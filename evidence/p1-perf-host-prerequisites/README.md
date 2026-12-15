# P1 prospective performance host prerequisites

This read-only preflight used the existing paired gate's default CPU selection, profile identity, thermal guard and telemetry. The recorded Linux host exposes CPUs 0–7 to the process. The default selected CPU is 7, with sibling list 3,7 and the schedutil governor. Both guard calls succeeded, all 16 observed throttle-counter entries matched across the two calls, and the thermal values are recorded in the log.

Five independent temporary sysfs stand-ins confirm the missing sensor, strict temperature boundary, and missing counter outcomes. At 75,000 millidegrees the guard permits continuation, and at 75,001 it refuses. The benchmark entry point also refuses an empty counter collection.

These observations cover the prerequisites at a single point in time. No CPU settings or affinity were changed and no timed benchmark was run. A/A repeatability, thermal behavior under workload, and prospective PERF acceptance remain open.

Run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-perf-host-prerequisites/replay.py` from the P1 worktree.
