# MIR allocation costs through capacity failure and rollback

AI++ 0.1.29.7.2.5.119-Fix1. Branch `verification/failure-cost` from 8d44ed6. Implementation bb19d88ae5f3ae721d74aa44cd6403b845aee5e4. Targets PO-01, PO-02, PO-09 and GAP-11. Only verification scripts changed. No production code, accepted Lean sources or historical evidence changed.

## Decision and scope

The previous successful-history check requires a terminal record. A RUN004 capacity trace stops at the rejected instruction. The existing PRC checker already predicts capacity failure, checks requests, verifies rollback and binds concrete identities. The new `p2_joint::failure::check` composes independent host charge reconstruction for every request through that cut with PRC. The check uses the same pinned runtime layout and active limits, one budget capped at 20 million units and no new runtime hooks. A regular terminal history cannot stand in for a capacity cut.

The implementation in scripts/p2_failure_cost.rs obtains the rejection point and collection schedule from predict_collection_history using MIR and layout alone. It executes the independent interpreter through that instruction, including its prospective object, with liveness pruning based on predicted collections and suspended callers. It reuses the Text, List and Wrap host charge calculation from scripts/p2_cost.rs. Neither request metadata nor observed byte counters supply the calculated charge.

A logical ledger applies predicted survivors by allocation ordinal. Periodic GC precedes the attempt's before counter. If the reconstructed request exceeds current capacity the pressure scan must occur. The ledger then evaluates capacity again. Earlier successful retries commit exactly once. The last request must still exceed capacity, match the predicted cause and issue no object or resource event. Its after counter equals the post-pressure ledger, excluding its requested charge. The rollback destination comes from MIR. The prior is captured after any periodic pruning and before the last pressure scan. Dead managed slots may be cleared by that scan. Suspended or unwinding frames retain their values. The final PRC pass authenticates concrete handles, graph and root identity, output, ownership and the rejection cause. The two checks share the existing predictor and interpreter, so this is not an independent implementation of PRC.

## Tests

The list matrix includes object, byte and combined limits, ordinary and suspended frames, earlier cleanup interruption, active unwind, periodic and pressure scans in one dispatch, and the one-byte-short controls. Five additional traces cover a first-instruction UTF-8 text rejection, three managed Some wrapper failures and a successful pressure retry followed by a later text rejection. The latter case ensures that an old slot cleared by the first collection is not restored.

Every failing trace is tested with a larger rejected payload, larger edge capacity, a falsely charged failure, inconsistent post-collection bytes, a false destination, missing pressure GC, altered pre-attempt bytes and matching fabricated before/after rollback values. A ninth control edits the preceding committed request, charge and resulting total whenever one exists. Each control must fail with the reconstruction mismatch. The larger rejected payload is also required to pass the isolated arithmetic ledger with unchanged final bytes. This distinguishes the new check from a byte-counter comparison. It does not imply that PRC alone accepted the forgery.

REJECT_COST rows list dispatch count, prior commits, bytes before the rejected attempt, retained bytes, prospective charge, cause, consumed budget, periodic scans and pressure scans. Primary runs only are counted. The paired fit suite intentionally repeats eight combined failures. Totals describe executions, not unique programs. The six isolated heap tests lack MIR histories and keep their own checks. Claims are limited to bounded MIR correspondence for the supported instruction subset and host ABI. No universal Rust proof or new mathematical theorem is claimed.

## Budget regression and correction

The first technical G4 at bb19d88 passed, but the supplemental retry suite failed on its exact budget. The PRC projection enumerates a hash set of candidate states and stops at the first matching final allocation failure. On the same trace reconstruction used 48084 units, while the PRC pass used 132042 or 132047 depending on candidate order. See diagnostics for the original failure and a diagnostic replay. Each debug cost row lists the initial joint cost, a separate reconstruction, a separate PRC pass and another joint run.

Commit a45beee78afcc8c7e224128e1a3af9a087dc6ab5 adds a verification-only observer to the disposable copy of the pinned exceptional machine. It preserves the PRC traversal and result. The new joint checker accounts for each unvisited final candidate header at one unit plus frame depth. It fails closed if the observer is missing or the sum overflows. The exact and one-unit-short assertions remain active for traces below 128 steps. Three extra runs of the retry fixture produced identical REJECT_COST rows for all 32 histories. These diagnostic runs are excluded from the coverage counts. The original production PRC budget remains order-sensitive at this boundary.

## Technical gate

Full Gate v2 passed at a45beee with 790 tests per mode across five modes, 298 functional checks, 855 source hashes, 58 historical checks, 148 public and 169 extended axiom-free records, 4202 production and 4458 historical replays. Six gate controls passed. Release exit 1, atomic exit 2 and CTR exit 0 preserve production BLOCKED. Ten blockers remain open. No GAP, PO or blocker closure or normative promotion. Independent acceptance remains pending. GC and feature freezes remain active.

Use Rust 1.75.0 and Lean 4.19.0 (6caaee842e94) on Linux. Run `python3 -B -u scripts/full_gate.py ARCHIVE OUT/g4` with the protected aiplus-evidence-29725119.zip (SHA-256 ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a). Run `GATE_PACKET=OUT/g4 python3 -B scripts/test_full_gate.py -v`. The supplemental suites run separately via `python3 -B scripts/p2_NAME.py OUT/NAME` for joint, pressure, dual, frames, mixed, interrupt, unwind, retry, combined and fit using fresh output directories. See status.log for the actual commands and exits.

To check the stored packet from the repository root, extract replay.zip and run `python3 -B scripts/verify_gate.py EXTRACTED/g4 13f80241a6b605320e7d6a3b46d1885ad45d04c7a1ac69282f000c7b51f88930`. Run `python3 -B EXTRACTED/compare.py` to repeat the archive comparisons and coverage counts. Keep the cost-ad451b2 evidence at its checked-in path. The suite logs contain intentional negative elaboration controls. Positive axiom inventories are recorded separately.

## Rejected allocation replay

The seven failure suites recorded 164 capacity failures, including eight paired repeats. The byte limit alone caused 74 failures, the object limit alone caused 41 and both limits caused 49. The checker reconstructed 1223 earlier commits, 148 periodic and 165 pressure collections. The pressure scans at rejection reclaimed 4692 bytes in total. The rejected requests would have cost 86616 bytes in aggregate. None was charged. All 1475 mutations were rejected. The 52 shorter traces also passed exact budget and one-unit-short checks.

The proof suites retain their established claims. No new Lean proof is inferred for the cost calculation. The extra Text and Some controls exercise the Rust correspondence check. Next, test coordinated edits of a prior committed request and all subsequent balances across collections, including both survival and reclamation of that object.

## Acceptance report

| Item | Result |
|---|---|
| Project and baseline | AI++ 0.1.29.7.2.5.119-Fix1, accepted baseline commit 9bec66887555cf2b536c910904c1181c0298b27e |
| Work package | Independent MIR allocation costs through capacity failure, verification/failure-cost from 8d44ed683df70100690b39e9bd012043e1abc7f0 |
| Verified commit | a45beee78afcc8c7e224128e1a3af9a087dc6ab5 |
| Targets | GAP-11, PO-01, PO-02, PO-09. No direct blocker closure claimed |
| Modified | scripts/p2_cost.rs, p2_dual.rs, p2_frames.rs, p2_joint.rs, p2_mixed.rs, p2_pressure.py, p2_pressure.rs, p2_retry.rs. Checkpoints in FINAL_ROADMAP.md and PROJECT_NOW.MD |
| Added | scripts/p2_failure_cost.rs and evidence/full-gate-v2/failure-cost-a45beee/ |
| Deleted | None |
| Source integrity | PASS, 855 source hashes, unchanged protected files |
| Targeted and module verification | PASS after correction, all seven failure suites |
| Integration | PASS, ten supplemental suites including the seven above. The previous 201 histories and 1386 committed allocations still passed, including 1608 negative controls and a separate 43 coordinated edits |
| Formal replay | PASS, 27 comparisons across nine suites covering generated Lean, exact axiom inventories and legacy observation rows. 1708 axiom-free inventory rows including repeated entries |
| Technical Full Gate | PASS, public 148, extended 169, historical replay 4458, production replay 4202 |
| Adversarial tests | PASS, 1475 failure-path edits |
| Evidence integrity | PASS, G4 verification and six controls. See recheck.log for extracted archive verification and SHA256SUMS for file pins |
| GAP, PO, blocker closures and normative promotions | Zero in each category |
| GC and feature freezes | ACTIVE |
| Production approval | BLOCKED |
| Remaining work | Universal Rust correspondence OPEN, independent acceptance PENDING. See the next test above |

During report preparation a shell expanded example commands against literal placeholder paths. Those paths were absent and the examples failed. The documentation generation was corrected. All six controls and packet verification were repeated successfully with the actual G4 directory.
