# P1 TYP-003 ABI scope and evidence

TYP-003 requires concrete specialization and states that generic functions cannot be directly exported through a foreign ABI. It calls for a concrete C-compatible wrapper. SRS §43.1 assigns core specialization to R1. Section 35.3 assigns the first C ABI profile, explicit C wrapper export, and C harness checks to R8 under FFI-003 (FR-022/031). The gate places all four FR-022/031 atomic rows in R8 as FUTURE_PROPOSED.

The P1 scope recommendation is to retain the generic ABI restriction and carry its C interoperability verification with FFI-003 in R8. The R1 evidence concerns source-level specialization. This recommendation leaves the approved requirements and gate inventory unchanged.

The current CLI runs a concrete Int function that calls a generic function and returns the value in both execution paths. The parser rejects both exploratory `extern "C"` declarations before semantic analysis. The two probes use hypothetical syntax to test the current parser. Its rejection does not demonstrate a generic-specific ABI restriction. The module loader resolves internal AI++ declarations and returns a linked AST, as implemented in `src/linking.rs`. This path exposes no C symbol.

| Check | Disposition |
| --- | --- |
| Internal concrete caller of a generic | Observed through check, interpreter, and MIR |
| Two exploratory foreign declaration forms | Both rejected with PAR001 in all three CLI modes |
| Generic-specific export rejection under an active FFI profile | Open. Requires the R8 C export path and its rejection fixture. |
| C scalar roundtrip through a concrete wrapper | Open. Requires the CT-FFI-03 C harness and R8 export implementation. |

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` followed by `python3 evidence/p1-typ003-abi/replay.py target/debug/aiplus`. This package adds scope evidence for P1 review. P1 signed acceptance and production approval remain pending and blocked, respectively.
