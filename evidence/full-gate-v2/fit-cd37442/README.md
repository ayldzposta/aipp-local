# Periodic reclamation at the exact byte limit during unwind

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/unwind-exact-fit` from d332051. Verification commit cd374425df7c3258521e23c1a8f1505603debe57. Targets PO-01, PO-02, PO-09 and GAP-11. Only verification scripts changed.

## Theorem and measured boundary

The Lean theorem exactFitSafe in scripts/P2Fit.lean assumes a valid scan with rooted pending wrappers, room for one more object and an exact byte fit after periodic collection. For any unused second ledger, compose records only the periodic phase, issues a handle, charges the exact limit and returns no rollback. Every object reachable from a waiting wrapper belongs to the survivor set. The theorem uses fitsExactly, periodicOnly and outerReachable. It assumes accurate root and charge inputs. Universal Rust correspondence remains open.

For each pair the same verified MIR runs twice under the same object limit. On dispatch 256 the unwinding fallback allocates a 64-element integer list after the innermost frame has popped. Before the sweep both limits would block the request. Survivor ordinals and host charges determine the remaining bytes. At equality, allocation commits directly. With one byte less, the combined scan and rollback checks apply. The driver compares periodic roots, edge multiplicity, survivors, charges, wrapper identities and diagnostic paths. Lean checks that the original pending errors and normal return wrappers match the reconstructed exit prefix and that the full fallback output matches the interruption model.

| Live bytes | Request | Exact limit | Short limit |
| --- | --- | --- | --- |
| 691 | 2144 | 2835 | 2834 |
| 1051 | 2144 | 3195 | 3194 |
| 920 | 2144 | 3064 | 3063 |

## Implementation correspondence

Run `python3 -B scripts/p2_fit.py OUT/fit` under Rust 1.75.0 and Lean 4.19.0 with a fresh path. The driver checks the production MIR digest and instruments only disposable copies. The first build checks the trace. The second reads actual suspended slots, Err wrappers, text and exit reasons after each scan. The next trace step must carry the same pending vector and the new local list handle. Ownership progresses through Created, Committed and Transferred to the local slot. No caller receives a pending value. The original panic or division by zero remains unhandled after successful allocation. The one-byte-short trace ends at RUN004.

An initial negative probe found that tac_check_history alone accepts a forged post-allocation byte count. The suite checks this field with audit_runtime_attempts and checks ownership with audit_tokens in addition to TAC. Other corruptions include a fabricated second scan, a missing periodic scan, discarded pending exits, false rollback and premature return transfer. This verification harness leaves the production checkers unchanged. The one-byte-short controls use prc_check. Invalid Lean controls are excluded from the positive inventory.

## Verification record

Both builds passed eight exact-fit executions and eight one-byte-short controls. Each exact-fit run reclaimed 485 or 616 bytes, issued one fresh handle and preserved its waiting outer entries (12 total across the eight successes). The observer checked 24 scans across both paths. Per build the checks rejected 56 altered success histories and 96 altered failure histories. Lean checked 87 axiom-free records for this paired suite. Six invalid controls failed as expected. Eight earlier suites matched 334 primary observation rows and 32 additional pair rows, generated proofs and inventories from combined-31b8f1d.

Technical G4 passed with 790 tests per mode across five modes, 855 source hashes, 58 historical checks, 148 public and 169 extended entries, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No normative promotion or GAP, PO or blocker closure. Independent acceptance remains pending. GC and feature freezes remain active.

Extract replay.zip and run python3 -B scripts/verify_gate.py EXTRACTED/g4 c843b2bbbb8cc5ce47c08c4ea7de1862c23571a016a212b1dc28679d0ef15d4f. Run lean EXTRACTED/fit/Fit.lean and compare stdout with EXTRACTED/fit/axioms.txt. Run python3 EXTRACTED/compare.py from the repository root to repeat the archive and boundary comparisons.
