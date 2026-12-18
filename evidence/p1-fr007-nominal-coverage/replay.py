"""Replay nominal record and enum witnesses and trial FR-007-A coverage."""

import os
import runpy
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


FOLDER = Path(__file__).resolve().parent
EVIDENCE = FOLDER.parent
CONFORMANCE = EVIDENCE.parent / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def check_coverage(gate_dir):
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    policy = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))["FR-007-A"]
    observed = dict(gate["criteria_details"]["FR-007-A"]["test_results"])
    assert observed == {"source:record_ok": "PASS"}
    assert not coverage_complete(policy, list(observed), observed)
    groups = {
        "positive": [*policy["groups"]["positive"], "trial:field-and-payload"],
        "negative": ["trial:wrong-nominal"],
        "boundary": ["trial:payloadless-variant"],
    }
    observed.update(dict.fromkeys(("trial:field-and-payload", "trial:wrong-nominal", "trial:payloadless-variant"), "PASS"))
    candidate = dict(policy, groups=groups)
    assert coverage_complete(candidate, list(observed), observed)
    for ref in observed:
        remaining = {key: value for key, value in observed.items() if key != ref}
        assert not coverage_complete(candidate, list(observed), remaining), ref
    unsigned = criterion(list(observed.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"FR-007-A candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    run = runpy.run_path(str(EVIDENCE / "p1-fr015-collector-scope/replay.py"))["run"]
    build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
    run(["rustc", "--version"])
    run(["git", "rev-parse", "HEAD"])
    run(["cargo", "build", "--locked", "--offline", "--lib"])
    with TemporaryDirectory(prefix="p1-fr007-nominal-") as directory:
        probe = Path(directory) / "probe"
        run(["rustc", "--edition=2021", FOLDER / "probe.rs", "--extern", f"aiplus={build / 'libaiplus.rlib'}",
             "-L", f"dependency={build / 'deps'}", "-o", probe])
        run([probe])
    run(["cargo", "test", "--locked", "--offline", "--test", "aggregates", "--test", "mir_cleanup"])
    check_coverage(Path(sys.argv[1]).resolve())
