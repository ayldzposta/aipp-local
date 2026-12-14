# P1 TYP-002 recursive signatures

Ten CLI observations compare explicit Int return, explicit Unit return, default Unit return, a value return without a return annotation and an untyped parameter. The interpreter and MIR agree. Explicit Int recursion prints the expected value. Recursive procedures with explicit and implicit Unit behave identically. A value return without the annotation receives SEM003, and omitting the parameter type receives PAR001.

TYP-002 says an omitted return type defaults to Unit and also requires explicit recursive signatures. The current compiler treats Unit defaulting as applicable to the observed recursive procedure. Clarify whether the recursive signature rule requires the literal Unit annotation before selecting a normative acceptance oracle. This package records observed behavior and leaves the gate and production source unchanged.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-typ002-recursive-signatures/replay.py target/debug/aiplus`.
