"""Check the separation of SRS ADR decisions and gate review targets."""

import csv
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from atomic_gate import blocker_ready, inventory


def main():
    srs = (ROOT / "conformance/baseline/REQ_v1.0.0-rc.1.md").read_text()
    decision_text = re.search(r"ADR-001–012 require individual accept/reject/defer records.*", srs)
    if not decision_text:
        raise SystemExit("ADR decision requirement missing")
    adr_ids = {f"ADR-{number:03}" for number in range(1, 13)}
    packet = (ROOT / "docs/P1_REVIEW_PACKET.md").read_text()
    packet_ids = set(re.findall(r"^\| (ADR-\d{3}) \|", packet, flags=re.MULTILINE))
    with (ROOT / "evidence/p1-attestation-matrix/targets.csv").open(newline="") as stream:
        targets = {row["target"] for row in csv.DictReader(stream)}
    design_ids = {row["id"] for row in inventory().values()
                  if row["scope"] == "CROSS_PROFILE_REVIEW"}
    if adr_ids != packet_ids or len(design_ids) != 20 or adr_ids & design_ids:
        raise SystemExit("Unexpected ADR or design inventory")
    if {target.split(":", 1)[1] for target in targets if target.startswith("design:")} != design_ids:
        raise SystemExit("Design targets differ from gate inventory")
    if any(re.search(r"ADR-\d{3}", target) for target in targets):
        raise SystemExit("An ADR target already exists in the matrix")

    policies = json.loads((ROOT / "conformance/BLOCKER_EVIDENCE.json").read_text())
    policy = next(row for row in policies if row["id"] == "QG-11")
    if policy["requirements"] != ["FR-032-A", "NFR-018-R1-A"] or policy["complete"]:
        raise SystemExit("Unexpected QG-11 policy")
    all_pass = dict.fromkeys(policy["requirements"], "PASS")
    if blocker_ready(policy, all_pass):
        raise SystemExit("Incomplete QG-11 became ready in the positive control")
    if not blocker_ready(dict(policy, complete=True), all_pass):
        raise SystemExit("Control with completed policy did not reach readiness")

    print(decision_text.group())
    print(f"ADR proposals in P1 packet: {len(packet_ids)}")
    print(f"Cross-profile design review targets: {len(design_ids)}")
    print("Individual ADR targets in current attestation matrix: 0")
    print("QG-11 prerequisites:", ", ".join(policy["requirements"]))
    print("QG-11 with hypothetical requirement PASS and registered policy: not ready")
    print("Isolated completeness-flag control: ready for subsequent signature check")


if __name__ == "__main__":
    main()
