# FR-015-A collection during cleanup with a pending return

The probe lowers a source program to verified MIR and compares the traced executor with `PreparedMir::run_general`. A `defer` block executes long enough to reach one periodic collection while the callee's `List[Int]` return is suspended. The caller uses its own list after the call. The probe binds the caller list, unused callee list and return list to their three allocation positions. [Periodic collection](../../src/mir.rs#L224) · [Root audit](../../src/safepoint_audit.rs) · [Verification log](verification.log)

In all five Full Gate configurations, the collection occurred at trace sequence 255 with two active frames. All three original handles appeared in the exact root and survivor sets. The unused callee list was retained during active cleanup along with the caller's live list and the pending return list. The trace and general executor produced the same output, ending in `7\n42\n`.

Both existing root audits accepted the full trace. A control removed the pending return handle from the root, survivor and graph fields of the recorded event. The event verifier rejected it when checking the required caller and return handles. The case supplies bounded periodic-collection evidence for FR-015-A and PO-03. Allocation-pressure temporary roots and universal root inclusion remain open. [Explicit collector roots](../p1-fr015-collector-scope/README.md) · [Production obligations](../../requirements/PRODUCTION_PO_CLOSURE.md)

Reproduce from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 python3 -u evidence/p1-fr015-cleanup-safepoint/replay.py`.
