# TYP-003 specialization across local modules

The SRS assigns core specialization to R1 and the full FR-008 generic profile to R8. The effective inventory places the two FR-005 function rows in R1 and the two FR-008 generic rows in R8. The verified Full Gate has no direct TYP-003 criterion. The review gap is a clause-level association with approved R1 evidence. [SRS profile split](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L2374) · [Existing single-source specialization evidence](../p1-typ003/README.md)

| Candidate observation | Expected and observed |
|---|---|
| Two local modules export a generic function named `id` | Both project execution modes exit 0 and print the same eight lines. Distinct output markers identify the module used at each call. |
| Calls use left Int, right Int, left Bool and then left Int again | Public linked typed IR contains exactly three concrete instances. It preserves module identity at equal type arguments, separates Bool from Int and reuses the left Int specialization. |
| An imported module has an invalid, uncalled generic body | Project check, interpreter and MIR all exit 1 with empty stdout and `61..64: SEM003: invalid operator operands`. |

Local project linking rewrites exported calls to module-specific identities before the typed IR planner records concrete instances. The direct proof obligation for R1 acceptance is still a reviewed criterion and exact link to applicable TYP-003 clauses. The C ABI and interface constraints retain their future-profile review path. [Linker](../../src/linking.rs#L9) · [Specialization planner](../../src/specialize.rs#L13) · [ABI review](../p1-typ003-abi/README.md)

```sh
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1
python3 -u evidence/p1-typ003-project-specialization/replay.py \
  evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119.zip
```

The replay is candidate evidence for the R1-SCOPE disposition. The preserved Full Gate covers `ea50ca4`. [Verification log](verification.log)
