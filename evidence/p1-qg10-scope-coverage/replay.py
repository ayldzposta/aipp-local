"""Measure how the pending LIB-008 source choice affects QG-10 coverage."""

import hashlib
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
OLDER = ROOT / "evidence/p1-api-fixture-proposal"
sys.path.insert(0, str(ROOT / "conformance"))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def replay(binary, case, path):
    path.write_text(case["source"] + "\n", encoding="utf-8")
    results = {}
    for mode in ("run", "run-mir"):
        command = [binary, mode, path]
        outcome = subprocess.run(command, capture_output=True, timeout=15)
        stderr = outcome.stderr.replace(bytes(path), b"<source>")
        print(f"+ {shlex.join(map(str, command))} [{case['id']}]")
        print(f"exit={outcome.returncode} stdout={outcome.stdout!r} stderr={stderr!r}")
        results[mode] = outcome.returncode, outcome.stdout, stderr
    return results


def main(binary, gate_dir):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"base_binding={gate['binding']} gate={gate['gate']} exit={gate['exit_code']}")

    proposal = load(OLDER / "fixture-proposal.json")
    registered = unique(load(ROOT / "conformance/differential.json"))
    cases = registered | unique(proposal["proposed_differential_cases"])
    policies = unique(load(ROOT / "conformance/COVERAGE_POLICY.json"))
    observations = {}
    with TemporaryDirectory(prefix="p1-qg10-scope-") as directory:
        path = Path(directory) / "case.aipp"
        for name, old in proposal["observations"].items():
            for mode, actual in replay(binary, cases[name], path).items():
                recorded = old[mode]
                expected = recorded["exit"], recorded["stdout"].encode(), recorded["stderr"].encode().replace(
                    b"case.aipp:", b"<source>:", 1
                )
                assert actual == expected, (name, mode, expected, actual)
                observations[f"differential:{name}:{mode}"] = "PASS"

        literal = replay(binary, {"id": "abs-literal", "source": "fn main(){print(abs(-3))}"}, path)
        assert literal["run"] == (0, b"3\n", b"")
        assert literal["run-mir"] == (1, b"", b"<source>:0..0: MIR001: unsupported MIR construct\n")
        prior = replay(binary, registered["v22_math_abs"], path)
        assert all(observation == (0, b"42\n", b"") for observation in prior.values())

    for item in proposal["candidate_criterion_mappings"]:
        key = item["id"]
        groups = item["proposed_groups"]
        policy = dict(policies[key], groups=groups)
        refs = item["proposed_link_references"]
        outcomes = {ref: observations[ref] for ref in refs}
        assert coverage_complete(policy, refs, outcomes)
        assert criterion(list(outcomes.values()), approved=False) == "PARTIAL"
        for ref in refs:
            missing = {key: value for key, value in outcomes.items() if key != ref}
            assert not coverage_complete(policy, refs, missing), ref
        print(f"{key} candidate_groups_complete=true removal_controls={len(refs)} unsigned=PARTIAL")
        if key == "LIB-008":
            for option, pair in (("literal", literal), ("bound_fixture", prior)):
                statuses = dict(outcomes)
                for ref, observed in zip(groups["positive"], pair.values(), strict=True):
                    statuses[ref] = "PASS" if observed == (0, b"3\n", b"") else "FAIL"
                assert not coverage_complete(policy, refs, statuses)
                print(f"LIB-008 source={option} exact_result_3_coverage_complete=false")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
