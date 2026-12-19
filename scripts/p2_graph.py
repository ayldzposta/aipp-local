"""Bind the TAC graph regression to an exact reachability proof per execution."""
import ast
from itertools import product
from pathlib import Path
import re
import subprocess
import sys

BASE = "emptyStable scalarStable objectHistory overwrite prunedRoot liveAlias aliasSurvives sweepOrder"
GRAPH = "hasMem appendCases waveSource sound bothTrue checked found exactClosure prunedButReachable"
BOOL = ("false", "true")


def observations(log):
    expected = set(product((2, 3, 5), BOOL, BOOL, BOOL))
    for row in log.splitlines():
        if not row.startswith("GRAPH "):
            continue
        _, depth, outer, read, double, prior, aborted, arrays = row.split(maxsplit=7)
        depth = int(depth)
        expected.remove((depth, outer, read, double))
        if prior not in BOOL or aborted not in BOOL:
            raise ValueError(row)
        parts = re.fullmatch(r"(\[[0-9, ]*\]) (\[[0-9, ()]*\]) (\[[0-9, ]*\])", arrays)
        if not parts:
            raise ValueError(row)
        roots, edges, live = map(ast.literal_eval, parts.groups())
        if live != sorted(set(live)):
            raise ValueError("noncanonical survivors")
        yield depth, outer, read, double, prior, aborted, roots, edges, live
    if expected:
        raise ValueError("missing graph cases")


def generate(rows):
    names = BASE.split() + ["Graph." + n for n in GRAPH.split()]
    proof = (Path("scripts/P2Overwrite.lean").read_text() +
             Path(__file__).with_name("P2Graph.lean").read_text())
    for i, (d, outer, read, double, prior, aborted, roots, edges, live) in enumerate(rows):
        proof += f"""
theorem shape{i} : shape {d} {outer} {read} {double} =
    ({roots}, {edges}, {prior}, {aborted}) := rfl
theorem closure{i} (j : Nat) :
    j ∈ {live} ↔ Reach {roots} {edges} j :=
  exactClosure (n := {d}) (by rfl) j
#print axioms shape{i}
#print axioms closure{i}
"""
        names.extend([f"Graph.shape{i}", f"Graph.closure{i}"])
    return proof + "end Graph\n", names


def verify(out, log):
    rows = list(observations(log))
    proof, names = generate(rows)
    path = out / "Graph.lean"
    path.write_text(proof)
    result = subprocess.run(["lean", path], text=True, capture_output=True, timeout=180)
    print("lean", path, "exit", result.returncode, result.stdout, result.stderr, sep="\n")
    result.check_returncode()
    if result.stdout.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("axiom inventory drift")
    row = next(r for r in rows if r[:4] == (2, "true", "false", "true"))
    for label, index, replacement in [
        ("hiddenRoot", 6, []), ("lostEdge", 7, row[7][1:]),
        ("wrongPrior", 4, "true"), ("wrongTerminal", 5, "false"),
        ("missingLeaf", 8, [1, 2]), ("extraObject", 8, [0, 1, 2, 3])
    ]:
        altered = list(row)
        altered[index] = replacement
        path = out / (label + ".lean")
        path.write_text(generate([altered])[0])
        result = subprocess.run(["lean", path], text=True, capture_output=True, timeout=90)
        print("lean", path, "exit", result.returncode, result.stdout, result.stderr, sep="\n")
        expected = "error: tactic 'rfl' failed" if index == 8 else "error: type mismatch"
        if result.returncode != 1 or expected not in result.stdout:
            raise ValueError(label)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    cmd = ["cargo", "test", "--locked", "--offline", "--test", "tac_graph", "--", "--nocapture"]
    result = subprocess.run(cmd, capture_output=True, text=True, timeout=600)
    print(*cmd, "exit", result.returncode, result.stderr)
    print(result.stdout)
    result.check_returncode()
    (out / "observations.txt").write_text(result.stdout)
    verify(out, result.stdout)
