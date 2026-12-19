"""Report the exact candidate delta without changing any historical binding."""
import json
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(root / "conformance"))
from source_inventory import source_hashes

base = Path(sys.argv[1]).resolve()
report = base / "evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/gate/report.json"
original = json.loads(report.read_text())["source_sha256"]
assert len(original) == 852 and original == source_hashes(base)
current = source_hashes(root)
added = current.keys() - original.keys()
removed = original.keys() - current.keys()
changed = {k for k in current.keys() & original.keys() if current[k] != original[k]}
print("original", len(original), "candidate", len(current))
for k in sorted(added | changed | removed):
    print(k, original.get(k), current.get(k))
assert added == {"tests/mir_expression_statements.rs"} and not removed
assert changed == {"src/mir.rs"}
print(json.dumps(current, sort_keys=True, indent=2))
