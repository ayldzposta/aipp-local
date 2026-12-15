#!/usr/bin/env bash
set -euo pipefail
ulimit -c 0
cd "$(dirname "$0")"
python3 - <<'PREFLIGHT'
import pathlib,sys
sys.path.insert(0,'conformance')
from source_inventory import release_version
v=release_version(pathlib.Path('.'))
if v!='0.1.29-rc.7.2.5.119': raise SystemExit('verification script version mismatch')
print('Version preflight: '+v)
PREFLIGHT
E="${AIPP_MIGRATION_RUN_DIR:?}/aiplus-evidence-29725119"; mkdir "$E"
# Private workspace for all nested temporary allocations.
BASE=$(realpath -e -- "${VIH_TMPDIR:-${TMPDIR:-/tmp}}")
MIN=${VIH_MIN_FREE_GIB:-25}
python3 conformance/vih.py preflight "$BASE" "$MIN" | tee "$E/vih-preflight.log"
python3 conformance/vih.py preflight "$E" 1 | tee -a "$E/vih-preflight.log"
T=$(mktemp -d "$BASE/aiplus-vih-XXXXXXXX")
MON=''
finish() {
 local rc=$?
 trap - EXIT
 if [[ -n "$MON" ]]; then kill "$MON" 2>/dev/null || true; wait "$MON" 2>/dev/null || true; fi
 if [[ -n "$T" ]]; then
  if ! python3 conformance/vih.py cleanup "$T" >> "$E/vih-cleanup.log" 2>&1; then
   echo "VIH cleanup failed: $T" >&2
   if [[ "$rc" == 0 ]]; then rc=1; fi
  fi
 fi
 echo "VIH_EXIT_CODE=$rc" >> "$E/vih-cleanup.log"
 exit "$rc"
}
trap finish EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
export TMPDIR="$T"
export RUSTUP_TOOLCHAIN=1.75.0
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
python3 conformance/vih.py monitor "$T" "$E/vih-disk.csv" & MON=$!
for attempt in {1..50}; do [[ -s "$E/vih-disk.csv" ]] && break; sleep 0.1; done
test -s "$E/vih-disk.csv"
python3 conformance/vih.py baseline | tee "$E/vih-baseline.log"
python3 conformance/ecr12_assessment.py "$E/ecr12-review.json" | tee "$E/ecr12-assessment.log"
python3 conformance/fcr2_assessment.py "$E/fcr2-review.json" | tee "$E/fcr2-assessment.log"
python3 conformance/ecr11_assessment.py "$E/ecr11-review.json" | tee "$E/ecr11-assessment.log"
python3 -m unittest discover -s conformance -p ctr_fix1_test.py 2>&1 | tee "$E/ctr-fix1-tests.log"
python3 -m unittest discover -s formal -p ctr_audit_test.py 2>&1 | tee "$E/ctr-audit-tests.log"
python3 formal/kdg2_audit.py "$E/kdg2-graph.json" | tee "$E/kdg2-graph.log"
python3 formal/kdg3_audit.py "$E/kdg3-graph.json" | tee "$E/kdg3-graph.log"
python3 formal/fnr3_audit.py "$E/fnr3-review.json" | tee "$E/fnr3-lean.log"
python3 formal/fnr2_audit.py "$E/fnr2-review.json" | tee "$E/fnr2-lean.log"
cp conformance/FNR2_2972594.json "$E/"
cp conformance/KDG2_2972593.json "$E/"
python3 conformance/ecr10_assessment.py "$E/ecr10-review.json" | tee "$E/ecr10-assessment.log"
cp conformance/ECR10_2972592.json conformance/MCB_ECFR_ACCEPTANCE_2972591.json "$E/"
python3 conformance/mcb_ecfr_assessment.py | tee "$E/mcb-ecfr-assessment.log"
cp conformance/MCB_ECFR_2972591.json conformance/MCB_MIO_ACCEPTANCE_2972590.json "$E/"
python3 conformance/mcb_mio_assessment.py | tee "$E/mcb-mio-assessment.log"
cp conformance/MCB_MIO_2972590.json conformance/FTS_FIX2_ACCEPTANCE_2972589.json "$E/"
python3 conformance/fts_assessment.py | tee "$E/fts-assessment.log"
cp conformance/FTS_2972589.json conformance/FTC_ACCEPTANCE_2972588.json "$E/"
python3 conformance/ftc_assessment.py | tee "$E/ftc-assessment.log"
cp conformance/FTC_2972588.json conformance/MCB_ACCEPTANCE_2972587.json "$E/"
python3 conformance/mcb_assessment.py | tee "$E/mcb-assessment.log"
cp conformance/MCB_2972587.json conformance/ECR9_ACCEPTANCE_2972586.json "$E/"
python3 conformance/ecr9_assessment.py "$E/ecr9-review.json" | tee "$E/ecr9-assessment.log"
cp conformance/ECR9_2972586.json conformance/FCR_ACCEPTANCE_2972585.json "$E/"
python3 conformance/fcr_assessment.py "$E/fcr-review.json" | tee "$E/fcr-assessment.log"
cp conformance/FCR_2972585.json conformance/FNR_FIX1_ACCEPTANCE_2972584.json "$E/"
python3 conformance/fnr_assessment.py | tee "$E/fnr-assessment.log"
cp conformance/FNR_2972584.json conformance/KDG_FIX1_ACCEPTANCE_2972583.json "$E/"
python3 formal/fnr_audit.py "$E/fnr-review.json" | tee "$E/fnr-lean.log"
python3 conformance/kdg_assessment.py | tee "$E/kdg-assessment.log"
cp conformance/KDG_2972583.json conformance/ECR8_ACCEPTANCE_2972582.json "$E/"
python3 formal/kdg_audit.py "$E/kdg-graph.json" 2>&1 | tee "$E/kdg-graph.log"
python3 conformance/ecr8_assessment.py | tee "$E/ecr8-assessment.log"
cp conformance/ECR8_2972582.json conformance/RTR_FIX1_ACCEPTANCE_2972581.json "$E/"
python3 conformance/rtr_assessment.py | tee "$E/rtr-assessment.log"
cp conformance/RTR_2972581.json conformance/ECFR_FIX1_ACCEPTANCE_2972580.json formal/rtr-manifest.json "$E/"
bash formal/check-rtr.sh 2>&1 | tee "$E/rtr-lean.log"
python3 conformance/ecfr_assessment.py | tee "$E/ecfr-assessment.log"
cp conformance/ECFR_2972580.json conformance/MIO_FIX1_ACCEPTANCE_2972579.json formal/ecfr-manifest.json "$E/"
bash formal/check-ecfr.sh 2>&1 | tee "$E/ecfr-lean.log"
python3 conformance/mio_assessment.py | tee "$E/mio-assessment.log"
cp conformance/MIO_2972579.json conformance/PRB_ACCEPTANCE_2972578.json formal/mio-manifest.json "$E/"
bash formal/check-mio.sh 2>&1 | tee "$E/mio-lean.log"
python3 conformance/prb_assessment.py | tee "$E/prb-assessment.log"
cp conformance/PRB_2972578.json conformance/ECR7_ACCEPTANCE_2972577.json formal/prb-manifest.json "$E/"
bash formal/check-prb.sh 2>&1 | tee "$E/prb-lean.log"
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
python3 conformance/stb_check.py | tee "$E/freeze.txt"
for mode in default arena reserve all_dead combined; do
 case $mode in default) args=();; arena) args=(--features arena-backend);; reserve) args=(--features experimental-reserve);; all_dead) args=(--features experimental-all-dead);; combined) args=(--features experimental-reserve,experimental-all-dead);; esac
 cargo +1.75.0 test --locked --offline "${args[@]}" --target-dir "$T/$mode" 2>&1 | tee "$E/msrv-$mode.txt"
 if [[ "$mode" != default ]]; then python3 conformance/vih.py cleanup "$T" "$mode"; fi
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
cargo +1.75.0 test --locked --offline --test prb2972578 --target-dir "$T/default" 2>&1 | tee "$E/prb-tests.log"
cargo +1.75.0 test --locked --offline --test mio2972579 --target-dir "$T/default" 2>&1 | tee "$E/mio-tests.log"
cargo +1.75.0 test --locked --offline --test ecfr2972580 --target-dir "$T/default" 2>&1 | tee "$E/ecfr-tests.log"
cargo +1.75.0 test --locked --offline --test rtr2972581 --target-dir "$T/default" 2>&1 | tee "$E/rtr-tests.log"
MCB_WITNESS_PATH="$E/mcb-witness.tsv" cargo +1.75.0 test --locked --offline --test mcb2972587 --target-dir "$T/default" 2>&1 | tee "$E/mcb-rust.log"
python3 formal/mcb_audit.py "$E/mcb-witness.tsv" "$E/mcb-review.json" | tee "$E/mcb-lean.log"
python3 formal/ftc_audit.py "$E/mcb-witness.tsv" "$E/ftc-review.json" | tee "$E/ftc-lean.log"
python3 formal/ftc_mutations.py "$E/mcb-witness.tsv" | tee "$E/ftc-mutations.log"
python3 formal/fts_audit.py "$E/mcb-witness.tsv" "$E/fts-review.json" | tee "$E/fts-lean.log"
MCB_MIO_WITNESS_PATH="$E/mcb-mio-witness.tsv" cargo +1.75.0 test --locked --offline --test mcb_mio2972590 --target-dir "$T/default" 2>&1 | tee "$E/mcb-mio-rust.log"
python3 formal/mcb_mio_audit.py "$E/mcb-mio-witness.tsv" "$E/mcb-mio-review.json" | tee "$E/mcb-mio-lean.log"
MCB_ECFR_WITNESS_PATH="$E/mcb-ecfr-witness.tsv" cargo +1.75.0 test --locked --offline --test mcb_ecfr2972591 --target-dir "$T/default" 2>&1 | tee "$E/mcb-ecfr-rust.log"
python3 formal/mcb_ecfr_audit.py "$E/mcb-ecfr-witness.tsv" "$E/mcb-ecfr-review.json" | tee "$E/mcb-ecfr-lean.log"
EWR_WITNESS_PATH="$E/ewr-witness.tsv" cargo +1.75.0 test --locked --offline --test ewr2972595 --target-dir "$T/default" 2>&1 | tee "$E/ewr-rust.log"
python3 formal/ewr_audit.py "$E/ewr-witness.tsv" "$E/ewr-review.json" | tee "$E/ewr-lean.log"
cp conformance/EWR_2972595.json "$E/"
MIT_WITNESS_PATH="$E/mit-witness.tsv" cargo +1.75.0 test --locked --offline --test mit2972596 --target-dir "$T/default" 2>&1 | tee "$E/mit-rust.log"
python3 formal/mit_audit.py "$E/mit-witness.tsv" "$E/mit-review.json" | tee "$E/mit-lean.log"
cp conformance/MIT_2972596.json "$E/"
MLR_WITNESS_PATH="$E/mlr-witness.tsv" cargo +1.75.0 test --locked --offline --test mlr2972597 --target-dir "$T/default" 2>&1 | tee "$E/mlr-rust.log"
python3 formal/mlr_audit.py "$E/mlr-witness.tsv" "$E/mlr-review.json" | tee "$E/mlr-lean.log"
cp conformance/MLR_2972597.json "$E/"
python3 formal/lcp98_audit.py "$E/mlr-witness.tsv" "$E/lcp98-review.json" | tee "$E/lcp98-lean.log"
cp conformance/LCP_2972598.json "$E/"
python3 formal/lip99_audit.py "$E/lip99-review.json" | tee "$E/lip99-lean.log"
cp conformance/LIP_2972599.json "$E/"
LRC_WITNESS_PATH="$E/lrc-witness.tsv" cargo +1.75.0 test --locked --offline --test lrc29725104 --target-dir "$T/default" 2>&1 | tee "$E/lrc-rust.log"
python3 formal/lrc_audit.py "$E/lrc-witness.tsv" "$E/lrc-review.json" | tee "$E/lrc-lean.log"
python3 formal/mlc_audit.py "$E/lrc-witness.tsv" "$E/mlc-review.json" | tee "$E/mlc-lean.log"
python3 formal/gld_audit.py "$E/lrc-witness.tsv" "$E/gld-review.json" | tee "$E/gld-lean.log"
python3 formal/dcp_audit.py "$E/lrc-witness.tsv" "$E/dcp-review.json" | tee "$E/dcp-lean.log"
python3 formal/idg_audit.py "$E/idg-review.json" | tee "$E/idg-lean.log"
python3 formal/dge_audit.py "$E/dge-review.json" | tee "$E/dge-lean.log"
python3 formal/csg_audit.py "$E/csg-review.json" | tee "$E/csg-lean.log"
python3 formal/cru_audit.py "$E/cru-review.json" | tee "$E/cru-lean.log"
python3 formal/cre_audit.py "$E/cre-review.json" | tee "$E/cre-lean.log"
python3 formal/cre_private_audit.py "$E/cre-private-review.json" | tee "$E/cre-private-lean.log"
python3 -m unittest discover -s formal -p 'cre*_test.py' 2>&1 | tee "$E/cre-tests.log"
cmp conformance/CRE_PHASE_A_29725114.json "$E/cre-review.json"
cp conformance/CRE_29725114.json conformance/CRE_PHASE_A_29725114.json conformance/CRE_PHASE_A_29725114.log "$E/"

python3 formal/crc_audit.py "$E/crc-review.json" | tee "$E/crc-lean.log"
python3 formal/crc_extended_audit.py "$E/crc-extended-review.json" | tee "$E/crc-extended-lean.log"
python3 -m unittest discover -s formal -p 'crc*_test.py' 2>&1 | tee "$E/crc-tests.log"
cmp conformance/CRC_PHASE_A_29725115.json "$E/crc-review.json"
cp conformance/CRC_29725115.json conformance/CRC_PHASE_A_29725115.json conformance/CRC_PHASE_A_29725115.log "$E/"
python3 formal/urc_audit.py "$E/urc-review.json" | tee "$E/urc-lean.log"
python3 formal/urc_extended_audit.py "$E/urc-extended-review.json" | tee "$E/urc-extended-lean.log"
python3 -m unittest discover -s formal -p 'urc*_test.py' 2>&1 | tee "$E/urc-tests.log"
cmp conformance/URC_PHASE_A_29725116.json "$E/urc-review.json"
cp conformance/URC_29725116.json conformance/URC_PHASE_A_29725116.json conformance/URC_PHASE_A_29725116.log "$E/"


python3 formal/udc_audit.py "$E/udc-review.json" | tee "$E/udc-lean.log"
python3 formal/udc_extended_audit.py "$E/udc-extended-review.json" | tee "$E/udc-extended-lean.log"
cmp conformance/UDC_PHASE_A_29725117.json "$E/udc-review.json"
cp conformance/UDC_29725117.json conformance/UDC_PHASE_A_29725117.json conformance/UDC_PHASE_A_29725117.log "$E/"
python3 formal/prc2_extended_audit.py replay "$E/prc2-review.json" | tee "$E/prc2-lean.log"
python3 formal/prc2_extended_audit.py "$E/prc2-extended-review.json" | tee "$E/prc2-extended-lean.log"
python3 -m unittest discover -s formal -p 'prc2*_test.py' 2>&1 | tee "$E/prc2-tests.log"
cp conformance/PRC2_29725118.json conformance/PRC2_PHASE_A_29725118.json conformance/PRC2_PHASE_A_29725118.log formal/prc2/UDC_ACCEPTANCE.json "$E/"
export CARGO_TARGET_DIR="$T/default"
python3 formal/prp_extended_audit.py replay "$E/prp-review.json" | tee "$E/prp-lean.log"
python3 formal/prp_extended_audit.py "$E/prp-extended-review.json" | tee "$E/prp-extended-lean.log"
python3 -m unittest discover -s formal -p 'prp*_test.py' 2>&1 | tee "$E/prp-tests.log"
cp conformance/PRP_29725119.json conformance/PRP_PHASE_A_29725119.json conformance/PRP_PHASE_A_29725119.log formal/prp/PRC2_ACCEPTANCE.json "$E/"
unset CARGO_TARGET_DIR
python3 conformance/vih.py cleanup "$T" default
python3 conformance/vih.py preflight "$T" "$MIN" | tee -a "$E/vih-preflight.log"
rm -f "$E/gate/report.json"
rc=0; bash verify.sh --out "$E/gate" 2>&1 | tee "$E/verification.log" || rc=$?
code=0
python3 conformance/atomic_gate.py --evidence "$E/gate" --out "$E/REQUIREMENT_STATUS.json" || code=$?
python3 conformance/ctr_fix1.py "$E" "$rc" "$code" | tee "$E/ctr-fix1-final.log"
cp conformance/CTR_LOCAL_ACCEPTANCE_2972565.json conformance/CTR_HISTORICAL_INVENTORY_2972565.json "$E/"
kill -0 "$MON"
kill "$MON"; wait "$MON" 2>/dev/null || true; MON=''
python3 conformance/vih.py cleanup "$T" | tee "$E/vih-cleanup.log"
T=''
echo 'VIH cleanup PASS; VIH_EXIT_CODE=0' >> "$E/vih-cleanup.log"
trap - EXIT
echo "VERIFICATION COMPLETE; PRODUCTION APPROVAL BLOCKED"

(cd "$E"; find . -type f ! -name SHA256SUMS -print0 | sort -z | xargs -0 sha256sum > SHA256SUMS; sha256sum -c SHA256SUMS)
(cd "$(dirname "$E")"; test ! -e "$(basename "$E").zip"; zip -qr "$(basename "$E").zip" "$(basename "$E")"; unzip -tq "$(basename "$E").zip")
