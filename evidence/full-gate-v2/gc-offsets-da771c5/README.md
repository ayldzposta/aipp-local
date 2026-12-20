# Offsetting allocation costs and GC visibility

AI++ 0.1.29.7.2.5.119-Fix1. Verified implementation da771c5cbd5a31e96a0104fcbe9659cc6e4ccf3b on top of 9964d4e1252c3e4b9df9c981e8c71b525284e20c. The implementation branch is verification/gc-offsets. The replay uses verification/gc-offsets-replay because the relocated checkout contained uncommitted differences matching the previous tree. Those files were left untouched. Targets are GAP-11, PO-01, PO-02 and PO-09.

## Detection

The existing joint checker stops at the first cost mismatch. In the disposable build, p2_joint::offsets::diagnose accepts MIR, one trace and a verification budget. It independently predicts the committed allocations and GC schedule through the existing private replay_history function. The harness attaches a child module to the pinned semantic correspondence source in a temporary copy. It leaves runtime execution, GC policy and accepted formal sources unchanged.

The diagnostic checks the recorded ledger and ownership, binds the observed surviving handles to predicted ordinals, and computes expected costs from MIR. It reports exactly two coexisting objects with opposite, equal nonzero charge differences. The report gives the inflated and reduced allocation ordinals and the byte amount. If a later scan keeps just one, first_split gives the zero-based dispatch, phase, surviving ordinal, expected total and claimed total. Sums count each reachable ordinal once. A scan on the second allocation's dispatch precedes its commit. A first object reclaimed by then cannot form a balanced pair with that second object.

A missing split can mean both objects survived or both were collected together. The checker rejects the charge edits in either case. No matching pair does not establish validity. Acceptance still requires the original joint checks, including output and rollback. The diagnostic has its own bounded pass capped at 20 million units. It covers the supported single-request MIR subset and exactly one pair, with no universal Rust correctness claim.

## Mathematical scope

Graph.Pressure.Dual.offsetVisibility proves the four possible visibility outcomes of assigning the same positive increment to opposite objects. Arbitrary prefix, middle and suffix charges are permitted. The totals agree if both live or both die. Otherwise one side is strictly larger by the increment. The result is conditional on the survivor set supplied to the ledger. An initial draft pulled in propext through standard append lemmas. Local inductions removed that dependency. Only the final proof and exact inventory enter the acceptance checks.

## Reproduction

Use Linux, Rust 1.75.0 and Lean 4.19.0 (6caaee842e94). Run `python3 -B -u scripts/full_gate.py ARCHIVE OUT/g4` on a clean checkout with aiplus-evidence-29725119.zip, SHA-256 ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a. Use `GATE_PACKET=OUT/g4 python3 -B scripts/test_full_gate.py -v` and the ten additional commands in status.log with fresh output directories. Rust executes with locked offline Cargo. Negative Lean elaboration controls are intentional. The reference packet is evidence/full-gate-v2/gc-balance-6125335/replay.zip.

OFFSET rows contain the case family, rejection flag, first and second allocation ordinals, signed change to the first charge and final signed balance difference. The remaining fields are either none or the first split sequence, pressure bit, retained ordinal, expected bytes and recorded bytes. Families 0 to 2 vary the second of three scans. Families 3 and 4 exercise a failed pressure retry during unwind without and with a preceding periodic scan. Family 5 is the paired periodic exact fit. The fit suite intentionally repeats eight failures. Observer reruns are excluded from counts.

## Supplemental verification

All ten supplemental jobs exited 0. The nine GC suite proofs and their positive inventories, the previous balance laws and the earlier observations matched the gc-balance-6125335 packet. All 2334 earlier single edits were preserved. The final offsetVisibility theorem has an empty axiom inventory. The rerun found 224 balanced edits in the primary executions, including 104 completed allocation histories and 120 capacity rollbacks. Every forged trace passed the arithmetic and token checks. Every joint rejection specifically matched the independent MIR cost diagnostic.

| First split | Count |
|---|---:|
| Periodic collection | 72 |
| Pressure collection | 92 |
| No split | 60 |

In 140 of the 164 split cases the earlier object survived. In 24 the later one survived. The claimed total was higher in 90 cases and lower in 74. In 24 split cases a later scan removed the remaining object, restoring the final total. Single changes, unequal deltas, three changes and non-overlapping lifetimes are negative classification controls. The tests also require rejection of incomplete accounting and a missing sweep.

## Acceptance report

| Check | Result |
|---|---|
| Modified | scripts/p2_cost.rs, p2_dual.py, p2_joint.rs, p2_gc_balance.rs, p2_pressure.py, p2_pressure.rs, p2_retry.rs and both project checkpoints |
| Added | scripts/P2Offsets.lean, scripts/p2_offsets.rs and evidence/full-gate-v2/gc-offsets-da771c5/ |
| Deleted | None |
| Targeted, module and integration | PASS, ten supplemental suites. Both regular and unwind paths covered |
| First Full Gate | FAIL in g4. The separate release cargo_test timed out at 180 seconds under concurrent load. CTR rejected the incomplete functional inventory |
| Repeated technical Full Gate | PASS in g4-retry with unchanged limits after supplemental jobs finished. 790 tests in each of five modes, 298 functional checks, six gate controls |
| Source integrity | PASS, 855 hashes. GC and feature freezes ACTIVE |
| Public and extended audits | PASS, 148 public and 169 extended axiom-free records |
| Replays | PASS, 4458 historical and 4202 production cases |
| Evidence integrity | See SHA256SUMS and recheck.log for the extracted replay |
| Closure | Zero GAP, PO or blocker closures and zero normative promotions. Ten blockers remain open |
| Production approval | BLOCKED. Independent acceptance PENDING |

The previous working session ended before its gate output was available. Both runs preserved here are from the recovered implementation commit. The original branch and uncommitted differences were left intact. No external review or approval is implied. Next extend diagnosis to multiple independent pairs without assuming a unique pairing.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4-retry 43fe4893e90b7a3b58fc5979f9b3439d1fe3f7a1b5de26c32db588e95fea26f4 then python3 -B EXTRACTED/compare.py from the repository root.
