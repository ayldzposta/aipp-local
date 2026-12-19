"""Certify failed pressure retries on active unwind in disposable MIR builds."""
import ast
from dataclasses import dataclass, replace
from itertools import product
from pathlib import Path
import sys

import p2_unwind
from p2_frames import instrument
from p2_dual import PREFIX
from p2_pressure import SCRIPTS, collect, run
from p2_unwind import lines


@dataclass(frozen=True)
class Row:
    n: int
    mask: int
    primary: int
    mode: int
    frame: int
    index: int
    objects: int
    limit: int
    cost: int
    cause: int
    before: int
    kept: int
    after: int
    old: int
    restored: int
    pending: list
    roots: list
    edges: list
    live: list
    temporary: list
    costs: list
    printed: list


def parse(log, *, modes=range(4)):
    expected = {(n, mask, fault, mode) for (n, mask), fault, mode in product(
        [(3, 2), (3, 5), (4, 5), (4, 10)], (2, 6), modes)}
    for line in lines(log, "RETRY "):
        header, *parts = line.split(" | ")
        r = Row(*map(int, header.split()[1:]), *map(ast.literal_eval, parts))
        expected.remove((r.n, r.mask, r.primary, r.mode))
        if r.frame != r.n - (r.mode == 3) or len(r.costs) != 2*r.n + bin(r.mask).count("1") + 2:
            raise ValueError("unexpected stack or allocation count")
        yield r
    if expected:
        raise ValueError("missing failure cases")


def observe(tree, mir, log):
    observed = instrument(tree, mir, "retry_replay")
    expected = [f"POST {r.index} 1 {r.frame-1} {r.mask % (1 << (r.frame-1))}"
                for r in parse(log)]
    if (lines(observed, "POST ") != expected or
            lines(observed, "RETRY ") != lines(log, "RETRY ")):
        raise ValueError("post-retry heap mismatch")


def generate(rows):
    source, names = p2_unwind.generate([])
    source, end = source.rsplit("end Unwind", 1)
    source += (SCRIPTS / "P2Retry.lean").read_text()
    prefix = PREFIX + "Frames.Mixed.Interrupt.Unwind.Retry."
    names.append(prefix + "rejectedSafe")
    for i, r in enumerate(rows):
        ks = [(r.mask >> k) & 1 for k in range(r.n)]
        popped = r.mode == 3
        initial = [1, 2, 3, 3][r.mode]
        reason = [1, 2, 3, 2][r.mode]
        old = 0 if popped else len(r.costs)
        temp = "[]" if popped else f"[lastText 1 {ks}, lastText 1 {ks}]"
        source += f"""
def scan{i} : Scan := ({r.pending}, {r.roots}, {r.edges}, {r.live})
theorem snapshot{i} :
    (expectedScan {ks} {r.frame}, ({temp} : List Nat),
     (observe (pendingExits {ks}) 0 {r.primary}).printed.take {1+int(popped)}) =
    (scan{i}, {r.temporary}, {r.printed}) := rfl
theorem rooted{i} : valid scan{i} = true := rfl
theorem rejected{i} :
    (account ⟨{r.objects},{r.limit}⟩ {r.costs} scan{i}.2.2.2 {r.cost} {old},
     {reason}, {r.kept}+{r.cost}) =
    (({initial},{r.cause},{r.before},{r.kept},
       ⟨{r.after},false,some (slot {r.old},slot {r.restored})⟩),
     {r.cause}, {r.limit}+{int(r.mode != 0)}) := rfl
"""
        for stem in ("snapshot", "rooted", "rejected"):
            names.append(prefix + stem + str(i))
            source += f"#print axioms {stem}{i}\n"
    return source + "end Retry\nend Unwind" + end, names


def verify(folder, log):
    rows = list(parse(log))
    source, names = generate(rows)
    path = folder / "Retry.lean"
    path.write_text(source)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{n}' does not depend on any axioms" for n in names]:
        raise ValueError("retry axiom drift")
    (folder / "axioms.txt").write_text(inventory)
    a, b = rows[-2:]
    for label, bad in [
        ("lostOld", replace(a, restored=0)),
        ("chargedFailure", replace(a, after=a.after+a.cost)),
        ("lostTemporary", replace(a, temporary=a.temporary[:1])),
        ("lostExit", replace(b, pending=b.pending[1:])),
        ("revivedBytes", replace(b, after=b.before)),
        ("falseFit", replace(b, limit=b.limit+1)),
        ("lostSurvivor", replace(b, live=b.live[1:])),
    ]:
        path = folder / (label + ".lean")
        path.write_text(generate([bad])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir()
    log = collect(retry=True, observer=observe)
    (out / "observations.txt").write_text(log)
    verify(out, log)
