"""List attestation targets and distinguish current criterion readiness."""

import csv
import json
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
REVIEW_ROLES = ("TECHNICAL", "QA", "SECURITY")


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def main():
    index = read(ROOT / "evidence/p1-review-handoff/review-ready-index.json")
    ready = {row["id"]: row for row in index["evidence_ready"]}
    result = subprocess.run(
        [sys.executable, "evidence/p1-approval-intake/check.py", "--preflight"],
        cwd=ROOT, capture_output=True, text=True, timeout=120, check=False,
    )
    if result.returncode != 2:
        raise SystemExit(result.stderr or result.stdout)
    gate = json.loads(result.stdout)
    if (gate["evidence_binding"] != index["replay_packet_binding"]
            or gate["evidence_ready"] != len(ready)
            or gate["review_approved_criteria"]):
        raise SystemExit("Unexpected unsigned preflight state")

    criteria = {row["id"] for row in read(CONFORMANCE / "ACCEPTANCE_CRITERIA.json")}
    if not ready.keys() <= criteria or any(
        row["review_target"] != f"criterion:{key}" or tuple(row["review_roles"]) != REVIEW_ROLES
        for key, row in ready.items()
    ):
        raise SystemExit("Review index does not agree with criterion targets")

    groups = {
        "criterion": {key: "EVIDENCE_READY" if key in ready else "INCOMPLETE" for key in criteria},
        "design": {
            row["id"]: "REVIEW_REQUIRED" for row in read(CONFORMANCE / "EVIDENCE_INDEX.json")
            if row["scope"] == "CROSS_PROFILE_REVIEW"
        },
        "scope": {
            row["id"]: "REVIEW_REQUIRED"
            for row in read(CONFORMANCE / "SCOPE_DECISIONS.json")["decisions"]
        },
        "blocker": {
            row["id"]: "OPEN" for row in read(CONFORMANCE / "R1_BLOCKERS.json")
        },
        "release": {"R1": "BLOCKED"},
    }
    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(["binding", "target", "role", "review_stage"])
    counts = Counter()
    for group, targets in groups.items():
        roles = ("OWNER", *REVIEW_ROLES, "RELEASE") if group == "release" else REVIEW_ROLES
        for key, stage in sorted(targets.items()):
            for role in roles:
                output.writerow([gate["evidence_binding"], f"{group}:{key}", role, stage])
                counts[stage] += 1
    print(json.dumps(dict(counts), sort_keys=True), file=sys.stderr)


if __name__ == "__main__":
    main()
