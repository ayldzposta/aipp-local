# v0.1.27 — partial runtime debt closure

Baseline: v0.1.26 functional report; 74 source hashes verified. MSRV pending. No new language or library API.

| ID | Status | Evidence / limitation |
|---|---|---|
| DEV27-01 | OPEN | Cleanup programs retain conservative roots |
| DEV27-02 | PARTIAL | Prune suspended caller after copying arguments; only when existing root maps available |
| DEV27-03 | PARTIAL | Explicit Open/Closed shared state, idempotent close |
| DEV27-04 | OPEN | No static alias dataflow |
| DEV27-05 | OPEN | No deduplicated accounting |
| DEV27-06 | OPEN | No new exceptional CFG verifier |
| DEV27-07 | OPEN | No exactly-once proof |
| DEV27-08 | OPEN | Existing unwinding retained |
| DEV27-09 | OPEN | Existing propagation retained |
| DEV27-10 | OPEN | No concurrent filesystem stress |
| DEV27-11 | PARTIAL | Repeated resource quota release test |
| DEV27-12 | PARTIAL | End-to-end comparative benchmark script, not executed |
| DEV27-13 | OPEN | No new adversarial MIR verification |
| DEV27-14 | OPEN | Existing atomic evidence retained, not full conformance |
| DEV27-15 | PARTIAL | Baseline hashes and test preservation verified; compilation pending |

All new tests NOT-RUN until actual Cargo execution. No CLOSED claims. R1 APPROVAL BLOCKED.
