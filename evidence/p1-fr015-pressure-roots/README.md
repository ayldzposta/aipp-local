# FR-015-A temporary roots during allocation pressure

This probe lowers a small source program and generates a verified MIR variant with 63 discarded one-MiB text allocations. The program then allocates an Int list and attempts to allocate a parent list containing it. The probe measures the initial allocation charge, then runs the same verified MIR at the exact byte budget and one byte below it using the public host budget API. [Fixture](probe.rs) · [Host budget](../../src/resource.rs#L42) · [Allocation root scan](../../src/mir.rs#L240)

| Allocation boundary | Default and arena observations |
|---|---|
| Exact fit | No collection occurs. The program prints `42\n`. |
| One byte below exact fit | The attempted parent allocation triggers one pressure collection. The child appears in the temporary roots and survives. The discarded allocations are absent from the root set. |
| After collection | Before the parent is allocated, charged bytes fall from 66,066,432 to 96 on both builds. The new parent records the original child edge, and both traced and general execution print `42\n`. |

Clearing only the temporary-root field in the recorded pressure event made the existing safepoint audit reject the trace. The first probe used a single oversized MIR text instruction, which the verifier rejected with `MIR002`. The revised fixture uses bounded instructions and exercises the same production allocator without test-only limits. [Successful verification](verification.log) · [Initial probe](initial-probe.log)

These are bounded FR-015-A and PO-03 observations for one list-construction case on the two collector backends. Universal root inclusion and reachability remain open. Run `RUSTUP_TOOLCHAIN=1.75.0 python3 -u evidence/p1-fr015-pressure-roots/replay.py` from the P1 worktree. [Production obligations](../../requirements/PRODUCTION_PO_CLOSURE.md)
