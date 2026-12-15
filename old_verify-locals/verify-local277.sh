#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-277"
mkdir -p "$E"
{ rustc +1.75.0 --version; CARGO_TARGET_DIR="$(mktemp -d)" cargo +1.75.0 test --locked --offline; } 2>&1 | tee "$E/msrv.txt"
bash verify.sh 2>&1 | tee "$E/verification.log"
cp evidence-r1/report.json "$E/report.json"
cargo build --release --locked --offline --examples
cargo build --release --locked --offline
CPU=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
printf '4000\n' > "$E/expected.txt"
taskset -c "$CPU" target/release/examples/managed_ab examples/wp01_bench.aipp "$E/expected.txt" | tee "$E/managed-ab.jsonl"
taskset -c "$CPU" target/release/examples/dispatch_ab | tee "$E/dispatch-ab.jsonl"
taskset -c "$CPU" target/release/examples/latency_profile examples/wp01_bench.aipp "$E/expected.txt" | tee "$E/latency-profile.jsonl"
python3 conformance/latency_gate.py ../aiplus-0.1.26/target/release/aiplus target/release/aiplus ../aiplus-0.1.26/target/release/examples/latency target/release/examples/latency --cpu "$CPU" | tee "$E/latency-v26-v277.json"
