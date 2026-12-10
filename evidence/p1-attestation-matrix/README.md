# P1 attestation target matrix

The exact unsigned migration binding is repeated in each CSV row. Each row identifies one target and authorized role recognized by the gate. These are review assignments by role. Reviewer identities and signatures must come from the independently established trust registry.

| Target group | Targets | Role statements | Current review stage |
| --- | ---: | ---: | --- |
| Evidence-ready criteria | 11 | 33 | First criterion review batch |
| Remaining criteria | 45 | 135 | Evidence incomplete |
| Cross-profile design reviews | 20 | 60 | Review required |
| Scope decisions | 2 | 6 | Review required |
| Production blockers | 10 | 30 | Open |
| R1 release decision | 1 | 5 | Blocked |

Technical, QA, and security are distinct roles for each criterion, design, scope, and blocker target. The release target additionally requires owner and release roles. The matrix counts 269 target/role pairs. It does not estimate the number of people or request that open targets be approved. The two ready NFR-018 R1 criteria still aggregate with CON-001-01 and CON-001-02 and depend on the separate SCOPE-CON review for requirement-level PASS.

Use the [bound review index](../p1-review-handoff/review-ready-index.json) to locate the eleven criteria and their evidence. The [signed intake helper](../p1-approval-intake/README.md) checks the registry pin and submitted approvals. It still returns exit 2 on unsigned preflight. The [review addendum](../p1-review-addendum/README.md) records candidate evidence outside this binding.

Regenerate the CSV from the repository root with `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-attestation-matrix/replay.py`.
