# P1 prospective performance threshold engine matrix

The current paired comparator and a subtraction-first candidate ran in memory on the existing NumPy and pure Python bootstrap paths. The inputs are synthetic integer durations. Three scales, two sample shapes and nine exact threshold cases give 108 observations. For each candidate case, the observed median, P95 and P99 changes and all three resampled intervals must agree with the exact proportional change. Cases immediately inside, on and outside the inclusive A/B and A/A thresholds are checked.

This validates the candidate arithmetic in a bounded proportional corpus. It does not change the protected gate, measure actual performance, validate arbitrary nonproportional resampling, or settle how point estimates and intervals jointly govern the prospective gate. ADR-011 ratification and PERF acceptance remain pending.

Run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-perf-boundary-engine-matrix/replay.py` on a host with NumPy already available. The probe explicitly exercises the comparator's built-in Python fallback as well.
