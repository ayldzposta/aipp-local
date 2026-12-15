# P1 PERF point-estimate policy trial

Ten synthetic summaries isolate P99 while keeping median and P95 within bounds. The existing decision function uses confidence intervals alone. In three controls it returns PASS because the interval is within the permitted bounds, even though the supplied point estimate is outside. The trial guard applies the inclusive observed limits described in STAB2713 in addition to the interval decision. It preserves the existing interval outcomes and returns INCONCLUSIVE for a point-only violation.

These summaries are hand-selected inputs to the decision function. They do not assert that a measured corpus produced such point and interval combinations. INCONCLUSIVE is a proposed classification for prospective review, not an approved policy change. This trial does not modify the gate or record real performance. The [threshold arithmetic matrix](../p1-perf-boundary-engine-matrix/README.md) addresses a separate rounding issue.

Run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-perf-point-estimate-policy/replay.py` from the P1 worktree.
