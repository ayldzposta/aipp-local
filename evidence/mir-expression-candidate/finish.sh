#!/usr/bin/env bash
set -eu
export PYTHONDONTWRITEBYTECODE=1 RUSTUP_TOOLCHAIN=1.75.0
out=${1:?candidate evidence folder}
producer=$(sed -n 's/^exit=//p' "$out/release.log")
code=0
python3 conformance/atomic_gate.py --evidence "$out/gate" --out "$out/REQUIREMENT_STATUS.json" || code=$?
echo "atomic exit=$code"
python3 conformance/ctr_fix1.py "$out" "$producer" "$code"
python3 -u evidence/p1-nfr019-parser-replay/replay.py target/debug/aiplus "$out/gate"
python3 - "$out" <<'PY'
import json, re, sys
from pathlib import Path
root = Path(sys.argv[1])
for mode in ("default", "arena", "reserve", "all_dead", "combined"):
    text = (root / f"msrv-{mode}.txt").read_text()
    totals = re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;", text)
    count = sum(map(int, totals))
    print(mode, count)
    assert count == 785 and "test discarded_list_dies_while_cleanup_root_survives ... ok" in text
report = json.loads((root / "gate/report.json").read_text())
assert len(report["source_sha256"]) == 853
status = json.loads((root / "REQUIREMENT_STATUS.json").read_text())
print("evidence ready", status["evidence_ready_count"], "binding", status["binding"])
PY
