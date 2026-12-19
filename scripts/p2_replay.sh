#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.elan/bin:$PATH"
export RUSTUP_TOOLCHAIN=1.75.0 ELAN_TOOLCHAIN=leanprover/lean4:v4.19.0
out=${1:?new output directory}
mkdir "$out"
run() {
    printf '+'
    printf ' %q' "$@"
    printf '\n'
    local rc=0
    "$@" || rc=$?
    echo "exit=$rc"
    return "$rc"
}
run git rev-parse HEAD
run rustc --version
rustc --version | grep -q "^rustc 1\.75\.0 "
cargo --version | grep -q "^cargo 1\.75\.0 "
lean --version | grep -q "4\.19\.0, .*commit 6caaee842e94"
run cargo --version
run lean --version
run sha256sum src/mir.rs scripts/p2_admission.rs scripts/P2Rank.lean scripts/p2_replay.sh
run cargo build --locked --offline --lib
lib=${CARGO_TARGET_DIR:-target}/debug
run rustc --edition=2021 scripts/p2_admission.rs --extern "aiplus=$lib/libaiplus.rlib" \
    -L "dependency=$lib/deps" -o "$out/probe"
cat scripts/P2Rank.lean > "$out/Check.lean"
echo "+ $out/probe >> $out/Check.lean"
rc=0
"$out/probe" >> "$out/Check.lean" || rc=$?
echo "exit=$rc"
((rc == 0))
run lean "$out/Check.lean" | tee "$out/lean.log"
for theorem in P2.acyclic call_dag branch_dag nested_dag; do
    grep -Fxq "'$theorem' does not depend on any axioms" "$out/lean.log"
done
run cargo test --locked --offline --test mir --test ctr2972565 --test cpr2972571 --test tcr2972575
