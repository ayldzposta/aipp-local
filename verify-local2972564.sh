#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
python3 - <<'PREFLIGHT'
import pathlib,sys
sys.path.insert(0,'conformance')
from source_inventory import release_version
v=release_version(pathlib.Path('.'))
if v!='0.1.29-rc.7.2.5.64': raise SystemExit('verification script version mismatch')
print('Version preflight: '+v)
PREFLIGHT
E="$HOME/Desktop/aiplus-evidence-2972564"; mkdir -p "$E"; rm -f "$E/REQUIREMENT_STATUS.json"
python3 conformance/ecr5_assessment.py | tee "$E/ecr5-assessment.log"
python3 -m unittest discover -s conformance -p ecr5_assessment_test.py 2>&1 | tee "$E/ecr5-tests.log"
cp conformance/ECR5_2972564.json conformance/CFA_ACCEPTANCE_2972563.json "$E/"
python3 conformance/ecr4_assessment.py | tee "$E/ecr4-assessment.log"
python3 -m unittest discover -s conformance -p ecr4_assessment_test.py 2>&1 | tee "$E/ecr4-tests.log"
cp conformance/CFA_2972563.json conformance/ARC_ACCEPTANCE_2972562.json conformance/ARC_2972562.json conformance/TRC_ACCEPTANCE_2972561.json conformance/PRC_ACCEPTANCE_2972560.json conformance/LCC_ACCEPTANCE_2972559.json "$E/"
cp conformance/ECR4_2972557.json "$E/"
cp formal/ifa-manifest.json "$E/"
bash formal/check-ifa.sh 2>&1 | tee "$E/ifa-lean.log"
cp formal/cfa-manifest.json "$E/"
bash formal/check-cfa.sh 2>&1 | tee "$E/cfa-lean.log"
python3 -m unittest discover -s formal -p ifa_audit_test.py 2>&1 | tee "$E/ifa-tests.log"
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
python3 conformance/stb_check.py | tee "$E/freeze.txt"
for mode in default arena reserve all_dead combined; do
 case $mode in default) args=();; arena) args=(--features arena-backend);; reserve) args=(--features experimental-reserve);; all_dead) args=(--features experimental-all-dead);; combined) args=(--features experimental-reserve,experimental-all-dead);; esac
 cargo +1.75.0 test --locked --offline "${args[@]}" --target-dir "$T/$mode" 2>&1 | tee "$E/msrv-$mode.txt"
done
cargo +1.75.0 test --locked --offline --test arc2972562 --target-dir "$T/default" 2>&1 | tee "$E/arc-tests.log"
rm -f "$E/gate/report.json"
rc=0; bash verify.sh --out "$E/gate" 2>&1 | tee "$E/verification.log" || rc=$?
code=0
python3 conformance/atomic_gate.py --evidence "$E/gate" --out "$E/REQUIREMENT_STATUS.json" || code=$?
if [ "$code" -ne 2 ]; then echo "Unexpected atomic gate exit: $code" >&2; exit 1; fi
python3 - "$E/gate/report.json" <<'CHECK'
import json,sys
with open(sys.argv[1]) as f: r=json.load(f)
if not r['results'] or not all(x['status']=='PASS' for x in r['results']): raise SystemExit(1)
CHECK
exit "$rc"
