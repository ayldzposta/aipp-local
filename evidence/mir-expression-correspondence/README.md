# MIR candidate and PRP integer formatting

This local assessment compares the MIR candidate at `de80de7` (source commit `4515335`) with the P1 parent at `69c1ed0`. The [candidate gate inventory](../mir-expression-candidate/gate/report.json) binds 853 files. The original P1 gate binds 852. The only differences are the new expression statement tests and the changed MIR lowering file.

## Candidate execution

The [original production test](../../tests/prp29725119.rs) prints the decimal representation of a nonnegative integer. It does not exercise a discarded expression. The [additional probe](discard.rs) calls a function that prints its argument and returns it inside the expression statement `tap(n)+0`. It checks that lowering emitted an addition and compares interpreter, prepared dispatch and general execution with the exact expected line. A skipped or repeated call changes the output.

Both tests use the same 4,202 distinct inputs, including the two greatest signed 64-bit values. The [Rust run](rust.log) records two byte-identical witnesses, [original](production.tsv) and [discarded expression](discard.tsv). The [model run](comparison.log) checked each against [Lean output](model.log) using the original PRP comparator. Three changes per witness were rejected, covering a missing row, a swap and an incorrect final digit. All 148 public axiom records matched the pinned inventory.

The [model](../../formal/prp/PRP.lean) states conditional results about observed integer formatting. The exact rows support bounded agreement. They do not prove universal correctness of MIR lowering, arithmetic evaluation, Rust formatting or the collector. The probe checks the presence of the addition instruction and the observable call effect. It cannot infer an unused sum from the printed argument.

## Evidence boundaries

The [original P1 replay](parent-replay.log) and [extended audit](parent-extended.log) run from the clean P1 checkout. Their baseline checks remain unchanged. The [review](review.log) verifies the archived source inventories and the 15 identical Phase A inputs before comparing the outputs. The candidate has its own source inventory. Historical acceptance does not transfer to the candidate. The [failed candidate Full Gate](../mir-expression-candidate/full-gate.log) and [failed PRP baseline](../mir-expression-candidate/prp.log) remain open. A separate reviewed baseline is required. Production approval remains blocked.

## Reproduction

Run from the candidate checkout. Set BASE to the clean P1 parent directory and OUT to an absolute path for a new result directory. The original scripts require the pinned local toolchains and existing audit archives.

```sh
set -eu
export PATH="$HOME/.elan/bin:$PATH"
export RUSTUP_TOOLCHAIN=1.75.0 ELAN_TOOLCHAIN=leanprover/lean4:v4.19.0
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
D=evidence/mir-expression-correspondence
mkdir "$OUT"
(cd "$BASE" && python3 formal/prp_extended_audit.py replay "$OUT/parent-replay.json") > "$OUT/parent-replay.log" 2>&1
echo exit=$? >> "$OUT/parent-replay.log"
(cd "$BASE" && python3 formal/prp_extended_audit.py "$OUT/parent-extended.json") > "$OUT/parent-extended.log" 2>&1
echo exit=$? >> "$OUT/parent-extended.log"
bash "$D/rust.sh" "$OUT" > "$OUT/rust.log" 2>&1
echo exit=$? >> "$OUT/rust.log"
python3 -u "$D/model.py" "$OUT" > "$OUT/comparison.log" 2>&1
echo exit=$? >> "$OUT/comparison.log"
python3 "$D/review.py" "$BASE" "$OUT"
```
