"""Compare two local candidate witnesses with the pinned PRP model."""
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

root = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(root / "formal"), str(root / "conformance")]
import prp_extended_audit as prp
from source_inventory import source_hashes


def main(out):
    report = root / "evidence/mir-expression-candidate/gate/report.json"
    hashes = source_hashes(root)
    assert len(hashes) == 853 and hashes == json.loads(report.read_text())["source_sha256"]
    phase_a = prp.binding()
    assert len(phase_a) == 15 and all(hashes[k] == v for k, v in phase_a.items())
    version = subprocess.check_output(["lean", "--version"], text=True)
    print(version.strip(), "phase_a=15 candidate_sources=853")
    assert "4.19.0" in version and "6caaee842e94" in version
    source = "\n".join((root / path).read_text() for path in prp.a.SOURCES)
    source += r"""
def main : IO Unit := do
 let values : List Nat := List.range 4198 ++ [9999,10000,9223372036854775806,9223372036854775807]
 for n in values do
   IO.println (toString n ++ "\t" ++ (AIpp.PRC2.model n).asString)
"""
    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "PRP.lean"
        path.write_text(source)
        q = subprocess.run(["lean", "--run", path], capture_output=True, text=True, timeout=600)
    (out / "model.log").write_text(q.stdout)
    print("lean_exit", q.returncode, "stderr", repr(q.stderr))
    assert q.returncode == 0 and not q.stderr
    records = q.stdout.splitlines()
    assert records[:148] == prp.public_records()
    for name in ("production", "discard"):
        rows = (out / (name + ".tsv")).read_text().splitlines()
        prp.a.compare(rows, records[148:])
        print(name, "exact_rows", len(rows))
        for mutation in (rows[:-1], [rows[1], rows[0], *rows[2:]], [*rows[:-1], rows[-1] + "0"]):
            try:
                prp.a.compare(mutation, records[148:])
            except ValueError:
                continue
            raise AssertionError("unexpected acceptance of altered witness")
        print(name, "rejected_controls=3")
    print("public_axiom_records=148 production_approval=BLOCKED universal_rust_proof=OPEN")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    main(Path(sys.argv[1]))
