#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
export RUSTUP_TOOLCHAIN=1.75.0
scratch=$(mktemp -d -t aipp-scalar-admission.XXXXXXXX)
trap 'rm -f "$scratch/probe" && rmdir "$scratch"' EXIT

run() {
    printf '+'
    printf ' %q' "$@"
    printf '\n'
    local status=0
    "$@" || status=$?
    printf 'exit=%s\n' "$status"
    return "$status"
}

run rustc --version
run cargo --version
run git rev-parse HEAD
run cargo build --locked --offline --lib
build_dir=${CARGO_TARGET_DIR:-target}/debug
run rustc --edition=2021 evidence/p1-scalar-admission-observation/probe.rs \
    --extern "aiplus=$build_dir/libaiplus.rlib" -L "dependency=$build_dir/deps" -o "$scratch/probe"
run "$scratch/probe"
run cargo test --locked --offline --test mir --test ctr2972565 --test cpr2972571 --test tcr2972575
