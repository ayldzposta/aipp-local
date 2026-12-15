"""Validate a completed P1 full-gate evidence run."""

import hashlib
import json
import re
import sys
from pathlib import Path
from zipfile import ZipFile

RUN = Path(__file__).resolve().parent
ROOT = RUN.parents[1]
PACKET = RUN / "aiplus-evidence-29725119"
ACCEPTED_ARCHIVE = Path(
    "/home/kuvars/Documents/Vipe_Coding_WS/aipp-local/audit-history/"
    "aiplus-evidence-29725119.zip"
)
sys.path.insert(0, str(ROOT / "conformance"))

from source_inventory import source_hashes


def require(condition, description):
    if not condition:
        raise SystemExit(description)


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def verify_archive():
    archive = PACKET.with_suffix(".zip")
    manifest = {}
    for line in (PACKET / "SHA256SUMS").read_text(encoding="utf-8").splitlines():
        checksum, name = line.split("  ", 1)
        rel = name.removeprefix("./")
        require(rel not in manifest and ".." not in Path(rel).parts and not Path(rel).is_absolute(),
                f"Invalid manifest path: {rel}")
        manifest[rel] = checksum
    require(len(manifest) == 303, "Unexpected manifest entry count")
    require({p.relative_to(PACKET).as_posix() for p in PACKET.rglob("*") if p.is_file()}
            == manifest.keys() | {"SHA256SUMS"}, "Evidence directory inventory mismatch")
    with ZipFile(archive) as zipped:
        members = [item.filename for item in zipped.infolist() if not item.is_dir()]
        expected = {f"{PACKET.name}/{name}" for name in manifest.keys() | {"SHA256SUMS"}}
        require(len(members) == len(expected) and set(members) == expected, "ZIP inventory mismatch")
        require(zipped.testzip() is None, "ZIP CRC mismatch")
        require(zipped.read(f"{PACKET.name}/SHA256SUMS") == (PACKET / "SHA256SUMS").read_bytes(),
                "Archived manifest differs from directory manifest")
        for rel, checksum in manifest.items():
            require(digest((PACKET / rel).read_bytes()) == checksum, f"Directory hash mismatch: {rel}")
            require(digest(zipped.read(f"{PACKET.name}/{rel}")) == checksum, f"ZIP hash mismatch: {rel}")
    return digest(archive.read_bytes())


def main():
    require((RUN / "exit-code.txt").read_text().strip() == "0", "Full Gate did not exit successfully")
    archive_hash = verify_archive()
    require(digest(ACCEPTED_ARCHIVE.read_bytes())
            == "ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a",
            "Accepted evidence archive SHA-256 mismatch")
    with ZipFile(ACCEPTED_ARCHIVE) as zipped:
        historical = json.loads(zipped.read(f"{PACKET.name}/gate/report.json"))["source_sha256"]
    report = load(PACKET / "gate/report.json")
    require(len(historical) == 852 and historical == report["source_sha256"] == source_hashes(ROOT),
            "Protected source hash mismatch")

    source = load(PACKET / "gate/source-results.json")
    require(report["binary_sha256"] == source["binary_sha256"], "Producer binary mismatch")
    require(report["gate"] == "APPROVAL BLOCKED", "Unexpected producer disposition")
    for artifact, count in ((report, 298), (source, 15)):
        results = artifact["results"]
        require(len(results) == len({row["id"] for row in results}) == count
                and all(row["status"] == "PASS" for row in results), "Functional result mismatch")

    prp = load(PACKET / "prp-review.json")
    extended = load(PACKET / "prp-extended-review.json")
    require((prp["public"], prp["production_cases"], prp["historical_replay"],
             len(prp["source_sha256"]), extended["axiom_records"]) == (148, 4202, 4458, 15, 169),
            "Unexpected PRP audit or replay totals")
    gate = load(PACKET / "REQUIREMENT_STATUS.json")
    require(gate["exit_code"] == 2 and gate["gate"] == "APPROVAL BLOCKED"
            and gate["evidence_integrity_checked"], "Unexpected atomic gate disposition")
    require(len(gate["blockers"]) == 10
            and all(row["evaluated_status"] == "OPEN" for row in gate["blockers"]), "Blocker mismatch")
    require(gate["evidence_ready_count"] == 11 and
            not any(row["review_approved"] for row in gate["criteria_details"].values()),
            "Unexpected signed-review state")
    require((PACKET / "freeze.txt").read_text().strip() == "GC freeze and feature isolation: PASS",
            "Freeze verification failed")
    require("VIH cleanup PASS; VIH_EXIT_CODE=0" in (PACKET / "vih-cleanup.log").read_text(),
            "Temporary gate workspace cleanup failed")
    mode_counts = {}
    for mode in ("default", "arena", "reserve", "all_dead", "combined"):
        log = (PACKET / f"msrv-{mode}.txt").read_text()
        results = re.findall(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)
        require(results and all(status == "ok" and failed == ignored == "0"
                                for status, _, failed, ignored in results), f"{mode} failed")
        mode_counts[mode] = sum(int(row[1]) for row in results)
    require(set(mode_counts.values()) == {780}, "Unexpected Rust test count")
    print(json.dumps({
        "full_gate_exit_code": 0, "atomic_gate_exit_code": gate["exit_code"],
        "atomic_gate": gate["gate"], "binding": gate["binding"], "binary_sha256": report["binary_sha256"],
        "archive_sha256": archive_hash, "manifest_entries": 303, "source_hashes": 852,
        "functional_checks": 298, "source_fixtures": 15, "rust_test_counts": mode_counts,
        "public_axioms": 148, "extended_axioms": 169, "phase_a_bindings": 15,
        "production_replay": 4202, "historical_replay": 4458, "open_blockers": 10,
        "evidence_ready_count": 11, "signed_criteria": 0,
    }, indent=2))


if __name__ == "__main__":
    main()
