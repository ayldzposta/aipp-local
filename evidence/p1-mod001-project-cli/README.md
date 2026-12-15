# P1 MOD-001 project CLI replay

Five isolated projects exercise a dotted import and rejection for a missing module, an import cycle, colliding aliases and a missing export. Both project execution modes reach the dotted function and print 42. The four rejection cases produce distinct exact diagnostics and no stdout in both modes.

These observations cover unlocked local project entry points. Locked snapshots have separate evidence in [P1 offline coverage](../../docs/P1_OFFLINE_COVERAGE.md). Canonical deduplication and other resolution boundaries require their own oracles before a full MOD-001 disposition.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-mod001-project-cli/replay.py target/debug/aiplus`.
