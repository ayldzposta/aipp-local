# FR-035 deferred file close after a host output failure

The source opens one fixture under an explicit read grant and registers `defer{print("before");file_close(file);print("after")}`. The sink either accepts writes or rejects the first body write and accepts subsequent writes. Linux procfs observes the exact fixture descriptor during each accepted write and after execution. The resource library's open count is checked against that observation. [Fixture](probe.rs) · [Verification log](verification.log)

| Condition | Interpreter | General MIR |
|---|---|---|
| Writes succeed | `body\nbefore\nafter\ndone\n`. Descriptor count changes from one to zero between the cleanup markers. | Same |
| First body write fails | `RUN005` and `before\nafter\n`. Descriptor count again changes from one to zero between the markers. | `RUN005`, empty output. The descriptor count is zero after the executor returns. |

The first failing write occurred with the descriptor open in both modes. Both modes released it before returning to the host in this fixture. Only the interpreter showed the language-level `file_close` between cleanup markers on the failure path. The after-return descriptor count alone cannot establish execution of the deferred block. The result extends the output-only witness with an external resource observer. [Output-only witness](../p1-lib001-cleanup-output/README.md) · [Existing FR-040 descriptor evidence](../p1-fr040-file-descriptor/README.md)

The source-level cleanup policy after `RUN005`, the accepted scope of the FR-035 and FR-040 oracles, and universal proof obligations remain open. Run `RUSTUP_TOOLCHAIN=1.75.0 python3 -u evidence/p1-fr035-output-file-cleanup/replay.py` from the P1 worktree. The four execution cases and 21 regression tests passed. [Owner decision form](../../docs/P1_OWNER_DECISIONS.md)
