# P1 MOD-001 canonical module identity

Three isolated projects exercise a diamond dependency graph, a repeated import, and two names that resolve to the same file through an in-project symbolic link. In each graph the module discovery command lists the shared canonical file once. Both project execution modes resolve the expected calls, and the project checker accepts each graph.

These twelve observations cover the listed module identity and alias cases. The discovery output checks one canonical entry in the graph. It does not count physical file reads across separate compiler phases. Locked project snapshots and import diagnostics have separate evidence.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-mod001-module-identity/replay.py target/debug/aiplus`.
