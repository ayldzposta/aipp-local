#!/bin/bash
set -ex
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1
git rev-parse HEAD
rustc -V
cargo -V
python3 -V
cargo build --locked --offline --bin aiplus
status=0
python3 -u evidence/p1-mir-expression-statements/replay.py target/debug/aiplus || status=$?
cargo test --locked --offline --test runtime --test semantic --test mir --test mir_cleanup --test mir_unwind --test mir_managed
exit "$status"
