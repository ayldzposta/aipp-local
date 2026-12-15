#!/usr/bin/env bash
set -euo pipefail
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1

git rev-parse HEAD
rustc --version
cargo build --locked --offline --bin aiplus
packages=(
    p1-mem003-resource-oracles
    p1-err003-cleanup-oracles
    p1-mem002-copy-semantics
    p1-static-type-oracles
    p1-rss13-parser-boundary
    p1-rss13-specialization-boundary
)
for i in "${!packages[@]}"; do
    package="evidence/${packages[i]}"
    (cd "$package" && sha256sum --quiet -c SHA256SUMS)
    python3 "$package/replay.py" target/debug/aiplus
    printf 'echo%d %s REPLAY_EXIT=0\n' "$((i+1))" "${packages[i]}"
done
