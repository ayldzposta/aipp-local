# NFR-019 parser diagnostics and execution discrepancy

Run `bash evidence/p1-nfr019-parser-replay/verify.sh` at the P1 root. At 48ce99a the [combined replay](verification.log) exits 1. The [first probe](initial.py) stopped on [bare-62](initial.log). The expanded replay collects all discrepancies and keeps the failing exit after running the independent Rust suites.

| Source | check | run | run-mir |
|---|---|---|---|
| Eight malformed inputs from parser::invalid | PAR001 | PAR001 | PAR001 |
| Bare integer with 0, 1 or 62 parenthesis pairs | Accepted | Silent success | MIR001 at 0..0 |
| Bare integer with 63 or 200 pairs | PAR001 at 73..74 | Same | Same |
| Integer inside print with 61 pairs | Accepted | Prints 1 | Prints 1 |
| Integer inside print with 62 pairs | PAR001 at 78..79 | Same | Same |

All 33 rejection outcomes matched exact byte spans, messages, empty stdout and exit 1. Of 45 CLI outcomes, 42 matched. The parser, lexer and MIR suites passed 6, 15 and 18 tests. The [registered tests](../../tests/parser.rs) check parse rejection. The extra CLI observations separate syntax and expression depth limits. NFR-019-A remains unsigned with two bound references.

The minimal discrepancy is `fn main(){ 1 }`. The [grammar](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L545) includes expression statements. The [MIR statement dispatcher](../../src/mir.rs#L58) has no bare integer arm and falls through to unsupported. This is a controlled lowering rejection independent of nesting depth. Review MIR profile applicability before authorizing any protected source change. The parity test remains FAIL.

Seven isolated controls exercise the [existing classifier](../p1-rss13-crash-oracles/replay.py) with a valid diagnostic prefix. Only the exact diagnostic and normal rejection exit match. A wrong exit, stray stdout, unexplained exit 101, ICE001 with 101, signal and timeout are distinguished from a match. No compiler crash was induced. NFR-019-B has no bound reference. The archived atomic gate remains blocked at exit 2. No Full Gate was rerun.
