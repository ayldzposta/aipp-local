# Interrupted return and caller destination preservation

AI++ .119-Fix1 candidate on formal/p2-interrupted-return. This technical checkpoint addresses the return path in PO-01, PO-02, PO-09 and GAP-11. Universal production refinement and managed alias provenance remain open. No production code or historical formal source changed.

## Model

ReturnPath.execute starts with an already evaluated return expression, a caller destination and a LIFO list of cleanup actions. Successful cleanup commits the saved value. A fault interrupts the executing return handler and dispatches the remaining handlers under unwind. A secondary fault aborts dispatch, including the caller's pending registration. The projection models one caller with registration zero and one returning function. It records lifecycle events, destination, transfer, disposition and code. Output and diagnostics are checked separately by the driver.

| General Lean theorem | Statement |
|---|---|
| interruptedCancels | Membership of Interrupted in a modeled execution implies the destination is unchanged, no transfer value or event exists and completion is unsuccessful. |
| faultCancels | A cleanup fault anywhere in the action list implies cancellation for any saved value and prior destination. |
| unwindSafe | Neither successful unwind nor abort can commit the pending return. |
| cancelledPayloadIndependent | Changing the saved value alone leaves the modeled cancellation result unchanged for the same actions and initial destination. This statement does not cover arbitrary cleanup side effects. |
| cleanCommit | A fault-free list commits the original saved value, including when cleanup changes its source local. |
| cleanTransfersOnce | Exactly one transfer event occurs on that success path. |

All six theorems are polymorphic in the value type. The final driver requires their exact axiom-free records as well as 16 closed replay equalities and an equality between two cancellation observations. The first two local proof elaborations failed at a conjunction constructor. The corrected proof builds without additional assumptions. The failed diagnostics are retained separately from the final audit.

## Concrete binding

The source harness compares interpreter, PreparedMir::run_general and exceptional trace output and diagnostics. It runs terminal ledger validation and TAC. A saved payload must remain identical while its return continuation is active. No pending payload may appear after interruption. On success the single transfer must carry the saved value and identify the actual source, destination and previous value. There is one call per program.

An isolated source copy observes the destination at dispatch boundaries, call entry, the actual write site, unwinding and abort. It also observes the saved value and remaining continuation count after cancellation. The compiler source in the checkout remains unchanged. Managed handles are execution-local. Their identities are compared within each execution, never by equating raw handle numbers across runs. The generated Lean equalities use the tokens from the observed general run.

Five seeded controls explicitly insert an Int constant 99 into the MIR destination before the call, then verify the modified MIR. The source interpreter provides the output and diagnostic reference. These are deliberately constructed MIR inputs. The other 11 programs use unmodified lowering. In successful cases cleanup rebinds the local to 7 or a fresh list containing 7. The caller receives 42 or the original list containing 42.

The observation concerns cancellation of a transfer and removal of the continuation. It does not establish immediate erasure of slot bytes, heap reclamation, universal alias safety or equivalence of the observation hook for arbitrary programs.

## Results and reproducibility

The targeted replay at 662b1a5317d920611b03420e1bf438f7ef0287f5 checked 16 cases. Thirteen interruptions preserved the existing destination and produced zero transfer events and zero destination writes. Ten ended Unhandled, three Aborted after a secondary fault. Three successful controls each wrote once. Two seeded cancellations with saved integers 17 and 29 produced equal projected results. The runner rejected seven altered Lean certificates, six altered slot observations and both a forged transfer and a stale payload per interrupted program.

The first 14-case replay, 131 Rust tests and regressions ran at 5d47aa0. The prior 12 cleanup, 15 arithmetic fault and 18 normal scenarios matched the saved e577268 packet on their program and observation files. Fresh Full Gate v2 at 5d47aa0 exited 0 with 58 historical checks, 853 source entries, 785 Rust tests per configuration in five configurations, 298 functional checks and 169 extended Lean records. The later proof and probe changes were verified separately and the G4 packet was revalidated. The release producer returned 1 and the atomic evaluator returned 2, with CTR Fix1 exit 0 under the blocked approval protocol. Independent review is pending. All freezes remain active. Production approval is BLOCKED.

Run from the clean worktree with the pinned tools. Use a new temporary directory in tmp. The packet includes raw observations and the generated proofs. The summary script runs with Python assertions enabled.

~~~bash
python3 -B scripts/p2_return.py "$tmp/verified"
cargo test --locked --offline --lib --test cpr2972571 --test ilc2972573 --test mir_cleanup --test ctr2972565 --test tcr2972575 --test elc2972568
python3 -B scripts/p2_cleanup.py "$tmp/cleanup"
python3 -B scripts/p2_errors.py "$tmp/errors"
python3 -B scripts/p2_steps.py "$tmp/normal" --increment 41 --increment 65535
python3 -B scripts/p2_observe.py
sha256sum -c evidence/full-gate-v2/p2-662b1a5/SHA256SUMS
python3 -m zipfile -e evidence/full-gate-v2/p2-662b1a5/replay.zip "$tmp/extracted"
python3 -B scripts/verify_gate.py "$tmp/extracted/g4" 67d880a9672a20aba16c9f25d3e5369c0bbbe435de63f590dba5ad906a647e6b
lean "$tmp/extracted/verified/Return.lean"
~~~
