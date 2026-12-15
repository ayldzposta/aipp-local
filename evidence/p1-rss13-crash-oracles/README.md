# P1 RSS-13 candidate crash and timeout classification

Four compiler controls check one successful compile and three exact diagnostics. Six isolated Python subprocess controls exercise the verdict paths for compiler panic encoding, signal termination, timeout, wrong diagnostic, unexpected exit and wrong success output. The controls do not inject a fault into the compiler. A timeout is recorded separately from a compiler crash and never satisfies an expected diagnostic.

The classifier uses exit 101 with ICE001 as the explicit panic signal of the current CLI. A signal and an unexplained exit are recorded separately. The exact exit, stdout and stderr must match the fixture oracle to pass a compiler control. The detached panic-encoding control does not prove that an actual production panic reaches the same path.

This is review evidence for NFR-019-B. Adding an approved harness oracle and a gate binding still requires review. Run with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-rss13-crash-oracles/replay.py target/debug/aiplus`.
