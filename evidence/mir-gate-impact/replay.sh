#!/usr/bin/env bash
set -euxo pipefail
export PATH="$HOME/.elan/bin:$PATH" ELAN_TOOLCHAIN=leanprover/lean4:v4.19.0
export RUSTUP_TOOLCHAIN=1.75.0 CARGO_NET_OFFLINE=true PYTHONDONTWRITEBYTECODE=1
out=$(realpath -m "${1:?fresh result directory}")
mkdir "$out"
prior=evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119
git rev-parse HEAD
rustc -V
lean -v
sha256sum src/mir.rs
export MCB_WITNESS_PATH="$out/mcb-witness.tsv"
export MCB_MIO_WITNESS_PATH="$out/mcb-mio-witness.tsv"
export MCB_ECFR_WITNESS_PATH="$out/mcb-ecfr-witness.tsv"
export EWR_WITNESS_PATH="$out/ewr-witness.tsv"
export MIT_WITNESS_PATH="$out/mit-witness.tsv"
cargo test --locked --offline --no-fail-fast --test rtr2972581 --test plr2972576 --test prb2972578 --test mio2972579 --test ecfr2972580 --test tcr2972575 --test ewr2972595 --test mit2972596 --test mcb2972587 --test mcb_mio2972590 --test mcb_ecfr2972591
for name in mcb mcb-mio mcb-ecfr ewr mit; do
    path="$name-witness.tsv"
    sha256sum "$out/$path" "$prior/$path"
    cmp "$out/$path" "$prior/$path"
done
for name in mcb ftc fts mcb_mio mcb_ecfr; do
    case "$name" in
        mcb_mio|mcb_ecfr) witness=${name/_/-} ;;
        *) witness=mcb ;;
    esac
    python3 "formal/${name}_audit.py" "$out/$witness-witness.tsv" "$out/$name-review.json"
done
python3 formal/ftc_mutations.py "$out/mcb-witness.tsv"
