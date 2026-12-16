"""Verify signed P1 reviews against the recorded migration evidence binding."""

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
REVIEW_INDEX = ROOT / "evidence/p1-review-handoff/review-ready-index.json"


def check(args):
    supplied = (args.registry, args.registry_pin, args.approvals)
    if args.preflight and any(supplied):
        raise ValueError("unsigned preflight takes no signing inputs")
    if not args.preflight:
        if not all(supplied):
            raise ValueError("signed intake requires registry, registry pin, and approvals")
        if not re.fullmatch(r"[0-9a-f]{64}", args.registry_pin):
            raise ValueError("the verified registry pin must be a lowercase SHA-256 digest")

    index = json.loads(REVIEW_INDEX.read_text(encoding="utf-8"))
    with TemporaryDirectory(prefix="aipp-p1-intake-") as temporary:
        report_path = Path(temporary) / "status.json"
        command = [
            sys.executable, str(ROOT / "conformance/atomic_gate.py"),
            "--evidence", str(args.evidence.resolve()), "--out", str(report_path),
        ]
        if not args.preflight:
            command.extend([
                "--registry", str(args.registry.resolve()), "--registry-pin", args.registry_pin,
                "--approvals", str(args.approvals.resolve()),
            ])
        result = subprocess.run(command, cwd=ROOT, capture_output=True, timeout=120)
        if not report_path.is_file():
            raise ValueError(f"atomic gate produced no report, exit {result.returncode}")
        gate = json.loads(report_path.read_text(encoding="utf-8"))

    if result.returncode == 3:
        raise ValueError(gate["error"])
    if gate["binding"] != index["replay_packet_binding"]:
        raise ValueError("atomic evidence binding differs from the P1 handoff")
    if result.returncode != gate["exit_code"] or not gate["evidence_integrity_checked"]:
        raise ValueError("atomic gate returned inconsistent evidence status")
    ready = sorted(key for key, row in gate["criteria_details"].items() if row["evidence_ready"])
    if ready != sorted(row["id"] for row in index["evidence_ready"]):
        raise ValueError("evidence-ready criteria differ from the P1 handoff")
    print(json.dumps({
        "evidence_binding": gate["binding"],
        "gate": gate["gate"],
        "gate_exit_code": gate["exit_code"],
        "evidence_ready": ready,
        "review_approved_criteria": sorted(
            key for key, row in gate["criteria_details"].items() if row["review_approved"]
        ),
    }, indent=2))
    return result.returncode


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", required=True, type=Path, help="gate directory of the migration packet")
    parser.add_argument("--preflight", action="store_true", help="verify without submitting reviews")
    parser.add_argument("--registry", type=Path)
    parser.add_argument("--registry-pin")
    parser.add_argument("--approvals", type=Path)
    try:
        return check(parser.parse_args())
    except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        print(json.dumps({"intake": "INVALID", "reason": str(error)}))
        return 3


if __name__ == "__main__":
    sys.exit(main())
