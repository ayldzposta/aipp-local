# Interrupted mixed exits after a successful allocation

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/mixed-interruption` from 69622bc. Verification commit 51183066800638ff29612046b7eda51b43b810a4. The targets are PO-01, PO-02, PO-09 and GAP-11. Only verification scripts changed. The compiler, runtime, GC policy and historical formal sources remain unchanged.

## Sequence being checked

The production source lowerer constructs two or three nested functions. Each explicitly returns Err(s) or propagates an error via the question-mark operator. Both forms produce Err, so the cleanup reason and wrapper identity must distinguish them. A fallback defer is registered before each exit cleanup. While all exits are suspended, the innermost cleanup allocates a list containing two references to its string. Padding precedes all allocations and puts this instruction at dispatch 256 or 512. The scheduled GC runs before the allocation. Exact-fit limits allow the allocation to commit without pressure. The program prints 7, then panics or divides by zero.

The test checks the newly allocated handle in the destination on the following step, verifies that both exit kinds are still pending, and requires an unchanged pending vector until the first fault. It also checks that the attempt ledger records no rejection and that ownership, transfer to the local allocation slot, and the final byte total agree. No later allocation or GC occurs in this slice. A successful local allocation is distinct from publishing a return value to a caller.

The source generator places an optional second fault at any fallback level. The second fault always uses the other error class. Each fallback prints its frame number. Sentinel prints following the fault, resumed calls or the successful branch of the question-mark operator must be absent. Registration 0 belongs to main. In frame f, registration 2f is the interrupted exit cleanup and 2f-1 is the fallback.

| Path | Observed behavior |
| --- | --- |
| Single fault | The running cleanup is interrupted. Its fallback unwinds. Outer saved values remain pending until their own cleanups are interrupted. Main completes its defer and the primary error escapes. |
| Second fault during unwind | The current exit has already been interrupted. Main, any remaining outer registrations and the failing fallback are marked Aborted in ledger order. No further fallback runs. The runtime reports the secondary diagnostic. |

Example for mask 5, three exits, dispatch 256 and a panic followed by division by zero in the deepest fallback. The payload kinds from outer to inner are propagation, normal return and propagation. The successful list allocation increases accounted bytes from 1051 to 1307 on this ABI. The output is 7 then 3. The innermost payload disappears, while the outer two remain until abort. The terminal code is RUN002. No function return is transferred. These byte counts are measured host charges and are not a portable size specification.

## Mathematical scope

P2Interrupt.lean extends the earlier mixed-exit model. The lifecycle projection uses event codes 1 for Interrupted, 2 for unwind dispatch, 3 for unwind completion and 4 for Aborted. Trace generation predicts ordered event triples, snapshots of pending object ordinals at each unwind entry, fault codes, printed markers and terminal classification. The replay acts on the saved stack in innermost-first order. Interruption pops the current payload, unwind completion does not deliver a return and abort clears the remaining pending values. Abort ledger rows after the first describe the same terminal action.

The general results prove cancellation for arbitrary finite payload stacks in this cleanup pattern, preservation of prior deliveries and the successful allocation charge, inability to publish a cancelled final value, the single-fault outcome and the secondary diagnostic for an in-range second fault. The secondary code is 8 minus the primary in the fixture where the two codes are 2 and 6. The charge theorem is conditional on a committed allocation and absence of subsequent collection. It does not claim that heap objects outlive execution. The terminal trace has no remaining frame or payload records.

The 56 bounded cases cover masks 1 and 2 with two exits, masks 2 and 5 with three exits, both dispatch boundaries and both error orders. Sixteen cases have only a primary fault. Forty have a second fault. The 211 positive axiom-free records comprise 38 reused results, five new model theorems and 168 generated checks. Each case binds saved allocation identities, verifies the lifecycle trace and folds the observed events over the saved stack. This is bounded correspondence with production Rust. The result is not a universal proof of the interpreter or arbitrary MIR.

## Reproduction

Run `python3 -B scripts/p2_interrupt.py OUT/interrupt` under the pinned toolchains with a fresh output path. The driver verifies the MIR digest, adds a test module only to a disposable copy, and runs the source lowerer and exceptional MIR executor under test limits. It invokes tac_check_history, the attempt ledger and ownership checks. Every case checks exact budget exhaustion and a one-unit shortfall. Rust mutations cover early transfer, stale and swapped payloads, false completion, fabricated allocation rollback and missing abort records. Ten intentionally invalid Lean controls must fail. Their diagnostics are excluded from the positive inventory.

## Gate record

Technical G4 passed at 5118306 (exit 0). All five Rust configurations passed 790 tests each. The gate checked 855 source hashes, 58 historical checks, 148 public and 169 extended axiom entries, 4202 production cases and 4458 historical cases. Six gate controls passed. Release exit 1 and atomic exit 2 retain production BLOCKED. CTR exit 0. All 134 earlier observations, generated positive proofs and axiom inventories matched the mixed-2b2bce1 archive.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 080750a9af01a4534fa2872a5960899f6da1238ab23248ee4b93599b37f15ab5. Check EXTRACTED/interrupt/Interrupt.lean with Lean 4.19.0 and compare its output with EXTRACTED/interrupt/axioms.txt. The interrupt.log contains the positive proof inventory and expected negative control results.

Ten production blockers remain open. GC and feature freezes remain active. No normative promotion or GAP, PO or blocker closure. Independent acceptance is pending.
