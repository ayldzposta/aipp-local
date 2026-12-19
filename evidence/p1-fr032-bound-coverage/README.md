# FR-032 candidate coverage with all bound references

Run `bash evidence/p1-fr032-bound-coverage/verify.sh` at the P1 root. The [log](verification.log) records exit 0 at 30048cd. The replay uses the [existing case definitions](../p1-rc01-decimal-oracles/replay.py) and retains all six registered mode references from the recorded Full Gate. The atomic gate still returns 2. No new Full Gate was run.

| Criterion | Registered observations retained | Candidate additions in both modes |
|---|---|---|
| FR-032-A | Thirds rounding and exact addition with output 3.5 | Mixed Float addition fails with SEM003. Adding 4e6110d to the maximum finite value rounds back to it. At 5e6110d the tie produces RUN002. |
| FR-032-B | Division by zero produces RUN002 | Finite division yields 1.5. Dividing the least positive subnormal by zero fails and dividing it by itself yields 1. |

A separate panic control prints 8 then 7 from deferred cleanup, skips the subsequent print of 9 and exits 1 with RUN002 at bytes 48..53. This control contributes no coverage reference.

All 20 CLI observations matched. Removing or failing each of 18 references separately broke candidate coverage in all 36 controls. Fourteen Decimal tests and five numeric tests passed. Both candidates remain unsigned PARTIAL. Reviewers still need to decide whether division rounding belongs under the addition criterion and approve the proposed groups. RC-01 remains open. Out-of-range literal evaluation timing remains a separate NUM-001-02 decision.
