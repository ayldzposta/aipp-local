# P1 Rune and Unicode String scope

The baseline SRS identifies Unicode text and Rune in SYN-001. Its R1 grammar discussion and QG-17 defer Rune literal syntax to the R8 extension and describe Rune values through std.string. The inspected implementation exposes String operations, with no built-in Rune type found in the type or standard-library registries.

Eight CLI observations check the source boundary. Both modes reject the tested single-quote literal form with LEX004 and reject the Rune type annotation with SEM008. Both accept the same character as a UTF-8 String and distinguish two UTF-8 bytes from one Unicode scalar.

Literal rejection agrees with deferral of the tested syntax. It does not resolve the outstanding Rune API and type applicability question. The Unicode String observations supply scoped evidence only, pending review of FR-018 and SYN-001 bindings.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-rune-string-boundary/replay.py target/debug/aiplus`.
