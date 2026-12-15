# P1 API and scope evidence for review

This P1 evidence increment exercises the bound .119 implementation through its CLI and public Rust execution paths. The owner has approved the LIB-001 minimum signature. LIB-006, LIB-007 and LIB-008 retain their current draft signatures for review. Candidate comparisons and the existing Decimal and standard-library regressions support technical review. The signed gate states remain the bound .119 states. [Owner decision](../evidence/p1-lib001/OWNER_DECISION.md) · [P1 review packet](P1_REVIEW_PACKET.md) · [Evidence and harness](../evidence/p1-api-scope-controls/observations.json)

## QG-10 candidate oracle coverage

| Criterion | Candidate controls | Review boundary |
|---|---|---|
| LIB-001 `print(String)` | Existing success, empty string and negative controls are recorded under the owner decision. An output sink refusing the first write returns RUN005 after one attempted write through both `runtime::run` and `mir::run`. | Review the exact successful stdout and failure requirements. The injected refusal occurs before any successful write; partial external output is a distinct scenario. |
| LIB-006 `length[T](List[T])` | Empty typed list returns zero. String argument is rejected with SEM003 in both execution modes. The earlier nonempty list observation supplies a separate positive control. | Confirm public name, generic scope and exact invalid-input oracle. The existing gate lacks the required negative group. |
| LIB-007 `byte_length(String)` | Empty input returns zero, the mixed-width UTF-8 input has seven bytes and Int input is rejected with SEM003. | Independently review the UTF-8 byte-count contract and scope boundaries with the prior two-byte control. |
| LIB-008 `abs(Int)` | Zero returns zero, String is rejected with SEM003 and the minimum Int produced by binary subtraction yields RUN002. | Review intrinsic overflow in the intended paths. Unary-minus MIR lowering remains a separate profile question. |

These controls are available for the missing QG-10 coverage groups once the applicable signatures and oracles have been reviewed. The witness program and replay script are outside the protected source inventory. [Draft signatures](../conformance/STANDARD_LIBRARY.md) · [Existing coverage policy](../conformance/COVERAGE_POLICY.json) · [Rust writer control](../evidence/p1-api-scope-controls/print_writer.rs) · [CLI replay](../evidence/p1-api-scope-controls/replay.py)

## Technical evidence for existing scope decisions

**RC-01 and NUM-001.** Both executions agreed on even and odd addition ties at the 34-digit rounding boundary, the smallest subnormal `1e-6176d`, and rounding half that value to zero. Overflow and division by zero returned RUN002. Decimal × Int produced the expected exact value in one large-Int case. The Decimal/Float assignment was rejected with SEM003. The candidate additions supply scoped boundary, positive and negative observations for review. Full once-rounded arithmetic and rejection of all forbidden forms still require an approved matrix. Review numeric equality separately from display spelling when finalizing FR-032-A. [SRS §35.2](../conformance/baseline/REQ_v1.0.0-rc.1.md#L1923) · [Scope decision](../conformance/SCOPE_DECISIONS.json) · [Evidence](../evidence/p1-api-scope-controls/observations.json)

**SCOPE-CON.** The undefined `worker()` and `send(1)` controls returned SEM001. When the same identifiers named user-defined ordinary functions, both modes succeeded and printed the expected sequential output. This distinguishes missing builtins from reserved names. It supplies a local output-order control while leaving approved single-thread applicability and any provider/heap isolation under CON-001-02 for independent review. [SRS §17.3](../conformance/baseline/REQ_v1.0.0-rc.1.md#L998) · [Criterion definitions](../conformance/ACCEPTANCE_CRITERIA.json) · [Evidence](../evidence/p1-api-scope-controls/observations.json)

## Remaining decisions and attestations

| Review target | Prepared evidence | Required decision or follow-up |
|---|---|---|
| LIB-001, LIB-006, LIB-007 and LIB-008 | Candidate executable positive, negative and boundary oracles, plus direct LIB-001 output error evidence. | Review scope and exact oracle definitions. Approve the remaining draft signatures and bind reviewed test fixtures and independent attestations. |
| RC-01 and SCOPE-CON | Existing owner allocations, replay and bound criterion gaps. | Review roster, candidate scope and exact witness applicability. Reconcile R1-facing allocation labels with the effective gate scope. |
| AIR-005 | Existing offline-source observations and traced network controls. | Confirm approved product mode and provider-call observation for the effective profile. |
| QG-15 and QG-11 | Clause crosswalk, candidate oracle split and disposition queue for ADR-001 through ADR-012. | Review clause completeness, decide the individual ADRs and bind scoped attestations using the existing trust model. |

No production blocker is closed. The current signed gate requirements remain the release acceptance boundary. [P1 scope matrix](../requirements/P1_SRS_CLAUSE_REVIEW.md) · [R1 review roles](R1_APPROVAL_CHECKLIST.md) · [Verification output](../evidence/p1-api-scope-controls/verification.log)
