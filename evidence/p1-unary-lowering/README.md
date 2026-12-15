# P1 prefix operator lowering assessment

The LIB-008 `abs(-3)` discrepancy occurs before execution of the intrinsic. The parser makes a unary expression for prefix minus and logical not. The semantic checker accepts the tested operands and assigns result types. The interpreter evaluates unary expressions and uses checked integer negation. MIR expression lowering has a binary arm and sends unary expressions to its unsupported fallback. The CLI cases below isolate that fallback from the absolute-value function.

| Expression | Semantic check | Interpreter | MIR |
| --- | --- | --- | --- |
| `-3` | OK | -3 | MIR001 |
| `!false` | OK | true | MIR001 |
| `-1.25d` | OK | -1.25 | MIR001 |
| Negate Int minimum constructed by subtraction | OK | RUN002 | MIR001 |
| `0-3` | OK | -3 | -3 |
| `!0` | SEM003 | SEM003 | SEM003 |

For QG-10, retain the literal LIB-008 sample as a failing MIR oracle and the subtraction form as a control for the intrinsic. For execution-scope review, record prefix operators among the observed AST/MIR boundaries. EXE-001 scopes interpreter/native AOT equivalence, and these observations concern the current MIR backend. They cannot decide the native AOT obligation.

If prefix operators are approved for the required MIR profile, the implementation review should cover evaluation of the operand once, type-correct Bool and numeric lowering within the supported MIR types, checked Int overflow, the diagnostic span, and Decimal behavior. This assessment records a correction target without assigning a new obligation or changing the protected baseline.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-unary-lowering/replay.py target/debug/aiplus`.
