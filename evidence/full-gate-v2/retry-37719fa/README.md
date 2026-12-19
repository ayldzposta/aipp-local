# Failed pressure retry during active unwind

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/unwind-rollback` from d218950. Implementation 37719fab1ce4ae73f5b1fef04b5b391fd4aeb940 targets PO-01, PO-02, PO-09 and GAP-11. Only verification scripts changed. GC and feature freezes remain active.

## Scope of the proof

The Lean theorem `rejectedSafe` in scripts/P2Retry.lean combines the existing failureAtomic and outerReachable results. Assume a scan with rooted pending wrappers and a valid graph closure certificate, a retained destination and an allocation that still exceeds the limits after collection. Then the modeled retry issues no handle, charges only the surviving bytes, records equal original and final slot values, and preserves every object reachable from each suspended exit. The theorem allows arbitrary finite graphs satisfying the certificate. It assumes the collector input, retained slot and resource model.

For the measured cases, Lean independently reconstructs pending identities, roots, graph edges, survivors, temporary references and the output prefix from the exit pattern. Survivor ordinals select the original allocation charges. The arithmetic checks the pressure cause before and after GC, the exact byte boundary and both sides of rollback. A zero slot code denotes an empty destination. Positive codes encode the allocation ordinal plus one. Host allocation charges are inputs measured in an unrestricted reference run and checked against the Rust ledger. This is bounded implementation correspondence. It leaves universal Rust correctness open.

## Runtime correspondence

Run `python3 -B scripts/p2_retry.py OUT/retry` under the pinned toolchains with a fresh output directory. The harness verifies the production MIR digest, lowers nested functions, inserts a list allocation at the first instruction of a selected unwind fallback and verifies the resulting MIR. Each reference execution checks its original panic or division-by-zero diagnostic. The limited execution must stop with RUN004 during unwind. The existing trace ends at the failed allocation. It contains no subsequent terminal panic record. The safety claim covers outer exits through that observation, including the absence of a caller write. No later cleanup or cancellation is inferred.

| Scenario | Trigger before GC | Rejection after GC | Target |
| --- | --- | --- | --- |
| 0 | Object count | Object count at exact byte fit | Existing list |
| 1 | Bytes | One byte short | Existing list |
| 2 | Both limits | Both limits | Existing list |
| 3 | Both limits | One byte short after reclamation | Empty slot |

The first three attempts reuse the original list operands, including two aliases of the same temporary string. In the last scenario, the deepest frame has been popped. Its unreachable objects are reclaimed. The failed retry cannot reverse that collection. The Rust checker prc_check validates failure correspondence. Ownership must follow Created, Protected, Aborted. The instrumented replay reads actual outer slots, wrapper tags and child strings after the pressured attempt. The trace checks identity against the original suspended values. The destination is independently read by the existing rollback recorder in src/mir.rs.

Seven mutations per execution exercise missing rollback, a forged destination, a false charge, missing exits, a lost survivor, an early return transfer and fabricated ownership commitment. Lean negative controls cover a lost old value, a charged failure, a missing temporary alias, a missing exit, restored dead bytes, a false fit and a lost survivor. Expected errors from these controls are excluded from the positive axiom inventory.

## Verification record

Both builds passed 32 limited executions with 72 suspended exits across the cases. The final pressure causes were object count in 8, byte limit in 16 and both in 8. All 24 occupied destinations retained the old list. The other 8 remained empty and accounted for 4404 reclaimed bytes in aggregate. The checker rejected 224 altered histories per build. Lean accepted 141 axiom-free records including rejectedSafe and 96 case checks. Seven invalid controls failed as expected. Six earlier suites matched all 270 prior observations, generated proofs and inventories from unwind-cf4171f.

Technical G4 passed with 790 tests in each of five modes, 855 source hashes, 58 historical checks, 148 public and 169 extended entries, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No normative promotion or GAP, PO or blocker closure. Independent acceptance remains pending.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 6651e22b9795d1378dd87de9e3133c75d6e32b6d45f8de7764c43adfeeafc936. Run lean EXTRACTED/retry/Retry.lean and compare stdout with EXTRACTED/retry/axioms.txt. Run python3 EXTRACTED/compare.py from the repository root to repeat the prior archive comparison. The next step is to combine periodic and failed pressure collection on a single unwind dispatch.
