# AI++ v0.9.4 — Atomic Requirements & Conformance Test Suite

Source: REQ_v0.9.3.md and its RTM/security/library companions. All new decompositions are proposed acceptance clauses, not approved requirements. 20 design principles are review records, 424 product clauses cover 210 parent IDs; 479 scenario records include 45 library and 10 security cases. Some clauses still require detailed API, precise oracle, or stakeholder decision; compound outcomes require further splitting. Scenarios are not executable tests. 14 separate source files exercise acceptance/rejection only, not runtime semantics.

Run `python3 validate_suite.py` to validate structure. `python3 run_source.py --adapter /absolute/path/to/adapter --out results.json` requires a real compiler adapter implementing the documented exit protocol. No adapter is supplied; no product tests were executed. A compiler crash must not be mapped to exit 1 by the adapter. Use an isolated development environment.

`sh isolate.sh` repeats only the trusted C probe from v0.9.3; never use it to run untrusted programs. Three limited checks passed again; seven security scenarios remain NOT-RUN. No production security claim.

QG-15 remains PARTIAL: review every clause against authoritative profile, complete oracle and executable fixture, obtain stakeholder approval. QG-10 remains PARTIAL; QG-11 open; VAL-05 PARTIAL.
