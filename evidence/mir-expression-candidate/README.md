# MIR expression statement candidate

Branch `fix/mir-expression-statements` at source commit `45153359f0562c04348b927b27bb2cfb00e19ce5` derives from P1 `69c1ed0bf3ed2da537991595547f4d0a5b94d03a`. The accepted release remains 0.1.29.7.2.5.119-Fix1. This local candidate has no release allocation or independent acceptance.

[Lower::stmt](../../src/mir.rs#L69) now passes remaining statement nodes through existing expression lowering and discards the resulting slot index. Existing call and control-flow handling remains first. Unsupported expression forms still return MIR001. No changes to interpreter behavior, collector policy, verifier, formal sources or historical bindings.

## Behavioral evidence

The [new Rust tests](../../tests/mir_expression_statements.rs) failed in four cases on the parent, with the unsupported Float control passing. All five passed after the correction. They check the absence of an extra binding copy, evaluation count, short circuiting, untaken branches, exact trap spans, deferred cleanup and managed list liveness through real lowering. [Before](before.log) and [after](targeted.log) were collected with `cargo test --locked --offline --test mir_expression_statements`.

The [expression comparison](checks/expressions.log) matches all 78 observations including the twelve previously rejected statements. The [P1 parser wrapper](checks/parser.log) rejects reuse of the old manifest in the candidate tree. A separate [cross-check](parser-cross-check.log) runs the candidate binary against the unmodified P1 fixture reader and packet in the parent checkout. All 45 CLI outcomes and seven isolated controls matched. The parent binding applies only to the historical packet.

## Integrity and release boundary

[Inventory](inventory.log) compares the 852 P1 entries with the 853 candidate entries. Only src/mir.rs changed and tests/mir_expression_statements.rs was added. The [historical packet](historical.log) was verified in the original P1 checkout. Its axiom counts and replay totals do not transfer to this candidate.

The unchanged [Full Gate](full-gate.log) exited 1 at the VIH check against the .105 archive. The [PRP baseline](prp.log) also rejected the changed MIR source. Two of three [PRP unit tests](prp-tests.log) passed and the binding check raised a source drift error. Historical hashes and exception lists remain intact. Candidate formal audits and production replay remain pending. A separately reviewed verification baseline is required before release acceptance.

## Reproduction

Use Rust 1.75.0 and Lean 4.19.0. Set BASE to the clean P1 parent directory, OUT to a fresh directory and D to evidence/mir-expression-candidate. Run from the candidate root.

```sh
export RUSTUP_TOOLCHAIN=1.75.0 ELAN_TOOLCHAIN=leanprover/lean4:v4.19.0 PYTHONDONTWRITEBYTECODE=1
mkdir "$OUT"
python3 "$D/inventory.py" "$BASE"
bash "$D/check.sh" "$OUT/checks"
```

The checks script returns nonzero for the historical packet mismatch. Run the independent comparisons separately.

```sh
python3 "$BASE/evidence/p1-nfr019-parser-replay/replay.py" target/debug/aiplus "$BASE/evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/gate"
python3 conformance/run_r1.py target/debug/aiplus --out "$OUT/r1.json"
bash verify.sh --out "$OUT/gate"
python3 conformance/atomic_gate.py --evidence "$OUT/gate" --out "$OUT/atomic.json"
```

The historical gate was run with an isolated output directory and existing toolchain locations.

```sh
mkdir -p "$OUT/gate-home/Desktop"
export RUSTUP_HOME="$HOME/.rustup" CARGO_HOME="$HOME/.cargo" ELAN_HOME="$HOME/.elan"
HOME="$OUT/gate-home" bash verify-local29725119.sh
python3 formal/prp_extended_audit.py baseline
python3 -m unittest discover -s formal -p 'prp*_test.py'
```

## Candidate gate and full Rust matrix

The [release producer](release.log) reports 298 passes and exits 1 as specified by the legacy producer. The first [atomic check](atomic.json) exited 3 because the standalone producer had no sibling MSRV logs. The [matrix](matrix.log) subsequently ran the complete suite with Rust 1.75.0 for default, arena, reserve, all_dead and combined. Each passed 785 tests with zero failures and zero ignored. The [freeze check](freeze.txt) passed.

With the matrix present the [candidate gate](REQUIREMENT_STATUS.json) verified the new inventory. The [final checks](final-checks.log) record atomic exit 2, CTR Fix1 verification success, 11 evidence-ready criteria and ten open blockers. The candidate packet supports 45 parser observations and seven isolated controls without using the parent packet. The parser replay uses the local debug executable after the combined build. Release results and the debug probes have separate executable identities. This candidate gate does not supersede the failed historical Full Gate.

To reproduce in a new directory, use the release command above, capturing its actual status as follows. Use a fresh OUT path with no prior gate or matrix.

```sh
mkdir "$OUT"
result=0
bash verify.sh --out "$OUT/gate" > "$OUT/release.log" 2>&1 || result=$?
echo "exit=$result" >> "$OUT/release.log"
bash "$D/matrix.sh" "$OUT"
bash "$D/finish.sh" "$OUT"
```

The first successful matrix check is retained in final-checks.log. The final logs include the recorded process exit codes after the complete Cargo output. Because this changes file hashes, the [final binding verification](verified.log) was repeated with these exact files. REQUIREMENT_STATUS.json refers to this last binding.
