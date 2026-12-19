"""Replay pressure collections in a disposable test build with pinned MIR source."""
import ast
from dataclasses import dataclass, replace
from hashlib import sha256
from itertools import product
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

from p2_graph import BASE, GRAPH

SCRIPTS = Path("scripts")
CAUSES = ("fits", "objects", "bytes", "both")
PROOFS = "fitsExactly retryCommits failureAtomic byteBalance temporaryClosure checkedAgreement reclaimMonotone"


def run(*args, cwd=None, reject=False):
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True, timeout=240)
    print(*args, "exit", result.returncode, flush=True)
    print(result.stdout, result.stderr, sep="", end="")
    if reject:
        if result.returncode != 1 or "error: type mismatch" not in result.stdout:
            raise ValueError("unexpected Lean control result")
    else:
        result.check_returncode()
    return result.stdout


def observe_failure_budget(tree):
    # Observe the unvisited suffix of the final candidate iterator without
    # changing PRC traversal order, state matching, charges or return values.
    path = tree / "src/exceptional_machine.rs"
    if sha256(path.read_bytes()).hexdigest() != "ae2df5c6afe7a48421ddb070ba04d939428498b08af0817638e83a553d1e7584":
        raise ValueError("exceptional machine drift")
    source = path.read_text()
    loop = "for state in candidates {"
    accepted = "step.allocation_attempts.last().is_some_and(|a|a.handle.is_none()){return Ok(())}"
    if source.count(loop) != 1 or source.count(accepted) != 1:
        raise ValueError("ambiguous final candidate observer")
    source = source.replace(loop, """let mut states = candidates.into_iter();
        for state in states.by_ref() {""")
    source = source.replace(accepted, accepted.replace("return Ok(())", """
                    crate::p2_joint::failure::observe_tail(
                        states.as_slice().iter().map(|s| s.frames.len()));
                    return Ok(())"""))
    path.write_text(source)


def install_joint(tree):
    observe_failure_budget(tree)
    # In the disposable build only, let the diagnostic call the private
    # MIR history predictor, including its exceptional terminal outcomes.
    sc = tree / "src/semantic_correspondence.rs"
    if sha256(sc.read_bytes()).hexdigest() != "e02eb300f8a1019531e9ac5b8c77337afcda71b6dc712c0752477ee60deee400":
        raise ValueError("semantic correspondence drift")
    shutil.copyfile(SCRIPTS / "p2_offsets.rs", tree / "src/p2_offsets.rs")
    with sc.open("a") as source:
        source.write('\n#[path = "p2_offsets.rs"] pub mod offsets;\n')
    shutil.copyfile(SCRIPTS / "p2_gc_balance.rs", tree / "src/p2_gc_balance.rs")
    shutil.copyfile(SCRIPTS / "p2_failure_cost.rs", tree / "src/p2_failure_cost.rs")
    shutil.copyfile(SCRIPTS / "p2_cost.rs", tree / "src/p2_cost.rs")
    shutil.copyfile(SCRIPTS / "p2_joint.rs", tree / "src/p2_joint.rs")
    with (tree / "src/lib.rs").open("a") as lib:
        lib.write("\nmod p2_cost;\npub mod p2_joint;\n")


def collect(*, dual=False, frames=False, mixed=False, unwind=False, interrupt=False, retry=False,
            combined=False, fit=False, observer=None):
    with tempfile.TemporaryDirectory() as tmp:
        tree = Path(tmp)
        shutil.copytree("src", tree / "src")
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copyfile(name, tree / name)
        install_joint(tree)
        mir = tree / "src/mir.rs"
        if sha256(mir.read_bytes()).hexdigest() != "ba13571b250a9a87387927c599f0cc8c5a2ba2163e09672eb3dbcfe9663b52e9":
            raise ValueError("MIR source drift")
        shutil.copyfile(SCRIPTS / "p2_pressure.rs", tree / "src/pressure_fixture.rs")
        if fit and not combined:
            raise ValueError("fit needs the paired combined replay")
        if combined and not retry:
            raise ValueError("combined scheduling requires retry replay")
        if sum((dual, frames, mixed, interrupt, unwind, retry)) > 1:
            raise ValueError("select one replay")
        test = "pressure_replay"
        for enabled, name in ((dual, "dual"), (frames, "frames"), (mixed, "mixed"),
                              (interrupt or unwind or retry, "interrupt"),
                              (unwind or retry, "unwind"), (retry, "retry")):
            if enabled:
                test = "frame_replay" if frames else name + "_replay"
                with (tree / "src/pressure_fixture.rs").open("a") as fixture:
                    fixture.write("\n" + (SCRIPTS / f"p2_{name}.rs").read_text())
        if combined:
            test = "fit_replay" if fit else "combined_replay"
        with mir.open("a") as source:
            source.write('\n#[cfg(test)] mod pressure_fixture { include!("pressure_fixture.rs"); }\n')
        log = run("cargo", "test", "--locked", "--offline", "--lib",
                  f"mir::pressure_fixture::{test}", "--", "--exact", "--nocapture",
                  cwd=tree)
        if "test result: ok. 1 passed; 0 failed;" not in log:
            raise ValueError("missing Rust test")
        # Completed histories only. Failed allocations have a separate PRC contract.
        expected = {"pressure_replay": 12, "dual_replay": 18, "frame_replay": 6,
                    "mixed_replay": 8, "interrupt_replay": 56, "unwind_replay": 32,
                    "fit_replay": 8, "retry_replay": 0, "combined_replay": 0}
        if sum(line.startswith("JOINT ") for line in log.splitlines()) != expected[test]:
            raise ValueError(f"incomplete joint audit for {test}")
        failures = {"pressure_replay": 23, "dual_replay": 30, "frame_replay": 18,
                    "mixed_replay": 24, "interrupt_replay": 0, "unwind_replay": 0,
                    "fit_replay": 8, "retry_replay": 32, "combined_replay": 32}
        if sum(line.startswith("REJECT_COST ") for line in log.splitlines()) != failures[test]:
            raise ValueError(f"incomplete failure cost audit for {test}")
        check_balances(log, test == "pressure_replay")
        check_offsets(log, test)
        if observer is not None:
            if not (frames or mixed or unwind or retry):
                raise ValueError("frame observer requires frame replay")
            observer(tree, mir, log)
        return log


def check_offsets(log, test):
    """Derive split witnesses from the fixture schedules and the original costs."""
    lines = log.splitlines()
    actual = [line for line in lines if line.startswith("OFFSET ")]
    expected = []
    if test == "pressure_replay":
        pairs = [(0, 1), (0, 2), (1, 3), (2, 3), (0, 4), (0, 5), (1, 4), (4, 7)]
        base = next(int(s.split(" | ")[0].split()[-2]) for s in lines if s.startswith("PRESSURE "))
        for phase, fail, (a, b), delta in product(range(3), range(2), pairs, (-6, -1, 1, 6)):
            last = {0, 4, 6, 7} if fail else {0, 4, 6}
            scans = [(4, 1, {0, 1}), (255 if phase else 7, int(not phase), {0, 4}),
                     ((9, 257, 258)[phase], 1, last)]
            detail = "none"
            # At the first scan only allocations 0..3 have committed, at
            # the second only 0..5. A collection precedes its own commit.
            for count, (seq, pressure, live) in zip((4, 6, 8), scans):
                if b < count and (a in live) != (b in live):
                    survivor = a if a in live else b
                    real = len(live) * (base + 6)
                    claim = real + (delta if a in live else -delta)
                    detail = f"{seq} {pressure} {survivor} {real} {claim}"
                    break
            final = delta * ((a in last) - (b in last))
            expected.append(f"OFFSET {phase} {fail} {a} {b} {delta} {final} {detail}")
    elif test in ("retry_replay", "combined_replay", "fit_replay"):
        for line in lines:
            if not line.startswith("RETRY "):
                continue
            fields = list(map(int, line.split(" | ")[0].split()[1:]))
            if fields[3] != 3:
                continue
            seq, second, kept = fields[5], fields[6] - 1, fields[11]
            if test == "fit_replay":
                expected.append(f"OFFSET 5 0 0 {second} -1 -1 {seq} 0 0 {kept} {kept-1}")
            pressure = int(test == "retry_replay")
            # The dead list relinquishes one u64 handle of spare capacity.
            expected.append(f"OFFSET {4-pressure} 1 0 {second} 8 8 {seq} {pressure} 0 {kept} {kept+8}")
        if len(expected) != (16 if test == "fit_replay" else 8):
            raise ValueError("missing unwind offset scenarios")
    if actual != expected:
        raise ValueError(f"offset witness drift for {test}")


def check_balances(log, pressure):
    lines = log.splitlines()
    rows = [tuple(map(int, line.split()[1:])) for line in lines if line.startswith("GC_BALANCE ")]
    histories = [line.split() for line in lines if line.startswith(("JOINT ", "REJECT_COST "))]
    for row, history in zip(rows, histories, strict=True):
        failed, commits, edits, kept, periodic, dropped, delayed, lowered, widened, fields = row
        if (failed, commits) != (int(history[0] == "REJECT_COST"), int(history[2])):
            raise ValueError("balance control attached to wrong history")
        if (not 0 <= lowered + widened <= edits <= commits or (failed and edits != commits)
                or edits != kept + periodic + dropped or delayed > periodic + dropped
                or min(row) < 0):
            raise ValueError("incomplete GC balance controls")
    if not any(row[2] for row in rows):
        raise ValueError("missing coordinated balance edits")
    if pressure:
        cases = [tuple(map(int, line.split()[1:])) for line in lines if line.startswith("BALANCE_CASE ")]
        if cases != list(product(range(3), range(2))):
            raise ValueError("missing multi-collection histories")
        for (phase, failed), row in zip(cases, rows[-6:], strict=True):
            periodic = 2 if phase else 0
            expected = (failed, 9 - failed, 8, 3 + failed, periodic, 5 - failed - periodic,
                        1, 8, 0, 62 + 2 * failed - periodic)
            if row != expected:
                raise ValueError("wrong balance propagation across successive collections")


@dataclass(frozen=True)
class Row:
    depth: int
    mode: int
    objects: int
    limit: int
    initial: int
    kept: int
    final: int
    issued: str
    rollback: str
    cause: int
    before: int
    after: int
    base: int
    width: int
    costs: list
    roots: list
    temporary: list
    edges: list
    live: list
    requests: list


def rows(log):
    expected = set(product((1, 2, 4), range(8)))
    for line in log.splitlines():
        if not line.startswith("PRESSURE "):
            continue
        fields, *arrays = line.split(" | ")
        items = fields.split()[1:]
        row = Row(*map(int, items[:7]), *items[7:9], *map(int, items[9:]),
                  *map(ast.literal_eval, arrays))
        expected.remove((row.depth, row.mode))
        if row.issued not in ("true", "false") or row.rollback not in ("true", "false"):
            raise ValueError("invalid disposition")
        if row.live != sorted(set(row.live)) or len(row.costs) != row.depth + 2 + (row.mode >= 3):
            raise ValueError("invalid allocation inventory")
        if len(row.requests) != len(row.costs):
            raise ValueError("missing allocation request")
        if row.rollback == "false" and (row.before or row.after):
            raise ValueError("unexpected rollback payload")
        yield row
    if expected:
        raise ValueError("incomplete pressure matrix")


def slot(encoded):
    return "none" if encoded == 0 else f"some (.obj {encoded - 1})"


def isolated_rows(log):
    expected = set(product((1, 2, 4), ("true", "false")))
    for line in log.splitlines():
        if not line.startswith("ISOLATED "):
            continue
        fields, *arrays = line.split(" | ")
        _, depth, garbage, limit, issued = fields.split()
        expected.remove((int(depth), garbage))
        temporary, edges, live = map(ast.literal_eval, arrays)
        if issued not in ("true", "false") or live != sorted(set(live)):
            raise ValueError("invalid allocator observation")
        yield int(depth), garbage, int(limit), issued, temporary, edges, live
    if expected:
        raise ValueError("missing isolated allocator cases")


def generate(cases, isolated=()):
    proof = "".join((SCRIPTS / f"P2{name}.lean").read_text()
                    for name in ("Overwrite", "Graph", "Pressure"))
    names = BASE.split() + ["Graph." + n for n in GRAPH.split()]
    names.extend("Graph.Pressure." + n for n in PROOFS.split())
    for i, r in enumerate(cases):
        d, m = r.depth, r.mode
        lim = f"(⟨{r.objects}, {r.limit}⟩ : Limits)"
        costs, charge = r.costs[:-1], r.costs[-1]
        rollback = "none" if r.rollback == "false" else f"some ({slot(r.before)}, {slot(r.after)})"
        proof += f"""
theorem charges{i} : charges {r.base} {r.width} {r.requests} = {r.costs} := rfl
theorem setup{i} : (limitsFor {d} {m} {costs} {charge}, fixture {d} {m}) =
    ({lim}, ({r.roots}, {r.temporary}, {r.edges})) := rfl
theorem pressure{i} : cause {lim} {len(costs)} {r.initial} {charge} ≠ .fits := by
  intro h
  cases h
theorem survive{i} (j : Nat) : j ∈ {r.live} ↔ Reach {r.roots} {r.edges} j :=
  exactClosure (n := {d}) (by rfl) j
theorem protect{i} (j : Nat) (path : Reach {r.temporary} {r.edges} j) : j ∈ {r.live} :=
  temporaryClosure (roots := {r.roots}) (fuel := {d}) (by rfl) (by rfl) path
theorem outcome{i} : measure {d} {m} {lim} {costs} {r.live} {charge} =
    ⟨{r.initial}, {r.kept}, .{CAUSES[r.cause]}, ⟨{r.final}, {r.issued}, {rollback}⟩⟩ := rfl
"""
        for stem in ("charges", "setup", "pressure", "survive", "protect", "outcome"):
            proof += f"#print axioms {stem}{i}\n"
            names.append(f"Graph.Pressure.{stem}{i}")
    for i, (d, garbage, limit, issued, temp, edges, live) in enumerate(isolated):
        proof += f"""
theorem isolated{i} : ([{d},{d}], chain {d}, {d+1} + (if {garbage} then 1 else 0),
    decide (({live} : List Nat).length < {limit})) =
    ({temp}, {edges}, {limit}, {issued}) := rfl
theorem onlyTemporary{i} (j : Nat) : j ∈ {live} ↔ Reach {temp} {edges} j :=
  exactClosure (n := {d}) (by rfl) j
#print axioms isolated{i}
#print axioms onlyTemporary{i}
"""
        names.extend([f"Graph.Pressure.isolated{i}", f"Graph.Pressure.onlyTemporary{i}"])
    return proof + "end Pressure\nend Graph\n", names


def verify(out, log):
    cases = list(rows(log))
    proof, names = generate(cases, isolated_rows(log))
    path = out / "Pressure.lean"
    path.write_text(proof)
    inventory = run("lean", path)
    if inventory.splitlines() != [f"'{name}' does not depend on any axioms" for name in names]:
        raise ValueError("pressure axiom inventory drift")
    (out / "axioms.txt").write_text(inventory)
    by_mode = {r.mode: r for r in cases if r.depth == 2}
    for name, mode, change in [
        ("wrongLayout", 0, dict(width=by_mode[0].width + 1)),
        ("missingTemporary", 2, dict(temporary=[2])),
        ("missingRoot", 2, dict(roots=[])),
        ("wrongCause", 2, dict(cause=1)),
        ("failedWrite", 3, dict(issued="true")),
        ("resurrection", 3, dict(after=4)),
        ("lostProtected", 4, dict(after=0)),
        ("missingRollback", 4, dict(rollback="false")),
        ("wrongCharge", 5, dict(final=by_mode[5].final - 1)),
        ("falseRollback", 6, dict(rollback="true")),
    ]:
        path = out / (name + ".lean")
        path.write_text(generate([replace(by_mode[mode], **change)])[0])
        run("lean", path, reject=True)


if __name__ == "__main__":
    folder = Path(sys.argv[1])
    folder.mkdir()
    output = collect()
    (folder / "observations.txt").write_text(output)
    verify(folder, output)
