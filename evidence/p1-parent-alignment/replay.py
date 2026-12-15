"""Reconcile baseline parent requirements with the recorded P1 gate scope."""

import csv
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from atomic_gate import inventory, require, unique


def read_csv(path):
    with (ROOT / path).open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


def main():
    source = read_csv("conformance/baseline/PARENT_RTM.csv")
    parents = {}
    for row in source:
        require(row["parent_id"] not in parents, "duplicate baseline parent")
        parents[row["parent_id"]] = row
    require(len(parents) == 230, "unexpected baseline parent count")

    gate = inventory()
    exported = unique(read_csv("conformance/R1_ATOMIC_RTM.csv"))
    trace = unique([
        row for row in read_csv("requirements/NORMATIVE_TRACEABILITY.csv")
        if row["record_type"] == "ATOMIC_RTM"
    ])
    require(len(gate) == 450 and gate.keys() == exported.keys() == trace.keys(),
            "gate and export inventories differ")

    grouped = defaultdict(list)
    for row_id, row in sorted(gate.items()):
        for field in ("parent", "release", "scope"):
            require(row[field] == exported[row_id][field], f"{row_id} export {field} differs")
        for field in ("parent", "scope"):
            require(row[field] == trace[row_id][field], f"{row_id} trace {field} differs")
        require(exported[row_id]["status"] == row["status"],
                f"{row_id} inventory status differs")
        grouped[row["parent"]].append(row_id)

    require(parents.keys() <= grouped.keys(), "baseline parents missing")
    additions = grouped.keys() - parents.keys()
    require(additions == {"LIB-001", "LIB-006", "LIB-007", "LIB-008"},
            "unexpected scope-derived parents")
    for parent, ids in grouped.items():
        if parent in parents:
            require(all(gate[row_id]["release"] == parents[parent]["release"] for row_id in ids),
                    f"{parent} declared release differs")
    exceptions = {row_id for row_id, row in gate.items()
                  if (row["release"] == "R1") != (row["scope"] == "R1_CANDIDATE")}
    require(exceptions == {"NFR-018-A", "NFR-018-B"}
            and all(gate[row_id]["scope"] == "R8_CANDIDATE" for row_id in exceptions),
            "unexpected R1 scope exceptions")

    output = csv.writer(sys.stdout, lineterminator="\n")
    output.writerow(["parent_id", "origin", "baseline_release", "effective_scope",
                     "gate_id", "inventory_status", "evaluated_status"])
    for parent, ids in sorted(grouped.items()):
        for row_id in ids:
            baseline = parents.get(parent)
            output.writerow([parent, "BASELINE" if baseline else "API_FIXTURE",
                             baseline["release"] if baseline else "", gate[row_id]["scope"],
                             row_id, gate[row_id]["status"], trace[row_id]["gate_row_status"]])


if __name__ == "__main__":
    main()
