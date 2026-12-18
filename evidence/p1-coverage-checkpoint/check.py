"""Reconcile selected local coverage trials with the verified migration gate."""

import hashlib
import json
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "evidence"
sys.path.insert(0, str(ROOT / "conformance"))

from atomic_gate import evaluate


TRIALS = {
    "p1-fr001-cli-coverage": {
        "FR-001-A": "bound_complete=false candidate_complete=true candidate_unsigned=PARTIAL",
    },
    "p1-rc01-decimal-oracles": dict.fromkeys(("FR-032-A", "FR-032-B"),
                                           "candidate_groups_complete=true unsigned=PARTIAL"),
    "p1-num001-coverage-trial": dict.fromkeys(("NUM-001-03", "NUM-001-04"),
                                            "candidate_complete=True missing=[] unsigned=PARTIAL"),
    "p1-qg10-scope-coverage": dict.fromkeys(("LIB-001", "LIB-006", "LIB-007", "LIB-008"),
                                           "candidate_groups_complete=true"),
    "p1-fr035-coverage-trial": dict.fromkeys(("FR-035-A", "FR-035-B"),
                                            "bound_complete=false trial_complete=true unsigned=PARTIAL"),
    "p1-air005-coverage-trial": {"AIR-005-B": "candidate_complete=True missing=[] unsigned=PARTIAL"},
    "p1-nfr020-coverage-trial": dict.fromkeys(("NFR-020-A", "NFR-020-B"),
                                            "local_groups_complete=true unsigned=PARTIAL"),
}


def log_for(package):
    directory = EVIDENCE / package
    manifest = (directory / "SHA256SUMS").read_text().splitlines()
    assert manifest
    files = set()
    for line in manifest:
        expected, name = line.split("  ", 1)
        path = (directory / name).resolve()
        relative = path.relative_to(directory).as_posix()
        assert relative not in files and hashlib.sha256(path.read_bytes()).hexdigest() == expected, path
        files.add(relative)
    assert "verification.log" in files
    return (directory / "verification.log").read_text()


def main(gate_dir):
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    details = gate["criteria_details"]
    ready = sorted(key for key, row in details.items() if row["evidence_ready"])
    reviewed = sorted(key for key, row in details.items() if row["review_approved"])
    assert len(ready) == gate["evidence_ready_count"] == 11 and not reviewed
    mapping = {}

    for package, criteria in TRIALS.items():
        lines = log_for(package).splitlines()
        for ident, expected in criteria.items():
            outcomes = [line for line in lines if line.startswith((ident + " ", ident + ": "))
                        and expected in line and "unsigned=PARTIAL" in line]
            assert len(outcomes) == 1 and ident not in mapping and ident in details, (ident, outcomes)
            mapping[ident] = package

    con_package = "p1-con001-coverage-trial"
    con_log = log_for(con_package)
    assert '"criterion": "CON-001-01"' in con_log and '"candidate_grouping_complete": true' in con_log
    assert f'"binding": "{gate["binding"]}"' in con_log and '"unsigned_state": "PARTIAL"' in con_log
    mapping["CON-001-01"] = con_package
    assert not set(ready) & mapping.keys() and mapping.keys() <= details.keys()
    outstanding = sorted(details.keys() - set(ready) - mapping.keys())
    print(json.dumps({
        "gate": gate["gate"], "gate_exit": gate["exit_code"], "binding": gate["binding"],
        "criteria": len(details), "bound_evidence_ready": ready, "bound_review_approved": reviewed,
        "local_complete_group_trials": dict(sorted(mapping.items())),
        "criteria_outside_these_ready_and_trial_sets": outstanding,
        "counts": {"bound": len(ready), "local_trials": len(mapping), "outside": len(outstanding)},
    }, indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
