"""Check whether BEN-001 and BEN-002 supply an existing R1 PERF binding."""

import csv
import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from atomic_gate import blocker_ready, evaluate, inventory, load, unique


def main(gate_dir):
    srs = (CONFORMANCE / "baseline/REQ_v1.0.0-rc.1.md").read_text(encoding="utf-8")
    benchmark = srs.split("### 38.1. Benchmark protokolü", 1)[1].split("\n### ", 1)[0]
    targets = dict(re.findall(r"^\| (NFR-00[1-6]) \|[^\n]+\| ([^|]+?) \|$", benchmark, re.MULTILINE))
    reproducibility = re.search(r"\*\*BEN-002 MUST \(([^)]+)\)", benchmark).group(1).split("/")
    assert targets == {
        "NFR-001": "R2", "NFR-002": "R8", "NFR-003": "R2 başlangıç / R3 tekrar",
        "NFR-004": "R2", "NFR-005": "R2", "NFR-006": "R2",
    }
    assert reproducibility == ["NFR-009", "AIR-035"]
    parents = set(targets) | set(reproducibility)

    with (CONFORMANCE / "R1_ATOMIC_RTM.csv").open(newline="", encoding="utf-8") as stream:
        rtm = unique(list(csv.DictReader(stream)))
    index = inventory()
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    assert len(index) == len(gate["results"])
    results = unique(gate["results"])
    perf = unique(load(CONFORMANCE / "BLOCKER_EVIDENCE.json"))["PERF"]
    assert not perf["requirements"] and not perf["complete"]
    assert not blocker_ready(perf, gate["criteria_status"])
    assert not blocker_ready(dict(perf, complete=True), gate["criteria_status"])

    rows = []
    for parent in sorted(parents):
        ids = sorted(key for key, row in index.items() if row["parent"] == parent)
        assert ids == [parent + "-A", parent + "-B"]
        for key in ids:
            row = index[key]
            assert rtm[key]["release"] == row["release"]
            assert row["release"] == ("R3" if parent == "AIR-035" else "R8" if parent == "NFR-002" else "R2")
            assert row["scope"] == results[key]["scope"] == "FUTURE_PROPOSED"
            assert results[key]["status"] == "SCOPE REVIEW"
            assert key not in gate["criteria_status"]
            rows.append({"id": key, "release": row["release"], "scope": row["scope"],
                         "gate_status": results[key]["status"]})

    print(json.dumps({
        "gate_binding": gate["binding"], "gate_exit": gate["exit_code"],
        "ben001_srs_targets": targets, "ben002_srs_parents": reproducibility,
        "matched_rows": rows, "active_r1_criteria_from_these_rows": 0,
        "registered_perf_requirement_count": len(perf["requirements"]),
        "empty_perf_policy_ready_when_marked_complete": False,
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
