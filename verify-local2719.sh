#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-2719"; mkdir -p "$E"
exec 2> >(tee -a "$E/errors.log" >&2)
MODE=${1:-quick}; [[ "$MODE" =~ ^(quick|full|gc)$ ]] || exit 2
python3 conformance/stat_checks.py test
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
{ rustc +1.75.0 --version; cargo +1.75.0 test --locked --offline --target-dir "$T/default"; cargo +1.75.0 test --locked --offline --features arena-backend --target-dir "$T/arena"; } 2>&1 | tee "$E/msrv.txt"
rm -f evidence-r1/report.json
rc=0; bash verify.sh 2>&1 | tee "$E/verification.log" || rc=$?
cp evidence-r1/report.json "$E/report.json"
python3 - "$E/report.json" <<'CHECK'
import json,sys
r=json.load(open(sys.argv[1])); assert r['results'] and all(x['status']=='PASS' for x in r['results'])
CHECK
for mode in default arena; do
  args=(); if [[ $mode == arena ]]; then args=(--features arena-backend); fi
  cargo build --release --locked --offline "${args[@]}" --bin aiplus --example paired_runner --example sweep_detail --example reclaim --example ablation --example gc_phases --example mixed_profile --target-dir "target/$mode"
done
CPU=${AIPLUS_BENCH_CPU:-7}
if [[ $MODE == gc ]]; then
printf '%s\n' 'fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}' > "$T/mixed.aipp"
printf '1000\n' > "$T/expected.txt"
for mode in default arena; do
 taskset -c "$CPU" "target/$mode/release/examples/gc_phases" > "$E/gc-phases-$mode.jsonl"
 taskset -c "$CPU" "target/$mode/release/examples/mixed_profile" "$T/mixed.aipp" "$T/expected.txt" > "$E/mixed-$mode.jsonl"
done
python3 conformance/stat_checks.py gc "$E"
taskset -c "$CPU" target/arena/release/examples/sweep_detail > "$E/sweep-detail.jsonl"
python3 conformance/sweep_detail_report.py "$E/sweep-detail.jsonl" > "$E/sweep-detail-summary.json"
python3 conformance/sweep_report.py "$E" > "$E/sweep-summary.json"
taskset -c "$CPU" target/arena/release/examples/reclaim > "$E/reclaim.jsonl"
python3 conformance/reclaim_report.py "$E/reclaim.jsonl" > "$E/reclaim-summary.json"
taskset -c "$CPU" target/arena/release/examples/ablation > "$E/ablation.jsonl"
python3 conformance/ablation_report.py "$E/ablation.jsonl" > "$E/ablation-summary.json"
exit 0
fi
B=../aiplus-0.1.26
# Build identical persistent runner in an isolated copy; never modify reference sources.
mkdir -p "$T/reference"; cp -a "$B/src" "$B/Cargo.toml" "$B/Cargo.lock" "$T/reference/"
mkdir -p "$T/reference/examples"; cp examples/paired_runner.rs "$T/reference/examples/"
cargo build --manifest-path "$T/reference/Cargo.toml" --release --locked --offline --bin aiplus --example paired_runner --target-dir "$T/ref-target"
CPU=${AIPLUS_BENCH_CPU:-$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')}
python3 conformance/host_preflight.py "$CPU" > "$E/host-before.json"
D=target/default/release; A=target/arena/release; R="$T/ref-target/release"
python3 conformance/stat_checks.py startup "$D/aiplus" "$A/aiplus" "$R/aiplus" > "$E/startup.json"
run_pair(){ local name=$1 x=$2 y=$3; shift 3; python3 conformance/paired_gate.py "$x/aiplus" "$y/aiplus" "$x/examples/paired_runner" "$y/examples/paired_runner" --cpu "$CPU" --checkpoint "$E/$name.checkpoint.json" "$@" > "$E/$name.json.tmp"; mv "$E/$name.json.tmp" "$E/$name.json"; }
check_aa(){ python3 -c 'import json,sys;sys.exit(not json.load(open(sys.argv[1]))["noise_ok"])' "$E/$1.json"; }
for n in default arena reference; do
 case $n in default) x=$D;; arena) x=$A;; reference) x=$R;; esac
 run_pair "quick-aa-$n" "$x" "$x" --aa --quick --samples 100 --sessions 1
 python3 -c 'import json,sys;sys.exit(any(r[m]["status"]=="FAIL" for r in json.load(open(sys.argv[1]))["rows"] for m in ("cli","runtime","batch")))' "$E/quick-aa-$n.json" || { echo "QUICK A/A FAIL: $n"; exit 3; }
done
if [[ $MODE == quick ]]; then echo 'QUICK SCREEN COMPLETE (not full approval)'; exit 0; fi
for n in default arena reference; do
 case $n in default) x=$D;; arena) x=$A;; reference) x=$R;; esac
 run_pair "aa-$n" "$x" "$x" --aa
 check_aa "aa-$n" || { echo "FULL A/A NOT PASSED: $n"; exit 3; }
done
run_pair reference-default "$R" "$D"
run_pair reference-arena "$R" "$A"
run_pair backends "$D" "$A"
python3 conformance/host_preflight.py "$CPU" > "$E/host-after.json"
sha256sum "$R/aiplus" "$R/examples/paired_runner" "$D/aiplus" "$D/examples/paired_runner" "$A/aiplus" "$A/examples/paired_runner" > "$E/binaries.txt"
python3 - "$E" <<'CHECK'
import json,sys,pathlib
p=pathlib.Path(sys.argv[1]); names=['aa-default','aa-arena','aa-reference','reference-default','reference-arena','backends'];r={n:json.loads((p/(n+'.json')).read_text()) for n in names};noise=all(r[n]['noise_ok'] for n in names[:3]); gates={n:sum(x[m]['passed'] for x in r[n]['rows'] for m in ('cli','runtime','batch')) for n in names[3:]};out=dict(noise_ok=noise,gates=gates,status='INCONCLUSIVE' if not noise else 'PASS' if all(v==72 for v in gates.values()) else 'FAIL' if any(x[m]['status']=='FAIL' for n in names[3:] for x in r[n]['rows'] for m in ('cli','runtime','batch')) else 'INCONCLUSIVE');(p/'performance-summary.json').write_text(json.dumps(out,indent=2));print(out)
CHECK
