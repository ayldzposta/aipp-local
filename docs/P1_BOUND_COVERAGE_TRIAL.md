# P1 coverage trial on one release binary

The trial checked all 56 criterion coverage groups against the pinned functional replay. It used the historical 298 rows, the 15 source fixture rows and the 24 proposed differential observations for the same executable. All observed inputs were bound to the same binary SHA-256. The accepted coverage rules and mappings were loaded from the protected tree. Proposed groups were evaluated in memory. [Functional replay](P1_UNIFIED_FUNCTIONAL_REPLAY.md) · [Review packet](../evidence/p1-bound-coverage-trial/coverage-trial.json)

| Measure | Baseline coverage | Proposed coverage on recorded outcomes |
|---|---:|---:|
| Criterion records checked | 56 | 56 |
| Structurally evidence-ready | 11 | 15 |
| Incomplete criterion coverage | 45 | 41 |
| Library additions with complete observed groups | 0 | 4 |

Only LIB-001, LIB-006, LIB-007 and LIB-008 changed readiness in the trial. Removing a required boundary result for each library prevented completeness. A mismatched producer binary identity was rejected. All four unsigned candidate criteria evaluate to PARTIAL. CON-001-02 and AIR-005-A remain incomplete. [Replay procedure and controls](../evidence/p1-bound-coverage-trial/replay.py) · [Verification log](../evidence/p1-bound-coverage-trial/replay.log)

## Review disposition

- **LIB-001** has the project owner's minimum `print(String)` scope decision. The positive, negative and boundary outcomes fit the proposed group map. Review the I/O refusal evidence separately against the applicable contract.
- **LIB-006** needs technical review of its current criterion, which states only the empty result `0`. The candidate map supplies distinct nonempty, empty and invalid-String outcomes for the proposed list element-count contract.
- **LIB-007** has scoped UTF-8 byte count, empty-string and invalid-type evidence. Confirm profile and oracle applicability.
- **LIB-008** has a positive result matching the criterion's `3`, plus invalid type, zero and checked minimum-Int overflow observations. Prefix-minus MIR support is a separate profile question.

[Owner decision](../evidence/p1-lib001/OWNER_DECISION.md) · [Exact fixture mapping](P1_API_FIXTURE_PROPOSAL.md) · [I/O refusal evidence](P1_API_SCOPE_EVIDENCE.md)

The review-packet SHA-256 binds the trial inputs and outcomes for comparison. A future production attestation must bind a new authorized gate report under the project's existing role and signature requirements. The trial assigns no production attestation binding. The .119 gate, protected source and approved production status remain recorded in their original evidence. [Independent review handoff](P1_INDEPENDENT_REVIEW_HANDOFF.md) · [Gate signature and binding rules](../conformance/approval.py)
