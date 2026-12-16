# PERF Loop MIR workload and execution-path review

The historical MIC workload named `loop_mir` runs a 1,000-iteration integer loop through the MIR CLI and expects `1000\n`. The paired gate uses a 4,000-iteration loop under `scalar` and expects `4000\n`. The replay reads both original definitions, records their source digests and checks them on the same release build. It relies on the historical source's literal workload definition and stops if that definition changes shape. [Historical launcher](../../conformance/mic2951.py) · [Paired harness](../../conformance/paired_gate.py)

| Path | Verified behavior |
|---|---|
| CLI interpreter and MIR | Both modes exited 0 with their exact workload output and empty stderr. |
| Rust prepared execution | Both verified programs were eligible for scalar dispatch. The automatic prepared path and explicitly selected general executor matched the same oracle. |
| Paired example runner | The single-run and 16-run requests passed their internal output checks for both workloads. Exchanging the two expected-output files caused rejection with exit 101 before a timing reply. |

The paired runner lowers once before reading requests. Each counted execution calls `mir::run`, which constructs and verifies a new prepared plan before dispatch. The paired CLI mode includes process launch and lowering. Thus a prospective decision on Loop MIR coverage must specify workload identity and whether the timed path includes verification. Matching output and eligibility support that decision. They provide no timing equivalence evidence. [Runner](../../examples/paired_runner.rs) · [MIR dispatch](../../src/mir.rs#L158)

The historical Loop MIR replay remains INCONCLUSIVE: the recorded A/A P95 upper confidence bound is about 1.03453, above the historical 1.03 calibration ceiling. The current PERF blocker registry has zero mapped requirements. The real readiness predicate rejects that empty mapping even under a hypothetical completed policy. Technical review needs to decide whether to retain the historical Loop MIR workload or adopt a newly approved scope, define the measured paths and map the approved criteria. Calibrated A/A and prospective A/B remain P8 work. [Historical replay](../../docs/SEC2952_REPLAY.json#L273) · [Blocker policy](../../conformance/BLOCKER_EVIDENCE.json)

```sh
export RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1
cargo build --release --locked --offline --lib --bin aiplus --example paired_runner
python3 -u evidence/p1-perf-loop-mir-scope/replay.py target/release/aiplus target/release/examples/paired_runner
```

The runner replies were checked for protocol validity. Durations were discarded and no prospective performance comparison was run. The log contains the executed commands and the verification outcome for the preserved Full Gate covering `ea50ca4`. [Verification log](verification.log)
