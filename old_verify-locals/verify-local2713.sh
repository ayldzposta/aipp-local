#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-2713"; mkdir -p "$E"
exec 2> >(tee -a "$E/errors.log" >&2)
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
  cargo build --release --locked --offline "${args[@]}" --bin aiplus --example paired_runner --example gc_phases --example mixed_profile --target-dir "target/$mode"
done
B=../aiplus-0.1.26
# Build identical persistent runner in an isolated copy; never modify reference sources.
mkdir -p "$T/reference"; cp -a "$B/src" "$B/Cargo.toml" "$B/Cargo.lock" "$T/reference/"
mkdir -p "$T/reference/examples"; cp examples/paired_runner.rs "$T/reference/examples/"
cargo build --manifest-path "$T/reference/Cargo.toml" --release --locked --offline --bin aiplus --example paired_runner --target-dir "$T/ref-target"
CPU=${AIPLUS_BENCH_CPU:-$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')}
python3 conformance/host_preflight.py "$CPU" > "$E/host-before.json"
D=target/default/release; A=target/arena/release; R="$T/ref-target/release"
run_pair(){ local name=$1 x=$2 y=$3; shift 3; python3 conformance/paired_gate.py "$x/aiplus" "$y/aiplus" "$x/examples/paired_runner" "$y/examples/paired_runner" --cpu "$CPU" "$@" > "$E/$name.json.tmp"; python3 -m json.tool "$E/$name.json.tmp" >/dev/null; mv "$E/$name.json.tmp" "$E/$name.json"; }
run_pair aa-default "$D" "$D" --aa
run_pair aa-arena "$A" "$A" --aa
run_pair aa-reference "$R" "$R" --aa
run_pair reference-default "$R" "$D"
run_pair reference-arena "$R" "$A"
run_pair backends "$D" "$A"
printf '%s\n' 'fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}' > "$T/mixed.aipp"
printf '1000\n' > "$T/expected.txt"
for mode in default arena; do
 taskset -c "$CPU" "target/$mode/release/examples/gc_phases" > "$E/gc-phases-$mode.jsonl"
 taskset -c "$CPU" "target/$mode/release/examples/mixed_profile" "$T/mixed.aipp" "$T/expected.txt" > "$E/mixed-$mode.jsonl"
done
python3 conformance/host_preflight.py "$CPU" > "$E/host-after.json"
sha256sum "$R/aiplus" "$R/examples/paired_runner" "$D/aiplus" "$D/examples/paired_runner" "$A/aiplus" "$A/examples/paired_runner" > "$E/binaries.txt"
python3 - "$E" <<'CHECK'
import json,sys,pathlib
p=pathlib.Path(sys.argv[1]); names=['aa-default','aa-arena','aa-reference','reference-default','reference-arena','backends'];r={n:json.loads((p/(n+'.json')).read_text()) for n in names};noise=all(r[n]['noise_ok'] for n in names[:3]); gates={n:sum(x[m]['passed'] for x in r[n]['rows'] for m in ('cli','runtime','batch')) for n in names[3:]};out=dict(noise_ok=noise,gates=gates,status='INCONCLUSIVE' if not noise else 'PASS' if all(v==72 for v in gates.values()) else 'FAIL');(p/'performance-summary.json').write_text(json.dumps(out,indent=2));print(out)
CHECK
