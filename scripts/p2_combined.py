"""Bind both collections and the failed retry at one unwind dispatch."""
import ast
from dataclasses import replace
from pathlib import Path
import sys

import p2_retry
from p2_dual import PREFIX
from p2_frames import instrument
from p2_pressure import CAUSES, SCRIPTS, collect, run
from p2_unwind import lines


def parse(log, *, modes=range(4)):
    pairs = lines(log, "PAIR ")
    for row, line in zip(p2_retry.parse(log, modes=modes), pairs, strict=True):
        header, phases, survivors = line.split(" | ")
        if header != f"PAIR {row.index}" or row.index != 255:
            raise ValueError("misaligned dual dispatch")
        yield row, ast.literal_eval(phases), ast.literal_eval(survivors)


def observe(tree, mir, log):
    observed = instrument(tree, mir, "combined_replay")
    expected = [f"POST {r.index} {phase} {r.frame-1} {r.mask % (1 << (r.frame-1))}"
                for r, _, _ in parse(log) for phase in (0, 1)]
    if lines(observed, "POST ") != expected or any(
            lines(observed, tag) != lines(log, tag) for tag in ("PAIR ", "RETRY ")):
        raise ValueError("combined observation mismatch")


def generate(cases):
    source, names = p2_retry.generate([])
    source, end = source.rsplit("end Retry", 1)
    source += (SCRIPTS / "P2Combined.lean").read_text()
    prefix = PREFIX + "Frames.Mixed.Interrupt.Unwind.Retry."
    names.append(prefix + "combinedSafe")
    for i, (r, phases, first) in enumerate(cases):
        ks = [(r.mask >> k) & 1 for k in range(r.n)]
        popped = r.mode == 3
        old = 0 if popped else len(r.costs)
        temp = "[]" if popped else f"[lastText 1 {ks},lastText 1 {ks}]"
        reason = [1, 2, 3, 2][r.mode]
        source += f"""
def periodic{i} : Scan := ({r.pending},{r.roots},{r.edges},{first})
def pressure{i} : Scan := ({r.pending},{r.roots},{r.edges},{r.live})
theorem schedule{i} :
    (({r.index}+1)%256, expectedScan {ks} {r.frame}, expectedScan {ks} {r.frame},
     ({temp} : List Nat), (observe (pendingExits {ks}) 0 {r.primary}).printed.take {1+int(popped)}) =
    (0,periodic{i},pressure{i},{r.temporary},{r.printed}) := rfl
theorem scans{i} :
    (valid periodic{i},valid pressure{i},every (fun x => has x periodic{i}.2.1) {r.temporary}) =
    (true,true,true) := rfl
theorem failure{i} :
    (compose ⟨{r.objects},{r.limit}⟩ {r.cost} (slot {old}) true
       (ledger {first} 0 {r.costs}) (ledger {r.live} 0 {r.costs}),
     {r.kept}+{r.cost}, {r.cause}, ({phases} : List Nat)) =
    (⟨{phases},{r.before},{r.kept},.{CAUSES[r.cause]},
      ⟨{r.after},false,some (slot {r.old},slot {r.restored})⟩⟩,
     {r.limit}+{int(r.mode != 0)}, {reason}, [0,1]) := rfl
"""
        for stem in ("schedule", "scans", "failure"):
            names.append(prefix + stem + str(i))
            source += f"#print axioms {stem}{i}\n"
    return source + "end Retry" + end, names


def verify(folder, log):
    cases = list(parse(log))
    source, names = generate(cases)
    path = folder / "Combined.lean"
    path.write_text(source)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("combined axiom drift")
    (folder / "axioms.txt").write_text(inventory)
    (a, phases, first), (b, _, kept) = cases[-2:]
    for label, case in [
        ("reordered", (a, phases[::-1], first)),
        ("lostPeriodic", (a, phases, first[1:])),
        ("lostPressure", (replace(a, live=a.live[1:]), phases, first)),
        ("lostTemporary", (replace(a, temporary=a.temporary[:1]), phases, first)),
        ("lostExit", (replace(a, pending=a.pending[1:]), phases, first)),
        ("lostOld", (replace(a, restored=0), phases, first)),
        ("revivedBytes", (replace(b, before=sum(b.costs)), phases, kept)),
        ("chargedFailure", (replace(b, after=b.after+b.cost), phases, kept)),
    ]:
        path = folder / (label + ".lean")
        path.write_text(generate([case])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(retry=True, combined=True, observer=observe)
    (out / "observations.txt").write_text(log)
    verify(out, log)
