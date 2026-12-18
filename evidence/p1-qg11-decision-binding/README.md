# QG-11 candidate ADR evidence binding

The replay checks the existing twelve-record ADR packet against its original proposal inputs and evaluates the archived migration gate. It then calculates a separate candidate digest over that gate binding, the ADR packet, and the SHA-256 manifests for newer evidence. It verifies every file listed in the supplemental manifests before using them. [Original review input](../p1-adr-review-packet/README.md) · [Gate target assessment](../p1-qg11-adr-binding/README.md)

| ADR | Supplemental evidence for review |
|---|---|
| ADR-003 | Verified MIR scope admission and scalar argument visibility |
| ADR-004 | Linked project in an isolated network namespace and five build configurations |
| ADR-007 | Offline dependency rejection and restoration |
| ADR-008 | Default and collector feature boundaries for the offline compiler |
| ADR-009 | NUM-001 coverage and Decimal literal rejection stages |
| ADR-010 | Offline local dependency resolution and its missing-file outcome |
| ADR-012 | Offline provider availability observations across five builds |

The trial passed 23 checks for changed hashes, missing ADRs and a changed base binding. All twelve decisions remain pending in the packet. The archived gate still returned `APPROVAL BLOCKED`, exit 2. The digest identifies these working inputs for review. Any authorized gate change must define how completed decisions and attestations bind to the final evidence. [Verification log](verification.log)

QG-11 requires individually recorded dispositions, named risk owners, technical review and an approved binding for signed acceptance. FR-032-A and NFR-018-R1-A remain direct prerequisites. From the P1 worktree, run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-qg11-decision-binding/replay.py /path/to/migration-packet/gate` using the extracted migration evidence.
