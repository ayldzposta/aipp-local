"""Run from the repository root with a fresh output directory."""
from itertools import product
from pathlib import Path
import subprocess
import sys

out = Path(sys.argv[1]).resolve()
out.mkdir()
probe = out / "observe"


def run(*args, reject=False):
    result = subprocess.run(args, capture_output=True, text=True, timeout=180)
    print(*args, "exit", result.returncode, flush=True)
    print(result.stdout, result.stderr, sep="", end="")
    if reject:
        if result.returncode != 1 or "type mismatch" not in result.stdout.lower():
            raise ValueError("expected Lean equality rejection")
    else:
        result.check_returncode()
    return result.stdout


run("cargo", "build", "--locked", "--offline", "--lib")
run("rustc", "--edition=2021", "scripts/p2_overwrite.rs", "--extern",
    "aiplus=target/debug/libaiplus.rlib", "-L", "dependency=target/debug/deps", "-o", probe)
rows = run(probe).splitlines()
expected = {" ".join(str(x).lower() for x in bits)
            for bits in product([False, True], repeat=5) if bits[0] or not bits[3]}
if len(rows) != len(expected) or {r.split(" = ")[0].removeprefix("example : project ")
                                  for r in rows} != expected:
    raise ValueError("execution matrix drift")
model = Path("scripts/P2Overwrite.lean").read_text()
names = "emptyStable scalarStable objectHistory overwrite prunedRoot liveAlias aliasSurvives sweepOrder".split()
for i, row in enumerate(rows):
    name = f"observed{i}"
    names.append(name)
    model += row.replace("example", "theorem " + name) + f"\n#print axioms {name}\n"
proof = out / "Overwrite.lean"
proof.write_text(model)
if run("lean", proof).splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
    raise ValueError("axiom inventory drift")
for label, old, new in [
    ("lostScalar", "(some (.scalar 7))", "none"),
    ("lostRetained", "(some (.obj 0))", "none"),
    ("resurrected", "⟨none,", "⟨some (.obj 0),"),
    ("wrongWrite", "⟨none, (.obj 1)", "⟨none, (.obj 0)"),
    ("lostAlias", "⟨none, (.obj 1), true, true", "⟨none, (.obj 1), true, false"),
    ("fakeRoot", "⟨none, (.obj 1), false, false", "⟨none, (.obj 1), true, false"),
]:
    row = next(r for r in rows if old in r)
    path = out / (label + ".lean")
    path.write_text(Path("scripts/P2Overwrite.lean").read_text() + row.replace(old, new) + "\n")
    run("lean", path, reject=True)
