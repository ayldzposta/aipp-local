# P1 RSS-13 specialization boundaries

The depth pair changes only the number of nested lists around an Int passed to a generic identity function. The computed type depth includes the leaf. The CLI accepts 31 list levels and rejects 32 with GEN001. The count pair generates one concrete Int instance for each distinct generic function. The checker and specialization listing accept 256 instances and reject the addition of the 257th.

All eight observations compare exact exit status and output. The instance-count pair stops at static checking and specialization reporting. It does not imply a MIR execution limit. The regressions support a candidate NFR-019-A budget rejection oracle. They do not establish whole-process memory limits or the NFR-019-B crash classification.

Replay with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-rss13-specialization-boundary/replay.py target/debug/aiplus`.
