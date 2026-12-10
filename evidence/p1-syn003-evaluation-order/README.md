# P1 SYN-003 execution-order candidates

The SRS clause review asks to separate parse nesting, observable runtime evaluation order and non-associative chain rejection. Six cases were replayed through the interpreter and MIR. Observable effects distinguish evaluation of left and right operands and function arguments. Subtraction distinguishes grouping direction. A separate marker verifies that right-side effects are skipped for Boolean short-circuit paths. The two chain rejections assert distinct byte spans and empty output.

These observations are review candidates for the SYN-003 crosswalk. Right-associative coalescing, broader precedence and the R1/R2 execution profile remain separate review obligations. The current gate has no direct SYN-003 criterion. See the [clause review](../../requirements/P1_SRS_CLAUSE_REVIEW.md) and [QG-15 package](../p1-qg15-atomic-oracles/README.md).

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-syn003-evaluation-order/replay.py target/debug/aiplus`.
