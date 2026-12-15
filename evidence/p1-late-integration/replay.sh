#!/usr/bin/env bash
set -euo pipefail
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1

git rev-parse HEAD
rustc --version
gate=evidence/p1-full-gate.fMvNkx7g
python3 "$gate/check-result.py" | diff - "$gate/postgate-verification.json"
printf 'FULL_GATE_EVIDENCE_CHECK_EXIT=0\n'
count=0
for manifest in evidence/p1-*/SHA256SUMS; do
    (cd "${manifest%/*}" && sha256sum --quiet -c SHA256SUMS)
    count=$((count+1))
done
printf 'P1_MANIFESTS_VERIFIED=%d\n' "$count"
cargo build --locked --offline --bin aiplus
packages=(
    p1-fr035-nested-cleanup
    p1-mod001-project-cli
    p1-mod001-module-identity
    p1-mod001-project-budgets
    p1-syn001-source-bytes
    p1-typ001-generic-invariance
    p1-typ002-recursive-signatures
    p1-typ002-contextual-inference
    p1-exe001-backend-boundary
    p1-typ004-option-result-types
)
for i in "${!packages[@]}"; do
    python3 "evidence/${packages[i]}/replay.py" target/debug/aiplus
    printf 'echo%d %s REPLAY_EXIT=0\n' "$((i+1))" "${packages[i]}"
done
cargo test --locked --offline --test lexer --test parser --test modules --test semantic     --test aggregates --test mir --test mir_managed --test mir_nominal --test mir_cleanup
printf 'TARGETED_RUST_TEST_EXIT=0\n'
rc=0
python3 evidence/p1-approval-intake/check.py --preflight || rc=$?
printf 'ATOMIC_PREFLIGHT_EXIT=%s\n' "$rc"
test "$rc" -eq 2
