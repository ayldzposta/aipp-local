#!/usr/bin/env bash
set -eu
export PYTHONDONTWRITEBYTECODE=1 RUSTUP_TOOLCHAIN=1.75.0 CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=4
out=${1:?fresh evidence folder}
python3 conformance/stb_check.py > "$out/freeze.txt"
for mode in default arena reserve all_dead combined; do
    case "$mode" in
        default) args=() ;;
        arena) args=(--features arena-backend) ;;
        reserve) args=(--features experimental-reserve) ;;
        all_dead) args=(--features experimental-all-dead) ;;
        combined) args=(--features experimental-reserve,experimental-all-dead) ;;
    esac
    rc=0
    cargo +1.75.0 test --locked --offline "${args[@]}" > "$out/msrv-$mode.txt" 2>&1 || rc=$?
    echo "exit=$rc" >> "$out/msrv-$mode.txt"
    echo "$mode exit=$rc" | tee -a "$out/matrix.log"
    if ((rc)); then exit "$rc"; fi
done
