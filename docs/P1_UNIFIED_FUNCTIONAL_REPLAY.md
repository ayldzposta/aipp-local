# P1 unified functional replay

On the isolated P1 tree, the unchanged .119 `verify.sh` entry point built a fresh release binary with Rust 1.75.0 and ran its 298 functional checks. The snapshot of the actual producer binary matched the SHA-256 in both the producer report and source-fixture report. The exact same executable then ran the 24 additional candidate API checks. [Replay driver](../evidence/p1-unified-functional-replay/replay.py) · [Producer report](../evidence/p1-unified-functional-replay/legacy-producer/report.json) · [Additional outcomes](../evidence/p1-unified-functional-replay/candidate-observations.json)

| Check | Result |
|---|---|
| Protected source inventory | Exact match across 852 bindings before, during and after replay |
| Existing functional result IDs | 298 distinct expected IDs, all PASS |
| Source fixture runner | 15 source cases PASS |
| Additional proposed API cases | 12 source fixtures using two modes, 24/24 PASS |
| Combined observed identifiers | 322 distinct IDs on one pinned executable |
| Binary SHA-256 | `5dba169a89dc6603910d5fca4ecff6f6488c16c08788495d38baa2d4553993a2` |
| Unchanged producer | Exit 1, APPROVAL BLOCKED |
| P1 replay wrapper | Exit 0 after combined functional and integrity checks |

The source-fixture results are part of the existing producer's command inventory. The 322 figure counts its 298 command results and the 24 additional mode-specific API rows. It does not add the individual source checks a second time. The replay contains recorded output rows from one executable rather than a union of historical and fresh observations. [Source fixture report](../evidence/p1-unified-functional-replay/legacy-producer/source-results.json) · [Replay log](../evidence/p1-unified-functional-replay/replay.log)

The accepted .119 wrapper keeps the 298-ID contract and production block. The 24 proposed observations are a separate P1 evidence section. This run covers the functional producer and candidate API cases. G4 includes additional formal and historical replay work, and the proposed data has no independent criterion attestations. Integration still needs reviewed version-specific mappings and inventory with a fresh authorized gate and a signed R1 evidence binding. [Gate inventory constraints](P1_GATE_INVENTORY_REVIEW.md) · [API fixture review](P1_API_FIXTURE_PROPOSAL.md)
