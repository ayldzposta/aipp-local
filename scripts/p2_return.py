"""Check cancellation of a saved result when a return cleanup fails."""
import ast
import os
from pathlib import Path
import re
import sys

from p2_observe import ROOT, observe, run
from p2_steps import reject

# Registration order, oldest first. The caller owns registration zero.
CASES = {
    "normal": ("plain", "cm"),
    "panicExit": ("plain", "cp"),
    "divideExit": ("plain", "cz"),
    "lastExit": ("plain", "pm"),
    "soleExit": ("plain", "z"),
    "abortExit": ("plain", "czp"),
    "seedSuccess": ("seed", "cm"),
    "seedPanic": ("seed", "cp"),
    "seedAbort": ("seed", "pz"),
    "listSuccess": ("managed", "cm"),
    "listPanic": ("managed", "cp"),
    "listDivide": ("managed", "cz"),
    "listLate": ("managed", "zm"),
    "listAbort": ("managed", "czp"),
}
FAULTS = {"p": ('panic("stop")', 6), "z": ("2/0", 2)}


def source(mode, actions):
    managed = mode == "managed"
    value = "[42]" if managed else "42"
    result = "List[Int]" if managed else "Int"
    access = "[0]" if managed else ""
    change = "x=[7];print(x[0])" if managed else "x=7;print(x)"
    bodies = {"c": "print(1)", "m": change, "p": change + ';panic("stop")',
              "z": change + ";print(2/0)"}
    cleanup = "".join("defer{" + bodies[a] + "};" for a in actions)
    return (f"fn f()->{result}{{var x={value};{cleanup}return x}}\n"
            f"fn main(){{defer{{print(9)}};print(f(){access})}}")


def cases():
    return [field for name, (mode, actions) in CASES.items()
            for field in (name, source(mode, actions), mode)]


def check_slots(rows, name, mode, failed, starts):
    if next(rows) != "begin " + name:
        raise ValueError("missing entry")
    slots, saved, cancelled = [], [], []
    before, writes = [], []
    for row in rows:
        if row == "end " + name:
            break
        if row.startswith("slot "):
            if not slots or slots[-1] != row[5:]:
                slots.append(row[5:])
        elif row.startswith("before "):
            before.append(row[7:])
        elif row.startswith("write "):
            writes.append(row[6:])
        elif row.startswith("saved "):
            saved.append(row[6:])
        elif row == "cancel 1 0":
            cancelled.append(len(saved))
        else:
            raise ValueError(row)
    else:
        raise ValueError("unterminated case")
    if not starts or len(saved) != starts or len(set(saved)) != 1:
        raise ValueError("return snapshot drift")
    pattern = r"Some\(Managed\(Handle\(([0-9]+)\)\)\)" if mode == "managed" else r"Some\(Int\((42)\)\)"
    match = re.fullmatch(pattern, saved[0])
    if not match or cancelled != ([starts] if failed else []):
        raise ValueError("cancellation or payload mismatch")
    expected = ["None"]
    if mode == "seed":
        expected.append("Some(Int(99))")
    if before != [expected[-1]] or writes != ([] if failed else [saved[0]]):
        raise ValueError("invalid transfer boundary")
    if not failed:
        expected.append(saved[0])
    if slots != expected:
        raise ValueError("destination drift " + name)
    def option(value):
        if value == "None":
            return "none"
        if value == "Some(Int(99))":
            return "(some 99)"
        if value != saved[0]:
            raise ValueError("unknown destination identity")
        return "some " + match[1]

    return match[1], option(before[0]), option(slots[-1]), option(writes[0] if writes else "None")


def compare(name, mode, actions, lines, rows):
    if next(lines) != "begin " + name:
        raise ValueError("trace order")
    trace_saved = next(lines)
    if mode == "managed":
        if not re.fullmatch(r"saved Managed\(Handle\([0-9]+\)\)", trace_saved):
            raise ValueError("expected managed snapshot")
    elif trace_saved != "saved Int(42)":
        raise ValueError("expected scalar snapshot")
    events = []
    for line in lines:
        if line.startswith("output "):
            output = ast.literal_eval(line[7:])
            break
        if not re.fullmatch(r"transfer|(?:returning|interrupted|completed|unwind|aborted) [0-9]+", line):
            raise ValueError(line)
        events.append("." + line)
    else:
        raise ValueError("missing output")
    terminal = next(lines).split()
    faults, digits, plan = [], [], []
    for i, action in reversed(list(enumerate(actions, 1))):
        if len(faults) < 2:
            digits.append(1 if action == "c" else 7)
        if action in FAULTS:
            faults.append(FAULTS[action])
            plan.append(f".fault {i} {FAULTS[action][1]}")
        else:
            plan.append(f".clean {i}")
    if not faults:
        digits.append(42)
    if len(faults) < 2:
        digits.append(9)
    if output != list("".join(f"{n}\n" for n in digits).encode()):
        raise ValueError("output " + name)
    stop = ("Finished", "Unhandled", "Aborted")[min(2, len(faults))]
    code = 0
    expected = [stop]
    if faults:
        site, code = faults[min(1, len(faults)-1)]
        start = source(mode, actions).encode().index(site.encode())
        expected += [f"RUN{code:03}", str(start), str(start + len(site.encode()))]
    if terminal != expected:
        raise ValueError((name, terminal, expected))
    starts = sum(e.startswith(".returning ") for e in events)
    token, old, destination, sent = check_slots(rows, name, mode, bool(faults), starts)
    # Handle numbers are execution-local. Rust checks exact identity in the traced
    # run. The general run supplies its own token for the same saved object.
    print(name, terminal, events, "destination", destination)
    return f"""
def {name}Observed : Result Nat :=
  ⟨[{', '.join(events)}], {destination}, {sent}, .{stop.lower()}, {code}⟩
theorem {name}Replay : execute {old} {token} [{', '.join(plan)}] = {name}Observed := by rfl
#print axioms {name}Replay
"""


def verify(folder, rows, stdout):
    records, slots = iter(stdout.splitlines()), iter(rows)
    proofs = {name: compare(name, *case, records, slots) for name, case in CASES.items()}
    if next(records, None) is not None or next(slots, None) is not None:
        raise ValueError("trailing observations")
    model = (ROOT / "scripts/P2Return.lean").read_text() + "\nopen ReturnPath\n"
    path = folder / "Return.lean"
    path.write_text(model + "".join(proofs.values()))
    out, err = run(["lean", path], ROOT)
    names = ["ReturnPath." + n for n in ("interruptedCancels", "unwindSafe",
                                        "faultCancels", "cleanCommit")]
    names += [name + "Replay" for name in proofs]
    if err or out.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("axiom inventory")
    for key, case, old, new in [
        ("missing", "panicExit", ".interrupted 2", ".completed 2"),
        ("forged", "listDivide", ".unwind 1", ".transfer, .unwind 1"),
        ("overwrite", "seedPanic", "(some 99), none", "(some 42), none"),
        ("lost", "seedAbort", "(some 99), none", "none, none"),
        ("stale", "soleExit", "none, none", "none, some 42"),
        ("wrongValue", "normal", "some 42, some 42", "some 7, some 7"),
        ("wrongStop", "abortExit", ".aborted, 2", ".unhandled, 2"),
    ]:
        proof = proofs[case]
        if old not in proof:
            raise ValueError(key)
        reject(folder, key, model + proof.replace(old, new, 1))


if __name__ == "__main__":
    os.environ["ELAN_TOOLCHAIN"] = "leanprover/lean4:v4.19.0"
    version, _ = run(["lean", "--version"], ROOT)
    if "4.19.0" not in version or "6caaee842e94" not in version:
        raise ValueError(version)
    folder = Path(sys.argv[1]).resolve()
    folder.mkdir()
    rows, stdout = observe(ROOT / "scripts/p2_return.rs", capture_stdout=True,
                           cases=cases(), returns=True)
    (folder / "events.txt").write_text("\n".join(rows) + "\n")
    (folder / "audit.txt").write_text(stdout)
    verify(folder, rows, stdout)
