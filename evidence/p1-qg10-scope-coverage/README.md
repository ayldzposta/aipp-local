# QG-10 coverage under the pending LIB-008 source decision

The replay uses the four existing candidate fixture sets. It checks the archived migration gate, reruns all candidate sources on one pinned binary, and compares exact exit codes, stdout and diagnostics against the earlier observations. The protected coverage predicate accepted all four temporary three-group mappings, and rejected 30 separate controls that each removed one observation. All four candidate results are unsigned PARTIAL. [Candidate fixture sets](../p1-api-fixture-proposal/fixture-proposal.json) · [Execution log](verification.log)

| Criterion | Candidate groups ready for technical review |
|---|---|
| LIB-001 | String success, invalid type and arity, and the empty String. The output-sink failure policy is a separate decision. |
| LIB-006 | Nonempty and empty List results and String rejection. The required callable spelling remains pending. |
| LIB-007 | UTF-8 byte counts, empty String and Int rejection. The required callable spelling remains pending. |
| LIB-008 | `abs(0-3)` yields `3\n` on both paths. String rejection, zero and minimum Int supply the other groups. The source spelling for the positive sample remains pending. |

The strict `abs(-3)` source passes on the interpreter and fails in MIR lowering with `MIR001`. The currently linked `v22_math_abs` sample passes on both paths with `42\n`. Substituting either sample into the exact `3\n` positive group made trial coverage incomplete. A scope decision must authorize the positive source and applicable execution paths before the mappings can be registered. [API decision form](../../docs/P1_OWNER_DECISIONS.md)

All 34 CLI outcomes matched. The archived gate reported `APPROVAL BLOCKED`, exit 2. From the P1 worktree, build the CLI using `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus`, then run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-qg10-scope-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
