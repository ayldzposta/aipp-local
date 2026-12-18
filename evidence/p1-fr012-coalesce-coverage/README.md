# FR-012-A exact Optional fallback coverage

FR-012-A specifies that an explicitly typed `Int?` initialized to `none` yields `3` through `?? 3`. The linked `optional_lazy` fixture exercises both Optional branches and produces `7\n9\n`. The replay confirms that output and separately exercises the exact criterion source. [Criterion and links](../../conformance/ACCEPTANCE_CRITERIA.json) · [Verification log](verification.log)

| Proposed group | Both execution paths |
|---|---|
| Positive | `let x:Int?=none;print(x??3)` exits 0 and prints `3\n`. |
| Negative | `x??true` with an `Int?` left operand yields `SEM003` at bytes `35..39`, with empty stdout. |
| Boundary | `Some(7)??(1/0)` skips division and prints `7\n`. Changing the initializer to `none` reaches the same fallback and yields `RUN002` at bytes `36..39`, with empty stdout. |

The local trial uses the exact source for positive coverage. It retains the linked fixture as a recorded regression observation. All ten CLI outcomes, eight missing-observation controls and twenty Rust tests passed. The trial is unsigned PARTIAL. Its fixture mapping requires technical approval before registration. The archived gate returned `APPROVAL BLOCKED`, exit 2. [Existing Optional evidence](../p1-option-result-oracles/README.md) · [Coverage rules](../../conformance/COVERAGE_POLICY.json)

From the P1 worktree, build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr012-coalesce-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
