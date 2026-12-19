"""Replay periodic and pressure collections at a single MIR dispatch."""
import ast
from dataclasses import dataclass, replace
from itertools import product
from pathlib import Path
import sys

from p2_pressure import BASE, GRAPH, PROOFS, CAUSES, SCRIPTS, collect, run, slot

DUAL = "sameLive sameLedger pruneTwice stableFailure periodicOnly"
PREFIX = "Graph.Pressure.Dual."


@dataclass(frozen=True)
class Case:
    seq: int
    depth: int
    mode: int
    objects: int
    limit: int
    base: int
    width: int
    entry: int
    before: int
    kept: int
    final: int
    issued: str
    rollback: str
    cause: int
    prior: int
    after: int
    costs: list
    requests: list
    events: list


def parse(log):
    expected = set(product((255, 511), (1, 2, 4), range(8)))
    for line in log.splitlines():
        if not line.startswith("DUAL "):
            continue
        header, *arrays = line.split(" | ")
        f = header.split()[1:]
        r = Case(*map(int, f[:11]), *f[11:13], *map(int, f[13:]), *map(ast.literal_eval, arrays))
        expected.remove((r.seq, r.depth, r.mode))
        if len(r.events) != 1 + (r.mode < 5) or len(r.costs) != r.depth + 2 + (r.mode >= 3):
            raise ValueError("event or charge inventory drift")
        if {r.issued, r.rollback} != {"false", "true"} or not 0 <= r.cause < len(CAUSES):
            raise ValueError("invalid outcome")
        if r.rollback == "false" and (r.prior or r.after):
            raise ValueError("rollback without failure")
        for _, roots, _, _, live in r.events:
            if live != sorted(set(live)) or roots != sorted(set(roots)):
                raise ValueError("noncanonical object set")
        yield r
    if expected:
        raise ValueError("incomplete dual GC matrix")


def generate(cases):
    source = "".join((SCRIPTS / f"P2{n}.lean").read_text()
                     for n in ("Overwrite", "Graph", "Pressure", "Dual"))
    names = BASE.split() + ["Graph." + n for n in GRAPH.split()]
    names.extend("Graph.Pressure." + n for n in PROOFS.split())
    names.extend(PREFIX + n for n in DUAL.split())
    for i, r in enumerate(cases):
        d, m = r.depth, r.mode
        lim = f"(⟨{r.objects}, {r.limit}⟩ : Limits)"
        costs, charge = r.costs[:-1], r.costs[-1]
        rollback = "none" if r.rollback == "false" else f"some ({slot(r.prior)}, {slot(r.after)})"
        keep = str(m == 4).lower()
        entry = slot(d + 2 if m >= 3 else 0)
        phases = [event[0] for event in r.events]
        first, last = r.events[0][-1], r.events[-1][-1]
        statements = {
            "setup": f"""(({r.seq}+1) % 256, charges {r.base} {r.width} {r.requests},
    limitsFor {d} {m} {costs} {charge}, ({entry} : Option Val)) =
    (0, {r.costs}, {lim}, {slot(r.entry)}) := rfl""",
        }
        for k, (_, roots, temp, edges, live) in enumerate(r.events):
            expected_temp = f"[{d},{d}]" if k else "[]"
            statements[f"event{k}_"] = f"""((fixture {d} {m}).1, ({expected_temp} : List Nat), chain {d}) =
    ({roots}, {temp}, {edges}) := rfl"""
            statements[f"reach{k}_"] = f"""∀ j : Nat, j ∈ {live} ↔ Reach {roots} {edges} j :=
  exactClosure (n := {d}) (by rfl)"""
            if k:
                statements["protectedPath"] = f"""∀ j : Nat, Reach {temp} {edges} j → j ∈ {live} :=
  fun _ path => temporaryClosure (roots := {roots}) (fuel := {d}) (by rfl) (by rfl) path"""
        statements["combined"] = f"""compose {lim} {charge} ({slot(r.entry)}) {keep}
    (ledger {first} 0 {costs}) (ledger {last} 0 {costs}) =
    ⟨{phases}, {r.before}, {r.kept}, .{CAUSES[r.cause]},
      ⟨{r.final}, {r.issued}, {rollback}⟩⟩ := rfl"""
        for stem, statement in statements.items():
            name = f"{stem}{i}"
            source += f"\ntheorem {name} : {statement}\n#print axioms {name}\n"
            names.append(PREFIX + name)
    return source + "end Dual\nend Pressure\nend Graph\n", names


def verify(folder, log):
    cases = list(parse(log))
    proof, names = generate(cases)
    path = folder / "Dual.lean"
    path.write_text(proof)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("dual axiom inventory drift")
    (folder / "axioms.txt").write_text(inventory)
    # Check the general ledger laws separately from the historical case inventory.
    base, base_names = generate([])
    balance = folder / "Balance.lean"
    balance.write_text(base + (SCRIPTS / "P2Balance.lean").read_text())
    names = base_names + [PREFIX + "editBalance", PREFIX + "hiddenEdit"]
    inventory = run("lean", balance)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("balance axiom inventory drift")
    (folder / "balance-axioms.txt").write_text(inventory)
    offsets = folder / "Offsets.lean"
    offsets.write_text(balance.read_text() + (SCRIPTS / "P2Offsets.lean").read_text())
    inventory = run("lean", offsets)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms"
                                  for n in names + [PREFIX + "offsetVisibility"]]:
        raise ValueError("offset axiom inventory drift")
    (folder / "offset-axioms.txt").write_text(inventory)
    rows = {r.mode: r for r in cases if r.seq == 255 and r.depth == 2}
    a, b = rows[3].events
    for label, mode, change in [
        ("offBoundary", 3, dict(seq=254)),
        ("reordered", 3, dict(events=[b, a])),
        ("duplicatePeriodic", 3, dict(events=[a, a])),
        ("lostPressure", 3, dict(events=[a])),
        ("missingTemporary", 3, dict(events=[a, (1, b[1], [], b[3], b[4])])),
        ("staleRollback", 3, dict(prior=4, after=4)),
        ("lostCleanupSlot", 4, dict(prior=0, after=0)),
        ("preSweepBytes", 3, dict(before=sum(rows[3].costs[:-1]))),
        ("doubleReclaim", 3, dict(kept=rows[3].kept - rows[3].costs[-2])),
        ("spuriousRetry", 5, dict(events=[a, b])),
    ]:
        control = folder / (label + ".lean")
        control.write_text(generate([replace(rows[mode], **change)])[0])
        run("lean", control, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    observations = collect(dual=True)
    (out / "observations.txt").write_text(observations)
    verify(out, observations)
