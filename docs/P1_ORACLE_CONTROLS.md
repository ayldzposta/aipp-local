# P1 executable oracle controls

The observations below use the same SHA-256-pinned .119 binary as the earlier P1 API probes. They are candidate evidence for review. The accepted fixture mapping, scope and approval statuses remain the inputs to the gate. [Prior API observations](../evidence/p1-api-observations/observations.json) · [New raw observations](../evidence/p1-oracle-controls/observations.json)

| Candidate oracle | Observed result | Review boundary |
|---|---|---|
| SYN-001 / FR-001-A paired LF and CRLF | One source program was encoded with two line-ending conventions. Both parsed ASTs were equal after converting every displayed source span to LF byte coordinates. Both sources passed `check`, and the interpreter and MIR CLI printed exactly `42\n`. | Review AST normalization and fixture boundaries separately from source-offset accuracy. The pair supplies evidence for one program. |
| SYN-001 / FR-001-B invalid UTF-8 | Exit 1, empty stdout, `LEX001` at byte span 17..18. | Review the exact lexical diagnostic contract independently of other syntax failures. |
| SYN-002 / FR-001-B incomplete block | Exit 1, empty stdout, `PAR001` at 18..18 with the observed message “expected statement separator”. | Retain the exact diagnostic and source witness. Review whether a distinct fixture is needed for missing braces after valid statement termination. |
| AIR-005-A network activity | Host `strace -f -qq -e trace=%network` recorded zero network syscalls for the normalized source under `check`, `run` and `run-mir`. All exited 0 with the expected stdout. The child environment contained only `LC_ALL=C`. | The observation covers the traced invocations and their descendants. Provider-call instrumentation, explicit profile controls and independent review remain pending. AIR-005-A stays NOT RUN at the gate. |

The first network-tracing attempt failed because the managed sandbox denied ptrace. The raw record preserves those three failed attempts and the separate successful unprivileged host retry. The host retry observed network syscalls and process outputs. It supplied no provider instrumentation.

The CLI probes exercise these specific inputs through the current product entry points. R1 scope, fixture coverage and contract review remain separate acceptance steps. [R1 clause review](../requirements/P1_SRS_CLAUSE_REVIEW.md) · [Coverage rules](../conformance/COVERAGE_POLICY.json) · [P1 review packet](P1_REVIEW_PACKET.md)
