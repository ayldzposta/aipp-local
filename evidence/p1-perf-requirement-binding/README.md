# PERF requirement binding and release allocation

The replay traces the six BEN-001 target IDs and both BEN-002 parent IDs from the SRS to the existing R1 RTM and verified migration gate. All 16 resulting atomic rows have `FUTURE_PROPOSED` scope and `SCOPE REVIEW` status. None is an active R1 criterion in that gate. [SRS benchmark protocol](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L1957) · [Execution log](verification.log)

| Source | Current allocation |
|---|---|
| BEN-001 AOT build, CLI startup, memory, binary size and C comparisons | Ten rows shown as R2. The SRS additionally schedules a CLI startup repeat in R3. |
| BEN-001 incremental module rebuild | Two rows shown as R8. |
| BEN-002 reproducible build | Two NFR-009 rows shown as R2 and two AIR-035 rows shown as R3. |

PERF has zero requirement links in the blocker policy. The protected `blocker_ready` predicate rejects the existing policy and also rejects a local control with only the completeness flag set. The archived gate returned exit 2. The replay also passed ten synthetic point-estimate controls and five existing calibration tests. No new performance timings were collected. [Blocker policy](../../conformance/BLOCKER_EVIDENCE.json) · [Blocker predicate](../../conformance/atomic_gate.py#L47)

The R1 decision must specify whether the paired interpreter/MIR regression protocol is an R1 acceptance obligation or a development measurement. An R1 obligation needs explicit criterion IDs, workloads including the agreed Loop MIR path, matched binaries, calibrated A/A, and signed evidence. Deferral requires a reviewed PERF applicability and gate policy. The later BEN target allocations stay in their recorded release scopes until explicitly revised. [Owner decision form](../../docs/P1_OWNER_DECISIONS.md)

From the P1 worktree, run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-perf-requirement-binding/replay.py /path/to/migration-packet/gate` with the extracted migration evidence.
