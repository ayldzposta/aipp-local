# STB28 — stabilization increment 1

No new GC algorithm. Default backend and fixed GC unchanged. Experimental second destructor panic aborts the process, not a language panic; this is a proposed host policy, not full panic safety.

| ID | Package | Status | Evidence / limitation |
|---|---|---|---|
| STB-01 | GC Architecture Freeze | IMPLEMENTED | Exact arena.rs and heap.rs hashes; arena_heap experimental panic policy changed |
| STB-02 | Experimental Feature Isolation | IMPLEMENTED | Feature check and five build configurations |
| STB-03 | Panic-Safe Payload Lifecycle | PARTIAL | Experimental second destructor panic aborts; default heap recovery open |
| STB-04 | Resource Lifecycle State Machine | PARTIAL | Existing Open/Closed state and new alias lifecycle regression |
| STB-05 | Resource Alias Dataflow | OPEN | Identity API only; static dataflow absent |
| STB-06 | Alias-Aware Memory Accounting | OPEN | No accounting change |
| STB-07 | Exceptional CFG Verification | PARTIAL | Existing stack checks; inverted span rejection |
| STB-08 | Cleanup Exactly-Once Verification | PARTIAL | Result cleanup regression; no full proof |
| STB-09 | Panic Unwinding Safety | PARTIAL | Grant unwind regression; language unwind existing |
| STB-10 | Result Propagation Safety | PARTIAL | AST/MIR differential regression |
| STB-11 | Adversarial MIR Verification | PARTIAL | Invalid span and cleanup target |
| STB-12 | Resource Exhaustion Stress Tests | PARTIAL | 1000 bounded heap cycles |
| STB-13 | Concurrent Filesystem Stress Tests | PARTIAL | Symlink swap stress; no exhaustive race proof |
| STB-14 | Atomic Conformance Closure | OPEN | Existing RTM unchanged; no unsupported closure |
| STB-15 | MSRV & Source Integrity | PENDING | Local Rust tests and gate required |

Rust compilation not run in packaging environment. R1 remains blocked.
