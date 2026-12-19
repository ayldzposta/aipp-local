#!/usr/bin/env bash
set -eu
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=4
out=${1:?supply a fresh log directory}
mkdir "$out"
run_check() {
    local name=$1 result=0
    shift
    (set -x; "$@") > "$out/$name.log" 2>&1 || result=$?
    if [[ $(tail -1 "$out/$name.log") == "" ]]; then echo "exit=$result" >> "$out/$name.log"; fi
    echo "$name exit=$result" | tee -a "$out/results.log"
    if ((result)); then failed=1; fi
}
failed=0
run_check identity git rev-parse HEAD
run_check rust rustc -V
run_check cargo cargo -V
run_check lean lean -v
run_check check cargo check --locked --offline
run_check expressions bash evidence/p1-mir-expression-statements/verify.sh
run_check parser bash evidence/p1-nfr019-parser-replay/verify.sh
run_check tests cargo test --locked --offline --no-fail-fast
for features in arena-backend experimental-reserve experimental-all-dead experimental-reserve,experimental-all-dead; do
    run_check "$features" cargo test --locked --offline --features "$features" --test mir_expression_statements
done
exit "$failed"
