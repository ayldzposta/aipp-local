# FR-015-B managed reference lifetime coverage

The default and arena builds exercise a valid source path and a separate host heap boundary. In the source program, an alias keeps the original list reachable after rebinding the original variable. Both source and general MIR execution print `41\n42\n`. [Probe](probe.rs) · [Verification log](verification.log)

At the host boundary, collection removes an unrooted object. The next allocation has a different handle and is retained through a parent edge. Attempting to replace that valid edge with the already-retired handle returns `InvalidHandle` without changing the charged bytes. Collecting from the parent afterwards keeps its original live child, confirming the failed update retained the previous edge.

The local FR-015-B trial retains the registered host and MIR rejection tests, uses the valid source path as positive coverage, and adds the lifetime boundary for both backends. Four candidate observations, six missing-observation controls and 18 Rust test executions passed. The candidate is unsigned PARTIAL. The source observation and host acceptance boundary need technical review before fixture registration. Universal prevention of invalid references in safe source remains a separate proof obligation. [Criterion wording](../../conformance/ACCEPTANCE_CRITERIA.json) · [Production obligations](../../requirements/PRODUCTION_PO_CLOSURE.md)

From the P1 worktree, run `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr015-handle-coverage/replay.py /path/to/migration-packet/gate`.
