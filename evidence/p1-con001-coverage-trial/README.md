# P1 candidate CON-001-01 coverage trial

The existing gate mapping contains four negative observations for direct worker and message rejection. It has no bound positive or boundary cases. This trial supplies the sequential trace for the positive group and indirect worker/message rejection before user output for the boundary group. Candidate labels in the log are local trial references. The gate's registered evidence kinds and independent reviews still govern actual acceptance.

Both candidate replays ran on the same executable. The existing coverage function accepted the three-group structure. Removing any one of the ten observations prevented completeness. The criterion evaluator returned PARTIAL without signatures. This trial evaluates evidence grouping only. It does not add a tracing oracle to the gate or establish CON-001-02 provider isolation.

To reproduce, set `RUSTUP_TOOLCHAIN=1.75.0`, build with `cargo build --locked --offline --bin aiplus`, and run `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-con001-coverage-trial/replay.py target/debug/aiplus`.
