# P1 CON-001-01 thread observation

On the pinned Linux build, a sequential user program loops, calls an ordinary function, and prints `3` through both CLI execution paths. The trace follows descendants and records clone, clone3, fork and vfork. Neither AI++ execution invoked those syscalls. A separate host thread control observed a successful CLONE_THREAD call. The preliminary manual probe returned PAR001 when it used `let mut`. The recorded replay uses AI++ mutable binding syntax (`var`).

This supplies a bounded positive candidate for CON-001-01 alongside the existing worker and message API refusal fixtures. It does not establish the boundary group or provider worker isolation for CON-001-02. The production gate still requires reviewed fixture bindings, applicable coverage and signed decisions.

Run `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-con001-thread-observation/replay.py target/debug/aiplus` from the P1 worktree. The trace uses the existing Linux strace tool.
