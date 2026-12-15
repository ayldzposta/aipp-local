# P1 R1 applicability, API and architecture review

**Status IN PROGRESS.** P1 opened on the independent FCA decision and conditional owner authorization. This entry records an initial technical triage. Decisions below require review before any normative release allocation, API or semantics change. [Independent FCA acceptance](../evidence/p1-start/INDEPENDENT_FCA_REVIEW.md) · [Owner authorization](../evidence/p1-owner-approval/APPROVAL.md)

## R1 applicability

| Decision | Bound finding | Review priority and required output |
|---|---|---|
| RC-01 | Primitive Decimal in R1 and extended std.decimal in R8 have owner approval. Technical decision remains pending. FR-032-A/B are BLOCKED. | Reconcile SRS §§35.2, 47 and 49 with the RTM and NUM-001-01 through -04. For FR-032-A the archived mapping lacks passing negative and boundary groups. Prepare clause-to-oracle alignment for technical, QA and security review. |
| SCOPE-CON | Single-thread R1 and worker/message passing in R8 have owner approval. NFR-018-R1-A/B are evidence-ready and PARTIAL. | Review approved reject boundaries and applicability of CON-001-01/02. Confirm the actual source and runtime lanes for R1 and the scope attestations necessary for technical closure. |
| R1-SCOPE | The index has 50 R1 candidates and 20 cross-profile review items. The other 380 rows are proposed future or R8 scope. AIR-005-A has no observations in the bound gate. | Resolve which SRS clauses apply to R1 and disposition any unallocated obligation. Review AIR-005-A explicitly with RC-01 and SCOPE-CON before accepting the release profile. |
| QG-15 | FR-001-A and FR-015-A remain PARTIAL. The gate has zero independently approved criteria. | Start with parser/name-resolution oracle review and exact observables. Enumerate mandatory clauses missing from the projection and review applicable positive, negative and boundary groups. |

[Recorded owner scope decisions](../conformance/SCOPE_DECISIONS.json) · [Normative candidate SRS](../conformance/baseline/REQ_v1.0.0-rc.1.md) · [Bound traceability export](../requirements/NORMATIVE_TRACEABILITY.csv) · [Gate implementation](../conformance/atomic_gate.py)

## API triage for QG-10

The four linked API drafts are PARTIAL. The missing groups below are derived from the bound FCA export and correspond to required groups under the current coverage policy. Candidate observations are review inputs.

| Criterion | Draft contract and mapped passing fixture | Missing groups | Contract and oracle to review |
|---|---|---|---|
| LIB-001 | `print(String) -> Unit`, `frc_hello` | Negative, boundary | Determine the allowed argument type, exact stdout including trailing newline, invalid argument diagnostic and observed empty-string behavior. Compare the accepted signature with actual runtime and MIR lowering. |
| LIB-006 | `length[T](List[T]) -> Int`, `frc_empty` | Negative | Confirm allowed generic input and element types. Review an invalid-input oracle and confirm that the required empty-list boundary is distinct from positive coverage as applicable. |
| LIB-007 | `byte_length(String) -> Int`, `frc_utf8` | Negative, boundary | Review an invalid-input oracle and empty and mixed-width text boundaries with UTF-8 byte counts. Distinguish `byte_length` from character-count `len`. |
| LIB-008 | `abs(Int) -> Int`, `v22_math_abs` | Negative, boundary | Review non-Int rejection, zero, ordinary signed inputs and the integer minimum. MIR uses checked absolute value with overflow diagnostic `RUN002`. Bind the approved result or diagnostic to both available product execution paths. |

[API drafts](../conformance/STANDARD_LIBRARY.md) · [MIR operation paths](../src/mir.rs#L267) · [Coverage policy](../conformance/COVERAGE_POLICY.json) · [Criterion mappings](../conformance/CRITERION_LINKS.json)

## Architecture decision queue for QG-11

The SRS calls for individual accept, reject or defer records with rationale, alternatives, evidence and risk owner. Group the review dependencies as follows while retaining individual decisions.

| Review order | ADR | Subject | Required first review input |
|---|---|---|---|
| 1 | ADR-009 | Release profiles | R1 clause allocation including Decimal, worker scope and AIR-005-A. |
| 2 | ADR-001 / ADR-002 / ADR-003 | Collector, type strategy and cleanup | Approved model boundaries, POC-GC-01, POC-TYP-01 and CT-ERR-01 evidence. ECF depends on P2 through P6. |
| 3 | ADR-005 / ADR-006 | Safe subset and contract analysis | Approved unsafe/FFI boundary, CT-SAFE-01 and CT-CTR-01, actual proof and analysis assumptions. |
| 4 | ADR-004 / ADR-007 / ADR-008 | Locked builds, offline fallback, provider capabilities and budgets | Reproducibility, input and policy boundaries, exact offline and denial oracles. |
| 5 | ADR-010 / ADR-011 / ADR-012 | Package resolution and compatibility, benchmarking, concurrency isolation | Approved scope and current SRS decision text, resolver and performance protocols, thread and managed-heap isolation evidence. |

[SRS §§34.1, 40, 49](../conformance/baseline/REQ_v1.0.0-rc.1.md) · [Approval roles](../conformance/approval.py) · [FCA blocker matrix](../requirements/PRODUCTION_BLOCKERS.md)

## Completion conditions

Submit a clause-level applicability matrix, individually reviewable ADR dispositions, API contract and oracle proposals, and agreed proof, safety and prospective performance scope. Obtain required product-owner decisions and distinct reviewer approvals on the relevant evidence. Closure of production blockers remains subject to the registered criteria and signed gate. Current stage results, scope dispositions and code freeze statuses are carried in the FCA baseline. [FCA roadmap](../FINAL_ROADMAP.md) · [R1 approval checklist](R1_APPROVAL_CHECKLIST.md)
