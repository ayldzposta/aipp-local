"""Check the candidate and parent evidence as separate claims."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(root / "formal"), str(root / "conformance")]
import prp_extended_audit as audit
from source_inventory import source_hashes


def main(parent, out):
    original = source_hashes(parent)
    current = source_hashes(root)
    assert original == json.loads((parent / "evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/gate/report.json").read_text())["source_sha256"]
    assert current == json.loads((root / "evidence/mir-expression-candidate/gate/report.json").read_text())["source_sha256"]
    assert len(original) == 852 and len(current) == 853
    assert current.keys() - original.keys() == {"tests/mir_expression_statements.rs"}
    assert {k for k, v in original.items() if current.get(k) != v} == {"src/mir.rs"}
    print("parent_sources=852 candidate_sources=853 changed=src/mir.rs added=tests/mir_expression_statements.rs")
    parent_replay = json.loads((out / "parent-replay.json").read_text())
    assert parent_replay == json.loads((root / "conformance/PRP_PHASE_A_29725119.json").read_text())
    hashes = audit.binding()
    assert hashes == parent_replay["source_sha256"]
    assert all(original[k] == current[k] == v for k,v in hashes.items())
    extended = json.loads((out / "parent-extended.json").read_text())
    assert extended == dict(axiom_records=169, source_sha256=hashes,
                            production_approval="BLOCKED", universal_rust_proof="OPEN")
    for name in ("parent-replay", "parent-extended", "rust", "comparison"):
        assert (out / (name + ".log")).read_text().splitlines()[-1] == "exit=0"
    records = [line for line in (out / "parent-extended.log").read_text().splitlines() if line.startswith("'")]
    audit.audit("\n".join(records))
    model = (out / "model.log").read_text().splitlines()
    assert model[:148] == audit.public_records()
    for name in ("production", "discard"):
        audit.a.compare((out / (name + ".tsv")).read_text().splitlines(), model[148:])
    print("identical_phase_a_inputs=15 parent_extended=169 parent_historical=4458")
    print("candidate_public=148 candidate_production=4202 candidate_discard=4202")
    print("candidate_full_gate=BLOCKED universal_rust_proof=OPEN production_approval=BLOCKED")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
