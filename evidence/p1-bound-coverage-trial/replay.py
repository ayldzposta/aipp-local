"""Evaluate P1 candidate coverage against one captured producer binary."""
import copy
from hashlib import sha256
import json
from pathlib import Path
import re
import sys

ROOT = Path.cwd()
EVIDENCE = ROOT / "evidence"
UNIFIED = EVIDENCE / "p1-unified-functional-replay"
OUTPUT = EVIDENCE / "p1-bound-coverage-trial"
sys.path.insert(0, str(ROOT / "conformance"))
from approval import criterion, digest
from atomic_gate import coverage_complete, unique
from source_inventory import source_hashes


def read(path):
    return json.loads(path.read_text())


def hash_file(path):
    return sha256(path.read_bytes()).hexdigest()


def results_for(refs, source_results, rows):
    outcomes = {}
    for ref in refs:
        kind, key = ref.split(":", 1)
        row = source_results.get(key) if kind == "source" else rows.get(key if kind == "differential" else ref)
        outcomes[ref] = row["status"] if row else "NOT RUN"
    return outcomes


def oracle_matches(case, row):
    codes = re.findall(r"\b(?:LEX|PAR|SEM|RUN|MIR|GEN|MOD)\d{3}\b", row["stderr"])
    wanted = [case["diagnostic"]] if case["diagnostic"] else []
    return (
        row["exit"] == case["exit"] and row["stdout"] == case["stdout"] and
        codes == wanted and (bool(case["diagnostic"]) or not row["stderr"])
    )


def validate_identity(legacy, sources, supplement):
    assert legacy["binary_sha256"] == sources["binary_sha256"] == supplement["binary_sha256"]


def main():
    legacy_path = UNIFIED / "legacy-producer/report.json"
    sources_path = UNIFIED / "legacy-producer/source-results.json"
    supplement_path = UNIFIED / "candidate-observations.json"
    proposal_path = EVIDENCE / "p1-api-fixture-proposal/fixture-proposal.json"
    legacy, sources, supplement, proposal = map(read, (legacy_path, sources_path, supplement_path, proposal_path))
    assert supplement["legacy_report_sha256"] == hash_file(legacy_path)
    assert supplement["source_report_sha256"] == hash_file(sources_path)
    validate_identity(legacy, sources, supplement)
    assert legacy["platform"] == sources["platform"]
    assert legacy["gate"] == supplement["production_approval"] == "APPROVAL BLOCKED"
    assert source_hashes(ROOT) == legacy["source_sha256"] and len(legacy["source_sha256"]) == 852
    legacy_results = unique(legacy["results"])
    source_results = unique(sources["results"])
    new_results = unique(supplement["observations"])
    assert len(legacy_results) == 298 and len(new_results) == 24
    assert legacy_results.keys().isdisjoint(new_results)
    all_results = legacy_results | new_results
    assert len(source_results) == 15 and all(row["status"] == "PASS" for row in source_results.values())
    assert len(all_results) == 322 and all(row["status"] == "PASS" for row in all_results.values())

    differential = unique(read(ROOT / "conformance/differential.json"))
    extra_cases = unique(proposal["proposed_differential_cases"])
    assert len(extra_cases) == 12 and differential.keys().isdisjoint(extra_cases)
    all_cases = differential | extra_cases
    for key, row in new_results.items():
        name = key.rsplit(":", 1)[0]
        assert oracle_matches(extra_cases[name], row), key
    policies = unique(read(ROOT / "conformance/COVERAGE_POLICY.json"))
    registry = unique(read(ROOT / "conformance/CRITERION_LINKS.json"))
    proposed = unique(proposal["candidate_criterion_mappings"])
    assert set(proposed) == {"LIB-001", "LIB-006", "LIB-007", "LIB-008"}

    checks = []
    for key, policy in policies.items():
        initial_refs = registry[key]["cases"]
        baseline_outcomes = results_for(initial_refs, source_results, legacy_results)
        initial_ready = coverage_complete(policy, initial_refs, baseline_outcomes)
        candidate = proposed.get(key)
        if candidate:
            updated_policy = {**policy, "groups": candidate["proposed_groups"]}
            refs = candidate["proposed_link_references"]
            for group, error in (("positive", False), ("negative", True)):
                for ref in updated_policy["groups"][group]:
                    _, name, _ = ref.split(":")
                    assert bool(all_cases[name]["diagnostic"]) is error, ref
            outcomes = results_for(refs, source_results, all_results)
            candidate_ready = coverage_complete(updated_policy, refs, outcomes)
            assert not initial_ready and candidate_ready, key
            boundary = updated_policy["groups"]["boundary"][0]
            missing = {ref: state for ref, state in outcomes.items() if ref != boundary}
            assert not coverage_complete(updated_policy, refs, missing), key
            assert criterion(list(outcomes.values()), approved=False) == "PARTIAL"
        else:
            refs = initial_refs
            outcomes = results_for(refs, source_results, all_results)
            candidate_ready = coverage_complete(policy, refs, outcomes)
            assert initial_ready == candidate_ready
        checks.append(dict(
            criterion=key,
            baseline_evidence_ready=initial_ready,
            candidate_evidence_ready=candidate_ready,
            review_status="PENDING",
            references=refs,
            outcomes=outcomes,
        ))

    by_id = {row["criterion"]: row for row in checks}
    assert all(not by_id[key]["candidate_evidence_ready"] for key in ("CON-001-02", "AIR-005-A"))
    assert sum(row["baseline_evidence_ready"] for row in checks) == 11
    assert sum(row["candidate_evidence_ready"] for row in checks) == 15
    assert len(checks) == 56
    mismatched = copy.copy(supplement)
    mismatched["binary_sha256"] = "0" * 64
    try:
        validate_identity(legacy, sources, mismatched)
    except AssertionError:
        pass
    else:
        raise AssertionError("binary mismatch control escaped")

    packet = dict(
        kind="P1_REVIEW_TRIAL", approval_authority="NONE",
        binary_sha256=legacy["binary_sha256"],
        inputs={path.relative_to(ROOT).as_posix(): hash_file(path) for path in (
            legacy_path, sources_path, supplement_path, proposal_path,
        )},
        attestation_binding=None, criteria=checks, production_approval="BLOCKED",
    )
    packet["review_packet_sha256"] = digest(packet)
    (OUTPUT / "coverage-trial.json").write_text(json.dumps(packet, indent=2, ensure_ascii=False) + "\n")
    print("298 historical and 24 candidate rows bound to the same executable.")
    print("56 criterion group checks: 11 evidence-ready baseline, 15 evidence-ready in the trial.")
    print("All four unsigned library candidates remain PARTIAL.")
    print("Missing boundary and binary mismatch negative controls rejected.")
    print("P1_BOUND_COVERAGE_TRIAL_EXIT_CODE=0")


if __name__ == "__main__":
    main()
