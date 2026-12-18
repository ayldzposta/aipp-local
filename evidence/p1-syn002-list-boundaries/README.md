# SYN-002 list separators and the empty-enum boundary

Twelve source cases ran through `syntax`, `check`, `run` and `run-mir` on one Rust 1.75.0 build. The replay asserts exact exit codes, stdout and diagnostic spans. [Core EBNF](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L525) · [Parser](../../src/parser.rs#L21) · [Verification log](verification.log)

| Case | Observed behavior |
|---|---|
| Struct fields, enum variants and record fields | Trailing commas and newline separators accepted. Both executors produced `3\n`. |
| Call arguments, function parameters, generic parameters, list literals, type arguments and enum payload types | Trailing comma rejected with `PAR001` at the closing delimiter. |
| `enum E{A()}` | `PAR001` at `9..10`, expected payload type. |
| `enum E{}` | `PAR001` at `8..9`, expected enum variant. |
| `enum E{A}` and `struct E{}` | Accepted. Both executors produced `3\n`. |

The EBNF marks the entire enum variant list optional with `[variant { member_sep variant } [member_sep]]`. The parser explicitly requires at least one variant. The empty enum result therefore needs a SYN-002 scope decision. The proposed disposition is to document a nonempty enum for R1, preserving the observed rejection. If empty enums are approved, define their semantics and authorize the parser change before registering a fixture. The protected grammar and implementation remain in their recorded versions. [Owner decision form](../../docs/P1_OWNER_DECISIONS.md)

Reproduce from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 -u evidence/p1-syn002-list-boundaries/replay.py target/debug/aiplus`.
