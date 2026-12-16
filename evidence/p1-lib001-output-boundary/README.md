# LIB-001 String output and a failing sink

This replay supplements the approved minimum `print(String)` contract and the earlier first-write refusal. It exercises the real `run` and `run-mir` CLI paths and the corresponding public execution functions. [Owner decision](../p1-lib001/OWNER_DECISION.md) · [Earlier output control](../../docs/P1_API_SCOPE_EVIDENCE.md)

| Sink | Observed result |
|---|---|
| Normal CLI capture | Both modes exited 0 and emitted `é\ntail\n` as UTF-8 with empty stderr. |
| CLI pipe with no reader | Both modes exited 1 with RUN005. The interpreter printed `10..21: RUN005: output failed`. MIR printed `0..0: RUN005: output failure`. |
| Rust writer limited to one byte per write | Both execution paths retried short writes and emitted the full eight bytes when the sink accepted them. |
| Rust writer limited to one, two, three or four bytes total | Both paths wrote the exact corresponding prefix and returned RUN005 at the next refused write. The one-byte prefix contains only the first byte of the UTF-8 character. The interpreter identifies the failing call span. MIR retains its default span. |

The output path uses fallible writes. The interpreter attaches the source expression span to its error. The MIR output branch constructs its diagnostic without that span and uses a different message. Decide whether the output failure oracle requires exact diagnostic parity and whether a sink failure may leave a partial byte prefix. Changing the diagnostic or output behavior requires the applicable profile decision. [Interpreter print](../../src/runtime.rs#L62) · [MIR print](../../src/mir.rs#L282)

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-lib001-output-boundary/replay.py`. The log records 4 CLI outcomes, 10 Rust writer controls, the standard library integration tests, and the verification of the preserved Full Gate for source snapshot `ea50ca4`. The observations are candidates for QG-10 review. [Verification log](verification.log)
