# FR-018-A UTF-8 byte-width coverage

The existing `byte_length("é")` source produces `2\n` in both the interpreter and MIR. For the negative candidate, the replay changes only the continuation byte in that literal. Both modes reject the source with `LEX001: invalid UTF-8` at bytes `29..30`, with empty stdout. [Verification log](verification.log)

The boundary fixture checks the selected Unicode values on both sides of each UTF-8 width transition. The outputs correspond to `U+007F`, `U+0080`, `U+07FF`, `U+0800`, `U+FFFF`, `U+10000`, and `U+10FFFF` in that order. Both modes print byte counts `1, 2, 2, 3, 3, 4, 4`, one count per line.

The candidate retains the registered positive fixture and adds the corrupted literal and width transitions in memory. Six CLI outcomes, six removal controls and 22 Rust tests passed. The trial remains unsigned PARTIAL and the archived gate remains blocked. Technical review should decide whether the same-literal lexical rejection belongs in FR-018-A's negative group, given the separately registered FR-018-B lexical rejection criterion. [Coverage rules](../../conformance/COVERAGE_POLICY.json) · [Prior source bytes evidence](../p1-syn001-source-bytes/README.md)

From the P1 worktree, build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr018-utf8-coverage/replay.py target/debug/aiplus /path/to/migration-packet/gate`.
