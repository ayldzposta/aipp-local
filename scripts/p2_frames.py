"""Check suspended frames and return payloads across same-instruction GC."""
import ast
from dataclasses import dataclass, replace
from itertools import product
from pathlib import Path
import sys

from p2_dual import DUAL, PREFIX
from p2_pressure import BASE, GRAPH, PROOFS, CAUSES, SCRIPTS, collect, run

FRAME = "lookupMember bindingRoot liftPath bothSweeps pendingProtected"


@dataclass(frozen=True)
class Row:
    depth: int
    seq: int
    mode: int
    objects: int
    limit: int
    cause: int
    before: int
    kept: int
    final: int
    frames: list
    pending: list
    events: list
    writes: list
    costs: list


def parse(log):
    expected = set(product((1, 2, 4), (255, 511), range(4)))
    for line in log.splitlines():
        if not line.startswith("FRAME "):
            continue
        header, *parts = line.split(" | ")
        row = Row(*map(int, header.split()[1:]), *map(ast.literal_eval, parts))
        expected.remove((row.depth, row.seq, row.mode))
        if len(row.events) != 1 + (row.mode != 3) or len(row.costs) != 2 * row.depth + 2:
            raise ValueError("unexpected collection or allocation count")
        if not 0 <= row.cause < len(CAUSES):
            raise ValueError("invalid cause")
        for _, roots, _, _, live in row.events:
            if roots != sorted(set(roots)) or live != sorted(set(live)):
                raise ValueError("noncanonical object sets")
        yield row
    if expected:
        raise ValueError("missing frame cases")


def generate(rows):
    source = "".join((SCRIPTS / f"P2{n}.lean").read_text()
                     for n in ("Overwrite", "Graph", "Pressure", "Dual", "Frames"))
    names = BASE.split() + ["Graph." + n for n in GRAPH.split()]
    names.extend("Graph.Pressure." + n for n in PROOFS.split())
    names.extend(PREFIX + n for n in DUAL.split())
    names.extend(PREFIX + "Frames." + n for n in FRAME.split())
    for i, r in enumerate(rows):
        n, mode = r.depth, r.mode
        lim = f"(⟨{r.objects},{r.limit}⟩ : Limits)"
        phases = [e[0] for e in r.events]
        roots, edges, first = (r.events[0][k] for k in (1, 3, 4))
        last = r.events[-1][-1]
        result = "true, none" if mode == 3 else "false, some (none, none)"
        claims = {
            "layout": f"""(({r.seq}+1) % 256, frameLimits {n} {mode} ({r.costs} : List Nat).sum,
    expected {n} {mode}) = (0, {lim}, ({r.frames}, {r.pending}, {r.writes})) := rfl""",
            "account": f"""compose {lim} {r.costs[-1]} none true
    (ledger {first} 0 {r.costs[:-1]}) (ledger {last} 0 {r.costs[:-1]}) =
    ⟨{phases}, {r.before}, {r.kept}, .{CAUSES[r.cause]}, ⟨{r.final}, {result}⟩⟩ := rfl""",
        }
        for k, (_, rs, temp, es, live) in enumerate(r.events):
            protected = [2*n, 2*n] if k else []
            claims[f"scan{k}_"] = f"""((bindings {n}).map (fun b => b.2.2),
    ({protected} : List Nat), links {n}) = ({rs}, {temp}, {es}) := rfl"""
            claims[f"live{k}_"] = f"""∀ j : Nat, j ∈ {live} ↔ Reach {rs} {es} j :=
  exactClosure (n := 1) (by rfl)"""
        if mode != 3:
            claims["caller"] = f"""∀ f v x j : Nat, lookup f v {r.frames} = some x →
    Reach [x] {edges} j → j ∈ {first} ∧ j ∈ {last} :=
  fun _ _ _ _ h path => bothSweeps (roots := {roots}) (n := 1) (m := 1)
    (by rfl) (by rfl) (by rfl) h path"""
            claims["saved"] = f"""∀ f reg slot x : Nat, (f,reg,slot,x) ∈ ({r.pending} : List Saved) →
    lookup f slot {r.frames} = some x ∧ x ∈ {first} ∧ x ∈ {last} :=
  fun _ _ _ _ h => pendingProtected (roots := {roots}) (es := {edges}) (n := 1) (m := 1)
    (by rfl) (by rfl) (by rfl) (by rfl) h"""
        for stem, claim in claims.items():
            name = f"{stem}{i}"
            source += f"\ntheorem {name} : {claim}\n#print axioms {name}\n"
            names.append(PREFIX + "Frames." + name)
    return source + "end Frames\nend Dual\nend Pressure\nend Graph\n", names


def instrument(tree, mir, test):
    # The historical trace snapshots precede dispatch. Check the actual
    # slots after each collection in a second, disposable instrumented build.
    code = mir.read_text()
    for marker, hook in (
        (" let stack_depth=stack.len();let (f,parents)=",
         """if sweep {
             if let Some(step)=trace.as_ref().and_then(|t|t.last()) {
                 if !step.payload_values.is_empty() {
                     pressure_fixture::check_saved(step,stack.iter(),&heap,false);
                 }
             }
         }
"""),
        ("       let attempt=heap.last_attempt.take()",
         """if !s.payload_values.is_empty() && s.safepoints.last().is_some_and(|e|e.pressure) {
             pressure_fixture::check_saved(s,parents.iter().chain(std::iter::once(&*f)),&heap,true);
         }
"""),
    ):
        if code.count(marker) != 1:
            raise ValueError("ambiguous frame observation site")
        code = code.replace(marker, hook + marker)
    mir.write_text(code)
    observed = run("cargo", "test", "--locked", "--offline", "--lib",
                   f"mir::pressure_fixture::{test}", "--", "--exact", "--nocapture",
                   cwd=tree)
    if "test result: ok. 1 passed; 0 failed;" not in observed:
        raise ValueError("missing observed frame test")
    return observed


def observe(tree, mir, baseline, *, mixed=False):
    test, marker = ("mixed_replay", "MIX ") if mixed else ("frame_replay", "FRAME ")
    observed = instrument(tree, mir, test)
    actual = [line for line in observed.splitlines() if line.startswith(("POST ", marker))]
    expected = []
    for line in baseline.splitlines():
        if line.startswith(marker):
            _, n, seq, mode, *rest = line.split()
            suffix = " " + rest[0] if mixed else ""
            for phase in (["false"] if mode == "3" else ["false", "true"]):
                expected.append(f"POST {seq} {phase} {int(n)+1} {n}{suffix}")
            expected.append(line)
    if actual != expected:
        raise ValueError("post-collection observation drift")


def verify(folder, log):
    cases = list(parse(log))
    source, names = generate(cases)
    path = folder / "Frames.lean"
    path.write_text(source)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("frame proof inventory drift")
    (folder / "axioms.txt").write_text(inventory)
    row = next(r for r in cases if (r.depth, r.seq, r.mode) == (2, 255, 2))
    a, b = row.events
    for label, change in [
        ("missingCaller", dict(frames=row.frames[1:])),
        ("wrongSlot", dict(frames=[row.frames[0], (1, 2, 2), row.frames[2]])),
        ("wrongOwner", dict(pending=[(3, 0, 1, 2), row.pending[1]])),
        ("wrongRegistration", dict(pending=[(1, 1, 1, 2), row.pending[1]])),
        ("swappedPayloads", dict(pending=row.pending[::-1])),
        ("lostPeriodicRoot", dict(events=[(0, [2, 4], *a[2:]), b])),
        ("lostPressureRoot", dict(events=[a, (1, [0, 4], *b[2:])])),
        ("lostChildLink", dict(events=[a, (1, b[1], b[2], b[3][2:], b[4])])),
        ("earlyTransfer", dict(writes=[(1, 0, 2, 2)])),
    ]:
        control = folder / (label + ".lean")
        control.write_text(generate([replace(row, **change)])[0])
        run("lean", control, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(frames=True, observer=observe)
    (out / "observations.txt").write_text(log)
    verify(out, log)
