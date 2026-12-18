# FR-005-A scalar call coverage trial

On the same Rust 1.75.0 CLI binary, the interpreter and MIR reproduced the registered `twice(3)` and `add(2,3)` results. Three additional source cases isolate call arity and the arithmetic boundary in the callee. [Verification log](verification.log)

| Candidate input | Both execution paths |
|---|---|
| `add(2)` | Reject at the call with `SEM007: argument count mismatch`, bytes `53..59`, empty stdout. |
| `add(9223372036854775807,0)` | Exit 0 and print `9223372036854775807\n`. |
| `add(9223372036854775807,1)` | Exit 1, empty stdout, `RUN002: integer overflow or division by zero` at the `a+b` expression, bytes `32..35`. |

The local trial retains the two registered positive sources, adds the arity rejection as negative coverage and pairs the two sums as the boundary. The protected coverage predicate rejects the mapping when any one of its ten observations is removed. The unsigned candidate state is PARTIAL. The existing FR-005-B criterion covers argument type separately. [Criteria](../../conformance/ACCEPTANCE_CRITERIA.json) · [Coverage rules](../../conformance/COVERAGE_POLICY.json)

Ten CLI outcomes and twenty Rust tests passed. Fixture registration and technical approval remain pending. The archived gate returned exit 2. From the P1 worktree, build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr005-call-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
