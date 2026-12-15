# P1 FR-040 file descriptor and closed-read evidence

Ten assertions run against the production resource library. Linux procfs identifies the exact fixture descriptor independently of the library's counter. Closing an alias removes that descriptor while the original shared handle remains available to observe the closed state. Both direct read APIs return BrokenPipe with the message `resource closed`. Repeated close leaves the quota unchanged. A fresh open succeeds after the quota is released.

This is a bounded Linux host observation for FR-040-A/B and MEM-003. The exact error belongs to the Rust resource API. It does not expose the AI++ language-level Err payload. The existing paired CLI observations establish early return after a closed read. The evidence remains a candidate for reviewed gate mapping.

Run `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-fr040-file-descriptor/replay.py` from the P1 worktree.
