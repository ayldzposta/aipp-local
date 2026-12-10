#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-279"; mkdir -p "$E"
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
cargo build --release --locked --offline --bin aiplus --example latency --example graph_ab --target-dir target
cargo build --release --locked --offline --features arena-backend --bin aiplus --example latency --example graph_ab --target-dir target/arena
cargo build --release --locked --offline --features control --bin aiplus --target-dir target/control
B=../aiplus-0.1.26/target/release
for f in "$B/aiplus" "$B/examples/latency" target/release/aiplus target/release/examples/latency target/arena/release/aiplus target/arena/release/examples/latency target/control/release/aiplus; do test -x "$f" || { echo "Missing executable: $f" >&2; exit 1; }; done
sha256sum "$B/aiplus" target/{release,arena/release,control/release}/aiplus | tee "$E/binaries.txt"
CPU=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
for mode in release arena/release; do taskset -c "$CPU" "target/$mode/examples/graph_ab" > "$E/graph-${mode//\//-}.jsonl"; done
for mode in release arena/release; do
 f="$E/latency-v26-${mode//\//-}.json"
 python3 -u conformance/latency_gate.py "$B/aiplus" "target/$mode/aiplus" "$B/examples/latency" "target/$mode/examples/latency" --cpu "$CPU" > "$f.tmp"
 python3 -m json.tool "$f.tmp" >/dev/null; mv "$f.tmp" "$f"
done
