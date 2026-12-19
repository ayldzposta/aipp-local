"""Replay scalar arguments with a single observation point in a temporary source copy."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path.cwd()
MIR = ROOT / "src/mir.rs"
PROBE = ROOT / "evidence/p1-scalar-argument-visibility/probe.rs"
HOOK = """ if trace.is_none() {
   eprintln!("state {:?}", stack.iter().map(|f| (f.id,f.pc,f.ip,f.dest,&f.slots)).collect::<Vec<_>>());
 }
"""


def run(args, directory):
    print("+", *args, flush=True)
    result = subprocess.run(args, cwd=directory, capture_output=True, text=True, timeout=180)
    print(result.stdout, result.stderr, "exit", result.returncode, flush=True)
    result.check_returncode()
    return result.stdout, result.stderr


def observe_propagation(path):
    """Observe pending interpreter state in the temporary build only."""
    source = path.read_bytes()
    if hashlib.sha256(source).hexdigest() != "ee853f5400181fca91e478caa23a56ce68a69b03df70a52f512cae471703881a":
        raise ValueError("unexpected interpreter source")
    for site, hook in [
        (b"self.propagated=Some(V::Err(v));", b'eprintln!("vm pending");'),
        (b"let pending=self.propagated.take();", b'if pending.is_some(){eprintln!("vm suspend");}'),
        (b"self.propagated=None;result=Err(e);",
         b'if pending.is_some(){eprintln!("vm cancel {}",self.propagated.is_none());}'),
        (b"self.propagated=pending;",
         b'if self.propagated.is_some(){eprintln!("vm restore");}'),
    ]:
        if source.count(site) != 1:
            raise ValueError("ambiguous interpreter site")
        source = source.replace(site, site + hook)
    commit = b'=>self.propagated.take().ok_or_else(||error(n,"RUN003","missing propagated value"))'
    if source.count(commit) != 1:
        raise ValueError("interpreter commit site")
    source = source.replace(commit, b'=>{eprintln!("vm commit");' + commit[2:] + b'}')
    print("observed interpreter SHA256", hashlib.sha256(source).hexdigest())
    path.write_bytes(source)


def observe(probe=PROBE, *, capture_stdout=False, cases=(), unwind=False, cleanup=False, returns=False, propagation=False):
    os.environ.update(RUSTUP_TOOLCHAIN="1.75.0", CARGO_NET_OFFLINE="true")
    os.environ.pop("CARGO_TARGET_DIR", None)
    source = MIR.read_bytes()
    if hashlib.sha256(source).hexdigest() != "ba13571b250a9a87387927c599f0cc8c5a2ba2163e09672eb3dbcfe9663b52e9":
        raise ValueError("unexpected MIR source")
    run(["git", "rev-parse", "HEAD"], ROOT)
    run(["rustc", "-V"], ROOT)
    run(["cargo", "-V"], ROOT)
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        shutil.copytree(ROOT / "src", folder / "src")
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copyfile(ROOT / name, folder / name)
        marker = b" loop {\n if let Some(trace)=trace.as_deref_mut(){"
        if source.count(marker) != 1:
            raise ValueError("observation site")
        instrumented = source.replace(marker, b" loop {\n" + HOOK.encode() + marker.removeprefix(b" loop {\n"))
        if returns:
            # The return probe admits one invoke and observes the caller at every
            # dispatch, just before abort and before the caller is unwound.
            slot = b'if trace.is_none(){eprintln!("slot {:?}",stack[0].slots[ret_dst]);}'
            find = b'let ret_dst=m.blocks.iter().flat_map(|b| &b.instructions).find_map(|i| if let Inst::Invoke(Some(d),..)=i{Some(*d)}else{None}).unwrap();'
            clear = b'f.resumes.clear();f.resume_ids.clear();'
            abort = b'trace_terminal(&mut trace,crate::exceptional_machine::PanicState::Aborted)'
            if source.count(clear) != 1 or source.count(abort) != 1:
                raise ValueError("return observation sites")
            instrumented = source.replace(marker, find + b' loop {\n' + slot + marker.removeprefix(b" loop {\n"))
            instrumented = instrumented.replace(abort, slot + abort)
            invoke = b'Inst::Invoke(d,target,args,span)=>{let mut slots=free_slots'
            commit = b'parent.slots[d]=Some(v);if let Some(s)'
            if source.count(invoke) != 1 or source.count(commit) != 1:
                raise ValueError("transfer observation sites")
            old = b'if trace.is_none() && f.id==0{eprintln!("before {:?}",f.slots[ret_dst]);}'
            write = b'if trace.is_none() && parent.id==0{eprintln!("write {:?}",parent.slots[d]);}'
            instrumented = instrumented.replace(invoke, invoke.replace(b'let mut', old + b'let mut'))
            instrumented = instrumented.replace(commit, commit.replace(b'if let', write + b'if let'))
            enter = b'f.resumes.push(CleanupContinuation{cleanup_id:*t,resume:Some'
            if source.count(enter) != 1:
                raise ValueError("return payload observation site")
            saved = b'if trace.is_none(){if let CleanupReason::Return(Some(i))=reason{eprintln!("saved {:?}",f.slots[i]);}}'
            if propagation:
                prior = b'if trace.is_none() && parent.id==1{eprintln!("producer {:?}",parent.slots[d]);}'
                if instrumented.count(write) != 1:
                    raise ValueError("inner transfer site")
                instrumented = instrumented.replace(write, write + prior)
                observe_propagation(folder / "src/runtime.rs")
                # Observe the operand before IsOk and the rewrapped value before each cleanup.
                test = b'Inst::IsOk(d,a)=>{let Payload::Wrap(k,_)=heap.get'
                if source.count(test) != 1:
                    raise ValueError("missing Result branch")
                inspect = b'if trace.is_none(){let Payload::Wrap(k,Some(Value::Int(x)))=heap.get(get(&f.slots,*a)?)? else{panic!("bad operand")};eprintln!("operand {} {} {:?}",k,x,f.slots[*a]);}'
                instrumented = instrumented.replace(test, test.replace(b'=>{', b'=>{' + inspect))
                saved = b"""if trace.is_none(){
                    let (kind,i)=match reason{
                        CleanupReason::ResultPropagation(i)=>("propagation",Some(i)),
                        CleanupReason::Return(Some(i))=>("return",Some(i)),
                        _=>("other",None)};
                    if let Some(i)=i{
                        let Payload::Wrap(k,Some(Value::Int(x)))=heap.get(get(&f.slots,i)?)? else{panic!("bad result")};
                        eprintln!("pending {} {} {}",kind,k,x);
                        eprintln!("saved {:?}",f.slots[i]);
                    }
                }"""
            instrumented = instrumented.replace(enter, saved + enter)
            before = b'let cancel=f.resumes.iter().any(|c|matches!(c.reason,CleanupReason::Return(Some(_))|CleanupReason::ResultPropagation(_)));'
            after = b'if trace.is_none(){if cancel{eprintln!("cancel {} {}",f.id,f.resumes.len());}if f.id==0{eprintln!("slot {:?}",f.slots[ret_dst]);}}'
            instrumented = instrumented.replace(clear, before + clear + after)
        if unwind:
            pop = b"stack.pop();}else{trace_terminal"
            if instrumented.count(pop) != 1:
                raise ValueError("unwind observation site")
            hook = b'if trace.is_none(){eprintln!("pop {:?}",(f.id,f.pc,f.ip,f.dest,&f.slots));}'
            instrumented = instrumented.replace(pop, hook + pop)
        if cleanup:
            close = b"h.close();"
            abort = b"trace_terminal(&mut trace,crate::exceptional_machine::PanicState::Aborted)"
            if not unwind or instrumented.count(close) != 1 or instrumented.count(abort) != 1:
                raise ValueError("cleanup observation sites")
            instrumented = instrumented.replace(
                close, close + b'if trace.is_none(){eprintln!("closed {}",h.is_closed());}')
            instrumented = instrumented.replace(
                abort, b'if trace.is_none(){for frame in stack.iter().rev(){eprintln!("atAbort {}",frame.id);}}' + abort)
        print("instrumented SHA256", hashlib.sha256(instrumented).hexdigest())
        outputs = []
        for tree in (ROOT, folder):
            if tree == folder:
                (tree / "src/mir.rs").write_bytes(instrumented)
            run(["cargo", "build", "--locked", "--offline", "--lib"], tree)
            flags = ["--cfg", "observe_frames"] if tree == folder and capture_stdout else []
            run(["rustc", "--edition=2021", *flags, probe, "--extern", "aiplus=target/debug/libaiplus.rlib",
                 "-L", "dependency=target/debug/deps", "-o", folder / "probe"], tree)
            outputs.append(run([folder / "probe", *cases], tree))
        if outputs[0][1] or outputs[0][0] != outputs[1][0]:
            raise ValueError("production probe mismatch")
        rows = outputs[1][1].splitlines()
        return (rows, outputs[0][0]) if capture_stdout else rows


def expected(argument, constant):
    """Independent expectations for the two fixed lowerings in the P1 probe."""
    dest = 5 if constant else 4
    caller = [None] * (dest + 1)
    callee = caller.copy()

    def frame(index, ip, slots):
        values = ", ".join("None" if v is None else f"Some(Int({v}))" for v in slots)
        target = f"Some({dest})" if index else "None"
        return f"({index}, {index}, {ip}, {target}, [{values}])"

    yield f"state [{frame(0, 0, caller)}]"
    caller[0] = argument
    yield f"state [{frame(0, 1, caller)}]"
    caller[1] = argument
    yield f"state [{frame(0, 2, caller)}]"
    suspended = frame(0, 3, caller)
    callee[2] = argument
    yield f"state [{suspended}, {frame(1, 0, callee)}]"
    callee[3] = 3 if constant else argument
    yield f"state [{suspended}, {frame(1, 1, callee)}]"
    if constant:
        callee[4] = 3
        yield f"state [{suspended}, {frame(1, 2, callee)}]"
    caller[dest] = 3 if constant else argument
    yield f"state [{frame(0, 3, caller)}]"
    yield f"state [{frame(0, 4, caller)}]"


def check(rows):
    reference = [row for constant in (True, False) for value in (17, 29)
                 for row in expected(value, constant)]
    if rows != reference:
        raise ValueError("scalar frame mismatch")


if __name__ == "__main__":
    actual = observe()
    check(actual)
    # Swap only the unused parameter in the first callee entry.
    swapped = actual.copy()
    caller, _, _ = actual[3].partition("(1, 1,")
    _, _, other = actual[11].partition("(1, 1,")
    swapped[3] = caller + "(1, 1," + other
    try:
        check(swapped)
    except ValueError:
        print("30 scalar frame snapshots matched, swapped unused argument rejected")
    else:
        raise ValueError("undetected argument exchange")
