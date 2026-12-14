# P1 MIR failure trace boundaries

Four production-library probes compare automatic dispatch, prepared general execution, and traced execution on the same verified MIR. In all four cases, the complete diagnostic and partial output agree across the three entry points. Every case prints exactly one line before the injected condition or runtime limit.

| Case | Diagnostic | Trace rows | Last trace record |
| --- | --- | ---: | --- |
| Division by zero | RUN002, checked arithmetic failure | 6 | Terminal Unhandled |
| Writer failure after the first line | RUN005, output failure | 4 | Failure marker RUN005 |
| Execution fuel exhausted | RUN004, MIR fuel exhausted | 100,001 | Failure marker RUN004 |
| Recursive call depth | RUN004, call depth limit | 66 | Failure marker RUN004 at maximum depth 64 |

The completed-trace auditor accepts the division-by-zero trace. It rejects the three failure prefixes, which have no terminal row. The failure marker field is named resource_failure even for writer and fuel failures. The public allocation failure audit has separate allocation-attempt requirements. A future production relation needs to specify the applicable failure labels, finite prefix claims and admissible evidence for each failure class.

This P1 scope observation does not establish general failure correspondence or amend the transition model. The previous [prepared MIR trace scope probe](../p1-prepared-mir-trace-scope/README.md) covers normal finish, explicit panic and double panic.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-mir-failure-trace-scope/replay.py`.
