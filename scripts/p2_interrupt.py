"""Certify cleanup interruption after a successful mixed-stack allocation."""
import ast
from dataclasses import dataclass, replace
from itertools import product
from pathlib import Path
import sys

from p2_dual import DUAL, PREFIX
from p2_frames import FRAME
from p2_mixed import MIXED, PATTERNS
from p2_pressure import BASE, GRAPH, PROOFS, SCRIPTS, collect, run

PROPERTIES = "cancelStack allocationSurvives interruptedCannotCommit singleFailure doubleFailure"


@dataclass(frozen=True)
class Row:
    depth: int
    mask: int
    second: int
    primary: int
    index: int
    before: int
    after: int
    error: int
    aborted: str
    transfers: int
    costs: list
    saved: list
    events: list
    snapshots: list
    faults: list
    printed: list


def parse(log):
    expected = {(n, mask, second, code, index) for n, mask in PATTERNS
                for second, code, index in product(range(n+1), (2, 6), (255, 511))}
    for line in log.splitlines():
        if not line.startswith("INT "):
            continue
        header, *parts = line.split(" | ")
        f = header.split()[1:]
        r = Row(*map(int, f[:8]), f[8], int(f[9]), *map(ast.literal_eval, parts))
        expected.remove((r.depth, r.mask, r.second, r.primary, r.index))
        if r.aborted not in ("true", "false") or len(r.costs) != 2*r.depth + bin(r.mask).count("1") + 2:
            raise ValueError("invalid interruption observation")
        yield r
    if expected:
        raise ValueError("missing interruption cases")


def generate(rows):
    source = "".join((SCRIPTS / f"P2{name}.lean").read_text()
                     for name in ("Overwrite", "Graph", "Pressure", "Dual", "Frames",
                                  "Mixed", "Interrupt"))
    names = BASE.split() + ["Graph." + n for n in GRAPH.split()]
    names.extend("Graph.Pressure." + n for n in PROOFS.split())
    names.extend(PREFIX + n for n in DUAL.split())
    names.extend(PREFIX + "Frames." + n for n in FRAME.split())
    names.extend(PREFIX + "Frames.Mixed." + n for n in MIXED.split())
    names.extend(PREFIX + "Frames.Mixed.Interrupt." + n for n in PROPERTIES.split())
    for i, r in enumerate(rows):
        kinds = [(r.mask >> k) & 1 for k in range(r.depth)]
        claims = {
            "entry": f"""(({r.index}+1) % 256, ({r.costs[:-1]} : List Nat).sum, pendingExits {kinds}) =
    (0, {r.before}, {r.saved}) := rfl""",
            "unwindTrace": f"""observe {r.saved} {r.second} {r.primary} =
    ⟨{r.events}, {r.snapshots}, {r.faults}, {r.printed}, {r.error}, {r.aborted}⟩ := rfl""",
            "noPublish": f"""finalState {r.saved} {r.events} {r.before} {r.costs[-1]} =
    ([], {r.transfers}, {r.after}) := rfl""",
        }
        for stem, claim in claims.items():
            name = stem + str(i)
            source += f"\ntheorem {name} : {claim}\n#print axioms {name}\n"
            names.append(PREFIX + "Frames.Mixed.Interrupt." + name)
    return source + "end Interrupt\nend Mixed\nend Frames\nend Dual\nend Pressure\nend Graph\n", names


def verify(folder, log):
    rows = list(parse(log))
    proof, names = generate(rows)
    path = folder / "Interrupt.lean"
    path.write_text(proof)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{name}' does not depend on any axioms" for name in names]:
        raise ValueError("interruption axiom drift")
    (folder / "axioms.txt").write_text(inventory)
    r = next(x for x in rows if (x.depth, x.mask, x.second, x.primary) == (3, 5, 2, 6))
    for label, changes in [
        ("swappedExits", dict(saved=r.saved[::-1])),
        ("falseCompletion", dict(events=[(3, 3, 6)] + r.events[1:])),
        ("lostAbort", dict(events=r.events[:-1])),
        ("stalePayload", dict(snapshots=[[x[2] for x in r.saved]] + r.snapshots[1:])),
        ("wrongFault", dict(error=r.primary)),
        ("lostSecond", dict(faults=[r.primary])),
        ("resumed", dict(printed=r.printed + [96])),
        ("falseRollback", dict(after=r.before)),
        ("earlyWrite", dict(transfers=1)),
        ("notAborted", dict(aborted="false")),
    ]:
        path = folder / (label + ".lean")
        path.write_text(generate([replace(r, **changes)])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(interrupt=True)
    (out / "observations.txt").write_text(log)
    verify(out, log)
