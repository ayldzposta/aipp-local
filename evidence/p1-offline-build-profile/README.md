# Offline compiler observations across the five Full Gate builds

The replay reuses the Full Gate feature combinations and the isolated-network project controls. For each combination, it validates the resolved Cargo graph, builds the product CLI with Rust 1.75.0, and traces the resulting binary in a fresh network namespace. The graph has one package, zero dependencies and zero build scripts in every build. [Cargo feature declarations](../../Cargo.toml) · [Execution log](verification.log)

| Build | Resolved features |
|---|---|
| Default | None |
| Arena | `arena-backend` |
| Reserve | `arena-backend`, `experimental-reserve` |
| All-dead | `arena-backend`, `experimental-all-dead` |
| Combined | `arena-backend`, `experimental-all-dead`, `experimental-reserve` |

Across 45 project runs, the two-file project succeeded on all three CLI paths. The sampled `std.ai` import and `ai(...)` call were rejected with the expected diagnostics. No project run made a network syscall visible to the tracer. Five socket controls confirmed that tracing could observe network syscalls. Each binary hash is recorded in the log. [Isolated network replay](../p1-air005-network-namespace/README.md)

This supplies candidate evidence for the R1 offline profile and its AIR-005-A configuration boundary. The proposed boundary binds the exact executable and resolved feature set to the linked-project observations. In-process provider invocations and provider-worker isolation require separate observations if applicable. Technical review must approve the applicable profile and whether its boundary requires further source or runtime observation. [Decision form](../../docs/P1_OWNER_DECISIONS.md)

Run `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-offline-build-profile/replay.py` from the P1 worktree. Linux user and network namespaces and `strace` are required.
