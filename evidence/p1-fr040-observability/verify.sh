#!/bin/bash
set -ex
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1
git rev-parse HEAD
rustc -V
cargo -V
python3 -V
cargo build --locked --offline --bin aiplus
python3 -u evidence/p1-fr040-observability/replay.py target/debug/aiplus evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/gate
cargo test --locked --offline --test resource --test resource_language --test resource_security
