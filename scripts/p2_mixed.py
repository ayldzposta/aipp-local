"""Bind source-lowered normal and propagated Err returns to consecutive GC."""
import ast
from dataclasses import dataclass, replace
from functools import partial
from itertools import product
from pathlib import Path
import sys

from p2_dual import DUAL, PREFIX
from p2_frames import FRAME, observe
from p2_pressure import BASE, GRAPH, PROOFS, CAUSES, SCRIPTS, collect, run

MIXED = "freshErr erasedMember protectedExit simultaneous"
PATTERNS = {(2, 1), (2, 2), (3, 2), (3, 5)}


@dataclass(frozen=True)
class Case:
    depth: int
    seq: int
    mode: int
    mask: int
    objects: int
    limit: int
    cause: int
    before: int
    kept: int
    final: int
    frames: list
    saved: list
    events: list
    writes: list
    costs: list


def parse(log):
    expected = set(product(PATTERNS, (255, 511), range(4)))
    for line in log.splitlines():
        if not line.startswith("MIX "):
            continue
        header, *parts = line.split(" | ")
        r = Case(*map(int, header.split()[1:]), *map(ast.literal_eval, parts))
        expected.remove(((r.depth, r.mask), r.seq, r.mode))
        if len(r.events) != 1 + (r.mode != 3) or not 0 <= r.cause < len(CAUSES):
            raise ValueError("unexpected pressure outcome")
        if len(r.costs) != 2 + 2*r.depth + bin(r.mask).count("1"):
            raise ValueError("unexpected object count")
        keys = [(f, v) for f, v, _ in r.frames]
        if len(set(keys)) != len(keys) or len(r.saved) != r.depth:
            raise ValueError("frame shape drift")
        for _, roots, _, _, live in r.events:
            if roots != sorted(set(roots)) or live != sorted(set(live)):
                raise ValueError("noncanonical object sets")
        yield r
    if expected:
        raise ValueError("incomplete mixed replay")


def member(index):
    proof = "(.head _)"
    for _ in range(index):
        proof = f"(.tail _ {proof})"
    return proof


def generate(cases):
    source = "".join((SCRIPTS / f"P2{n}.lean").read_text()
                     for n in ("Overwrite", "Graph", "Pressure", "Dual", "Frames", "Mixed"))
    names = BASE.split() + ["Graph." + n for n in GRAPH.split()]
    names.extend("Graph.Pressure." + n for n in PROOFS.split())
    names.extend(PREFIX + n for n in DUAL.split())
    names.extend(PREFIX + "Frames." + n for n in FRAME.split())
    names.extend(PREFIX + "Frames.Mixed." + n for n in MIXED.split())
    for i, r in enumerate(cases):
        kinds = [(r.mask >> k) & 1 for k in range(r.depth)]
        success = r.mode == 3
        costs, request = r.costs[:-1], r.costs[-1]
        lim = f"(⟨{r.objects},{r.limit}⟩ : Limits)"
        roots, edges, first = (r.events[0][k] for k in (1, 3, 4))
        last = r.events[-1][-1]
        phases = [e[0] for e in r.events]
        result = "true, none" if success else "false, some (none, none)"
        statements = {
            "exits": f"""(identities 0 1 {kinds}, writesFor {kinds} {str(success).lower()}) =
    (({r.saved} : List Tagged).map identityOf, {r.writes}) := rfl""",
            "layout": f"""(({r.seq}+1) % 256, {lim}, every (attached {r.frames})
    (({r.saved} : List Tagged).map eraseKind), every (rooted {roots}) {r.frames}) =
    (0, ⟨{len(costs) + r.mode % 2},{sum(r.costs) - int(r.mode in (1, 2))}⟩, true, true) := rfl""",
            "allocation": f"""compose {lim} {request} none true
    (ledger {first} 0 {costs}) (ledger {last} 0 {costs}) =
    ⟨{phases}, {r.before}, {r.kept}, .{CAUSES[r.cause]}, ⟨{r.final}, {result}⟩⟩ := rfl""",
        }
        for k, (_, rs, temp, es, live) in enumerate(r.events):
            text = f"lastText 1 {kinds}"
            exp = f"[{text},{text}]" if k else "[]"
            statements[f"scan{k}_"] = f"""(List.range {len(costs)}, ({exp} : List Nat), linksFor 1 {kinds}) =
    ({rs}, {temp}, {es}) := rfl"""
            statements[f"closure{k}_"] = f"""∀ j : Nat, j ∈ {live} ↔ Reach {rs} {es} j :=
  exactClosure (n := 1) (by rfl)"""
        if not success:
            evidence = f"""(bindings := {r.frames}) (ps := {r.saved}) (roots := {roots})
    (es := {edges}) (n := 1) (m := 1) (by rfl) (by rfl) (by rfl) (by rfl)"""
            statements["allSaved"] = f"""∀ f reg v x kind : Nat,
    (f,reg,v,x,kind) ∈ ({r.saved} : List Tagged) →
    lookup f v {r.frames} = some x ∧ x ∈ {first} ∧ x ∈ {last} ∧
    ∀ j, Reach [x] {edges} j → j ∈ {first} ∧ j ∈ {last} :=
  fun _ _ _ _ _ h => protectedExit {evidence} h"""
            # Instantiate both witnesses, so the mixed theorem cannot pass vacuously.
            f, reg, v, x, _ = next(p for p in r.saved if p[-1] == 0)
            g, s, w, y, _ = next(p for p in r.saved if p[-1] == 1)
            statements["pair"] = f"""(lookup {f} {v} {r.frames} = some {x} ∧
    lookup {g} {w} {r.frames} = some {y}) ∧
    ({x} ∈ {first} ∧ {y} ∈ {first}) ∧ ({x} ∈ {last} ∧ {y} ∈ {last}) :=
  simultaneous (r := {reg}) (s := {s}) {evidence} {member(reg)} {member(s)}"""
        for stem, claim in statements.items():
            name = stem + str(i)
            source += f"\ntheorem {name} : {claim}\n#print axioms {name}\n"
            names.append(PREFIX + "Frames.Mixed." + name)
    return source + "end Mixed\nend Frames\nend Dual\nend Pressure\nend Graph\n", names


def verify(folder, log):
    rows = list(parse(log))
    proof, names = generate(rows)
    path = folder / "Mixed.lean"
    path.write_text(proof)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("mixed axiom inventory drift")
    (folder / "axioms.txt").write_text(inventory)
    row = next(r for r in rows if (r.depth, r.mask, r.mode, r.seq) == (2, 1, 2, 255))
    a, b = row.events
    q, ordinary = row.saved
    for label, change in [
        ("reasonSwap", dict(saved=[(*q[:-1], 0), (*ordinary[:-1], 1)])),
        ("oldWrapper", dict(saved=[(*q[:3], q[3]-1, 1), ordinary])),
        ("ownerSwap", dict(saved=[ordinary, q])),
        ("staleSlot", dict(saved=[(q[0], q[1], ordinary[2], *q[3:]), ordinary])),
        ("lostNormal", dict(events=[(0, a[1][:-1], *a[2:]), b])),
        ("lostPropagation", dict(events=[a, (1, [x for x in b[1] if x != q[3]], *b[2:])])),
        ("lostInnerEdge", dict(events=[a, (1, b[1], b[2], b[3][:-1], b[4])])),
        ("prematureWrite", dict(writes=[(1, 0, q[3])])),
    ]:
        path = folder / (label + ".lean")
        path.write_text(generate([replace(row, **change)])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(mixed=True, observer=partial(observe, mixed=True))
    (out / "observations.txt").write_text(log)
    verify(out, log)
