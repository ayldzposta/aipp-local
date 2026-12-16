# R1 clause review crosswalk

The mapping CSV converts the existing P1 clause discussion into reviewable links for all 17 SYN, TYP, ERR, MEM and EXE clauses listed there. The checker verifies the SRS definition headings, the exact Full Gate archive SHA-256, actual gate row identity and effective profile, and the existence of each cited evidence package. It prints the recorded status of each linked R1 row. [Existing clause review](../../requirements/P1_SRS_CLAUSE_REVIEW.md) · [Candidate links](mappings.csv)

The replay found zero direct gate parents among the 17 clause IDs. Seven distinct related criterion rows are evidence-ready, and 27 existing evidence packages are referenced. Readiness remains a property of the original gate rows. The candidate relationships need review for relevance, exact observable and scope. [Original gate criteria](../../conformance/ACCEPTANCE_CRITERIA.json)

| Scope decision | Trace from the crosswalk |
|---|---|
| TYP-003 | FR-005-A/B are related R1 candidates. FR-008-A/B are future-profile rows. Review the direct R1 specialization oracle separately from R8 generics. |
| TYP-005 and ERR-002 | FR-032-A/B remain BLOCKED. The Decimal oracles and rejection-stage decision are inputs to RC-01. |
| MEM-004 | AIR-005-A is NOT RUN. Review the applicable offline provider profile and its required observation. |
| EXE-001 | The related CLI observations cover current execution paths. Review the R1 MIR boundary and keep the native AOT scope decision explicit. |

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-r1-clause-crosswalk/check.py \
  --archive evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119.zip
```

The initial checker accepted only the bare MUST heading form. The corrected replay recognizes the parenthesized SYN headings too. It verified the 17-clause mapping, rejected five invalid inputs, and independently reran the existing 450-row parent alignment. The recorded Full Gate for source snapshot `ea50ca4` passed evidence verification. [Verification log](verification.log)
