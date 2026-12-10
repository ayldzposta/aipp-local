#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-291"; mkdir -p "$E"
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
python3 conformance/stb_check.py | tee "$E/freeze.txt"
for mode in default arena reserve all_dead combined; do
 case $mode in default) args=();; arena) args=(--features arena-backend);; reserve) args=(--features experimental-reserve);; all_dead) args=(--features experimental-all-dead);; combined) args=(--features experimental-reserve,experimental-all-dead);; esac
 cargo +1.75.0 test --locked --offline "${args[@]}" --target-dir "$T/$mode" 2>&1 | tee "$E/msrv-$mode.txt"
done
rm -f "$E/gate/report.json"
rc=0; bash verify.sh --out "$E/gate" 2>&1 | tee "$E/verification.log" || rc=$?
python3 - "$E/gate/report.json" <<'CHECK'
import json,sys
r=json.load(open(sys.argv[1]));assert r['results'] and all(x['status']=='PASS' for x in r['results'])
CHECK

python3 conformance/atomic_gate.py --evidence "$E/gate" --out "$E/REQUIREMENT_STATUS.json" || { code=$?; [ "$code" -eq 2 ] || exit "$code"; }
exit "$rc"
