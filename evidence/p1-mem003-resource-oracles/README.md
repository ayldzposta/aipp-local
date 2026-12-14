# P1 MEM-003 external resource lifetime

The two CLI modes produced matching outcomes for five independent file scenarios under an explicit read grant. The live read controls for fixture accessibility. Closing an alias changes the original handle from open to closed. Repeating close succeeds. Reading after close skips the successful read continuation and returns to the caller. Deferred close executes before its state observer on both normal and explicit Err returns.

These observations cover the language-visible file state and control flow. The closed-read oracle does not identify the exact Err payload, and the close oracle does not measure an operating-system descriptor. FR-040-A and FR-040-B still need approved negative and boundary groups. These are review candidates for MEM-003, FR-035 and FR-040.

Replay with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-mem003-resource-oracles/replay.py target/debug/aiplus`.
