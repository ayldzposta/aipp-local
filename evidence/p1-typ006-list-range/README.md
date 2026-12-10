# P1 TYP-006 list and range oracles

Seven list literal and index sources exercise homogeneous values, contextual empty lists, an untyped empty literal, a mixed element type, low and high indices, and a Bool index. The interpreter and MIR agree on all fourteen outcomes, including error messages and byte spans.

Five independent loop cases exercise exclusive, inclusive and reversed ranges, list iteration, and a single range value at Int maximum. The interpreter matches each expected output. The current MIR CLI rejects all five with MIR001. This is a separate shared-execution scope question for the TYP-006 and FR-016 review. These outcomes do not establish native AOT behavior.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-typ006-list-range/replay.py target/debug/aiplus`.
