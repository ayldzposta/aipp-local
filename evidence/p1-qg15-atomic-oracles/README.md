# P1 QG-15 atomic oracle candidates

The current QG-15 blocker policy names FR-001-A and FR-015-A and marks its evidence incomplete. SRS CTS-001 calls for a source, input, precondition, single observable result, release, fixture, evidence and responsible reviewer. These probes support the existing atomization proposals without changing the protected gate.

| Candidate observation | Input and precondition | Exact observed outcome |
| --- | --- | --- |
| FR-001-A syntax equivalence | Identical valid `main` with LF and CRLF, parsed through the same public parser | The ASTs match after removing their original byte spans. Their end positions differ. |
| FR-001-B rejection control | Remove the final block delimiter from the valid LF source | PAR001 at byte span 20..20. |
| FR-015-A reachability | A two-object cycle in the default graph heap with one explicit root | Both original handles remain. |
| FR-015-A unreachable reclaim | A fresh graph with the same two-object cycle and no roots | Both original handles are absent after collection. |

The heap probes exercise production collector code with explicit roots. The separate targeted suites passed 18 tests, including verified MIR root and cleanup paths. This does not establish a correspondence proof or applicability to every backend. The proposed observables need reviewed fixture bindings and risk-owner approval. Full clause-level atomization remains open.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-qg15-atomic-oracles/replay.py`. The targeted suites used `RUSTUP_TOOLCHAIN=1.75.0 cargo test --locked --offline --test rsc294 --test precise_gc --test mir_cleanup`.
