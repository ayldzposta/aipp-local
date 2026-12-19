"""Generate closed Lean replay equalities from the two pinned Rust traces."""
import os
from pathlib import Path
import re
import sys
import subprocess

from p2_projection import checked
from p2_observe import ROOT, observe, run

SCRIPTS = ROOT / "scripts"
FRAME = re.compile(r"\((\d+), (\d+), (\d+), (None|Some\(\d+\)), \[([^\]]*)\]\)")


def slot(value):
    if value == "None":
        return "none"
    match = re.fullmatch(r"Some\((Int|Bool)\((-?\d+|true|false)\)\)", value)
    if not match:
        raise ValueError(value)
    return f"some (.{match[1].lower()} ({match[2]}))"


def stack(line):
    frames = list(FRAME.finditer(line))
    if not frames or line != "state [" + ", ".join(m[0] for m in frames) + "]":
        raise ValueError(line)
    result = []
    for m in frames:
        dest = "none" if m[4] == "None" else "some " + m[4][5:-1]
        slots = ", ".join(map(slot, m[5].split(", ")))
        result.append(f"⟨{m[1]}, {m[2]}, {m[3]}, {dest}, [{slots}]⟩")
    return "[" + ", ".join(result) + "]"


def certificate(rows, programs):
    if len(rows) != 31:
        raise ValueError("trace length")
    text = (SCRIPTS / "P2Step.lean").read_text() + "\nopen Scalar\n"
    for name, trace, output in (("add", rows[:9], [51, 10]),
                               ("nested", rows[9:], [51, 10, 52, 10])):
        width, body = programs[name]
        states = ",\n  ".join(map(stack, trace))
        text += f"""
def {name}Case : Program := {body}

def {name}Observed : List Stack := [
  {states}]

theorem {name}Replay : replay {name}Case {len(trace)} (start {width}) =
    some ({name}Observed, {output}) := by rfl
#print axioms {name}Replay
"""
    return text


def verify(folder, rows, programs):
    source = certificate(rows, programs)
    path = folder / "Replay.lean"
    path.write_text(source)
    stdout, stderr = run(["lean", path], ROOT)
    expected = [f"'{case}Replay' does not depend on any axioms" for case in ("add", "nested")]
    if stdout.splitlines() != expected or stderr:
        raise ValueError("axiom inventory")
    for label, old, new in [
        ("addition", "some (.int (3))", "some (.int (4))"),
        ("destination", "some 6, [none", "some 5, [none"),
        ("branch", "⟨2, 4, 0,", "⟨2, 3, 0,"),
        ("resume", "⟨3, 1, 2,", "⟨3, 1, 1,"),
        ("output", "[51, 10, 52, 10]", "[52, 10, 51, 10]"),
        ("omitted", "[.jump 5]", "[]"),
    ]:
        if old not in source:
            raise ValueError(label)
        control = folder / (label + ".lean")
        control.write_text(source.replace(old, new, 1))
        result = subprocess.run(["lean", control], capture_output=True, text=True, timeout=60)
        print("lean", control, "exit", result.returncode, flush=True)
        (folder / (label + ".log")).write_text(result.stdout + result.stderr)
        if result.returncode != 1 or "error: tactic 'rfl' failed" not in result.stdout or result.stdout.count("error:") != 1:
            raise ValueError("unexpected control result " + label)


if __name__ == "__main__":
    os.environ["ELAN_TOOLCHAIN"] = "leanprover/lean4:v4.19.0"
    version, _ = run(["lean", "--version"], ROOT)
    if "4.19.0" not in version or "6caaee842e94" not in version:
        raise ValueError(version)
    out = Path(sys.argv[1]).resolve()
    out.mkdir()
    observed, stdout = observe(SCRIPTS / "p2_cases.rs", capture_stdout=True)
    (out / "programs.txt").write_text(stdout)
    programs = checked(stdout, (SCRIPTS / "p2_cases.expected").read_text())
    (out / "states.txt").write_text("\n".join(observed) + "\n")
    verify(out, observed, programs)
