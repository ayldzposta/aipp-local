# P1 gate inventory transition review

The release-profile binary built with Rust 1.75.0 and `cargo build --release --locked --offline --bin aiplus`. It reproduced all 30 candidate interpreter/MIR observations byte-for-byte against the earlier debug observations. This binary's SHA-256 differs from both archived .119 binaries. The archived 298 functional results and these release probes therefore belong to separate evidence packets. [Build and binary identity](../evidence/p1-gate-inventory/release-build.log) · [Recorded IDs and release observations](../evidence/p1-gate-inventory/inventory-review.json)

| Validation | Result |
|---|---|
| Historical inventory | Both the accepted and migration .119 reports passed unchanged CTR Fix1 checks against exactly 298 unique historical IDs. |
| Proposed inventory arithmetic | The 12 proposed fixtures yield 24 distinct paired-mode IDs, disjoint from the historical 298. The exact ordered union has 322 IDs. |
| Inventory negative controls | Missing historical ID, duplicate existing ID and a substitute unregistered ID all failed the independent in-memory inventory check. |
| Historical validator boundary | CTR Fix1 rejected the in-memory 322-ID probe at its functional inventory check. |
| Reuse of predecessor inputs | The .105, .117 and .118 pinned archives each bind the same four affected gate inputs. All 852 current protected bindings matched the accepted archive. |
| Targeted tests | 3 CTR Fix1 and 22 atomic gate tests passed. |

The 322-ID probe is an inventory calculation combining IDs in memory to exercise rejection. The 298 historical results were reused as archived evidence. There was no 322-case fresh Full Gate in this work package. [Reproducible check](../evidence/p1-gate-inventory/replay.py) · [Verification log](../evidence/p1-gate-inventory/replay.log)

## Integration handoff

1. Approve the P1 API fixture proposal and resolve LIB-006's literal criterion wording before receipt of a new gate binding. Keep the four affected historical JSON files unchanged at their accepted paths. They are used for predecessor checks, including strict .118 source verification. [Candidate API proposal](P1_API_FIXTURE_PROPOSAL.md) · [PRP predecessor check](../formal/prp_extended_audit.py)
2. For an approved gate implementation package, version the new case, criterion, link and coverage inputs separately. Bind them to the exact candidate source manifest and use a version-specific expected inventory for the full ordered union. Exercise rejection of missing, duplicate and unexpected IDs. Maintain separate historical verification with the existing 298-ID validator. [Historical inventory check](../conformance/ctr_fix1.py) · [Source inventory](../conformance/source_inventory.py)
3. On the reviewed new gate, produce 322 actual functional outcomes from the candidate release build with exact expected IDs. Use one binary identity for the producer, source runner and all differential evidence entering the atomic gate. Collect matching review attestations on the resulting fresh binding after approval of scope, applicability and oracle choices. [Atomic report validation](../conformance/atomic_gate.py) · [Independent review handoff](P1_INDEPENDENT_REVIEW_HANDOFF.md)

P1 continues as review work. The migration and historical baselines are the release evidence authorities for their accepted scopes. Production approval remains BLOCKED.
