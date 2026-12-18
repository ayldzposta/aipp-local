# FR-013 Result propagation coverage across two call frames

The replay reruns the two registered `?` fixtures and adds four source cases on one CLI binary. The new paired program changes only the initial `Result` variant. It marks entry to both propagation frames, the continuation after each `?`, and the continuation in `main`. [Verification log](verification.log)

| Criterion | Boundary in both executors | Negative control |
|---|---|---|
| FR-013-A | `Ok(7)` reaches both continuations and prints `2\n1\n7\n8\n3\n`. | `?` in `main`, which returns Unit, is rejected with `SEM006` at bytes `55..59`. |
| FR-013-B | `Err(false)` skips both continuations and prints `2\n1\n3\n`. The final caller discards the returned Result and exits 0. | A caller with incompatible error type `String` receives `SEM006` at bytes `77..81`. |

The local group trial retains both registered positive fixtures. Twelve CLI outcomes, twelve removal controls and twenty Rust tests passed. Both unsigned candidate states are PARTIAL. FR-013-B still needs technical agreement on how the approved profile observes or reports the returned `Err`; this replay observes continuation behavior and process exit. Exact payload authentication remains a separate obligation. [Criterion wording](../../conformance/ACCEPTANCE_CRITERIA.json) · [Earlier payload observation](../p1-error-payload-observation/README.md)

From the P1 worktree, build using `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus`, then run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr013-result-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
