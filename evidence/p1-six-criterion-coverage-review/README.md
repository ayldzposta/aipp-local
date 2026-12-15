# P1 review of six open criterion mappings

The six criteria below have 12 empty required groups in the bound coverage policy. The candidate evidence is available for independent review. Each gap needs an approved fixture mapping or explicit applicability disposition before the gate can use it.

| Marker | Criterion | Empty groups | Candidate evidence and remaining decision |
| --- | --- | --- | --- |
| echo1 | FR-035-A | Negative, boundary | The explicit-return fixture tests two defers in LIFO order. A fallthrough fixture is a comparison case. Approve a nested-frame return boundary and decide what constitutes a negative observation for return ordering. |
| echo2 | FR-035-B | Boundary | The second-panic fixture observes the cleanup panic site, exit 1 and suppression of the pending cleanup. Decide whether this exceptional edge belongs here or in a separate disposition criterion. |
| echo3 | FR-040-A | Negative, boundary | The alias fixture observes the transition from open to closed and repeated close. The named runtime suite checks shared quota and release. Approve the exact resource-release observable and the negative case. |
| echo4 | FR-040-B | Negative, boundary | The paired live and closed read cases distinguish normal continuation from early Err return. Current CLI evidence does not assert the error payload. Define whether payload or only the Err category is required and approve the negative control. |
| echo5 | NFR-019-A | Negative, boundary | Adjacent parser and specialization input pairs show an ordinary rejection with exact PAR001 or GEN001, with no signal or timeout. Decide whether the compilable adjacent input is part of a boundary pair and retain separate malformed syntax cases. |
| echo6 | NFR-019-B | Positive, negative, boundary | No approved crash-outcome fixture is available. Specify how the gate distinguishes controlled diagnostics, abnormal exits, signals, and harness timeouts. Select an isolated harness control before proposing a fixture binding. |

The evidence includes [cleanup](../p1-err003-cleanup-oracles/README.md), [file lifecycle](../p1-mem003-resource-oracles/README.md), [parser limits](../p1-rss13-parser-boundary/README.md), and [specialization limits](../p1-rss13-specialization-boundary/README.md). The [combined replay](../p1-six-check-integration/README.md) verifies their exact recorded outcomes. This review neither changes the gate bindings nor closes ECF, RSS-13 or the relevant production proof obligations.
