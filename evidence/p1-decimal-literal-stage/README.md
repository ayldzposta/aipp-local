# RC-01 Decimal literal rejection stage

The replay checks four programs through eight CLI commands with exact exit codes, stdout and diagnostic spans. The finite literal `1e6144d` passed every stage. Syntax and both semantic checks also accepted all three programs containing `1e6145d`. MIR verification then rejected the invalid literal during lowering, before execution. [Verification log](verification.log)

| Source containing `1e6145d` | Interpreter and project interpreter | MIR verification, execution and project execution |
|---|---|---|
| Direct print | Exit 1, no stdout, `RUN002` at `16..23` | Exit 1, no stdout, `MIR001` at `0..0` |
| After `print(7)` | Exit 1, `7\n`, `RUN002` at `25..32` | Exit 1, no stdout, `MIR001` at `0..0` |
| Inside an untaken branch | Exit 0, `7\n`, no diagnostic | Exit 1, no stdout, `MIR001` at `0..0` |

The semantic layer assigns `Type::Decimal`. The two backends call the same finite parser at different stages. An approved pre-execution rule would reject all three programs at the literal span and produce no program output. An approved evaluation-time rule would keep the interpreter's three observed results and require corresponding MIR behavior. Either choice needs an explicit diagnostic contract and authorization before implementation. Arithmetic overflow in otherwise valid expressions has its separate NUM-001-03 runtime requirement. [Semantic analysis](../../src/semantic.rs#L45) · [Interpreter](../../src/runtime.rs#L46) · [MIR lowering](../../src/mir.rs#L35) · [Owner decision form](../../docs/P1_OWNER_DECISIONS.md)

From the P1 worktree, run `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` followed by `python3 -u evidence/p1-decimal-literal-stage/replay.py target/debug/aiplus`.
