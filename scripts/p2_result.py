"""Replay Result propagation and contrast it with the success branch of ?."""
import ast
import os
from pathlib import Path
import re
import sys

from p2_observe import ROOT, observe, run
from p2_return import check_slots, FAULTS
from p2_steps import reject

# Actions in registration order. The caller registers cleanup zero.
CASES = {
    "localClean": ("err", "cm", 42),
    "localPanic": ("err", "cp", 42),
    "localDivide": ("err", "cz", 42),
    "localLate": ("err", "pm", 42),
    "localSole": ("err", "z", 42),
    "localDouble": ("err", "czp", 42),
    "localReverse": ("err", "pz", 42),
    "pairA": ("err", "cp", 17),
    "pairB": ("err", "cp", 29),
    "innerClean": ("errCall", "cm", 42),
    "innerPanic": ("errCall", "cp", 42),
    "innerLate": ("errCall", "zm", 42),
    "innerDouble": ("errCall", "czp", 42),
    "okClean": ("ok", "cm", 42),
    "okPanic": ("ok", "cp", 42),
    "okNested": ("okCall", "cm", 42),
}


def source(mode, actions, payload):
    nested = mode.endswith("Call")
    tag = "Err" if mode.startswith("err") else "Ok"
    value = f"{tag}({payload})"
    producer = f"fn g()->Result[Int,Int]{{return {value}}}\n" if nested else ""
    init = "" if nested else f"let r:Result[Int,Int]={value};"
    operand = "g()" if nested else "r"
    bodies = {"c": "print(1)", "m": "print(7)", "p": 'print(7);panic("stop")',
              "z": "print(7);print(2/0)"}
    cleanup = "".join("defer{" + bodies[a] + "};" for a in actions)
    return (producer + f"fn f()->Result[Int,Int]{{{init}{cleanup}let x={operand}?;"
            "print(5);return Ok(x)}\nfn main(){defer{print(9)};f();print(8)}")


def capture(folder):
    args = [item for name, (mode, actions, payload) in CASES.items()
            for item in (name, source(mode, actions, payload), mode, str(payload))]
    rows, stdout = observe(ROOT / "scripts/p2_return.rs", capture_stdout=True,
                           cases=args, returns=True, propagation=True)
    (folder / "events.txt").write_text("\n".join(rows) + "\n")
    (folder / "audit.txt").write_text(stdout)
    return rows, stdout


def snapshot(name, rows, failed, starts, producer):
    section = [next(rows)]
    operand, pending, prior = [], [], []
    for row in rows:
        if row.startswith("producer "):
            if operand:
                raise ValueError("late producer")
            prior.append(row[9:])
        elif row.startswith("operand "):
            operand.append(row)
        elif row.startswith("pending "):
            pending.append(row)
        else:
            section.append(row)
        if row == "end " + name:
            break
    token, old, dest, sent = check_slots(iter(section), name, "managed", 0, failed, starts)
    if len(operand) != 1 or len(pending) != starts or len(set(pending)) != 1 or old != "none":
        raise ValueError("operand or cleanup inventory")
    source_value = re.fullmatch(r"operand (Err|Ok) (\d+) Some\(Managed\(Handle\((\d+)\)\)\)", operand[0])
    result = re.fullmatch(r"pending (propagation|return) (Err|Ok) (\d+)", pending[0])
    if not source_value or not result or source_value[3] == token:
        raise ValueError("expected a distinct rewrapped Result")
    if source_value.groups()[:2] != result.groups()[1:]:
        raise ValueError("changed tag or payload")
    if prior != ([f"Some(Managed(Handle({source_value[3]})))"] if producer else []):
        raise ValueError("producer did not supply the operand")
    expected_vm = []
    if result[1] == "propagation":
        expected_vm.append("vm pending")
        for i in range(starts):
            expected_vm += ["vm suspend", "vm cancel true" if failed and i+1 == starts else "vm restore"]
        if not failed:
            expected_vm.append("vm commit")
    signals = []
    for expected in expected_vm:
        observed = next(rows)
        if observed != expected:
            raise ValueError("interpreter propagation mismatch")
        signals.append("." + observed.split()[1])
    tag = "error" if result[2] == "Err" else "ok"
    value = f"(.{tag} {result[3]})"
    return result[1], value, signals, ["none" if v == "none" else "some " + value for v in (dest, sent)]


def compare(name, mode, actions, payload, lines, rows):
    nested = mode.endswith("Call")
    propagating = mode.startswith("err")
    if next(lines) != "begin " + name:
        raise ValueError("case order")
    tac = next(lines)
    if not re.fullmatch(r"saved Managed\(Handle\(\d+\)\)", next(lines)):
        raise ValueError("missing Result handle")
    events, routes = [], []
    producer = False
    for line in lines:
        if line.startswith("output "):
            output = ast.literal_eval(line[7:])
            break
        if line == "producer" and not events and not producer:
            producer = True
            continue
        if not re.fullmatch(r"transfer|(?:propagating|returning|interrupted|completed|unwind|aborted) [0-9]+", line):
            raise ValueError(line)
        if line.startswith(("propagating ", "returning ")):
            routes.append(line.split()[0])
        events.append("." + line.replace("propagating", "returning"))
    else:
        raise ValueError("missing terminal")
    terminal = next(lines).split()
    faults, plan, digits = [], [], []
    for i, action in reversed(list(enumerate(actions, 1))):
        if len(faults) < 2:
            digits.append(1 if action == "c" else 7)
        if action in FAULTS:
            faults.append(FAULTS[action])
            plan.append(f".fault {i} {faults[-1][1]}")
        else:
            plan.append(f".clean {i}")
    if not faults:
        digits.append(8)
    if len(faults) < 2:
        digits.append(9)
    continued = output[:2] == [53, 10]
    if continued:
        digits.insert(0, 5)
    if output != list("".join(f"{n}\n" for n in digits).encode()):
        raise ValueError("output mismatch")
    expected = ["Finished"]
    code = 0
    if faults:
        expr, code = faults[min(1, len(faults)-1)]
        start = source(mode, actions, payload).encode().index(expr.encode())
        expected = ["Aborted" if len(faults) > 1 else "Unhandled",
                    f"RUN{code:03}", str(start), str(start + len(expr))]
    if terminal != expected or tac != ("TAC Unsupported" if nested and faults else "TAC PASS"):
        raise ValueError((terminal, expected, tac))
    reason, value, signals, (dest, sent) = snapshot(name, rows, bool(faults), len(routes), producer)
    if set(routes) != {"propagating" if reason == "propagation" else "returning"}:
        raise ValueError("trace and general cleanup reasons differ")
    route = "propagate" if reason == "propagation" else "ordinary"
    inner = "some " + value if producer else "none"
    tag = "error" if propagating else "ok"
    if value != f"(.{tag} {payload})":
        raise ValueError("operand differs from fixture")
    print(name, tac, terminal, reason, "producer", producer, "destination", dest)
    return f"""
def {name}Observed : Observation Nat :=
  ⟨{inner}, .{route}, {str(continued).lower()}, [{", ".join(signals)}],
   ⟨[{', '.join(events)}], {dest}, {sent}, .{terminal[0].lower()}, {code}⟩⟩
theorem {name}Replay : question {str(nested).lower()} none (.{tag} {payload}) [{', '.join(plan)}] =
    {name}Observed := by rfl
#print axioms {name}Replay
"""


def verify(folder, rows, stdout):
    records, slots = iter(stdout.splitlines()), iter(rows)
    proofs = {name: compare(name, *case, records, slots) for name, case in CASES.items()}
    if next(records, None) is not None or next(slots, None) is not None:
        raise ValueError("unexpected trailing records")
    model = "".join(Path(__file__).with_name(file).read_text() for file in ("P2Return.lean", "P2Result.lean"))
    model += "\nopen ReturnPath Propagation\n"
    path = folder / "Result.lean"
    path.write_text(model + "".join(proofs.values()) + """
theorem cancelledPair : pairAObserved.outer = pairBObserved.outer := by rfl
#print axioms cancelledPair
""")
    out, err = run(["lean", path], ROOT)
    names = ["ReturnPath." + n for n in ("cancelledPayloadIndependent", "cleanTransfersOnce",
             "interruptedCancels", "unwindSafe", "faultCancels", "cleanCommit")]
    names += ["Propagation." + n for n in ("interruptedSignals", "noCommitAfterFault",
             "cancellationAtFirstFault", "interrupted", "priorTransfer", "noOuterLeak", "cleanPropagates")]
    names += [name + "Replay" for name in CASES] + ["cancelledPair"]
    if err or out.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("axiom inventory")
    for key, case, old, new in [
        ("falseCommit", "localLate", ".cancel]", ".commit]"),
        ("earlyCancel", "localClean", ".restore,", ".cancel,"),
        ("lostInner", "innerPanic", "some (.error 42)", "none"),
        ("leak", "innerLate", "none, none,", "some (.error 42), some (.error 42),"),
        ("resume", "localPanic", ".propagate, false", ".propagate, true"),
        ("confusion", "okClean", ".ordinary", ".propagate"),
        ("stale", "localDivide", ".interrupted", ".completed"),
        ("wrongPayload", "localClean", "some (.error 42)", "some (.error 7)"),
        ("doubleFault", "innerDouble", ".aborted, 2", ".unhandled, 6"),
    ]:
        if old not in proofs[case]:
            raise ValueError(key)
        reject(folder, key, model + proofs[case].replace(old, new, 1))


if __name__ == "__main__":
    os.environ["ELAN_TOOLCHAIN"] = "leanprover/lean4:v4.19.0"
    version, _ = run(["lean", "--version"], ROOT)
    if "4.19.0" not in version or "6caaee842e94" not in version:
        raise ValueError(version)
    folder = Path(sys.argv[1]).resolve()
    folder.mkdir()
    verify(folder, *capture(folder))
