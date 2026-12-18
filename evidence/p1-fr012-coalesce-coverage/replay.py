"""Trial the exact FR-012-A output and the Optional fallback boundary."""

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
    registered = unique(load(CONFORMANCE / "differential.json"))["optional_lazy"]
    assert (registered["exit"], registered["stdout"], registered["diagnostic"]) == (0, "7\n9\n", None)
    cases = {
        "optional_lazy": (registered["source"], b"7\n9\n", b""),
        "exact-fallback": ("fn main(){let x:Int?=none;print(x??3)}", b"3\n", b""),
        "incompatible-fallback": ("fn main(){let x:Int?=none;print(x??true)}", b"",
                                  b"<source>:35..39: SEM003: type mismatch\n"),
        "skipped-fallback": ("fn main(){let x:Int?=Some(7);print(x??(1/0))}", b"7\n", b""),
        "evaluated-fallback": ("fn main(){let x:Int?=none;print(x??(1/0))}", b"",
                               b"<source>:36..39: RUN002: integer overflow or division by zero\n"),
    }
    common["replay"](binary, cases)

    policy = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))["FR-012-A"]
    bound = gate["criteria_details"]["FR-012-A"]["test_results"]
    assert bound == dict.fromkeys(refs("differential", "optional_lazy"), "PASS")
    assert not coverage_complete(policy, list(bound), bound)
    groups = {
        "positive": refs("trial", "exact-fallback"),
        "negative": refs("trial", "incompatible-fallback"),
        "boundary": refs("trial", "skipped-fallback", "evaluated-fallback"),
    }
    candidate = dict(policy, groups=groups)
    observed = dict.fromkeys((ref for members in groups.values() for ref in members), "PASS")
    assert coverage_complete(candidate, list(observed), observed)
    for ref in observed:
        remaining = {key: value for key, value in observed.items() if key != ref}
        assert not coverage_complete(candidate, list(observed), remaining), ref
    unsigned = criterion(list(observed.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"FR-012-A candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
