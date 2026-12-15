# P1 independent criterion review queue

The existing gate marks 11 criteria evidence-ready. All 11 lack signed review in the recorded binding. This dossier adds nine paired controls to make review of the registered rejections faster. Each negative case was rerun on the same release binary previously used for the 322 functional results. The corresponding positive control passed. This package supplies review arguments for the existing mappings. Candidate controls stay outside the protected gate registry. [Bound review index](../evidence/p1-review-handoff/review-ready-index.json) · [Exact paired observations](../evidence/p1-criterion-review/paired-observations.json)

| Criterion | Review lane | Confirm before signing the bound criterion |
|---|---|---|
| FR-002-B | Focused oracle | A String assigned to Int fails with SEM003 and a type-matched Int assignment passes. Scope the claim to the exact type rejection. |
| FR-003-B | Focused oracle | Untyped `none` fails with SEM005 and typed `Int? = none` passes. Scope the claim to explicit missing inference context. |
| FR-004-B | Focused oracle | Assignment to a `let` binding fails with SEM004 and equivalent `var` reassignment passes. Review the binding-level claim. |
| FR-005-B | Focused oracle | Wrong argument type fails with the same exact SEM003 diagnostic in both modes and corrected argument succeeds in both. |
| FR-018-B | Focused oracle | Invalid UTF-8 produces LEX001 at bytes 17..18 and a valid UTF-8 string passes source checking. |
| FR-007-4 | Focused oracle | String payload for `E.B(Int)` fails with SEM003. The same constructor with Int input passes. |
| FR-001-B | Oracle alignment | Missing brace and missing member separator both return PAR001. They have distinct causes, messages and spans. The missing-brace criterion requires an explicit decision about the supplemental separator fixture. Both corrected forms pass. |
| FR-012-B | Shared witness review | The untyped-none case is the same source witness used for FR-003-B. A typed positive control sharpened its scope. Review the distinct claim about nullability and the rationale for using a common witness. |
| FR-015-A | Runtime applicability | The direct heap witness checks reachable-cycle retention and unreachable reclaim. Call, cleanup and pressure regressions exercise runtime root preservation. Agree on the scope of the concrete collector and execution-path evidence, with general root and marking correspondence still open. |
| NFR-018-R1-A | Scope-coupled review | Undefined worker API fails with SEM001. A normally declared function named worker succeeds as a local function. Review the actual R1 API boundary and CON-001 scope dependencies independently. |
| NFR-018-R1-B | Scope-coupled review | Undefined message API fails with SEM001. The name send can denote an ordinary local function. Review the actual R1 API boundary, the requested scope attestation and conditional provider isolation. |

[Current clauses](../conformance/ACCEPTANCE_CRITERIA.json) · [Current mapping](../conformance/CRITERION_LINKS.json) · [Heap-cycle witness](../tests/rsc294.rs#L2) · [Worker and message controls](P1_API_SCOPE_EVIDENCE.md)

## Review order

Start with the six focused oracle reviews. Route the three alignment, shared-witness and runtime-scope entries to joint technical and QA review, with security review for the applicable claims. Review both concurrency criteria alongside the existing SCOPE-CON decision and CON-001-02 provider applicability. This prioritization is a review aid. Each signed target still requires the project's distinct authorized technical, QA and security roles.

The review-ready index names the current migration evidence binding. The paired controls are supplemental evidence that helps interpret the exact gate references. Any approved revision to the protected mappings or their evidence requires a new exact binding. P1 remains PENDING and production approval remains BLOCKED. [Prior evidence binding](../evidence/p1-review-handoff/review-ready-index.json) · [Independent P1 decision](../evidence/p1-independent-review/DECISION.md) · [Attestation verifier](../conformance/approval.py)
