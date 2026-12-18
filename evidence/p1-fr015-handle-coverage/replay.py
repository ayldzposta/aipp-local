"""Trial FR-015-B with valid source and the heap lifetime boundary."""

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
    policy = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))["FR-015-B"]
    observed = dict(gate["criteria_details"]["FR-015-B"]["test_results"])
    assert observed == dict.fromkeys(policy["groups"]["negative"], "PASS")
    assert not coverage_complete(policy, list(observed), observed)
    positive = [f"trial:{mode}:valid-source" for mode in ("default", "arena")]
    boundary = [f"trial:{mode}:host-lifetime" for mode in ("default", "arena")]
    groups = dict(policy["groups"], positive=positive, boundary=boundary)
    observed.update(dict.fromkeys(positive + boundary, "PASS"))
    candidate = dict(policy, groups=groups)
    assert coverage_complete(candidate, list(observed), observed)
    for ref in observed:
        remaining = {key: value for key, value in observed.items() if key != ref}
        assert not coverage_complete(candidate, list(observed), remaining), ref
    unsigned = criterion(list(observed.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"FR-015-B candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    collector = runpy.run_path(str(EVIDENCE / "p1-fr015-collector-scope/replay.py"))
    run = collector["run"]
    build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
    run(["rustc", "--version"])
    run(["git", "rev-parse", "HEAD"])
    with TemporaryDirectory(prefix="p1-fr015-handle-") as directory:
        probe = Path(directory) / "probe"
        for mode in ("default", "arena"):
            selected = collector["MODES"][mode]
            features = ["--features", selected] if selected else []
            print(f"config={mode}")
            run(["cargo", "build", "--locked", "--offline", *features, "--lib"])
            run(["rustc", "--edition=2021", FOLDER / "probe.rs", "--extern", f"aiplus={build / 'libaiplus.rlib'}",
                 "-L", f"dependency={build / 'deps'}", "-o", probe])
            run([probe])
            run(["cargo", "test", "--locked", "--offline", *features, "--test", "rcs29722", "--test", "rsc294"])
    check_coverage(Path(sys.argv[1]).resolve())
