# P1 expression statement scope assessment

At 8fc68e2, run `bash evidence/p1-mir-expression-statements/verify.sh`. The [log](verification.log) records exit 1. The 26 source programs yield 78 observations. All semantic checks and interpreter runs match. Fourteen MIR outcomes match and twelve fail with MIR001 at 0..0 and empty stdout. All 57 existing Rust tests in six suites pass.

| Paired program | Bare form | Unused binding |
|---|---|---|
| Int, Bool, String, Decimal, addition, list and index | Seven MIR rejections | Both modes print 3, 9, 7 |
| Direct tap() call | Both modes print 3, 4, 9, 7 | Same |
| tap()+1 | Only the interpreter prints 3, 4, 9, 7 | Both modes print 3, 4, 9, 7 |
| Integer division by zero or invalid index | Interpreter prints 3, 7 and reports RUN002. MIR rejects before execution. | Both modes print 3, 7 and report RUN002 at the expression |
| Untaken tap()+1 or division by zero | Interpreter prints 3, 9, 7. MIR rejects both programs. | Both modes print 3, 9, 7 |

The [parser](../../src/parser.rs#L39) permits expression statements. The [interpreter](../../src/runtime.rs#L41) evaluates the expression and discards its value. The [MIR statement dispatcher](../../src/mir.rs#L58) handles calls directly and passes binding initializers to expression lowering. Other tested statement roots reach the unsupported branch. No runtime cleanup executes when lowering fails. The paired programs isolate that distinction. They do not establish equivalent resource lifetimes for unused bindings.

The [grammar](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L545) lists expression statements. [EXE-001](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L598) names interpreter and AOT. These CLI comparisons alone cannot settle the R1 MIR profile. This extends the [parser finding](../p1-nfr019-parser-replay/README.md) without changing NFR-019 bindings.

## Proposed correction scope pending owner decision

Review discarded values only for expressions already supported by MIR. Preserve the existing statement and call paths, evaluate reachable expressions once, retain exact trap spans and cleanup, and skip effects on untaken paths. Review temporary root lifetimes before any managed-value change. Keep unsupported forms fail-closed. Validate this replay, the original parser parity replay and existing regression suites against a separately authorized candidate. Preserve historical source hashes and evidence. No scope change or acceptance is recorded here.
