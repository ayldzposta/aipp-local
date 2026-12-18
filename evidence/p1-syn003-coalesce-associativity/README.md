# SYN-003 coalescing associativity and short-circuit behavior

Three sources exercise the production parser, source interpreter and `PreparedMir::run_general`. In each AST, the right child of the outer `??` holds the inner `??`. The three functions print a marker when evaluated, so output identifies the exact evaluation order and the first Optional value that supplies the result. [SYN-003 clause](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L571) · [Earlier execution-order cases](../p1-syn003-evaluation-order/README.md)

| First Optional | Second Optional | Exact output in both executors |
|---|---|---|
| `Some(8)` | `Some(7)` | `1\n8\n` |
| `none` | `Some(7)` | `1\n2\n7\n` |
| `none` | `none` | `1\n2\n3\n4\n` |

Explicitly grouping `(first()??second())??last()` parsed successfully in all three sources and failed semantic checking with `SEM003` at the asserted source spans. This provides a control that distinguishes parser form from the Optional typing rule. The three executions, three semantic controls and 24 existing parser and MIR tests passed. [Verification log](verification.log)

These bounded observations supply candidate SYN-003 coverage for the QG-15 clause review. The recorded gate has no direct SYN-003 criterion. Its FR-001-A and FR-015-A prerequisites and approved atomization remain open. [Clause review](../../requirements/P1_SRS_CLAUSE_REVIEW.md) · [QG-15 blocker](../../requirements/PRODUCTION_BLOCKERS.md)

Reproduce from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 python3 -u evidence/p1-syn003-coalesce-associativity/replay.py`.
