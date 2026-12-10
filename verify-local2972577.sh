#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
python3 - <<'PREFLIGHT'
import pathlib,sys
sys.path.insert(0,'conformance')
from source_inventory import release_version
v=release_version(pathlib.Path('.'))
if v!='0.1.29-rc.7.2.5.77': raise SystemExit('verification script version mismatch')
print('Version preflight: '+v)
PREFLIGHT
E="$HOME/Desktop/aiplus-evidence-2972577"; mkdir "$E"
python3 -m unittest discover -s conformance -p ctr_fix1_test.py 2>&1 | tee "$E/ctr-fix1-tests.log"
python3 -m unittest discover -s formal -p ctr_audit_test.py 2>&1 | tee "$E/ctr-audit-tests.log"
python3 conformance/ecr7_assessment.py | tee "$E/ecr7-assessment.log"
cp conformance/ECR7_2972577.json conformance/PLR_FIX1_ACCEPTANCE_2972576.json "$E/"
python3 conformance/plr_assessment.py | tee "$E/plr-assessment.log"
cp conformance/PLR_2972576.json conformance/TCR_ACCEPTANCE_2972575.json formal/plr-manifest.json "$E/"
bash formal/check-plr.sh 2>&1 | tee "$E/plr-lean.log"
python3 conformance/tcr_assessment.py | tee "$E/tcr-assessment.log"
cp conformance/TCR_2972575.json conformance/AFR_ACCEPTANCE_2972574.json formal/tcr-manifest.json "$E/"
bash formal/check-tcr.sh 2>&1 | tee "$E/tcr-lean.log"
python3 conformance/afr_assessment.py | tee "$E/afr-assessment.log"
cp conformance/AFR_2972574.json conformance/ILC_FIX1_ACCEPTANCE_2972573.json formal/afr-manifest.json "$E/"
bash formal/check-afr.sh 2>&1 | tee "$E/afr-lean.log"
python3 conformance/ilc_assessment.py | tee "$E/ilc-assessment.log"
cp conformance/ILC_2972573.json conformance/URO_FIX1_ACCEPTANCE_2972572.json formal/ilc-manifest.json "$E/"
bash formal/check-ilc.sh 2>&1 | tee "$E/ilc-lean.log"
python3 conformance/uro_assessment.py | tee "$E/uro-assessment.log"
cp conformance/URO_2972572.json conformance/CPR_ACCEPTANCE_2972571.json formal/uro-manifest.json "$E/"
bash formal/check-uro.sh 2>&1 | tee "$E/uro-lean.log"
python3 conformance/cpr_assessment.py | tee "$E/cpr-assessment.log"
cp conformance/CPR_2972571.json conformance/ECR6_ACCEPTANCE_2972570.json formal/cpr-manifest.json "$E/"
bash formal/check-cpr.sh 2>&1 | tee "$E/cpr-lean.log"
python3 conformance/ecr6_assessment.py | tee "$E/ecr6-assessment.log"
cp conformance/ECR6_2972570.json conformance/FLP_ACCEPTANCE_2972569.json "$E/"
python3 conformance/flp_assessment.py | tee "$E/flp-assessment.log"
cp conformance/FLP_2972569.json conformance/ELC_ACCEPTANCE_2972568.json formal/flp-manifest.json "$E/"
bash formal/check-flp.sh 2>&1 | tee "$E/flp-lean.log"
python3 conformance/elc_assessment.py | tee "$E/elc-assessment.log"
cp conformance/ELC_2972568.json conformance/HAC_FIX1_ACCEPTANCE_2972567.json formal/elc-manifest.json "$E/"
bash formal/check-elc.sh 2>&1 | tee "$E/elc-lean.log"
python3 conformance/hac_assessment.py | tee "$E/hac-assessment.log"
cp conformance/HAC_2972567.json conformance/IRA_ACCEPTANCE_2972566.json formal/hac-manifest.json "$E/"
bash formal/check-hac.sh 2>&1 | tee "$E/hac-lean.log"
python3 conformance/ira_assessment.py | tee "$E/ira-assessment.log"
python3 -m unittest discover -s conformance -p '*test.py' 2>&1 | tee "$E/conformance-tests.log"
python3 -m unittest discover -s formal -p '*test.py' 2>&1 | tee "$E/formal-tests.log"
cp conformance/IRA_2972566.json conformance/CTR_FIX1_ACCEPTANCE_2972565.json formal/ira-manifest.json "$E/"
bash formal/check-ira.sh 2>&1 | tee "$E/ira-lean.log"
python3 conformance/ctr_assessment.py | tee "$E/ctr-assessment.log"
cp conformance/CTR_2972565.json conformance/ECR5_ACCEPTANCE_2972564.json "$E/"
cp formal/ctr-manifest.json formal/ctr_audit.py "$E/"
bash formal/check-ctr.sh 2>&1 | tee "$E/ctr-lean.log"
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
cargo +1.75.0 test --locked --offline --test ctr2972565 --target-dir "$T/default" 2>&1 | tee "$E/ctr-tests.log"
cargo +1.75.0 test --locked --offline --test ira2972566 --target-dir "$T/default" 2>&1 | tee "$E/ira-tests.log"
cargo +1.75.0 test --locked --offline --test hac2972567 --target-dir "$T/default" 2>&1 | tee "$E/hac-tests.log"
cargo +1.75.0 test --locked --offline --test elc2972568 --target-dir "$T/default" 2>&1 | tee "$E/elc-tests.log"
cargo +1.75.0 test --locked --offline --test flp2972569 --target-dir "$T/default" 2>&1 | tee "$E/flp-tests.log"
cargo +1.75.0 test --locked --offline --test cpr2972571 --target-dir "$T/default" 2>&1 | tee "$E/cpr-tests.log"
cargo +1.75.0 test --locked --offline --test uro2972572 --target-dir "$T/default" 2>&1 | tee "$E/uro-tests.log"
cargo +1.75.0 test --locked --offline --test ilc2972573 --target-dir "$T/default" 2>&1 | tee "$E/ilc-tests.log"
cargo +1.75.0 test --locked --offline --test afr2972574 --target-dir "$T/default" 2>&1 | tee "$E/afr-tests.log"
cargo +1.75.0 test --locked --offline --test tcr2972575 --target-dir "$T/default" 2>&1 | tee "$E/tcr-tests.log"
cargo +1.75.0 test --locked --offline --test plr2972576 --target-dir "$T/default" 2>&1 | tee "$E/plr-tests.log"
rm -f "$E/gate/report.json"
rc=0; bash verify.sh --out "$E/gate" 2>&1 | tee "$E/verification.log" || rc=$?
code=0
python3 conformance/atomic_gate.py --evidence "$E/gate" --out "$E/REQUIREMENT_STATUS.json" || code=$?
python3 conformance/ctr_fix1.py "$E" "$rc" "$code" | tee "$E/ctr-fix1-final.log"
cp conformance/CTR_LOCAL_ACCEPTANCE_2972565.json conformance/CTR_HISTORICAL_INVENTORY_2972565.json "$E/"
echo "VERIFICATION COMPLETE; PRODUCTION APPROVAL BLOCKED"
