"""Check the first P1 review batch against the pinned migration archive."""

import argparse
import csv
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path


EVIDENCE = Path(__file__).resolve().parents[1]
ROLES = ("TECHNICAL", "QA", "SECURITY")
FIELDS = ("binding", "target", "role", "review_stage")


def check(archive, targets):
    intake = EVIDENCE / "p1-archive-review-intake/check.py"
    preflight = subprocess.run(
        [sys.executable, str(intake), "--archive", str(archive), "--preflight"],
        capture_output=True, text=True, timeout=120,
    )
    if preflight.returncode != 2:
        raise ValueError(f"migration preflight exit {preflight.returncode}: {preflight.stdout.strip()}")
    gate = json.loads(preflight.stdout)
    if gate["gate"] != "APPROVAL BLOCKED" or gate["review_approved_criteria"]:
        raise ValueError("expected an unsigned blocked gate on the migration archive")
    expected = Counter(
        (gate["evidence_binding"], f"criterion:{ident}", role, "EVIDENCE_READY")
        for ident in gate["evidence_ready"]
        for role in ROLES
    )
    with targets.open(newline="", encoding="utf-8") as stream:
        records = csv.DictReader(stream)
        if records.fieldnames != list(FIELDS):
            raise ValueError("unexpected review batch columns")
        actual = Counter()
        for row in records:
            if set(row) != set(FIELDS) or any(not row[field] for field in FIELDS):
                raise ValueError(f"invalid review batch row at line {records.line_num}")
            actual[tuple(row[field] for field in FIELDS)] += 1
    if actual != expected:
        missing = sum((expected - actual).values())
        unexpected = sum((actual - expected).values())
        raise ValueError(f"review batch mismatch: {missing} missing, {unexpected} unexpected or duplicate rows")
    print(json.dumps({
        "binding": gate["evidence_binding"],
        "criterion_targets": len(gate["evidence_ready"]),
        "role_assignments": sum(actual.values()),
        "archive_preflight_exit": preflight.returncode,
        "signature_count": 0,
        "gate": gate["gate"],
    }, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--targets", type=Path, default=EVIDENCE / "p1-first-review-batch/targets.csv")
    args = parser.parse_args()
    try:
        check(args.archive, args.targets)
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
