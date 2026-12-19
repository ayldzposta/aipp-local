"""Verify the cleanup-only projection after a first fault in straight-line call chains."""
import ast
import os
from pathlib import Path
import re
import sys
from tempfile import TemporaryDirectory

from p2_observe import ROOT, observe, run
from p2_steps import reject

# Caller first, registrations in source order. Only the leaf may own a file.
CASES = {
    "lifo": (["123"], 2),
    "panicPrimary": (["12"], 6),
    "nested": (["1", "23", "45"], 2),
    "emptyMiddle": (["1", "", "3"], 6),
    "abortSame": (["1p"], 2),
    "abortOuter": (["1z", "2", "3"], 6),
    "abortInner": (["1", "2", "3z4"], 2),
    "abortMiddle": (["1", "2p", "3"], 6),
    "fileOrder": (["1", "scs"], 2),
    "filePanic": (["1", "sc"], 6),
    "closeBeforeAbort": (["1", "spc"], 2),
    "abortBeforeClose": (["1", "scz"], 6),
}
PRIMARY = {2: "print(1/0)", 6: 'panic("first")'}
BODIES = {
    "s": ("print(file_closed(h))", ".status"),
    "c": ("file_close(h)", ".close"),
    "p": ('print(8);panic("second")', ".fail 8 6"),
    "z": ("print(9);print(2/0)", ".fail 9 2"),
}


def inputs(frames, primary):
    functions, model, registered = [], [], []
    for i, bodies in enumerate(frames):
        name = "main" if i == 0 else f"f{i}"
        file = "c" in bodies
        signature = "->Result[Bool,String]" if file else ""
        stmts = ['let h=file_open("Cargo.toml")?'] if file else []
        entries = []
        for action in bodies:
            src, op = BODIES.get(action, (f"print({action})", f".emit {action}"))
            stmts.append("defer{" + src + "}")
            entries.append(f"({len(registered)}, {op})")
            registered.append((i, len(registered)))
        model.append(f"⟨{i}, [{', '.join(entries)}]⟩")
        stmts.append(f"f{i+1}()" if i+1 < len(frames) else PRIMARY[primary])
        if file:
            stmts.append("return Ok(true)")
        functions.append(f"fn {name}(){signature}" + "{" + ";".join(stmts) + "}")
    return "\n".join(reversed(functions)), "[" + ", ".join(model) + "]", registered


def section(lines, name):
    if next(lines) != "begin " + name:
        raise ValueError("case order")
    popped, retained, closes = [], [], []
    for line in lines:
        if line == "end " + name:
            return popped, retained, closes
        if line.startswith("state "):
            continue
        if line.startswith("pop "):
            popped.append(int(re.match(r"pop \(([0-9]+),", line)[1]))
        elif line.startswith("atAbort "):
            retained.append(int(line.split()[1]))
        elif line == "closed true":
            closes.append(True)
        else:
            raise ValueError(line)
    raise ValueError("missing frame boundary")


def compare(name, frames, primary, lines, events):
    source, model, expected = inputs(frames, primary)
    popped, retained, closes = section(events, name)
    if next(lines) != "begin " + name:
        raise ValueError("trace inventory")
    history = {key: [] for key in ("Registered", "Executing", "Completed", "Aborted")}
    at_abort = []
    for row in lines:
        if row.startswith("output "):
            output = ast.literal_eval(row[7:])
            break
        if row.startswith("atAbort "):
            at_abort.append(int(row.split()[1]))
        else:
            phase, frame, registration = row.split()
            history[phase].append((int(frame), int(registration)))
    else:
        raise ValueError("missing output")
    if history["Registered"] != expected or retained != at_abort or len(closes) > 1:
        raise ValueError("registration, frame or close mismatch")
    terminal, code, start, end = next(lines).split()
    if terminal not in ("Unhandled", "Aborted") or code not in ("RUN002", "RUN006"):
        raise ValueError("terminal")
    site = source.encode()[int(start):int(end)].decode()
    failure = next((action for action in "".join(frames)[::-1] if action in "pz"), None)
    expected_site = {"p": 'panic("second")', "z": "2/0"}.get(
        failure, 'panic("first")' if primary == 6 else "1/0")
    if site != expected_site or int(start) != source.encode().index(expected_site.encode()):
        raise ValueError("diagnostic site " + site)
    if not isinstance(output, list) or any(type(x) is not int or not 0 <= x < 256 for x in output):
        raise ValueError("bytes")
    print(name, history, popped, retained, output, terminal, code, site)
    return f"""
def {name}Frames : List Frame := {model}
def {name}Observed : Result :=
  ⟨{history['Executing']}, {history['Completed']}, {history['Aborted']},
   {popped}, {retained}, {output}, {str(bool(closes)).lower()}, .{terminal.lower()}, {int(code[3:])}⟩
theorem {name}Replay : run {primary} (schedule {name}Frames) false = {name}Observed := by rfl
#print axioms {name}Replay
theorem {name}Unique :
    (run {primary} (schedule {name}Frames) false).started.Nodup ∧
    (run {primary} (schedule {name}Frames) false).popped.Nodup :=
  ⟨noRedispatch _ _ _ (by decide), noDoublePop _ _ _ (by decide)⟩
#print axioms {name}Unique
"""


def verify(folder, rows, stdout):
    events, lines = iter(rows), iter(stdout.splitlines())
    proofs = {name: compare(name, *case, lines, events) for name, case in CASES.items()}
    if next(lines, None) is not None or next(events, None) is not None:
        raise ValueError("trailing records")
    model = Path(__file__).with_name("P2Cleanup.lean").read_text() + "\nopen Cleanup\n"
    path = folder / "Cleanup.lean"
    path.write_text(model + "".join(proofs.values()))
    out, err = run(["lean", path], ROOT)
    names = ["Cleanup." + n for n in ("dispatchPrefix", "unhandledDrains", "registrationsAccounted", "stackAccounted",
                                      "doubleFaultStops", "staysClosed", "noRedispatch", "noDoublePop")]
    names += [name + suffix for name in proofs for suffix in ("Replay", "Unique")]
    if err or out.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("axiom inventory")
    for label, case, old, new in [
        ("order", "lifo", "[(0, 2), (0, 1)", "[(0, 1), (0, 2)"),
        ("duplicate", "lifo", "[(0, 2), (0, 1)", "[(0, 2), (0, 2)"),
        ("pop", "nested", "[2, 1, 0]", "[2, 0]"),
        ("lost", "abortSame", "[(0, 0), (0, 1)]", "[(0, 1)]"),
        ("continue", "abortSame", "[56, 10]", "[56, 10, 49, 10]"),
        ("terminal", "abortSame", ".aborted, 6", ".unhandled, 2"),
        ("close", "fileOrder", "true, .unhandled", "false, .unhandled"),
        ("earlyClose", "abortBeforeClose", "false, .aborted", "true, .aborted"),
    ]:
        if old not in proofs[case]:
            raise ValueError(label)
        reject(folder, label, model + proofs[case].replace(old, new, 1))


if __name__ == "__main__":
    os.environ["ELAN_TOOLCHAIN"] = "leanprover/lean4:v4.19.0"
    version, _ = run(["lean", "--version"], ROOT)
    if "4.19.0" not in version or "6caaee842e94" not in version:
        raise ValueError(version)
    folder = Path(sys.argv[1]).resolve()
    folder.mkdir()
    args = [v for name, case in CASES.items() for v in (name, inputs(*case)[0])]
    rows, stdout = observe(ROOT / "scripts/p2_cleanup.rs", capture_stdout=True,
                           cases=args, unwind=True, cleanup=True)
    (folder / "events.txt").write_text("\n".join(rows) + "\n")
    (folder / "audit.txt").write_text(stdout)
    verify(folder, rows, stdout)
    # observe() built the unmodified library in ROOT as well as the temporary copy.
    with TemporaryDirectory() as tmp:
        binary = Path(tmp) / "resources"
        run(["rustc", "--edition=2021", Path(__file__).with_name("p2_resources.rs"),
             "--extern", "aiplus=target/debug/libaiplus.rlib",
             "-L", "dependency=target/debug/deps", "-o", binary], ROOT)
        counts, errors = run([binary], ROOT)
        if errors:
            raise ValueError("unexpected resource diagnostic")
        (folder / "resources.txt").write_text(counts)
