# Scalar call argument visibility in the current MIR trace

Four acyclic sources exercise the source interpreter, verified `PreparedMir::run_general`, and `run_exceptional_trace`. Each run finishes successfully with identical output across those three paths. The fixture varies a single Int argument from 17 to 29 in each source pair. [Execution log](verification.log)

| Callee | Result of exchanging the two traces while holding each program and its stdout fixed |
|---|---|
| Returns a constant `3` | All nine trace rows are identical. Both the control audit and transfer audit accept either trace. |
| Returns its Int argument | The recorded return transfer is the only trace difference. The control audit accepts both exchanged traces. The transfer audit rejects both. |

The general executor reads the caller slot and initializes the callee parameter slot in `Inst::Invoke`. The existing trace does not directly expose that scalar write. The unchanged-output pair shows that output, control trace and recorded return transfers together can leave an incoming argument unobserved. The first P2 checkpoint needs a justified source for caller argument values and initialized callee parameters at the call transition. [Invoke implementation](../../src/mir.rs#L293) · [Control comparison](../../src/independent_exceptional.rs#L93) · [Transfer comparison](../../src/semantic_correspondence.rs#L29) · [Draft checkpoint](../../docs/P2_NARROW_SCOPE_DECISION.md)

The initial probe exited 101 because it expected the control audit to reject a changed return transfer. The revised probe checks the control and transfer audits separately. All four cases and 25 existing CTR, CPR and TCR tests passed on Rust 1.75.0. Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 python3 -u evidence/p1-scalar-argument-visibility/replay.py` from the P1 worktree. [Initial probe output](initial-probe.log)
