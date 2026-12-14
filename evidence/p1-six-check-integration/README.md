# P1 integration replay across six evidence packages

All six fixture replays passed in one offline build on Rust 1.75.0. They share one executable hash. The manifest in each source package was verified before execution.

| Marker | Scope | CLI observations |
| --- | --- | ---: |
| echo1 | MEM-003 file lifecycle | 10 |
| echo2 | ERR-003 cleanup and termination | 10 |
| echo3 | MEM-002 copy and rebinding | 8 |
| echo4 | TYP-001 and TYP-002 typing | 20 |
| echo5 | RSS-13 parser nesting | 6 |
| echo6 | RSS-13 specialization limits | 8 |
| Total | | 62 |

The log records empty required groups for FR-035-A/B, FR-040-A/B, and NFR-019-A/B. Each passing replay checks its exact expected behavior, including expected diagnostics. The observations are proposed evidence and leave the gate inputs and approval status unchanged. Remaining decisions include approval of the corresponding fixture mappings and the NFR-019-B crash oracle.

Run `bash evidence/p1-six-check-integration/replay.sh` from the P1 checkout to reproduce the six runs.
