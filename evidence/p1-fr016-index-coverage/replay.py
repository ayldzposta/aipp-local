"""Replay exact FR-016 fixtures and the adjacent list-index boundaries."""

import hashlib
import runpy
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def bounds(span):
    return f"<source>:{span}: RUN002: index out of bounds\n".encode()


def main(binary, gate_dir):
    common = runpy.run_path(str(ROOT / "evidence/p1-fr003-fr004-binding-coverage/replay.py"))
    refs = common["refs"]
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    registered = unique(load(CONFORMANCE / "differential.json"))
    cases = {
        "list_index": (registered["list_index"]["source"], b"2\n", b""),
        "list_bounds": (registered["list_bounds"]["source"], b"", bounds("26..30")),
        "exact-index-zero": ("fn main(){let xs=[1];print(xs[0])}", b"1\n", b""),
        "index-one-outside": ("fn main(){let xs=[1];print(xs[1])}", b"", bounds("27..32")),
        "negative-index": ("fn main(){let xs=[1];print(xs[0-1])}", b"", bounds("27..34")),
        "empty-list": ("fn main(){let xs:List[Int]=[];print(xs[0])}", b"", bounds("36..41")),
        "last-valid-index": ("fn main(){let xs=[1,2,3];print(xs[2])}", b"3\n", b""),
        "wrong-index-type": ("fn main(){let xs=[1];print(xs[true])}", b"", b"<source>:30..34: SEM003: type mismatch\n"),
        "panic-cleanup": ("fn main(){let xs=[1];defer{print(7)};print(xs[1]);print(8)}", b"7\n", bounds("43..48")),
    }
    common["replay"](binary, cases)

    policies = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))
    for ident, bound, positive, negative, boundary in (
        ("FR-016-A", "list_index", "exact-index-zero", "wrong-index-type", ("last-valid-index",)),
        ("FR-016-B", "list_bounds", "exact-index-zero", "index-one-outside", ("negative-index", "empty-list", "panic-cleanup")),
    ):
        policy = policies[ident]
        recorded = gate["criteria_details"][ident]["test_results"]
        assert recorded == dict.fromkeys(refs("differential", bound), "PASS")
        assert not coverage_complete(policy, list(recorded), recorded)
        groups = dict(positive=refs("trial", positive), negative=refs("trial", negative),
                      boundary=refs("trial", *boundary))
        candidate = dict(policy, groups=groups)
        observed = dict.fromkeys((ref for group in groups.values() for ref in group), "PASS")
        assert coverage_complete(candidate, list(observed), observed)
        for ref in observed:
            remaining = {key: value for key, value in observed.items() if key != ref}
            assert not coverage_complete(candidate, list(observed), remaining), ref
        unsigned = criterion(list(observed.values()), approved=False)
        assert unsigned == "PARTIAL"
        print(f"{ident} candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
