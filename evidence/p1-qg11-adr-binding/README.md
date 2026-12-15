# P1 QG-11 ADR review binding

SRS §49 requires individual decisions for ADR-001 through ADR-012, with rationale, alternatives, evidence and a risk owner. The P1 review packet provides twelve proposals and suggested risk roles. No authorized individual decision or assigned risk owner was established by this check.

The current gate exposes 20 cross-profile design targets for DC records and no individual ADR target. The QG-11 policy names FR-032-A and NFR-018-R1-A and has its completion flag set to false. A control using hypothetical PASS for both requirements stayed blocked at the policy readiness function. Changing the flag in memory made the readiness function return true. The latter control did not run release approval or produce an attestation.

For QG-11 review, obtain the twelve explicit dispositions and risk-owner assignments, link approved scope and evidence for each, and define how their decision records will be bound in the reviewed gate input set. Also resolve the existing Decimal and concurrency prerequisites. The cross-profile DC signature targets cover their own design-principle rows. The present QG-11 blocker signature target is a separate target.

Reproduce with `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-qg11-adr-binding/replay.py`.
