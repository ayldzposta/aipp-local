# P1 SYN-001 encoding and identifier boundaries

Five sources yield ten observations in the interpreter and MIR. Identical LF and CRLF sources accept an ASCII identifier with an underscore and digit and preserve UTF-8 text output. A Unicode identifier character yields LEX004 at the exact byte span. A single invalid byte inside a quoted string and a truncated multibyte sequence at EOF yield distinct LEX001 byte spans and no stdout.

The observations supplement the existing bound source fixtures. They cover the bounded source forms in this replay. Rune support and a full lexing conformance claim remain separate review items.

Replay using `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-syn001-source-bytes/replay.py target/debug/aiplus`.
