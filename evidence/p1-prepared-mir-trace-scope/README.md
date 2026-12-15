# P1 prepared MIR and trace scope

A standalone probe lowers five sources with the production library and compares three paths on the same verified MIR. It calls PreparedMir::run, the dispatcher used by the CLI, then PreparedMir::run_general with prepared metadata, then run_exceptional_trace. All three paths agree on exact stdout and diagnostic outcome for all five cases. The probe does not launch a separate CLI process.

| Case | Trace rows including the terminal row | Maximum frame depth | Traced outcome |
| --- | ---: | ---: | --- |
| Scalar loop | 22 | 1 | Finished |
| Nested scalar return | 16 | 3 | Finished, transfers Int 6 and Int 7 |
| Nested cleanup return | 19 | 2 | Finished, transfers Int 7 |
| Nested panic | 13 | 2 | Unhandled |
| Nested double panic | 10 | 2 | Aborted |

The existing control-projection auditor accepted all five traces. The prepared scalar-loop flag is true, so observable agreement on this case crosses the scalar fast path and general executor. The other cases have a false scalar-loop flag. That flag alone does not identify scalar-call dispatch. Only the instrumented general executor produced trace rows. The two panic cases use the same public diagnostic code, RUN006, and have different internal terminal states.

This supports the [P1 proof-scope proposal](../../docs/P1_PROOF_SCOPE.md). Matching output, diagnostics and bounded audit results do not establish transition equivalence, branch feasibility or general production correspondence. P2 implementation and PO closure remain pending.

Run `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-prepared-mir-trace-scope/replay.py` from the P1 worktree.
