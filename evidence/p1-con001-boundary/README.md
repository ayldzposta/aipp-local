# P1 CON-001-01 rejection boundary

The existing bound negative fixtures reject unresolved `worker()` and `send(1)` directly. These candidate fixtures call each name through a relay function. The caller would print `started` before invoking the relay. The semantic check, interpreter and MIR CLI each report SEM001 at the unresolved call, with empty stdout. Adding an ordinary AI++ function of the same name preserves the caller and relay and produces `started\n1\n` in both execution paths. This supplies a control for symbol resolution and rejection before execution.

Candidate review for CON-001-01 can combine the bound direct negative fixtures, the separate [bounded single-thread observation](../p1-con001-thread-observation/README.md), and these rejection boundary probes. The latter two still require a reviewed fixture classification and gate binding. CON-001-02 provider-worker applicability remains open.

Run `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-con001-boundary/replay.py target/debug/aiplus` from the P1 worktree.
