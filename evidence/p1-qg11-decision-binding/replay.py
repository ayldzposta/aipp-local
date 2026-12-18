"""Prepare a candidate digest over validated ADR inputs and recent P1 evidence."""

import copy
import json
import runpy
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "evidence"
PACKET = EVIDENCE / "p1-adr-review-packet"
CHECK = runpy.run_path(str(PACKET / "check.py"))
sys.path.insert(0, str(ROOT / "conformance"))

from approval import digest
from atomic_gate import evaluate


SUPPLEMENTS = {
    "ADR-003": ("p1-scalar-admission-observation", "p1-scalar-argument-visibility"),
    "ADR-004": ("p1-air005-network-namespace", "p1-offline-build-profile"),
    "ADR-007": ("p1-air005-coverage-trial",),
    "ADR-008": ("p1-offline-build-profile",),
    "ADR-009": ("p1-num001-coverage-trial", "p1-decimal-literal-stage"),
    "ADR-010": ("p1-air005-coverage-trial",),
    "ADR-012": ("p1-offline-build-profile",),
}


def document_digest(base_binding, packet, supplemental_evidence):
    return digest({
        "kind": "P1_QG11_ADR_BINDING_TRIAL",
        "base_gate_binding": base_binding,
        "adr_review_input": packet,
        "supplemental_evidence": supplemental_evidence,
    })


def main(gate_dir):
    packet = json.loads((PACKET / "review-input.json").read_text(encoding="utf-8"))
    statuses = CHECK["verify"](packet, CHECK["packet"]())
    assert statuses["pending_records"] == 12 and statuses["approval_authority"] == "NONE"
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    evidence = {}
    for adr, names in SUPPLEMENTS.items():
        assert adr in CHECK["IDS"]
        evidence[adr] = []
        for name in names:
            directory = EVIDENCE / name
            manifest = (directory / "SHA256SUMS").read_text().splitlines()
            for line in manifest:
                sha256, filename = line.split("  ", 1)
                path = (directory / filename).resolve().relative_to(directory)
                record = CHECK["pin"](str((directory / path).relative_to(ROOT)))
                assert record["sha256"] == sha256, record["path"]
            evidence[adr].append(CHECK["pin"](f"evidence/{name}/SHA256SUMS"))

    binding = gate["binding"]
    trial = document_digest(binding, packet, evidence)
    reordered = dict(packet, records=list(reversed(packet["records"])))
    CHECK["verify"](reordered, CHECK["packet"]())
    reordered["records"].sort(key=lambda record: record["id"])
    assert document_digest(binding, reordered, evidence) == trial

    controls = 0
    for adr, entries in evidence.items():
        for index in range(len(entries)):
            altered = copy.deepcopy(evidence)
            altered[adr][index]["sha256"] = "0" * 64
            assert document_digest(binding, packet, altered) != trial
            controls += 1
    assert document_digest("0" * 64, packet, evidence) != trial
    for index in range(len(packet["records"])):
        changed = copy.deepcopy(packet)
        del changed["records"][index]
        try:
            CHECK["verify"](changed, CHECK["packet"]())
        except ValueError:
            assert document_digest(binding, changed, evidence) != trial
        else:
            raise AssertionError("missing ADR accepted")

    print(json.dumps({
        "base_gate_binding": binding,
        "base_gate_result": gate["gate"],
        "base_gate_exit": gate["exit_code"],
        "adr_review_input": statuses,
        "supplemental_evidence": evidence,
        "candidate_digest": trial,
        "supplement_hash_mutation_controls": controls,
        "missing_adr_controls": len(packet["records"]),
        "base_binding_mutation_controls": 1,
    }, indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
