# Scalar branch and return observations for P1 scope review

The proposed P2 slice needs PO-01 per-step correspondence and PO-02 reachable-edge completeness. This P1 replay checks what the current diagnostic trace exposes for a Bool parameter, two scalar branches and a value return. Both source variants call the same function body. Each supplies a different literal argument and is lowered separately. The replay invokes the real `run` and `run-mir` CLI paths, then checks the verified MIR using `PreparedMir::run_general` and `run_exceptional_trace`.

| Argument | Expected and observed CLI result in both modes | Traced edge | Traced transfer |
|---|---|---|---|
| `true` | Exit 0, `11\n`, empty stderr | Block 2 from the branch at sequence 3 | Callee frame 1 to caller frame 0, slot 7, `None → Int(11)` |
| `false` | Exit 0, `22\n`, empty stderr | Block 3 from the branch at sequence 3 | Callee frame 1 to caller frame 0, slot 7, `None → Int(22)` |

Both traces contain ten rows and end in `Finished`. The prepared general path and the traced path match exact output. The existing control audit accepts both traces. The probe links each recorded transfer to the call destination and checks that the next frame list is the caller's.

The branch predicate slot is identified by the MIR terminator. Its Bool value and initialized scalar slot state at each step are absent from the trace rows. The control audit assesses the projected successor path and explicitly leaves branch feasibility outside its scope. The fixture supplies the expected branch from the original source input. For the P2 decision, a relation that includes branch feasibility or all scalar slot initialization will need an independently derived scalar state or approved state observation. These observations leave PO-01, PO-02 and GAP-11 open. [Trace and audit](../../src/exceptional_machine.rs#L280) · [Production proof matrix](../../requirements/PRODUCTION_PO_CLOSURE.md)

From the P1 root, run `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-scalar-branch-observation/replay.py`. The replay uses the existing locked, offline build. The preserved Full Gate covers source snapshot `ea50ca4`. Its verification is reused for this P1 assessment change. [Executed commands and exit codes](verification.log)
