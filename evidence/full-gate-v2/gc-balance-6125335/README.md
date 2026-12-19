# Coordinated MIR allocation costs across collections

AI++ 0.1.29.7.2.5.119-Fix1. Work package on `verification/gc-balance` from fc9514d1c91970b7ccf9183d7c0e9fb27b99b3a8. Verified implementation 6125335e89f49549f0b73cd4a02e059bf705086a. Targets GAP-11, PO-01, PO-02 and PO-09.

## What the check establishes

The previous single-step negative control could leave later counters inconsistent. The existing joint verifier already compared earlier requests to independently reconstructed MIR costs. This package tests whether that comparison still detects edits when the request, charge and all affected balances agree. It retains the earlier negative controls.

The disposable verification build runs real MIR traces with unchanged collector behavior. After an unmodified history passes, scripts/p2_gc_balance.rs edits each successful allocation preceding a later collection, one at a time. It changes the payload by one byte or raises the edge capacity by one handle, adjusts the matching observation and charge, then updates the allocation's final byte count. The sign is chosen for the replay limits. No edit can be counted if it changes the recorded pressure decisions, final rejection cause or number of commits.

The handle is followed through every subsequent collection. Before a periodic sweep the edit contributes to any intervening balances. On that dispatch the sweep precedes the allocation's `before` field. A pressure sweep follows `before` and precedes `after_collection`. If the handle survives, the adjustment continues through `after`, including a failed retry with rollback. If the object dies, subsequent balances return to the original values. Neither reachability, handles, ownership events, rollback slots nor the final failed request are fabricated. The trace supplies the survivor lists only to construct the negative controls.

Every edited trace must pass the isolated byte ledger and ownership token audits under the original limits. Those checks validate the entire suffix, including subsequent requests after the target dies. The final total must equal the original total if reclaimed, or the adjusted total if retained. The corresponding joint path must then report the independent MIR cost diagnostic. A budget error, generic rejection, or arithmetic mismatch fails the test. No claim is made that PRC alone accepts the changed histories.

Six additional histories exercise three collections each with four object slots. Object 0 survives all three. Object 1 survives the first and is reclaimed in the second. That sweep occurs under pressure, at a periodic allocation dispatch or on a periodic non-allocating dispatch. There are intervening commits before the last pressure collection. The last allocation either succeeds or fails with RUN004 and rollback. The suite checks the live allocation ordinals at all three scans and the exact number of changed later balance fields.

## Formal scope

The two Lean laws use the established Graph.Pressure.Dual.ledger. For arbitrary natural costs, starting ordinal, allocation prefix and suffix, and survivor list, `editBalance` proves an increase contributes the full delta if the ordinal is live and zero otherwise. Reversing histories covers decreases. `hiddenEdit` proves that after reclamation the final totals agree but the full charge lists still differ for any positive delta. This is a mathematical result about the ledger for a given survivor set. The Rust evidence covers bounded single-request MIR steps on the pinned host layout. It does not prove universal Rust correspondence, either the authenticity of an arbitrary survivor set or all possible simultaneous edits of multiple allocations.

## Reproduction

Use Rust 1.75.0, Lean 4.19.0 (6caaee842e94), Linux and the pinned Cargo lockfile. From a clean checkout run `python3 -B -u scripts/full_gate.py ARCHIVE OUT/g4` with the protected aiplus-evidence-29725119.zip (SHA-256 ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a). Then run `GATE_PACKET=OUT/g4 python3 -B scripts/test_full_gate.py -v`. The ten supplemental suites run via `python3 -B scripts/p2_NAME.py OUT/NAME` with a fresh path for each suite named in status.log. The Rust fixture commands use locked offline Cargo. Observer reruns are excluded from the coverage counts. The fit suite deliberately repeats eight one-byte-short failures. Counts refer to executions and mutations, not distinct programs.

GC_BALANCE columns give the rejection flag, original commit count, coordinated edits, retained, periodic removals, pressure removals, removals after earlier survival, payload decreases, edge capacity increases and changed subsequent balance fields. The delayed removals are a subset of all removals. Each row precedes its JOINT or REJECT_COST record.

An early exploratory build combined incompatible observer fixtures and failed with duplicate check_saved definitions. The supported runners isolate these fixtures. A first induction proof needed an explicit addition rewrite and the opposite orientation of associativity. The diagnostic logs preserve those failures and the subsequent proof check. The negative Lean controls in the regular suites are intentional. Only positive inventory files count towards axiom results.

## Acceptance report

| Item | Recorded result |
|---|---|
| Work package | GC balance verification on 6125335 |
| Modified | scripts/p2_dual.py, scripts/p2_failure_cost.rs, scripts/p2_joint.rs, scripts/p2_pressure.py, scripts/p2_pressure.rs, FINAL_ROADMAP.md and PROJECT_NOW.MD |
| Added | scripts/P2Balance.lean, scripts/p2_gc_balance.rs and evidence/full-gate-v2/gc-balance-6125335/ |
| Deleted | None |
| Source integrity | PASS, 855 protected hashes. No runtime or historical formal changes |
| Technical Full Gate | PASS, 790 Rust tests per configuration in five configurations, 298 functional checks, 58 historical checks and six additional gate controls |
| Public and extended audits | PASS, 148 public and 169 extended axiom-free records |
| Historical and production replays | PASS, 4458 historical and 4202 production cases |
| Release assessment | Release exit 1, atomic exit 2, CTR exit 0. Production BLOCKED |
| GAP, PO, blocker closures and normative promotions | Zero in each category. All ten production blockers remain open |
| GC and feature freezes | ACTIVE |
| Independent acceptance | PENDING |
| Targeted and module checks | PASS, six additional three-collection histories and five malformed coverage controls |
| Integration | PASS, ten supplemental suites. Nine prior generated Lean files, 1708 prior positive axiom rows and the earlier trace projections matched the reference packet. Both additional ledger laws were axiom-free |
| Evidence integrity | PASS, see recheck.log and SHA256SUMS. Six suites also reproduced the same GC_BALANCE records in disposable observer builds |

### Coordinated edits

| Path | Executions | Edits rejected | Retained | Periodic removal | Pressure removal | Changed later fields |
|---|---:|---:|---:|---:|---:|---:|
| Completed allocations including subsequent faults | 140 | 1087 | 857 | 154 | 76 | 14611 |
| Capacity rejection and rollback | 167 | 1247 | 1141 | 66 | 40 | 18493 |
| Total | 307 | 2334 | 1998 | 220 | 116 | 33104 |

Every eligible allocation was edited in a separate trace. The first-instruction failure had no prior successful allocation, so 306 of 307 executions contributed edits. The 116 other commits occurred on or after the final scan with no subsequent scan. Of the 336 edits with unchanged final bytes, 158 targeted objects that survived one or more earlier scans. The 2334 edits comprise 1375 payload decreases, 437 payload increases and 522 edge capacity increases. All passed arithmetic and ownership checks and failed the MIR comparison. The ten suites also exercised 64 additional completed allocation histories outside this GC matrix. Existing controls counted 1632 completed-history and 1502 rejected-history mutations separately.

For archive verification, extract replay.zip and run these commands from the repository root with EXTRACTED replaced by the output directory.

```sh
python3 -B scripts/verify_gate.py EXTRACTED/g4 736afd49643d231e5d86e7d56540369737b28f54edb3b989d9d8f68090a8f3ef
python3 -B EXTRACTED/compare.py
python3 -B EXTRACTED/verify_controls.py
lean EXTRACTED/dual/Balance.lean
sha256sum -c evidence/full-gate-v2/gc-balance-6125335/SHA256SUMS
```

The comparison requires the unchanged failure-cost-a45beee packet in the repository. Universal Rust correspondence remains open. A further test can pair opposite edits on different objects so that their effects cancel before a collection and diverge when only one survives.
