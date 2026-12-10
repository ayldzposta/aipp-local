# P1 API call forms for QG-10

The SRS draft's minimum API table uses input `-3` for LIB-008 and lists the API under `std.math`. The proposed differential fixture uses the value-equivalent expression `0-3`. The results show why the independent review should decide the required call form explicitly.

| Probe | Interpreter | MIR |
| --- | --- | --- |
| `abs(-3)` | 3 | MIR001, unsupported construct |
| `abs(0-3)` | 3 | 3 |
| `std.math.abs(0-3)` | SEM009 | SEM009 |
| `length` on two-element Bool and nested List inputs | 2 for each input | 2 for each input |
| `byte_length` and `len` on composed and decomposed accented text | Byte counts 2 and 3, scalar counts 1 and 2 | Same |

The subtraction fixture supports the checked absolute-value behavior for a supplied Int. The negative literal source example remains a recorded interpreter/MIR discrepancy. The qualified form is a separate source-level probe. If either spelling is required in the approved contract, the existing evidence cannot satisfy its oracle. LIB-006 and LIB-007 observations support their proposed contracts and await scope and oracle approval. The replay asserts twelve outcomes, including the expected diagnostics, and leaves the signed gate state pending.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-api-call-forms/replay.py target/debug/aiplus`.
