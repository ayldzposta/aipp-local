# P1 VAL-05 CLI read grant and byte boundary

Five cases run in both interpreter and MIR modes with ordinary temporary files. The same short file is readable with the explicit grant and has no read continuation without the grant. A missing file also has no read continuation. An ASCII file of 1,048,576 bytes is read and its exact byte count is printed. Adding one byte suppresses the read continuation.

These are language-visible outcomes. The caller intentionally discards the Result and prints a continuation marker. Its successful exit in the three error cases is expected. The tests do not identify the exact Err payload or establish broader process isolation. The approved VAL-05 threat model and production acceptance remain open.

Build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and run `python3 evidence/p1-val05-cli-grant-boundary/replay.py target/debug/aiplus`.
