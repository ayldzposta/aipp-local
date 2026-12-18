"""Trial FR-005-A call coverage using the pinned gate and CLI."""

import hashlib
import runpy
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def main(binary, gate_dir):
    common = runpy.run_path(str(ROOT / "evidence/p1-fr003-fr004-binding-coverage/replay.py"))
    refs = common["refs"]
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    registered = unique(load(CONFORMANCE / "differential.json"))
    names = ("scalar_call", "frc_add")
    cases = {name: (registered[name]["source"], registered[name]["stdout"].encode(), b"") for name in names}
    add = "fn add(a:Int,b:Int)->Int{return a+b}\n"
    cases.update({
        "missing-argument": (add + "fn main(){print(add(2))}", b"",
                             b"<source>:53..59: SEM007: argument count mismatch\n"),
        "largest-sum": (add + "fn main(){print(add(9223372036854775807,0))}", b"9223372036854775807\n", b""),
        "overflow-in-callee": (add + "fn main(){print(add(9223372036854775807,1))}", b"",
                               b"<source>:32..35: RUN002: integer overflow or division by zero\n"),
    })
    common["replay"](binary, cases)

    policy = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))["FR-005-A"]
    observed = dict(gate["criteria_details"]["FR-005-A"]["test_results"])
    assert observed == dict.fromkeys(refs("differential", *names), "PASS")
    assert not coverage_complete(policy, list(observed), observed)
    groups = dict(policy["groups"], negative=refs("trial", "missing-argument"),
                  boundary=refs("trial", "largest-sum", "overflow-in-callee"))
    observed.update(dict.fromkeys(groups["negative"] + groups["boundary"], "PASS"))
    candidate = dict(policy, groups=groups)
    assert coverage_complete(candidate, list(observed), observed)
    for ref in observed:
        remaining = {key: value for key, value in observed.items() if key != ref}
        assert not coverage_complete(candidate, list(observed), remaining), ref
    unsigned = criterion(list(observed.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"FR-005-A candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
