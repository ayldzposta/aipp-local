# Interrupted Result propagation

AI++ .119-Fix1 candidate, branch formal/p2-result-interruption. Technical scope for PO-01, PO-02, PO-09 and GAP-11. The production code, accepted sources and historical packets are unchanged.

## Question-mark semantics

A local Result or the return value of a producer enters the question-mark expression. On Err the MIR extracts the error, builds a distinct Err wrapper, then runs the registered cleanups under ResultPropagation. The normal continuation marker must be absent. On Ok the continuation prints its marker and returns Ok through ordinary Return cleanup. The fixture caller prints its own marker only on successful transfer, followed by a caller cleanup. Division by zero and explicit panic are checked against the interpreter, including output bytes and final byte span. The second failure wins on abort.

The temporary interpreter build observes INTERNAL_PROPAGATE creation, suspension, restoration, cancellation and commit. The general MIR build observes the incoming wrapper, caller destination, optional producer write, cleanup reason, rewrapped payload, continuation removal and actual outer write. For the selected Int payloads the wrappers must differ and the tag and integer must match. The producer handle must equal the operand handle when a producer exists. Handle numbers are only compared within one execution. The unmodified and observed probes must produce identical projected trace and diagnostic records.

The Rust audit checks every payload row, registration identity, interruption, empty pending vector after cancellation, lifecycle ledger and terminal transfer count. Missing inner transfers, forged outer writes and stale payloads are rejected. The earlier producer return from frame 2 to frame 1 must survive. A failed propagation must never commit a transfer from frame 1 to frame 0.

## Proof and observations

P2Result.lean uses the existing polymorphic cancellation and commit model in P2Return.lean. The driver checks the exact 30-record axiom inventory, including six reused return theorems, seven new general results, sixteen concrete equalities and the paired outer cancellation result for integers 17 and 29. Each concrete equality compares the observed interpreter signals, continuation marker, cleanup reason, producer presence, cleanup events, final caller destination, transfer, terminal state and code. Output and diagnostic byte spans are checked by the harness.

| Property | Meaning in this model |
|---|---|
| interruptedSignals | A modeled MIR interruption entails interpreter cancellation, absence of commit and an unchanged caller destination. |
| noCommitAfterFault | No interpreter commit occurs if the action list contains a fault. |
| cancellationAtFirstFault | Clean actions suspend and restore. The first failure ends the pending sequence with cancellation. |
| interrupted | Interrupted error propagation skips the success continuation, preserves the old destination and emits no outer transfer. |
| priorTransfer | A successful inner return remains recorded while the outer result is cancelled. |
| noOuterLeak | Varying the error payload alone leaves the cancelled outer projection unchanged. |
| cleanPropagates | Successful cleanup forwards Err once with the same payload. |

The campaign contains 13 Err programs and three Ok controls. Eleven interrupted Err cases include three secondary faults and three failures following a producer transfer. Two clean Err cases transfer successfully. Two Ok controls finish and one interrupts an ordinary return. The checks distinguish explicit cancellation from eventual heap reclamation.

## Remaining limits

The legacy TAC checker returned Unsupported (MIR001) on innerPanic, innerLate and innerDouble. Its exceptional branch excludes traces containing an earlier return transfer. The driver records that exact outcome separately and requires semantic correspondence and DLC audit success plus concrete transfer checks. The other 13 cases passed TAC. No unsupported case is counted as a TAC pass. The legacy checker remains unchanged.

The model assumes a fixed cleanup plan and one caller with a pending defer. It does not cover arbitrary cleanup side effects or establish general Rust refinement, managed alias provenance, immediate memory erasure or GC completeness. The fixtures use Result[Int,Int]. No requirement is closed or promoted. GC and feature freezes remain active. Independent review is pending and production approval is BLOCKED.

## Reproduction and evidence

The initial replay, 131 targeted Rust tests and fresh technical Full Gate v2 ran at 5ac63e5a93b282090e894d56a34bafa9722e30de. All 58 historical checks, 853 candidate source hashes, five modes of 785 tests, 298 functional checks and 169 extended Lean records passed. Release producer exit 1 and atomic exit 2 were validated by CTR Fix1 under the blocked approval protocol. G4 was rechecked after the final dedicated proof additions at e51b1dd99433a8f7f60cabda5bf7bb8d73772ed9. The dedicated replay is separate from the G4 driver.

The 16 ordinary return, 12 cleanup, 15 arithmetic fault and 18 normal program regressions retained matching observations against the prior packet. The new runner rejected nine altered Lean certificates and the offline checker rejected twelve corrupted observation sequences. The initial 29-record replay is archived in verified and the final 30-record replay in final. Both use the same raw observations.

Use the pinned toolchains from the project root and a fresh temporary directory in tmp.

~~~bash
python3 -B scripts/p2_result.py "$tmp/final"
python3 -B scripts/p2_result_controls.py "$tmp/final"
cargo test --locked --offline --lib --test cpr2972571 --test ilc2972573 --test mir_cleanup --test ctr2972565 --test tcr2972575 --test elc2972568
python3 -B scripts/p2_return.py "$tmp/return"
python3 -B scripts/p2_cleanup.py "$tmp/cleanup"
python3 -B scripts/p2_errors.py "$tmp/errors"
python3 -B scripts/p2_steps.py "$tmp/normal" --increment 41 --increment 65535
sha256sum -c evidence/full-gate-v2/p2-e51b1dd/SHA256SUMS
python3 -m zipfile -e evidence/full-gate-v2/p2-e51b1dd/replay.zip "$tmp/extracted"
python3 -B scripts/verify_gate.py "$tmp/extracted/g4" 2f62b84e26fdd677e7b7f475dc2441c77f9ea27a236d73c3e20a293b7799dd36
lean "$tmp/extracted/final/Result.lean"
~~~
