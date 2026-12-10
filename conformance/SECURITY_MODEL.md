# Security Hardening v0.9.3

## Normative proposed production profile
- SH-001: Broker denies by default; authorization binds principal, canonical resource, operation, expiry and request ID. Recheck immediately before effect; model output cannot grant permission.
- SH-002: Native tool launch requires dedicated unprivileged identity, isolated mount/user/PID/network namespaces, minimal read-only root, bounded writable scratch, no host secrets, no inherited descriptors except explicitly brokered pipes, no host /proc or devices. Drop capabilities, set no_new_privs, architecture-checked seccomp allowlist, deny mount/ptrace/namespace creation. No fallback to unsandboxed launch.
- SH-003: Network default none; permitted requests use broker with DNS/IP validation, redirect reauthorization, TLS validation, response size and time limits. Block metadata/private addresses unless explicit separate policy permits.
- SH-004: Apply cgroup v2 CPU/memory/pids limits, wall deadline and output quota before launch; terminate entire process group/cgroup on timeout. If controls unavailable refuse launch.
- SH-005: Filesystem broker uses descriptor-relative resolution with no symlink escape and no race-prone check-then-open; immutable input snapshot; atomic approved output commit. Reject traversal, device nodes and unexpected hardlinks.
- SH-006: Audit request ID, principal, policy version, decision, tool hash, resource class and outcome; redact secrets; append-only protected storage. No raw prompt by default.
- SH-007: R3 native tool execution disabled; R7 enable only after independent adversarial review and all SH tests pass. Existing AI provider calls remain subject to AI-POL-001.

## Test matrix
| Test | Expected | Status |
|---|---|---|
| SH-T01 host /etc/passwd read | denied | PASS limited probe |
| SH-T02 scratch write | allowed | PASS limited probe |
| SH-T03 socket syscall | EPERM | PASS limited probe |
| SH-T04 symlink/hardlink race | denied | NOT-RUN |
| SH-T05 inherited descriptor | absent | NOT-RUN |
| SH-T06 capability escape / mount / ptrace | denied | NOT-RUN |
| SH-T07 cgroup exhaustion and deadline | entire workload terminated | NOT-RUN |
| SH-T08 DNS/redirect/SSRF | denied by policy | NOT-RUN |
| SH-T09 audit secret redaction | no secret | NOT-RUN |
| SH-T10 broker approval replay | denied | NOT-RUN |

Probe uses static trusted C executable, disposable chroot and namespaces, socket-only seccomp deny filter. It is NOT a production sandbox: no capability drop, full syscall allowlist, descriptor cleanup, resource enforcement or adversarial workload. Do not run untrusted programs with it. VAL-05 improves from FAIL to PARTIAL, production gate remains blocked.
