# v0.1.27.9 experimental graph heap
Default HashMap implementation unchanged. Feature arena-backend replaces graph storage for AST and MIR at compile time. Handles grow from 8 bytes to owner/index/generation; this may increase Value size and memory cost. Payload maps remain separate; co-location is OPEN. Logical byte accounting includes edge capacity and payload charge, not arena reserved capacity or scratch buffers. GC work and sweep buffers reused. No new unsafe or dependencies. Fixed GC unchanged. Control feature inherited, not proof of profiling elimination.

| ID | Status | Evidence/limitation |
|---|---|---|
|01|IMPLEMENTED|compile-time backend selection|
|02|IMPLEMENTED|graph arena|
|03|IMPLEMENTED|iterative mark/sweep|
|04|OPEN|payload maps separate|
|05|PARTIAL|logical budget only|
|06|IMPLEMENTED|owner/index/generation|
|07|PARTIAL|existing roots preserved; alternate backend tests pending|
|08|PARTIAL|existing suspended roots preserved|
|09|PARTIAL|existing cleanup preserved|
|10|IMPLEMENTED|cycle test|
|11|PARTIAL|GC scratch reuse only|
|12|PARTIAL|control binary build only|
|13|IMPLEMENTED|equivalent graph and full workload benchmarks; not run|
|14|PARTIAL|four new tests; no fuzzing|
|15|PARTIAL|existing tests unchanged; MSRV not run|

All statuses unverified until local evidence. No CLOSED. R1 BLOCKED. Graph benchmark phases are sequential per binary, not randomized paired samples. No statistical CI. Full runtime benchmark compares each backend with v0.1.26, not direct paired backend A/B. Arena not default.
