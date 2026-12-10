# P1 parent requirements and effective gate scope

The baseline RTM contains 230 distinct SRS parent requirements. All appear in the effective gate inventory. The 450 gate rows cover those parents and four additional API fixture parents. The gate inventory, conformance export, and P1 traceability table agree on row identity, parent, and effective scope. The CSV preserves inventory and evaluated statuses in separate columns. The evaluated P1 snapshot records PARTIAL for 43 rows whose inventory status is NOT RUN.

| Effective scope | Rows |
| --- | ---: |
| R1 candidate | 50 |
| Cross-profile review | 20 |
| Future proposed | 378 |
| R8 candidate | 2 |

- **SCOPE-CON.** NFR-018-A and NFR-018-B retain the baseline R1 release field and are evaluated as R8 candidates. The gate uses NFR-018-R1-A and NFR-018-R1-B for rejection of user worker and message-passing APIs in R1. The owner scope decision is recorded and its technical disposition is pending.
- **RC-01.** Both FR-032 rows are R1 candidates for the Decimal primitive. The owner decision places extended `std.decimal` in R8. The technical disposition is pending.
- **Generics.** FR-008's specialization checks remain R8 proposals. The SRS also discusses basic generics under TYP-003 in §43.1. Their acceptance scope needs its own trace to the R1 criteria.
- **API fixtures.** LIB-001, LIB-006, LIB-007, and LIB-008 enter the gate through R1 fixtures. The owner approved the minimum `print(String)` contract for LIB-001. The other three contracts remain candidates within the QG-10 review.

Reproduce the alignment from the repository root with `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-parent-alignment/replay.py`. P1 closure and signed review remain pending.
