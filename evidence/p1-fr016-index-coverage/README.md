# FR-016 exact list-index fixtures and adjacent boundaries

FR-016-A specifies index 0 of `[1]` with result `1`. Its current linked fixture reads index 1 of `[1,2,3]` and prints `2`. FR-016-B specifies a panic at index 1; its linked fixture reads index 2 of `[1]`. The replay verifies both registered observations and checks the exact criterion inputs separately. [Criteria](../../conformance/ACCEPTANCE_CRITERIA.json) · [Verification log](verification.log)

| Observation | Both execution paths |
|---|---|
| `[1]` at index 0 | Exit 0, `1\n`. |
| `[1]` at index 1 | Exit 1, `RUN002: index out of bounds`, empty stdout. |
| Last index of `[1,2,3]` | Index 2 returns `3`. |
| Negative index and index 0 of a typed empty list | Both yield exact `RUN002` at the index expression. |
| Bool index | `SEM003` at the invalid index value before execution. |
| Pending `defer` at the index-1 panic | Prints the cleanup marker `7\n`, skips the following statement and exits 1 with `RUN002`. |

The two candidate mappings satisfy the protected coverage predicate and remain unsigned PARTIAL. Eighteen CLI observations, sixteen missing-observation controls and twenty-eight Rust tests passed. The archived gate returned exit 2. Technical review must approve the exact fixtures and the panic and type-checking coverage groups before registration. [Coverage rules](../../conformance/COVERAGE_POLICY.json)

From the P1 worktree, build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr016-index-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
