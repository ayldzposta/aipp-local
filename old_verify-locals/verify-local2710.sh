#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
E="$HOME/Desktop/aiplus-evidence-2710"; mkdir -p "$E"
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
cargo build --release --locked --offline --bin aiplus --example latency --example graph_ab --example latency_profile --example mixed_profile --target-dir target
cargo build --release --locked --offline --features arena-backend --bin aiplus --example latency --example graph_ab --example latency_profile --example mixed_profile --target-dir target/arena
cargo build --release --locked --offline --features control --bin aiplus --target-dir target/control
B=../aiplus-0.1.26/target/release
for f in "$B/aiplus" "$B/examples/latency" target/release/aiplus target/release/examples/latency target/arena/release/aiplus target/arena/release/examples/latency target/control/release/aiplus target/release/examples/graph_ab target/arena/release/examples/graph_ab target/release/examples/latency_profile target/arena/release/examples/latency_profile target/release/examples/mixed_profile target/arena/release/examples/mixed_profile; do test -x "$f" || { echo "Missing executable: $f" >&2; exit 1; }; done
sha256sum "$B/aiplus" target/{release,arena/release,control/release}/aiplus | tee "$E/binaries.txt"
CPU=$(python3 -c 'import os; print(max(os.sched_getaffinity(0)))')
for mode in release arena/release; do taskset -c "$CPU" "target/$mode/examples/graph_ab" > "$E/graph-${mode//\//-}.jsonl"; done
for mode in release arena/release; do
 rc=0
 f="$E/latency-v26-${mode//\//-}.json"
 python3 -u conformance/latency_gate.py "$B/aiplus" "target/$mode/aiplus" "$B/examples/latency" "target/$mode/examples/latency" --cpu "$CPU" > "$f.tmp" || rc=$?
 python3 -m json.tool "$f.tmp" >/dev/null; mv "$f.tmp" "$f"; echo "Performance exit: $rc ($mode)"
done

f="$E/latency-backends.json"
rc=0
python3 -u conformance/latency_gate.py target/release/aiplus target/arena/release/aiplus target/release/examples/latency target/arena/release/examples/latency --cpu "$CPU" > "$f.tmp" || rc=$?
python3 -m json.tool "$f.tmp" >/dev/null; mv "$f.tmp" "$f"; echo "Backend comparison exit: $rc"
printf '%s\n' 'fn main(){var i=0;while i<1000{let x=[i];i=x[0]+1};print(i)}' > "$T/mixed.aipp"
printf '1000\n' > "$T/expected.txt"
for mode in release arena/release; do taskset -c "$CPU" "target/$mode/examples/latency_profile" "$T/mixed.aipp" "$T/expected.txt" > "$E/mixed-profile-${mode//\//-}.jsonl"; done
for mode in release arena/release; do taskset -c "$CPU" "target/$mode/examples/mixed_profile" "$T/mixed.aipp" "$T/expected.txt" > "$E/mixed-components-${mode//\//-}.jsonl"; done
python3 - "$E" <<'CHECK'
import json, pathlib, sys
p=pathlib.Path(sys.argv[1]); results={}
for name in ('latency-v26-release.json','latency-v26-arena-release.json','latency-backends.json'):
 r=json.loads((p/name).read_text()); rows=r['rows']; assert len(rows)==24
 mixed=[x for x in rows if x['workload']=='mixed']; results[name]={'median_p95_pass':r['passed'],'mixed_p99_pass':all(x['cli_stats'][1]['p99']<=1.05*x['cli_stats'][0]['p99'] and x['in_process_stats'][1]['p99']<=1.05*x['in_process_stats'][0]['p99'] for x in mixed)}
(p/'performance-summary.json').write_text(json.dumps(results,indent=2)); print(json.dumps(results,indent=2))
CHECK
