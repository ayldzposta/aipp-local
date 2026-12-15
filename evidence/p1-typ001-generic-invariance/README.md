# P1 TYP-001 generic parameter compatibility

Three paired controls distinguish matching Int instantiations from mismatched Bool instantiations at a list binding, nominal record binding and function argument. Both CLI execution paths accept the matched forms and reject the mismatches with SEM003 at exact byte spans. Rejected programs produce no stdout.

These observations support the selected List and Box cases in the TYP-001 review. They do not cover all generic constructors or type relations. The proposed gate mapping remains pending.

Replay with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-typ001-generic-invariance/replay.py target/debug/aiplus`.
