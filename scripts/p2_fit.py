"""Pair periodic-only success with a one-byte-short failure on identical MIR."""
import ast
from dataclasses import dataclass, replace
from pathlib import Path
import sys

import p2_combined
from p2_dual import PREFIX
from p2_frames import instrument
from p2_pressure import SCRIPTS, collect, run
from p2_unwind import lines


@dataclass(frozen=True)
class Fit:
    limit: int
    before: int
    kept: int
    after: int
    pending: list
    printed: list


def parse(log):
    failures = p2_combined.parse(log, modes=(3,))
    for case, line in zip(failures, lines(log, "FIT "), strict=True):
        r = case[0]
        head, *values = line.split(" | ")
        n, mask, primary, index, limit, cost, before, kept, after = map(int, head.split()[1:])
        pending, roots, edges, live, costs, printed = map(ast.literal_eval, values)
        if (n, mask, primary, index, cost, roots, edges, live, costs) != (
                r.n, r.mask, r.primary, r.index, r.cost, r.roots, r.edges, r.live, r.costs):
            raise ValueError("paired inputs or periodic observations diverged")
        yield case, Fit(limit, before, kept, after, pending, printed)


def observe(tree, mir, log):
    observed = instrument(tree, mir, "fit_replay")
    expected = [f"POST {r.index} {phase} {r.frame-1} {r.mask % (1 << (r.frame-1))}"
                for (r, _, _), _ in parse(log) for phase in (0, 0, 1)]
    if lines(observed, "POST ") != expected or any(
            lines(observed, tag) != lines(log, tag) for tag in ("FIT ", "PAIR ", "RETRY ")):
        raise ValueError("paired observer drift")


def generate(rows):
    source, names = p2_combined.generate([case for case, _ in rows])
    source, end = source.rsplit("end Retry", 1)
    source += (SCRIPTS / "P2Fit.lean").read_text()
    prefix = PREFIX + "Frames.Mixed.Interrupt.Unwind.Retry."
    names.append(prefix + "exactFitSafe")
    for i, ((r, _, _), fit) in enumerate(rows):
        ks = [(r.mask >> k) & 1 for k in range(r.n)]
        source += f"""
theorem boundary{i} :
    (let lim : Limits := ⟨{r.objects},{fit.limit}⟩
     let costs : List Nat := {r.costs}
     let state := ledger periodic{i}.2.2.2 0 costs
     (cause lim costs.length costs.sum {r.cost}, {r.limit}+1,
      compose lim {r.cost} none true state (0,0))) =
    (.both, {fit.limit}, ⟨[0],{fit.before},{fit.kept},.fits,⟨{fit.after},true,none⟩⟩) := rfl
theorem preserved{i} :
    (periodic{i}.1.map (fun p => (p.1,p.2.1,p.2.2.1)),
     (observe (pendingExits {ks}) 0 {r.primary}).printed, {fit.before}+{r.cost}, {fit.after}) =
    ({fit.pending}, {fit.printed}, {fit.limit}, {fit.limit}) := rfl
"""
        for stem in ("boundary", "preserved"):
            names.append(prefix + stem + str(i))
            source += f"#print axioms {stem}{i}\n"
    return source + "end Retry" + end, names


def verify(folder, log):
    rows = list(parse(log))
    source, names = generate(rows)
    path = folder / "Fit.lean"
    path.write_text(source)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("fit axiom drift")
    (folder / "axioms.txt").write_text(inventory)
    case, fit = rows[-1]
    for label, bad in [
        ("short", replace(fit, limit=fit.limit-1)),
        ("spare", replace(fit, limit=fit.limit+1)),
        ("lostExit", replace(fit, pending=fit.pending[1:])),
        ("falseCharge", replace(fit, after=fit.kept)),
        ("falseReclaim", replace(fit, kept=fit.kept-1)),
        ("lostUnwind", replace(fit, printed=fit.printed[:-1])),
    ]:
        path = folder / (label + ".lean")
        path.write_text(generate([(case, bad)])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(retry=True, combined=True, fit=True, observer=observe)
    (out / "observations.txt").write_text(log)
    verify(out, log)
