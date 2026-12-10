# v0.1.27.2 experimental candidate
Baseline v0.1.27.1: all 78 reported source hashes matched; existing tests unchanged.
PERF-01 open: equivalent v26 profiling not implemented.
PERF-02–05 implemented, unverified: scan/prune/alloc timers and root buffer capacity growth events. Allocation timer includes pressure GC, excludes payload construction. Growth events are not allocator calls.
PERF-06 open: managed slot cache not implemented.
PERF-07 implemented, unverified: reusable root buffer, borrowed slices; pressure collection copies roots and includes prospective edges.
PERF-08–09 open: no lazy scanning or interval changes; preserve safety.
PERF-10 partial: existing cleanup safety tests unchanged; no new proof.
PERF-11–13 partial: three workloads, alternating 5 warmups + 30 samples, separate single RSS run, proposed 5% gate. GNU time required. No execution evidence.
PERF-14–15 partial: baseline integrity verified; regression and MSRV execution pending.
No debt item closed. Root cause remains unknown. No new dependencies or language features.
