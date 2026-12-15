#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-2720"; mkdir -p "$E"
CPU=${AIPLUS_BENCH_CPU:-7}
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
for mode in default reference reserve all_dead combined; do
 case $mode in default) args=();; reference) args=(--features arena-backend);; reserve) args=(--features experimental-reserve);; all_dead) args=(--features experimental-all-dead);; combined) args=(--features experimental-reserve,experimental-all-dead);; esac
 cargo +1.75.0 test --locked --offline "${args[@]}" --target-dir "$T/$mode" 2>&1 | tee "$E/msrv-$mode.txt"
 cargo build --release --locked --offline "${args[@]}" --example runtime_whv --example warm_heap --target-dir "target/whv-$mode"
done
printf '%s\n' 'fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}' > "$T/mixed.aipp"
printf '1000\n' > "$T/expected.txt"
for mode in reference reserve all_dead combined; do
 taskset -c "$CPU" "target/whv-$mode/release/examples/runtime_whv" "$T/mixed.aipp" "$T/expected.txt" > "$E/runtime-$mode.txt"
done
taskset -c "$CPU" target/whv-reference/release/examples/warm_heap > "$E/warm.jsonl"
python3 conformance/warm_report.py "$E/warm.jsonl" > "$E/warm-summary.json"
rc=0; bash verify.sh > "$E/verification.log" 2>&1 || rc=$?
cp evidence-r1/report.json "$E/report.json"
python3 - "$E/report.json" <<'CHECK'
import json,sys
r=json.load(open(sys.argv[1]));assert r['results'] and all(x['status']=='PASS' for x in r['results'])
CHECK
