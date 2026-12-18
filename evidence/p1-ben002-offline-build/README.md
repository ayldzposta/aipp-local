# BEN-002 clean release builds in an isolated network namespace

This replay copies the same 31 hashed Rust package inputs into two source roots with different path lengths. Each build uses a separate empty Cargo home and a clean target directory. Both builds use the Rust and Cargo 1.75.0 binaries, locked offline resolution, release mode, and path remaps to the same virtual source path. The Linux network namespace exposes only loopback and has no IPv4 route. A separate socket control verifies that tracing can observe socket calls. [Earlier cross-root build](../p1-ben002-cross-root-build/README.md) · [Commands and results](verification.log)

The build check follows descendants and inspects network-related syscalls. The first clean compile succeeded, but the initial assertion expected an empty trace and flagged local Unix socket pairs and signal notifications. The revised check accepts a local `socketpair(AF_UNIX, …)` and a read of end-of-file on a descriptor created by that process. It rejects socket creation, connection attempts and unmatched receives. [Initial trace](initial-trace.log)

Both clean builds exited 0 and produced byte-identical 5,476,824-byte binaries. Their SHA-256 is `246ca1dc3621948e30cfc5eb354dcbca618ca51b3da89e13c481ee01dbe8e7cd`. Each trace contained four local socket pairs and three local end-of-file reads. Neither trace contained an external network call. Both binaries reported version `0.1.29-rc.7.2.5.119`.

The result is candidate BEN-002 and ADR-004 evidence for this source snapshot and one Linux toolchain. NFR-009 remains in R2 scope and AIR-035 in R3 scope. The build recipe and exact fixture still require technical review before gate registration. [Release allocation](../p1-perf-requirement-binding/README.md)

Replay from the P1 worktree with `PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-ben002-offline-build/replay.py`. The host needs the pinned toolchain, `strace`, and unprivileged user and network namespaces.
