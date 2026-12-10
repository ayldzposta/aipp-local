"""Evaluate the P1 fixture inventory with the unchanged historical gate."""
from collections import Counter
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile
import json
import sys

ROOT = Path.cwd()
EVIDENCE = ROOT / "evidence/p1-gate-inventory"
PROPOSAL = ROOT / "evidence/p1-api-fixture-proposal"
BASELINE = Path("/home/kuvars/Documents/Vipe_Coding_WS/aipp-local")
RELEASE = ROOT / "target/release/aiplus"
PIN = "ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a"
MIGRATION_PIN = "acd9f2a5ecbe130dc9025b8bc16a0961fff0f82c5be5a3e0dff27638894c955e"
ROOT_ENTRY = "aiplus-evidence-29725119/"
PREDECESSOR_PINS = {
    "29725118": "470dbc37311b8d96e1b81aea1fd6813a768db7be8f9c098be4e5e38f6de69625",
    "29725117": "7d6266f6c61bcb50325ccbb56e7e7df5ad283df9fd826cacb25d90e16f9f9992",
    "29725105": "cf74e210d3dafffe61c04d9678ccbf3f3f2ad9ad10d3954c8c74234b606b8ed5",
}
REVIEWED_PATHS = (
    "conformance/differential.json",
    "conformance/ACCEPTANCE_CRITERIA.json",
    "conformance/CRITERION_LINKS.json",
    "conformance/COVERAGE_POLICY.json",
)

sys.path.insert(0, str(ROOT / "conformance"))
from ctr_fix1 import check
from source_inventory import source_hashes


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def evidence(path, expected_hash):
    assert digest(path) == expected_hash, path
    with ZipFile(path) as archive:
        report = json.loads(archive.read(ROOT_ENTRY + "gate/report.json"))
        status = json.loads(archive.read(ROOT_ENTRY + "REQUIREMENT_STATUS.json"))
    return report, status


def paired_replay(proposal):
    spec = spec_from_file_location("p1_fixture_replay", PROPOSAL / "replay.py")
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    module.BINARY = RELEASE
    registered = {row["id"]: row for row in module.load("conformance/differential.json")}
    additions = {row["id"]: row for row in proposal["proposed_differential_cases"]}
    assert len(additions) == 12 and additions.keys().isdisjoint(registered)
    selected = list(proposal["observations"])
    with TemporaryDirectory(prefix="aipp-p1-release-replay-") as tmp:
        return {
            name: module.run_case((registered | additions)[name], Path(tmp))
            for name in selected
        }


def validate_ids(observed, expected):
    counts = Counter(observed)
    return counts.keys() == expected and all(n == 1 for n in counts.values())


def main():
    original, original_gate = evidence(BASELINE / "audit-history/aiplus-evidence-29725119.zip", PIN)
    migration, migration_gate = evidence(
        BASELINE / "evidence/local-migration-29725119.oK6z5EF6/aiplus-evidence-29725119.zip",
        MIGRATION_PIN,
    )
    acceptance = json.loads((ROOT / "conformance/CTR_LOCAL_ACCEPTANCE_2972565.json").read_text())
    expected_ids = acceptance["functional_ids"]
    assert len(expected_ids) == len(set(expected_ids)) == 298
    check(original, original_gate, 1, 2, expected_ids)
    check(migration, migration_gate, 1, 2, expected_ids)
    protected = source_hashes(ROOT)
    assert len(protected) == 852 and original["source_sha256"] == migration["source_sha256"] == protected

    predecessor_bindings = []
    for stage, pin in PREDECESSOR_PINS.items():
        path = ROOT / f"audit-history/aiplus-evidence-{stage}.zip"
        assert digest(path) == pin
        with ZipFile(path) as archive:
            predecessor = json.loads(archive.read(f"aiplus-evidence-{stage}/gate/report.json"))
        entries = predecessor["source_sha256"]
        assert all(entries[name] == protected[name] for name in REVIEWED_PATHS)
        predecessor_bindings.append(dict(stage=stage, archive_sha256=pin, bound_source_entries=len(entries)))

    proposal = json.loads((PROPOSAL / "fixture-proposal.json").read_text())
    observations = paired_replay(proposal)
    assert observations == proposal["observations"]
    extras = [
        f"{fixture['id']}:{mode}"
        for fixture in proposal["proposed_differential_cases"]
        for mode in ("run", "run-mir")
    ]
    assert len(extras) == len(set(extras)) == 24 and set(extras).isdisjoint(expected_ids)
    projected = expected_ids + extras
    expected = set(projected)
    assert len(projected) == len(expected) == 322 and validate_ids(projected, expected)
    assert not validate_ids(projected[1:], expected)
    assert not validate_ids(projected[:-1] + [projected[0]], expected)
    assert not validate_ids(projected[:-1] + ["unregistered"], expected)

    upgraded_inventory_probe = {"gate": original["gate"], "results": []}
    upgraded_inventory_probe["results"] = original["results"] + [
        dict(id=ref, status=observations[ref.rsplit(":", 1)[0]][ref.rsplit(":", 1)[1]]["status"])
        for ref in extras
    ]
    try:
        check(upgraded_inventory_probe, original_gate, 1, 2, projected)
    except ValueError as error:
        assert str(error) == "functional inventory"
    else:
        raise AssertionError("the historical validator accepted an incompatible inventory")

    result = dict(
        status="REVIEW_CANDIDATE", legacy_functional_count=298, proposed_addition_count=24,
        projected_functional_count=322, ordered_legacy_ids=expected_ids, ordered_new_ids=extras,
        original_gate_binary_sha256=original["binary_sha256"],
        migration_gate_binary_sha256=migration["binary_sha256"],
        current_release_binary_sha256=digest(RELEASE),
        debug_binary_sha256=proposal["binary_sha256"],
        archived_input_hashes={name: protected[name] for name in REVIEWED_PATHS},
        predecessor_source_bindings=predecessor_bindings,
        in_memory_negative_controls=["missing-legacy-id", "duplicate-id", "unexpected-id"],
        release_candidate_observations=observations,
    )
    (EVIDENCE / "inventory-review.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    print("Both exact historical 298-ID archives pass CTR Fix1 validation.")
    print("Candidate release replay: 30/30 mode outcomes match the debug evidence exactly.")
    print("Projected inventory: 298 historical + 24 new = 322 distinct IDs.")
    print("Missing, duplicate and unexpected ID controls rejected.")
    print("Historical CTR validator rejected the expanded inventory as expected.")
    print("Release evidence binary matches migration evidence:", result["current_release_binary_sha256"] == migration["binary_sha256"])
    print("852 protected source bindings and the four affected inputs across three predecessors verified.")
    print("P1_INVENTORY_REPLAY_EXIT_CODE=0")


if __name__ == "__main__":
    main()
