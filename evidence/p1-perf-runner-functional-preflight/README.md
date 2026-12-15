# P1 benchmark workload and runner preflight

The release CLI and the existing paired runner completed functional checks for all eight workloads in the paired gate. The CLI output matched exactly in MIR mode. For each workload, the runner accepted a single-run request, a request for 16 executions, and a quit command. It checked output internally and emitted two positive numeric replies. In a negative control, an intentionally wrong expected-output file caused exit 101 before any sample was emitted.

The runner measures elapsed time as part of its protocol. This preflight validates replies without retaining timings or comparing speed. No A/A or A/B run was performed. Loop MIR coverage and calibrated PERF acceptance remain separate.

Build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --release --bin aiplus --example paired_runner`. Replay with `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-perf-runner-functional-preflight/replay.py target/release/aiplus target/release/examples/paired_runner`.
