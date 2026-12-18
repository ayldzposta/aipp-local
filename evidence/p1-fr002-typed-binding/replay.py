"""Inspect typed HIR and MIR for the existing Int fixture and its upper boundary."""

import os
import runpy
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


FOLDER = Path(__file__).resolve().parent
CONFORMANCE = FOLDER.parents[1] / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def check_coverage(gate_dir):
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    policy = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))["FR-002-A"]
    statuses = dict(gate["criteria_details"]["FR-002-A"]["test_results"])
    assert statuses == {"source:type_ok": "PASS"}
    assert not coverage_complete(policy, list(statuses), statuses)
    groups = dict(policy["groups"], negative=["trial:one-above-max"],
                  boundary=["trial:max", "trial:one-above-max"])
    candidate = dict(policy, groups=groups)
    statuses.update({"trial:max": "PASS", "trial:one-above-max": "PASS"})
    assert coverage_complete(candidate, list(statuses), statuses)
    for ref in statuses:
        reduced = {key: value for key, value in statuses.items() if key != ref}
        assert not coverage_complete(candidate, list(statuses), reduced), ref
    unsigned = criterion(list(statuses.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"FR-002-A trial_complete=true unsigned={unsigned} removal_controls={len(statuses)}")


run = runpy.run_path(str(FOLDER.parent / "p1-fr015-collector-scope/replay.py"))["run"]
build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
run(["rustc", "--version"])
run(["git", "rev-parse", "HEAD"])
run(["cargo", "build", "--locked", "--offline", "--lib"])
with TemporaryDirectory(prefix="p1-fr002-int-") as directory:
    probe = Path(directory) / "probe"
    run(["rustc", "--edition=2021", FOLDER / "probe.rs", "--extern", f"aiplus={build / 'libaiplus.rlib'}",
         "-L", f"dependency={build / 'deps'}", "-o", probe])
    run([probe])
run(["cargo", "test", "--locked", "--offline", "--test", "semantic", "--test", "mir"])
check_coverage(Path(sys.argv[1]).resolve())
