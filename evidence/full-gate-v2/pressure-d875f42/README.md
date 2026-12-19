# Pressure collection, temporary roots and capacity rollback

AI++ 0.1.29.7.2.5.119-Fix1. Branch `formal/pressure-rollback` from cea40a9. The technical targets are PO-01, PO-02 and GAP-11. GC behavior, language semantics, accepted formal sources and prior evidence remain unchanged.

## What the checker caught

The original successful path of prc_check accepted an allocation attempt with a forged final byte count after a pressure retry. The new regression first failed on this substitution. The existing failure auditor already checks the attempt ledger. Commit d875f42 also requires the host attempt ledger and the ownership sequence on successful paths and rejects spurious rollback or failure fields. This changes diagnostic coverage and verification budget consumption. It does not change allocation limits, the collector or retry behavior.

## Execution and abstraction

Run `python3 -B scripts/p2_pressure.py OUT` at the repository root with the pinned toolchains and a fresh output path. The driver checks the MIR digest, copies src and Cargo inputs to temporary storage and appends only a test module to the copied mir.rs. The probe uses existing thread-local FrsLimits and calls verify, run_exceptional_trace and prc_check. The calibration run records charges under the normal test defaults. The bounded run uses the same program under controlled limits. Object header sizes, handle sizes, reserved edge capacities and payload bytes are host observations. The Lean replay independently computes every charge and checks it against calibration. Layout agreement is conditional on the input ABI.

Every fixture allocates a string and nested lists with two edges to the same child at each level. Depths 1, 2 and 4 each run eight modes. The final allocation holds two temporary references to the top list. The event root set is normalized, and the temporary vector retains order and duplicates. In these MIR executions a frame root also protects the referenced operand. Six additional allocator tests call ManagedHeap::alloc with an empty frame scan. In those tests the duplicated temporary handle is the sole root. At each depth the old graph survives, and a retry succeeds exactly when an unrelated garbage object is reclaimed. The isolated tests directly exercise the production allocator method under test limits, outside the MIR dispatcher. The graph theorem applies to every path from a protected temporary root under the certificate hypotheses.

| Mode | Setup | Result |
| --- | --- | --- |
| 0 | Empty destination, object limit reached | Object limit rejection |
| 1 | Empty destination, one byte short | Byte limit rejection |
| 2 | Empty destination, both limits exceeded | Combined rejection |
| 3 | Old destination pruned, still one byte short | Byte limit rejection, old reference absent |
| 4 | Cleanup keeps old destination live | Combined rejection, old reference retained |
| 5 | Both limits trigger collection | Commit at exact byte and object limits |
| 6 | Byte pressure only | Commit at exact byte limit |
| 7 | Object pressure only | Commit at exact object limit |

The failure boundary is after collection. A capacity rejection emits no handle or committed allocation. Its final bytes equal the post-collection bytes. Rollback reports the prior slot and the slot remaining after permitted pruning. A dead reference is never recreated. During cleanup the prior destination remains protected. The attempt ownership sequence is Created, Protected and then Aborted or Committed. Committed values must also be transferred to the destination.

## Proof scope

P2Pressure.lean extends P2Overwrite.lean and P2Graph.lean. Seven new general theorems establish the precise capacity boundary, retry decision, failure atomicity, byte balance, protection of reachable descendants, agreement with checked host arithmetic and monotonicity under reclamation. The arithmetic proof assumes nonnegative sizes and a byte budget bounded by the host maximum. The retry model covers valid capacity requests. It excludes unrelated allocator or OS errors. The graph proof requires inclusion of temporary roots and an exact closure certificate. The fixture checks that those hypotheses hold for each recorded graph. Allocation ordinals represent opaque handles. A zero rollback slot code means absent, and a positive code is one plus the allocation ordinal.

The replay checks six statements per case covering charge calculations, fixture layout, pressure trigger, exact survivor membership, temporary reachability and the complete observed outcome. The 180 axiom-free entries consist of 17 reused model proofs, seven new general results, 144 MIR replay results and 12 isolated allocator results. Every MIR case checks exact budget exhaustion and rejects a budget one unit smaller. Rust controls mutate the protection event, temporary vector, survivor list, final bytes and rollback record. Lean controls alter layout, temporary roots, roots, failure classification, disposition, pruning, cleanup retention, rollback and charging. Deliberately invalid control files are excluded from the positive proof inventory. This is bounded implementation correspondence and does not certify all Rust heaps.

## Verification record

Full Gate v2 passed at d875f42. Technical exit 0, release exit 1, atomic exit 2 and CTR exit 0. The gate checked 855 source hashes, 58 historical checks, 790 Rust tests per mode in five modes, 148 public and 169 extended axiom records, 4202 production cases and 4458 historical cases. The supplementary proof driver at 5deb866 passed separately. Six gate controls and packet verification passed on that commit.

The archive includes the original failing substitution log, the corrected fixture run and the final proof replay. The initial mutation test reproduced the problem against cea40a9 before the ledger fix. Run python3 -B scripts/verify_gate.py EXTRACTED/g4 832163df009d2796aa52d60ca992dbe10f3da9598cdd45916f0d0e1a54e1f084. Run lean EXTRACTED/final/Pressure.lean and compare stdout with EXTRACTED/final/axioms.txt. The ten intentionally invalid Lean files are negative controls. The Lean diagnostics in final.log for these rejected files include recovery terms. The positive inventory requires exactly 180 axiom-free records. No failed control file contributes a proof.

GC and feature freezes remain active. Ten production blockers remain open. No normative promotion, GAP, proof obligation or production blocker closure. Production approval remains BLOCKED pending final independent acceptance and owner approval.
