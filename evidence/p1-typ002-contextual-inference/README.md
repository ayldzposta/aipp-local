# P1 TYP-002 expected-type propagation

Three source pairs exercise contextual typing of a nullary generic enum variant, a generic record literal, and an empty list argument. Both execution modes agree on all twelve outcomes. A typed receiver resolves the nullary variant. An Int field matches the Int record context and fails in a Bool context. A function parameter with an exact List[Int] type admits the empty literal, while length alone supplies insufficient element context.

The results cover selected TYP-002 inference cases and complement the recursive signature replay. They do not establish completeness of inference for all supported constructors. Approved gate linkage remains open.

Replay with Rust 1.75.0 using `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-typ002-contextual-inference/replay.py target/debug/aiplus`.
