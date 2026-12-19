"""Check scalar RUN002 diagnostics and cleanup-free frame removal against Lean."""
import os
from pathlib import Path
import sys

from p2_observe import ROOT, observe, run
from p2_projection import decode
from p2_steps import SCRIPTS, stack, reject


def scenarios():
    minimum = "(0-9223372036854775807-1)"
    for name, expr, fault in [
        ("addHigh", "9223372036854775807+1", "overflow"),
        ("addLow", minimum + "+(0-1)", "overflow"),
        ("subLow", "0-9223372036854775807-2", "overflow"),
        ("subHigh", "9223372036854775807-(0-1)", "overflow"),
        ("mulHigh", "3037000500*3037000500", "overflow"),
        ("mulLow", minimum + "*2", "overflow"),
        ("divHigh", minimum + "/(0-1)", "overflow"),
        ("remHigh", minimum + "%(0-1)", "overflow"),
        ("divZero", "5/0", "zeroDivisor"),
        ("remZero", "5%0", "zeroDivisor"),
    ]:
        yield name, f"fn main(){{print(7);print({expr});print(8)}}", expr, "7\n", fault
    yield "firstFault", "fn main(){print(1/0);print(2%0)}", "1/0", "", "zeroDivisor"
    yield "untakenFault", (
        "fn main(){if false{print(4/0)}else{print(2);print(1%0)}}"
    ), "1%0", "2\n", "zeroDivisor"
    # Successful intermediate results distinguish truncation from floor division.
    yield "signedPrefix", (
        "fn main(){print((0-7)/3+5);print((0-7)%3+5);print(3*4);print(8/0)}"
    ), "8/0", "3\n4\n12\n", "zeroDivisor"
    for name, expr, arg, fault in [
        ("nestedAdd", "x+1", 9223372036854775807, "overflow"),
        ("nestedDiv", "9/x", 0, "zeroDivisor"),
    ]:
        source = (f"fn fail(x:Int)->Int{{print(6);return {expr}}}\n"
                  "fn relay(x:Int)->Int{return fail(x)}\n"
                  f"fn main(){{print(7);print(relay({arg}));print(8)}}")
        yield name, source, expr, "7\n6\n", fault


def certificate(case, lines, events):
    name, source, expr, output, reason = case
    header, projection, terminal = lines
    label, dump = header.split(" ", 1)
    width, body = decode(dump, spans=True)
    if label != name or projection != f"projection {width} {body}":
        raise ValueError("arithmetic projection " + name)
    lo = source.encode().index(expr.encode())
    hi = lo + len(expr.encode())
    expected = list(output.encode())
    if terminal != f"Unhandled RUN002 {lo} {hi} {expected}":
        raise ValueError("diagnostic " + name)
    if next(events) != "begin " + name:
        raise ValueError("missing entry")
    states, popped = [], []
    for event in events:
        if event == "end " + name:
            break
        if event.startswith("state ") and not popped:
            states.append(stack(event))
        elif event.startswith("pop "):
            popped.append(stack("state [" + event[4:] + "]")[1:-1])
        else:
            raise ValueError("invalid unwind order")
    else:
        raise ValueError("missing termination")
    if not states or not popped:
        raise ValueError("empty trace")
    return f"""
def {name}Case : Program := {body}
def {name}Observed : List Stack := [{', '.join(states)}]
def {name}Error : Unhandled :=
  ⟨"RUN002", .{reason}, {lo}, {hi}, [{', '.join(popped)}], {expected}⟩
theorem {name}Replay : replayError {name}Case {len(states)} (start {width}) =
    some ({name}Observed, {name}Error) := by rfl
#print axioms {name}Replay
"""


def verify(folder, cases, rows, stdout):
    lines = stdout.splitlines()
    if len(lines) != 3 * len(cases):
        raise ValueError("result count")
    events = iter(rows)
    proofs = {case[0]: certificate(case, lines[i*3:i*3+3], events)
              for i, case in enumerate(cases)}
    if next(events, None) is not None or len(proofs) != len(cases):
        raise ValueError("trace inventory")
    model = (SCRIPTS / "P2Step.lean").read_text() + "\nopen Scalar\n"
    path = folder / "Errors.lean"
    lemma = (SCRIPTS / "P2Failure.lean").read_text()
    path.write_text(model + lemma + "".join(proofs.values()))
    out, err = run(["lean", path], ROOT)
    names = ["Scalar.noNormalStep", *(f"{k}Replay" for k in proofs)]
    if err or out.splitlines() != [f"'{k}' does not depend on any axioms" for k in names]:
        raise ValueError("axiom inventory")
    for key, old, new in [
        ("cause", ".zeroDivisor,", ".overflow,"),
        ("code", '"RUN002"', '"RUN004"'),
        ("span", ".zeroDivisor, 25,", ".zeroDivisor, 24,"),
        ("output", "[55, 10, 54, 10]", "[55, 10, 54, 10, 56, 10]"),
        ("unwind", "[⟨2, 2,", "[⟨1, 2,"),
        ("write", "none, none]⟩], [55, 10]", "some (.int (0)), none]⟩], [55, 10]"),
        ("safe", "(.int (9223372036854775807))", "(.int (9223372036854775806))"),
    ]:
        proof = proofs[{"output": "nestedDiv", "unwind": "nestedDiv", "safe": "addHigh"}.get(key, "divZero")]
        if old not in proof:
            raise ValueError(key)
        # For the safe input change every observed copy as well as the literal.
        reject(folder, key, model + proof.replace(old, new, -1 if key == "safe" else 1))


if __name__ == "__main__":
    os.environ["ELAN_TOOLCHAIN"] = "leanprover/lean4:v4.19.0"
    version, _ = run(["lean", "--version"], ROOT)
    if "4.19.0" not in version or "6caaee842e94" not in version:
        raise ValueError(version)
    folder = Path(sys.argv[1]).resolve()
    folder.mkdir()
    cases = list(scenarios())
    args = [field for case in cases for field in case[:4]]
    rows, stdout = observe(SCRIPTS / "p2_errors.rs", capture_stdout=True, cases=args, unwind=True)
    (folder / "events.txt").write_text("\n".join(rows) + "\n")
    (folder / "programs.txt").write_text(stdout)
    verify(folder, cases, rows, stdout)
