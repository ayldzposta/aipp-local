# AI++ final roadmap

## Accepted starting point

- Baseline `0.1.29.7.2.5.119-Fix1`, root commit `9bec66887555cf2b536c910904c1181c0298b27e`.
- PRP Phases A and B ACCEPTED_SCOPED. The migration and Full Gate evidence verify 852/852 source entries, 15/15 Phase A bindings, 303/303 evidence entries, 148 public and 169 extended axiom-free records, 4,202 production cases and 4,458 historical cases.
- Local migration and .120 FCA received independent scoped acceptance. The owner's conditional authorization opened P1, and the P1 technical dossier received scoped technical acceptance. Independent acceptance is deferred to P9 under the [owner decision](docs/FULL_GATE_V2_DECISION.md).
- GC Freeze and Feature Freeze ACTIVE. Production approval BLOCKED, with 12 GAPs, 12 production POs and 10 blockers open.

[Independent migration decision](evidence/fca-29725120/independent-migration-review.md) · [FCA assessment](docs/FCA29725120.md)

## Engineering work packages

[P2 technical evidence](evidence/full-gate-v2/p2-b0033cf/README.md) covers structural admission and bounded frame observations. Production correspondence and final independent acceptance remain open.
[Bounded Lean replay](evidence/full-gate-v2/p2-a4a43d4/README.md) checks normal scalar and Unit transitions. General simulation and exceptional coverage remain open.
[Automatic MIR projection](evidence/full-gate-v2/p2-b7ac36e/README.md) removes manual Lean program transcription for the supported scalar subset. Projection correctness for arbitrary verified MIR remains open.
[Generated scenarios](evidence/full-gate-v2/p2-7c9fac3/README.md) extend bounded normal replay to repeated calls, silent branches and multi-digit output up to the i64 maximum.
[Scalar arithmetic faults](evidence/full-gate-v2/p2-0c52227/README.md) cover unhandled RUN002 without cleanup. Registered cleanup, secondary faults and general refinement remain open.
[Registered cleanup and double faults](evidence/full-gate-v2/p2-e577268/README.md) cover bounded unwind, abort and file-handle release. Normal-return interruption and general production refinement remain open.
[Interrupted return](evidence/full-gate-v2/p2-662b1a5/README.md) covers saved scalar and managed list values, preserved caller destinations and secondary faults. Managed alias provenance and universal refinement remain open.
[Interrupted Result propagation](evidence/full-gate-v2/p2-e51b1dd/README.md) covers Err cancellation and Ok controls. [TAC prior transfers](evidence/full-gate-v2/tac-4fe6fcf/README.md) now cover completed writes into independently empty destinations before interruption. [Overwrite and pruning](evidence/full-gate-v2/overwrite-0ab2642/README.md) covers slot histories and direct aliases for leaf objects. [Exact-history TAC and graph closure](evidence/full-gate-v2/graph-fe014a3/README.md) now cover exceptional overwrites and certified reachability with nested list replay. [Pressure collection and capacity rollback](evidence/full-gate-v2/pressure-d875f42/README.md) cover temporary roots, retry decisions and the post-collection destination. [Same-instruction GC composition](evidence/full-gate-v2/dual-32751a6/README.md) covers stable root sets at fixed periodic boundaries. [Suspended callers and pending returns](evidence/full-gate-v2/frames-c17cffc/README.md) cover up to four simultaneous saved returns. [Mixed exit replay](evidence/full-gate-v2/mixed-2b2bce1/README.md) covers simultaneous normal Err returns and question-mark propagation. [Mixed cleanup interruption](evidence/full-gate-v2/interrupt-5118306/README.md) covers single and double faults after successful list allocation. [Repeated unwind GC](evidence/full-gate-v2/unwind-cf4171f/README.md) covers periodic collections and successful pressure retries with outer exits still pending. [Failed unwind retries](evidence/full-gate-v2/retry-37719fa/README.md) cover capacity rollback and preserved outer exits through RUN004. [Combined unwind scans](evidence/full-gate-v2/combined-31b8f1d/README.md) cover periodic GC, pressure GC and failed allocation rollback in one dispatch. [Exact-fit unwind allocation](evidence/full-gate-v2/fit-cd37442/README.md) covers periodic-only success and paired failures one byte below capacity. [Joint TAC and resource verification](evidence/full-gate-v2/joint-96a41e5/README.md) covers earlier successful allocation histories under one budget. [Independent MIR cost reconstruction](evidence/full-gate-v2/cost-ad451b2/README.md) covers Text, List and Wrap in completed allocation histories. [Capacity failure cost replay](evidence/full-gate-v2/failure-cost-a45beee/README.md) extends independent costs through predicted periodic and pressure GC, failed retries and rollback. [Coordinated allocation balances across GC](evidence/full-gate-v2/gc-balance-6125335/README.md) covers one changed request and its downstream balances through survival, reclamation and rollback. [Offsetting MIR charges](evidence/full-gate-v2/gc-offsets-da771c5/README.md) identifies two compensating edits and the first GC retaining exactly one object. Multiple simultaneous offsets and universal production correspondence remain open.

Effort is in engineer-weeks. Estimates cover the currently identified R1 closure work and assume access to Lean and Rust expertise plus independent reviewers. They reflect the complexity of the gaps, the scope of existing bounded evidence and verification effort. Owner-approved changes in R1 applicability, tooling work or backend scope require re-estimation. [GAP register](requirements/GAP_CLOSURE.md) · [PO register](requirements/PRODUCTION_PO_CLOSURE.md) · [Blocker register](requirements/PRODUCTION_BLOCKERS.md)

| Package | Scope and exit criteria | Dependencies | Effort estimate |
|---|---|---|---:|
| P1 Release applicability, API and ADR review | Produce owner-approved R1 clause allocation with reviewed positive, negative and boundary oracles. Deliver technical disposition for RC-01, SCOPE-CON, QG-10/11/15 and R1-SCOPE, and approve proof, safety and performance scope. Leave production closure to complete evidence and attestations. | Independent FCA review and owner approval | 2–4 |
| P2 Production transition relation and edges | Bind Rust verified MIR, state projection and observed labels to a checked relation under PO-01/02 and GAP-11. Cover initial, per-step and terminal cases and proof of sufficient exceptional edges. Use a small bounded slice as a feasibility checkpoint before expanding to the approved profile. | P1 scope and theorem claims | 5–9 |
| P3 Roots and reachability | Bind production mode selection, safepoint root classes and graph marking/sweep for both approved backends under GAP-08/11 and PO-03/04. Check both fallback triggers and reachability witnesses. | P2 simulation and edge model | 3–6 |
| P4 Cleanup and progress | Prove fresh registrations, at-most-once dispatch, terminal identity, LIFO and conditional progress under GAP-04/05/11 and PO-05/06/07/08/12. Validate double panic, arbitrary supported nesting, and distinct terminal outcomes. | P2 edge model. P3 coupling reviewed for final ECF. | 5–9 |
| P5 Resource conservation and rollback | Approve logical charge and ABI boundary and prove checked allocation conservation and failed-allocation atomicity under GAP-06/07/12 and PO-10/11. Supply cross-backend and selected cross-ABI controls. | P1 contract decision, P2 relation, P3 graph/collection effects | 4–8 |
| P6 Exact transfers and independent adversarial coverage | Prove payload and previous/new destination authenticity under GAP-01/02/03/09/10 and PO-09. Integrate aliases, recursion, interrupted transfer and rejection cases. Require authentic and isolated negative controls. ECF technical readiness requires this evidence. | P2 transition relation and P5 failure boundary. Fixture design can start with P2. | 3–6 |
| P7 Security and static analysis budgets | Establish R1 applicability and fail-closed controls for VAL-05 and bound memory/work for RSS-13. Produce pinned independent adversarial security evidence on actual paths. | P1 scope. Budget and threat review can run alongside P2. | 4–8 |
| P8 Prospective performance | Ratify measurable gate and registry binding. Calibrate and reproduce approved candidate/reference benchmarks, including required Loop MIR and platform scope, and retain raw results. | P1 calibration scope. Final measurements follow P3/P4/P6/P5/P7 stabilization. | 2–5 |
| P9 Integrated verification and acceptance | Complete FR-035-A/B and the rest of the approved profile requirements, run Full Gate and independently verify all proof manifests and source bindings. Obtain exact required technical, QA, security, owner and release signatures. | P1–P8 evidence complete | 2–4 |

The owner authorized technical work on existing GAPs, POs and blockers. Full Gate v2 is active on `verification/full-gate-v2`. P2 can proceed on defined inputs while unresolved profile decisions stay open. [Current checkpoint](PROJECT_NOW.MD) · [Independent FCA review](evidence/p1-start/INDEPENDENT_FCA_REVIEW.md) · [P1 technical review](evidence/p1-independent-review/DECISION.md) P2 is the critical technical feasibility checkpoint. A failure to bind real executor transitions is reported before more model-only work is commissioned.

## Dependency graph

```mermaid
flowchart TD
    FCA["Independent FCA review and owner approval"] --> P1["P1 R1 scope, API, ADR and oracles"]
    P1 --> P2["P2 Rust transition refinement and edges"]
    P1 --> P7["P7 Security and static budgets"]
    P2 --> P3["P3 Roots and reachability"]
    P2 --> P4["P4 Cleanup and conditional progress"]
    P2 --> P6["P6 Exact transfer and adversarial coverage"]
    P3 --> P5["P5 Conservation and failed allocation"]
    P5 --> P6
    P3 --> P8["P8 Prospective performance"]
    P4 --> P8
    P6 --> P8
    P5 --> P8
    P7 --> P8
    P8 --> P9["P9 Full Gate and independent acceptance"]
```

The preliminary critical chain is P1 → P2 → P3 → P5 → P6 → P8 → P9. ECF technical readiness requires the P2 through P6 results as a coherent proof chain, including exact transfers under PO-09. The final gate also depends on P7 and P8 acceptance. The graph represents proposed engineering sequencing. [Independent FCA clarification](evidence/p1-start/INDEPENDENT_FCA_REVIEW.md)

## Accelerated schedule and completion estimate

1. **Complete P1 review.** Prepare evidence for final signed review and resolve the remaining scope and oracle decisions. The original 2–4 engineer-week estimate describes the package effort. Preserve both freezes until specifically approved otherwise.
2. **Prove the first production slice.** P2 requires an estimated 5–9 engineer-weeks after P1. Reuse accepted proofs where the inputs and assumptions match. In parallel, P7 can review and exercise the actual R1 security controls, and P8 can design and calibrate its measurement lane once applicability and measurement criteria are approved.
3. **Close the dependent proof lanes.** P3 and P4 can progress in parallel after the transition relation stabilizes. Sequence P5 after root/collection effects and finish P6 after its failure contract. Use separate worktrees and follow each proof addition with targeted checks.
4. **Freeze a candidate and verify it.** Run approved prospective P8 measurements on the pinned candidate. P9 runs G4 and prepares G5 evidence and signed review. Apply exact source and evidence bindings to the approved release scope.

The identified workload totals **30–59 engineer-weeks**. With two available engineers, aligned review capacity and limited overlap on the critical chain, the preliminary 21–42 working-week chain yields a planning window of about **25–51 working weeks** with a 20% reserve. These are order-of-magnitude planning estimates. They exclude any new R1 scope uncovered by P1 and future-profile features. Delivery dates depend on approved scope, staff availability, proof feasibility and independent review scheduling. The current verified production closure is **0/12 GAPs, 0/12 POs and 0/10 blockers closed**. [Measured completion](docs/FCA29725120.md#measured-completion)

## Acceptance boundaries

Individual packages need exact scoped proof statements, supported runtime mappings, applicable positive/negative/boundary checks, source and evidence manifests. Independent acceptance is required at P9. Run the mandatory Full Gate against the source identity being accepted at implementation boundaries. The production gate authorizes release only with approved mandatory requirements, closed blockers and bound independent approvals. [R1 checklist](docs/R1_APPROVAL_CHECKLIST.md) · [Atomic gate](conformance/atomic_gate.py)
