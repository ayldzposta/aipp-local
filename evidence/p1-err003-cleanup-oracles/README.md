# P1 ERR-003 cleanup oracles

Five sources isolate fallthrough, explicit return, Err return, panic and a panic raised by cleanup during unwinding. The interpreter and MIR match the exact exit code, output and diagnostic for each source. Two deferred actions execute once each in reverse registration order in the first four cases. The second panic reports the cleanup panic site and prevents the remaining cleanup marker. The process returns exit 1.

These bounded CLI observations support the proposed FR-035-A/B atomization. The second-panic result establishes visible behavior for this source. It does not prove an executor-wide terminal invariant or discharge the related production proof obligations.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` followed by `python3 evidence/p1-err003-cleanup-oracles/replay.py target/debug/aiplus`.
