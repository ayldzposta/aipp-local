# P1 TYP-005 checked integer and contextual literal boundaries

Eight paired sources exercise checked signed addition, subtraction, overflow on Int minimum divided by -1, zero division, sign-sensitive truncation, contextual Byte bounds, and refused Int-to-Float assignment. Both execution paths agree on the five Int arithmetic sources and on the two invalid typing sources, including diagnostic spans. Minimum divided by -1 uses subtraction-based expressions to isolate division from the separately observed prefix-minus lowering boundary.

A contextual Byte literal of 255 reaches execution in the interpreter. MIR returns MIR001 for the same source. Both reject the out-of-range literal 256 in semantic analysis. The observations refine the candidate TYP-005 mapping and expose a separate shared execution scope decision. Float IEEE behavior and native AOT applicability remain outside this run.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-typ005-integer-boundaries/replay.py target/debug/aiplus`.
