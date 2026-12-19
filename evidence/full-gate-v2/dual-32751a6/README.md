# Periodic collection followed by pressure at one MIR instruction

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/dual-collection` from 1230435, verification commit 32751a669888673dba9d5f01b286617f2d2a2f04. Targets PO-01, PO-02 and GAP-11. The change is confined to verification scripts. The collector, allocation policy, MIR dispatcher, historical evidence and formal baseline are unchanged.

## Result and assumptions

At a scheduled dispatch the active frame is pruned and the periodic collector runs. Only then does allocation capture its prior destination and test capacity. The first sweep has no temporary payload. The pressure sweep, when required, protects the two references in the pending list. The references are already rooted operands in these executions. A set of roots and a vector of temporary edges have distinct meanings. The replay normalizes only the root set and preserves duplicate temporary edges.

In scripts/P2Dual.lean, sameLive derives identical membership from two independently valid closure certificates for the same roots and graph. sameLedger folds over the allocation cost table by ordinal, so duplicate paths cannot double-count objects or bytes. pruneTwice proves idempotence under the same slot policy. stableFailure combines these results. If the post-periodic request still exceeds capacity and both collections have the same normalized roots and edges, the second sweep cannot free more bytes. The rejected attempt records the post-periodic slot twice and issues no handle. periodicOnly proves that a fitting request skips pressure and is charged once.

These are conditional model results. A changed heap, distinct new roots or a different liveness policy would require a separate argument. The Rust correspondence is finite. It covers the fixed 256-dispatch schedule, direct list allocation, normal execution and cleanup. Adaptive schedules, other allocation kinds and universal Rust correctness are outside the replay.

## Executions

The driver uses the existing test-only FrsLimits in temporary source copies with pinned MIR. It calls the production MIR verifier, exceptional trace executor and prc_check. It pads before allocation so the target is dispatch 256 or 512 (zero-based trace index 255 or 511). At 512 the earlier sweep sees an empty heap. Three depths (1, 2, 4) and both dispatches give six executions per mode.

| Mode | Destination and limit | Events and disposition |
| --- | --- | --- |
| 0 | Empty, object limit | Periodic then pressure, object rejection |
| 1 | Empty, one byte short | Periodic then pressure, byte rejection |
| 2 | Empty, both limits | Periodic then pressure, combined rejection |
| 3 | Old reference pruned, still one byte short | Periodic then pressure, both rollback slots empty |
| 4 | Cleanup protects old reference | Periodic then pressure, both rollback slots retain it |
| 5–7 | Reclaiming the old destination suffices | Periodic only, successful allocation |

The 30 dual traces and 18 periodic-only controls bind host charges, limits, old destination, phases, roots, edges, survivors, pressure cause, pre-attempt and final bytes, rollback and handle issuance. Each run checks the exact verification budget and one unit below it. Rust rejects event deletion, swapped phases, missing temporary edges, lost survivors, forged byte counts, stale rollback and spurious retries where applicable. Ten deliberately invalid Lean inputs test these boundaries. Their error diagnostics are excluded from the positive inventory.

## Reproduction

Run `python3 -B scripts/p2_dual.py OUT/dual` and `python3 -B scripts/p2_pressure.py OUT/pressure` with pinned toolchains and fresh output paths. The generated Dual.lean contains 24 reused results, five new general theorems and 282 concrete results (seven per dual case and four per periodic-only case). All 311 positive records must have empty axiom inventories. The independent pressure regression retains its own 180-record inventory.

## Gate record

Full Gate v2 technical PASS at 32751a6 (exit 0). Five modes passed 790 Rust tests each. Historical checks 58, source inventory 855, public and extended axiom audits 148 and 169, production replay 4202, historical replay 4458. Six gate controls passed. Release exit 1 and atomic exit 2 retain production BLOCKED. CTR exit 0. The prior pressure proof, its axiom inventory and all 30 observation rows matched the pressure-d875f42 archive.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 8ba26ff4fc4046569335eb86b37feb6d545d2a844519a98f0305b0d8ebd4543a. Recheck EXTRACTED/dual/Dual.lean and EXTRACTED/pressure/Pressure.lean with Lean 4.19.0 and compare output with the corresponding axioms.txt. Negative controls are intentionally rejected and do not form part of the positive proofs.

Ten blockers remain open. GC and feature freezes remain active. No normative promotion or GAP, PO or blocker closure. Independent acceptance is pending.
