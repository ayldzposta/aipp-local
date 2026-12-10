#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-278"; mkdir -p "$E"
{ rustc +1.75.0 --version; CARGO_TARGET_DIR="$(mktemp -d)" cargo +1.75.0 test --locked --offline; } 2>&1 | tee "$E/msrv.txt"
rm -f evidence-r1/report.json
rc=0; bash verify.sh 2>&1 | tee "$E/verification.log" || rc=$?
cp evidence-r1/report.json "$E/report.json"
python3 - "$E/report.json" <<'CHECK'
import json,sys
r=json.load(open(sys.argv[1])); assert r['results'] and all(x['status']=='PASS' for x in r['results'])
CHECK
cargo build --release --locked --offline --examples
cargo build --release --locked --offline --features control --bin aiplus --target-dir target/control
CPU=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
printf '4000\n' > "$E/expected.txt"
taskset -c "$CPU" target/release/examples/arena_ab | tee "$E/arena-ab.jsonl"
taskset -c "$CPU" target/release/examples/managed_ab examples/wp01_bench.aipp "$E/expected.txt" | tee "$E/managed-ab.jsonl"
python3 conformance/latency_gate.py ../aiplus-0.1.26/target/release/aiplus target/release/aiplus ../aiplus-0.1.26/target/release/examples/latency target/release/examples/latency --cpu "$CPU" | tee "$E/latency-v26-v278.json"
sha256sum target/control/release/aiplus target/release/aiplus | tee "$E/binaries.txt"
