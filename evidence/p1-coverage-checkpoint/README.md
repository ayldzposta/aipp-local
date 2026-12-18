# P1 coverage and review checkpoint

The migration gate was reevaluated and the first review batch was validated against the same archived evidence. The checkpoint also verifies the manifests and recorded outcomes of eight selected local trial packages. These packages used multiple executable and report identities. Their coverage results remain individually attributable to the corresponding trials. [Verification and criterion list](verification.log)

| Status | Count | Required next input |
|---|---:|---|
| Evidence-ready in the migration gate | 11 of 56 | Trusted reviewer registry and the 33 independent role statements for the existing binding |
| Complete group structure in a selected local trial | 15 distinct criteria in addition to the 11 above | Technical approval of scope and oracles, registered fixtures and evidence bound to an approved gate report |
| Criteria outside those two sets | 30 | Criterion-level assessment. The list includes criteria with partial observations and unresolved applicability. |
| Verified independent approvals | 0 | Authorized technical, QA and security review |

The 15 local results include four library criteria, four Decimal criteria, two cleanup criteria, two locked-dependency integrity criteria, the parser boundary, user-thread scope and offline missing-dependency behavior. The archived gate still returns `APPROVAL BLOCKED`, exit 2. [Decision form](../../docs/P1_OWNER_DECISIONS.md) · [First reviewer assignments](../p1-first-review-batch/README.md)

The decisions with the broadest downstream dependencies are the narrowly scoped P2 start, RC-01 literal stage and SCOPE-CON provider profile. These affect the production transition work and the existing FR-032-A and NFR-018-R1-A prerequisites for QG-11. Individual ADR dispositions and risk-owner assignments still require authorized input. [Critical path record](../p1-critical-path-decisions/README.md)

From the P1 worktree, run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-coverage-checkpoint/check.py /path/to/migration-packet/gate` with the extracted migration evidence. The checker provides an inventory of trial results and does not merge them into a production report.
