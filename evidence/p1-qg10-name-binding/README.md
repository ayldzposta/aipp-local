# QG-10 intrinsic names and local bindings

For each of `print`, `length`, `byte_length` and `abs`, the replay checks redeclaration, local use as a value, and a call through a shadowing local binding. The same source cases ran through the standalone interpreter, standalone MIR, linked interpreter and linked MIR. All 48 outcomes matched exact stdout, exit status and diagnostics. [Verification log](verification.log)

| Case | Standalone execution | Linked-project execution |
|---|---|---|
| Top-level function with an intrinsic name | `SEM002` at the declaration span | `MOD006` at `0..0` |
| Local Int binding read as a value | Exit 0, `7\n` | Exit 0, `7\n` |
| Call through the local Int binding | `SEM007` at the call span, empty stdout | Same |

The call fixture contains an earlier `println(1)` to confirm the rejection occurs before output. The linker rejects top-level intrinsic declarations during linking. The standalone path rejects them during semantic analysis. Technical review should decide which entry points the QG-10 oracle covers and whether the observed stage-specific diagnostics are acceptable. The evidence concerns name resolution under the proposed bare call form. The LIB-001 minimum signature approval and the remaining draft contracts are recorded separately. [Linker](../../src/linking.rs#L24) · [Semantic name checks](../../src/semantic.rs#L20) · [Owner decision form](../../docs/P1_OWNER_DECISIONS.md)

From the P1 worktree, build using `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `python3 -u evidence/p1-qg10-name-binding/replay.py target/debug/aiplus`. The log also records 25 passing standard-library and MIR tests.
