# LIB-001 output failure with deferred actions pending

The source registers one deferred print in the caller and one in the callee. The host writer accepts a chosen prefix of `body`, fails one write, then accepts subsequent writes. This lets later output expose whether cleanup executed. The probe uses the source interpreter, `PreparedMir::run_general` and the production MIR diagnostic trace. [Fixture](probe.rs) · [Verification log](verification.log)

| Sink behavior | Interpreter output | General and traced MIR output |
|---|---|---|
| No failure | `body\nlater\ninner\nouter\n` | Same |
| Fail before the first byte | `inner\nouter\n` | Empty |
| Fail after two bytes | `boinner\nouter\n` | `bo` |
| Fail before the newline | `bodyinner\nouter\n` | `body` |

Both paths return `RUN005` for all three failures. The interpreter emits `output failed` at `29..42` and runs both deferred actions. MIR emits `output failure` at `0..0` and records both pending registrations as `Aborted` without executing either one. This difference affects observable output and any other cleanup effects in the applicable path. [Interpreter cleanup](../../src/runtime.rs#L32) · [MIR error dispatch](../../src/mir.rs#L312)

ERR-003 enumerates normal exit, return, propagation and panic. The accepted LIB-001 minimum signature does not decide the cleanup behavior of a host output failure. Decide that contract, its diagnostic, and the allowed partial output before registering the same oracle for both paths. [ERR-003](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L592) · [Owner decision form](../../docs/P1_OWNER_DECISIONS.md)

Run `RUSTUP_TOOLCHAIN=1.75.0 python3 -u evidence/p1-lib001-cleanup-output/replay.py` from the P1 worktree. The replay and all 17 existing standard-library and cleanup tests passed.
