#!/usr/bin/env bash
set -euxo pipefail
export RUSTUP_TOOLCHAIN=1.75.0 CARGO_NET_OFFLINE=true
out=$(realpath "${1:?output directory}")
here=$(dirname "$0")
git rev-parse HEAD
rustc -V
cargo -V
sha256sum src/mir.rs tests/prp29725119.rs "$here/discard.rs"
PRP_WITNESS_PATH="$out/production.tsv" cargo test --locked --offline --test prp29725119
cargo build --locked --offline --lib
build=${CARGO_TARGET_DIR:-target}/debug
scratch=$(mktemp -d)
rustc --edition=2021 "$here/discard.rs" --extern "aiplus=$build/libaiplus.rlib" -L "dependency=$build/deps" -o "$scratch/discard"
"$scratch/discard" > "$out/discard.tsv"
wc -l "$out/production.tsv" "$out/discard.tsv"
cmp "$out/production.tsv" "$out/discard.tsv"
