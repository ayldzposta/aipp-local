# P1 RSS-13 parser nesting boundary

An otherwise identical source changes from 61 to 62 nested parentheses around an Int literal. The first passes check, interpreter and MIR. The second exits 1 through all three commands and emits the exact PAR001 nesting diagnostic. The source nesting count is specific to this fixture because the parser's internal depth also accounts for surrounding grammar nodes and expression recursion.

The six subprocess observations include peak resident memory measured by GNU time. The figures describe this executable and host. They do not establish a memory ceiling or a runtime execution fuel limit. This is a candidate NFR-019-A diagnostic observation. NFR-019-B crash handling and approved whole-process resource limits remain open.

Replay with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-rss13-parser-boundary/replay.py target/debug/aiplus`.
