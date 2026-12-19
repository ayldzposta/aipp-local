"""Bind shrinking unwind stacks and repeated GC events to Lean certificates."""
import ast
from itertools import product
from pathlib import Path
import sys

import p2_interrupt
from p2_frames import instrument
from p2_pressure import SCRIPTS, collect, run


def lines(log, prefix):
    return [line for line in log.splitlines() if line.startswith(prefix)]


def observe(tree, mir, baseline):
    observed = instrument(tree, mir, "unwind_replay")
    expected = []
    for line in lines(baseline, "GC "):
        _, _, mask, _, _, _, frame, index, phase, *_ = line.split()
        count = int(frame) - 1
        expected.append(f"POST {index} {phase} {count} {int(mask) % (1 << count)}")
    if (lines(observed, "POST ") != expected or
            lines(observed, "GC ") != lines(baseline, "GC ")):
        raise ValueError("unwind observer drift")


def parse(log):
    rows = iter(lines(log, "GC "))
    for (n, mask), second, primary, mode in product(
            [(3, 2), (3, 5), (4, 5), (4, 10)], (0, 2), (2, 6), (0, 1)):
        scans = []
        for f in range(n, 1, -1):
            header, saved, roots, edges, live, printed = next(rows).split(" | ")
            fields = header.split()[1:]
            index = [511, 515, 767][n-f] if mode else 511 + 256*(n-f)
            if list(map(int, fields[:-2])) != [
                    n, mask, second, primary, mode, f, index, int(mode and f == n-1)]:
                raise ValueError("wrong GC schedule")
            outcome = (ast.literal_eval(printed), int(fields[-2]), fields[-1])
            if scans and outcome != previous:
                raise ValueError("inconsistent unwind outcome")
            previous = outcome
            scans.append(tuple(map(ast.literal_eval, (saved, roots, edges, live))))
        yield [(mask >> k) & 1 for k in range(n)], second, primary, scans, outcome
    if next(rows, None) is not None:
        raise ValueError("unexpected GC")


def generate(cases):
    source, names = p2_interrupt.generate([])
    source, end = source.rsplit("end Interrupt", 1)
    source += (SCRIPTS / "P2Unwind.lean").read_text()
    prefix = p2_interrupt.PREFIX + "Frames.Mixed.Interrupt.Unwind."
    names.append(prefix + "outerReachable")
    for i, (ks, second, primary, scans, (printed, error, aborted)) in enumerate(cases):
        frames = list(range(len(ks), 1, -1))
        source += f"""
def history{i} : List Scan := {scans}
theorem shape{i} : ({frames} : List Nat).map (expectedScan {ks}) = history{i} := rfl
theorem closure{i} : every valid history{i} = true := rfl
theorem outcome{i} :
    (let t := observe (pendingExits {ks}) {second} {primary}
     (t.snapshots.take {len(scans)}, t.printed, t.error, t.aborted)) =
    (history{i}.map (fun s => s.1.map (fun p => p.2.2.1)), {printed}, {error}, {aborted}) := rfl
"""
        for stem in ("shape", "closure", "outcome"):
            names.append(prefix + stem + str(i))
            source += f"#print axioms {stem}{i}\n"
    return source + "end Unwind\nend Interrupt" + end, names


def verify(folder, log):
    cases = list(parse(log))
    source, names = generate(cases)
    path = folder / "Unwind.lean"
    path.write_text(source)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{name}' does not depend on any axioms" for name in names]:
        raise ValueError("unwind axiom drift")
    (folder / "axioms.txt").write_text(inventory)
    ks, second, primary, scans, outcome = cases[-1]
    saved, roots, edges, live = scans[-1]
    obj = saved[0][2]
    for label, bad in [
        ("lostRoot", (saved, [x for x in roots if x != obj], edges, live)),
        ("lostChild", (saved, roots, edges[1:], live)),
        ("lostWrapper", (saved, roots, edges, [x for x in live if x != obj])),
        ("revival", (scans[-2][0], roots, edges, live)),
        ("staleObject", (saved, roots, edges, live + [scans[0][3][-1]])),
    ]:
        path = folder / (label + ".lean")
        path.write_text(generate([(ks, second, primary, scans[:-1] + [bad], outcome)])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(unwind=True, observer=observe)
    (out / "observations.txt").write_text(log)
    verify(out, log)
