# TAC authentication before interrupted Result propagation

AI++ 0.1.29.7.2.5.119-Fix1. Branch `verification/tac-prior-transfer` from 866b775e. Implementation 3d2c7cd. Technical gate profile 4fe6fcf. PO-01, PO-02, PO-09 and GAP-11 remain open.

## Scope and observations

A producer returns Err(42) to the intermediate frame. Its write must remain authenticated even if cleanup later cancels propagation to the outer caller. The caller receives no cancelled value.

| Case | Observed cleanup sequence |
| --- | --- |
| innerPanic | Cleanup 2 interrupts propagation. Remaining cleanups unwind. |
| innerLate | Cleanup 2 completes before cleanup 1 interrupts propagation. |
| innerDouble | Cleanup 3 interrupts propagation. A second fault during unwind aborts execution. |

The oracle aligns trace rows and establishes that the producer destination was empty and no unwind was pending. TAC requires matching transfer presence and runs the semantic audit for the source, caller, slot, prior and value, including handle correspondence. DLC still checks cleanup. Safepoints, resource failures, pending unwind transfers and overwrites on exceptional traces are outside this extension. Managed prior values may require reconstruction after pruning.

The Rust integration tests use production MIR traces and challenge missing, duplicate and altered transfers, stale payloads, forged empty destinations and budget boundaries. The Result driver requires successful TAC checks for all 16 executions. Its mutations also require rejection of a substituted producer value and a fabricated outer write.

## Reproduction

Extract this replay and the earlier p2-e51b1dd replay into separate folders. Run `python3 -B NEW/compare.py OLD NEW` on the extracted folders. The comparator permits exactly three named TAC decision changes and checks the raw observations and generated Lean inputs byte for byte. The Lean model checks cancellation and commit on the replayed observations. Universal correctness of the Rust checker remains open.

## Verification record

- Targeted Rust integration and library tests passed (151). Result replay passed (16/16), with 30 axiom-free Lean records, nine rejected Lean mutations and twelve rejected observation mutations. Return, cleanup, errors and normal execution replays also passed.
- Full Gate v2 technical PASS at 4fe6fcf3a5ee0b3be0b7d4cf896e8cec62aec301. Historical 852-source and MIR 853-source inventories remain pinned. The new 854-source profile binds one changed checker and one new test file. The expected ECFR review updates only the checker digest in memory.
- All five modes passed 789 tests each. Historical checks passed (58). Public and extended axiom audits passed (148 and 169). Production and historical replay counts were 4202 and 4458. Gate packet verification and six gate controls passed.
- The technical gate exited 0. The release and atomic checks returned 1 and 2 respectively with production BLOCKED. Ten production blockers remain open. GC and feature freezes remain active. No GAP, PO, blocker or normative status changed. Independent acceptance is pending.
- Run python3 -B scripts/verify_gate.py NEW/g4 ca090faa4d738b4f32c8076bb0255f154bb2efafbb6ff994be67e3167d9c2a6f from this checkout. The packet includes command logs and exit records. The scoped replay commands are listed in status.log.
- Remaining work includes authenticating prior overwritten managed values across pruning before broadening exceptional TAC coverage.
