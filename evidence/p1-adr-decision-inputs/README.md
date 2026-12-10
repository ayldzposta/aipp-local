# P1 individual ADR decision inputs

The [P1 review packet](../../docs/P1_REVIEW_PACKET.md#individual-adr-review-dispositions) supplies the proposed dispositions, alternatives and risk roles. This index supplies the evidence and specific remaining decision for each. All twelve decisions and named risk-owner assignments are pending.

| ADR | Evidence available | Question for the authorized decision record |
| --- | --- | --- |
| ADR-001 | [Heap oracle probes](../p1-qg15-atomic-oracles/README.md), [production PO matrix](../../requirements/PRODUCTION_PO_CLOSURE.md) | Which collector model, approved backends and root classes are covered while the GC freeze is active? |
| ADR-002 | [Core specialization](../p1-typ003/README.md), [ABI boundary](../p1-typ003-abi/README.md) | Which core generic cases belong to R1, and what code-size and compile-cost limits must later checks use? |
| ADR-003 | [Proof scope](../../docs/P1_PROOF_SCOPE.md), [production PO matrix](../../requirements/PRODUCTION_PO_CLOSURE.md) | Which observed cleanup and terminal edges may ground the proposed scalar MIR proof scope? |
| ADR-004 | [Build reproducibility](../../docs/P1_MEASUREMENT_SCOPE.md#adr-004-and-ben-002-build-reproducibility), [offline coverage](../../docs/P1_OFFLINE_COVERAGE.md) | What normalized build inputs and reviewed provider-disabled oracle are required? |
| ADR-005 | [Safety scope](../../docs/P1_SAFETY_SCOPE.md), [FFI allocation](../p1-typ003-abi/README.md) | Which safe R1 boundary is in scope, and how will R8 C ABI acceptance be reviewed? |
| ADR-006 | [Safety scope](../../docs/P1_SAFETY_SCOPE.md), [closure roadmap](../../FINAL_ROADMAP.md) | Which bounded analysis and runtime assertion obligations apply at each profile? |
| ADR-007 | [Offline coverage](../../docs/P1_OFFLINE_COVERAGE.md) | Which operations must succeed offline and which must refuse deterministically? Is fallback applicable in R1? |
| ADR-008 | [Default provider applicability](../p1-provider-applicability/README.md) | Is the default profile provider-disabled, and what conditional capability and budget evidence is required for an enabled profile? |
| ADR-009 | [Parent alignment](../p1-parent-alignment/README.md), [RC-01 crosswalk](../p1-rc01-crosswalk/README.md), [clause review](../../requirements/P1_SRS_CLAUSE_REVIEW.md) | Which candidate clause, API and execution-path allocations belong to the reviewed R1 scope? |
| ADR-010 | [Offline locked project controls](../../docs/P1_OFFLINE_COVERAGE.md) | Which resolver, compatibility and reproducibility contract should apply to the approved package profile? |
| ADR-011 | [Measurement scope](../../docs/P1_MEASUREMENT_SCOPE.md), [threshold reproduction](../p1-perf-threshold-exactness/README.md) | Which prospective performance requirements, thresholds and host policies should enter the gate? |
| ADR-012 | [Concurrency coverage trial](../p1-con001-coverage-trial/README.md), [provider applicability](../p1-provider-applicability/README.md) | Which observations support the R1 single-thread boundary, and when does provider-worker isolation apply? |

Each decision record needs its ADR ID, accept/reject/defer outcome, exact profile and scope, rationale, alternatives, evidence references, named risk owner and reviewer provenance. Determine and approve the gate binding for these records before collecting the corresponding attestations. The [QG-11 binding assessment](../p1-qg11-adr-binding/README.md) describes the current prerequisite and target separation.
