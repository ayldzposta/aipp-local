"""Run the existing gate for the exact P1 handoff evidence binding."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path.cwd()
PACKET = Path(
    "/home/kuvars/Documents/Vipe_Coding_WS/aipp-local/evidence/"
    "local-migration-29725119.oK6z5EF6/aiplus-evidence-29725119/gate"
)
REVIEW_INDEX = ROOT / "evidence/p1-review-handoff/review-ready-index.json"


def failed(reason):
    print(json.dumps({"intake": "INVALID", "reason": reason}, indent=2))
    return 3


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preflight", action="store_true", help="Check the recorded packet without submitted approvals")
    parser.add_argument("--registry", type=Path)
    parser.add_argument("--registry-pin", help="Independently established SHA-256 value")
    parser.add_argument("--approvals", type=Path)
    args = parser.parse_args()

    supplied = (args.registry, args.registry_pin, args.approvals)
    if args.preflight:
        if any(supplied):
            return failed("preflight accepts no registry or approval arguments")
    elif not all(supplied):
        return failed("signed intake requires a registry, an independent registry pin and signed approvals")
    elif not re.fullmatch(r"[0-9a-f]{64}", args.registry_pin):
        return failed("the independent registry pin must be a lowercase SHA-256 digest")
    elif not (args.registry.is_file() and args.approvals.is_file()):
        return failed("registry and signed approvals must be existing files")

    expected_binding = json.loads(REVIEW_INDEX.read_text())["replay_packet_binding"]
    with TemporaryDirectory(prefix="aipp-p1-approval-intake-") as temporary:
        report_path = Path(temporary) / "report.json"
        command = [sys.executable, str(ROOT / "conformance/atomic_gate.py"),
                   "--evidence", str(PACKET), "--out", str(report_path)]
        if not args.preflight:
            command.extend(["--registry", str(args.registry), "--registry-pin", args.registry_pin,
                            "--approvals", str(args.approvals)])
        result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=120)
        if not report_path.is_file():
            return failed(f"atomic gate produced no report, exit {result.returncode}")
        gate = json.loads(report_path.read_text())

    if result.returncode == 3:
        return failed(gate["error"])
    if gate["binding"] != expected_binding:
        return failed("atomic evidence binding differs from the P1 handoff")
    if result.returncode != gate["exit_code"]:
        return failed("atomic report and process exit code disagree")
    print(json.dumps({
        "mode": "UNSIGNED_PREFLIGHT" if args.preflight else "SIGNED_INTAKE",
        "evidence_binding": gate["binding"],
        "gate": gate["gate"],
        "gate_exit_code": result.returncode,
        "evidence_ready": gate["evidence_ready_count"],
        "review_approved_criteria": [key for key, detail in gate["criteria_details"].items() if detail["review_approved"]],
        "requirement_counts": gate["counts"],
    }, indent=2))
    return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())
