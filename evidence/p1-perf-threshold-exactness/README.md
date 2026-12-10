# P1 ADR-011 inclusive performance thresholds

Nine deterministic synthetic sample sets exercise the actual paired bootstrap comparison. Exactly +5% in A/B and exactly -3% or +3% in A/A currently return FAIL. In these constant sample cases, ratio-first floating-point arithmetic produces 5.000000000000004 or ±3.0000000000000027 for both the estimate and the interval endpoints. The documented STAB2713 limits are inclusive.

The in-memory candidate calculates percentage change by subtracting before dividing. It accepts the exact endpoints for these samples and retains rejection for the outside controls and acceptance for the inside controls. This is a bounded numerical correction trial. It does not settle point-estimate policy, establish platform performance, or edit the historical gate. Prospective application depends on approved ADR-011 protocol and authorized gate changes.

Reproduce with `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-perf-threshold-exactness/replay.py`. The output records the bootstrap engine and exact deltas, bounds and statuses.
