# P1 provider-worker applicability

CON-001-02 requires isolation if provider workers exist. The default .119 Cargo graph resolves to one package, no dependencies and no enabled features. The standard-module registry in `src/stdlib.rs` exposes core, math, string, collections, convert and io. The production CLI dispatch in `src/main.rs` exposes compiler and execution commands. The inspection located no provider-specific feature or command in that configuration.

Nine project CLI observations cover three sources. An exploratory `std.ai` import fails with MOD001. An exploratory `ai("test")` call fails with SEM001 and empty output. An existing `std.math` import checks and executes successfully. The probes cover these entry forms only. The absence of a Cargo dependency is supporting configuration evidence and does not rule out arbitrary in-process capabilities.

Submit a candidate applicability decision for the default .119 compiler profile. Keep the conditional isolation requirement for a profile that enables provider workers. This evidence does not exercise managed-heap isolation or an in-process provider-call observer. CON-001-02 remains NOT RUN in the signed gate snapshot, and AIR-005-A retains its distinct provider-observation gap.

Reproduce with `export RUSTUP_TOOLCHAIN=1.75.0`, `cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-provider-applicability/replay.py target/debug/aiplus`.
