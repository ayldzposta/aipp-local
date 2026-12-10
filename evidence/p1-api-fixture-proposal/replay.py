"""Validate a proposed R1 API fixture mapping in memory against the existing gate."""
import copy
import hashlib
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path.cwd()
EVIDENCE = ROOT / "evidence/p1-api-fixture-proposal"
BINARY = ROOT / "target/debug/aiplus"
sys.path.insert(0, str(ROOT / "conformance"))
from approval import criterion
from atomic_gate import coverage_complete

GATE_ROOT = Path(
    "/home/kuvars/Documents/Vipe_Coding_WS/aipp-local/evidence/"
    "local-migration-29725119.oK6z5EF6/aiplus-evidence-29725119"
)
MODES = ("run", "run-mir")


def candidate(name, body, stdout="", diagnostic=None):
    return dict(
        id="p1_" + name, source=f"fn main(){{{body}}}",
        exit=int(diagnostic is not None), stdout=stdout, diagnostic=diagnostic,
    )


NEW_CASES = [
    candidate("print_empty", 'print("")', "\n"),
    candidate("print_list", "print([1])", diagnostic="SEM003"),
    candidate("print_arity", "print()", diagnostic="SEM007"),
    candidate("length_nonempty", "print(length([1,2]))", "2\n"),
    candidate("length_string", 'print(length("ab"))', diagnostic="SEM003"),
    candidate("byte_length_empty", 'print(byte_length(""))', "0\n"),
    candidate("byte_length_mixed", 'print(byte_length("aé🙂"))', "7\n"),
    candidate("byte_length_int", "print(byte_length(1))", diagnostic="SEM003"),
    candidate("abs_negative_three", "print(abs(0-3))", "3\n"),
    candidate("abs_zero", "print(abs(0))", "0\n"),
    candidate("abs_int_min", "let x = 0 - 9223372036854775807 - 1; print(abs(x))", diagnostic="RUN002"),
    candidate("abs_string", 'print(abs("1"))', diagnostic="SEM003"),
]
PROPOSED_GROUPS = {
    "LIB-001": {
        "positive": ["frc_hello"],
        "negative": ["p1_print_list", "p1_print_arity"],
        "boundary": ["p1_print_empty"],
    },
    "LIB-006": {
        "positive": ["p1_length_nonempty"],
        "negative": ["p1_length_string"],
        "boundary": ["frc_empty"],
    },
    "LIB-007": {
        "positive": ["frc_utf8"],
        "negative": ["p1_byte_length_int"],
        "boundary": ["p1_byte_length_empty", "p1_byte_length_mixed"],
    },
    "LIB-008": {
        "positive": ["p1_abs_negative_three"],
        "negative": ["p1_abs_string"],
        "boundary": ["p1_abs_zero", "p1_abs_int_min"],
    },
}


def load(path):
    return json.loads((ROOT / path).read_text())


def references(names):
    return [f"differential:{name}:{mode}" for name in names for mode in MODES]


def run_case(case, folder):
    source = folder / "case.aipp"
    source.write_text(case["source"], encoding="utf-8")
    pair = {}
    for mode in MODES:
        result = subprocess.run(
            [str(BINARY), mode, source.name], cwd=folder, env={"LC_ALL": "C"},
            capture_output=True, text=True, timeout=10,
        )
        codes = re.findall(r"\b(?:LEX|PAR|SEM|RUN|MIR|GEN|MOD)\d{3}\b", result.stderr)
        expected_codes = [case["diagnostic"]] if case["diagnostic"] else []
        assert (result.returncode, result.stdout, codes) == (case["exit"], case["stdout"], expected_codes), (case['id'], mode, result.stderr)
        assert case["diagnostic"] or not result.stderr
        pair[mode] = dict(exit=result.returncode, stdout=result.stdout, stderr=result.stderr, status="PASS")
    if case["diagnostic"]:
        assert pair["run"]["stderr"] == pair["run-mir"]["stderr"], case["id"]
    return pair


def main():
    registered = {row["id"]: row for row in load("conformance/differential.json")}
    policies = {row["id"]: row for row in load("conformance/COVERAGE_POLICY.json")}
    links = {row["id"]: row for row in load("conformance/CRITERION_LINKS.json")}
    criteria = {row["id"]: row for row in load("conformance/ACCEPTANCE_CRITERIA.json")}
    base_gate = json.loads((GATE_ROOT / "REQUIREMENT_STATUS.json").read_text())
    binary_hash = hashlib.sha256(BINARY.read_bytes()).hexdigest()
    assert binary_hash == load("evidence/p1-api-observations/observations.json")["binary_sha256"]
    assert not registered.keys() & {row["id"] for row in NEW_CASES}
    cases = registered | {row["id"]: row for row in NEW_CASES}
    selected = list(dict.fromkeys(name for groups in PROPOSED_GROUPS.values() for names in groups.values() for name in names))
    with tempfile.TemporaryDirectory(prefix="aipp-p1-lib-fixtures-") as temporary:
        observations = {name: run_case(cases[name], Path(temporary)) for name in selected}

    decisions = []
    for key, groups in PROPOSED_GROUPS.items():
        old_policy = policies[key]
        old_refs = links[key]["cases"]
        old_evidence = base_gate["criteria_details"][key]["test_results"]
        assert not coverage_complete(old_policy, old_refs, old_evidence), key
        candidate_groups = {group: references(names) for group, names in groups.items()}
        proposed = copy.deepcopy(old_policy)
        proposed["groups"] = candidate_groups
        refs = list(dict.fromkeys(ref for listed in candidate_groups.values() for ref in listed))
        outcomes = {}
        for ref in refs:
            _, case, mode = ref.split(":")
            outcomes[ref] = observations[case][mode]["status"]
        assert all(cases[name]["exit"] == 0 for name in groups["positive"])
        assert all(cases[name]["exit"] == 1 for name in groups["negative"])
        assert coverage_complete(proposed, refs, outcomes), key
        without_boundary = copy.deepcopy(proposed)
        without_boundary["groups"]["boundary"] = []
        assert not coverage_complete(without_boundary, refs, outcomes), key
        assert criterion(list(outcomes.values()), approved=False) == "PARTIAL"
        decisions.append(dict(
            id=key, authority="REVIEW_CANDIDATE", existing_contract=criteria[key]["criterion"],
            old_link_references=old_refs, proposed_link_references=refs, proposed_groups=candidate_groups,
            current_bound_gate_status=base_gate["criteria_status"][key], candidate_groups_complete=True,
            unsigned_candidate_state="PARTIAL",
        ))

    prior_abs = registered["v22_math_abs"]
    assert prior_abs["stdout"] == "42\n" and criteria["LIB-008"]["criterion"] == "3"
    data = dict(
        status="REVIEW_CANDIDATE", source_packet_binding=base_gate["binding"], binary_sha256=binary_hash,
        proposed_differential_cases=NEW_CASES, candidate_criterion_mappings=decisions,
        observations=observations,
    )
    (EVIDENCE / "fixture-proposal.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(selected)} CLI cases in both modes. {len(decisions)} candidate mappings verified.")
    print("Boundary-removal negative controls: 4/4 rejected by coverage_complete.")
    print("Unsigned criterion state: PARTIAL for all candidate mappings.")
    print("LIB-008 current positive oracle mismatch: criterion 3, registered linked stdout 42.")


if __name__ == "__main__":
    main()
