"""Exercise the protected coverage predicate with local NUM-001 candidates."""

import hashlib
import runpy
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "evidence"
sys.path.insert(0, str(ROOT / "conformance"))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def pair(*names):
    return [f"trial:{name}:{mode}" for name in names for mode in ("run", "run-mir")]


def check_candidate(policies, recorded, ident, group, additions):
    policy = policies[ident]
    observed = dict(recorded[ident]["test_results"])
    assert set(observed.values()) == {"PASS"}, ident
    assert not coverage_complete(policy, list(observed), observed), ident
    groups = {key: list(refs) for key, refs in policy["groups"].items()}
    for name, refs in zip(group, additions, strict=True):
        assert not groups[name], (ident, name)
        groups[name].extend(refs)
        observed.update(dict.fromkeys(refs, "PASS"))
    candidate = dict(policy, groups=groups)
    missing = [key for key in candidate["required"] if not groups[key]]
    complete = coverage_complete(candidate, list(observed), observed)
    assert complete == (not missing), ident
    controls = 0
    if complete:
        for refs in additions:
            for ref in refs:
                incomplete = {key: value for key, value in observed.items() if key != ref}
                assert not coverage_complete(candidate, list(observed), incomplete), ref
                controls += 1
    unsigned = criterion(list(observed.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"{ident} candidate_complete={complete} missing={missing} unsigned={unsigned} removal_controls={controls}")


def main(binary, gate_dir):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    current = evaluate(gate_dir)
    assert current["evidence_integrity_checked"] and current["exit_code"] == 2
    print(f"recorded_binding={current['binding']} gate={current['gate']} exit={current['exit_code']}")
    recorded = current["criteria_details"]
    policies = unique(load(ROOT / "conformance" / "COVERAGE_POLICY.json"))

    single_rounding = runpy.run_path(str(EVIDENCE / "p1-decimal-single-rounding/replay.py"))
    single_rounding["main"](binary)
    range_replay = runpy.run_path(str(EVIDENCE / "p1-rc01-decimal-oracles/replay.py"))
    with TemporaryDirectory(prefix="p1-num001-range-") as directory:
        for case in range_replay["RANGE_CASES"]:
            range_replay["run_case"](binary, Path(directory), *case)
    type_replay = runpy.run_path(str(EVIDENCE / "p1-decimal-type-boundary/replay.py"))
    type_replay["main"](binary)

    check_candidate(policies, recorded, "NUM-001-01", ("boundary",),
                    (pair("positive-below-half", "negative-below-half"),))
    check_candidate(policies, recorded, "NUM-001-02", ("boundary",),
                    (pair("normal-minimum", "subnormal-minimum", "max-finite"),))
    check_candidate(policies, recorded, "NUM-001-03", ("positive",),
                    (pair("rounds-to-zero", "positive-half"),))
    check_candidate(policies, recorded, "NUM-001-04", ("positive", "boundary"),
                    (pair("fractional-product"), pair("int-min", "int-max")))


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
