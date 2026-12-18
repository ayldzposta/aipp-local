# NFR-020 dependency integrity coverage trial

The replay evaluates the actual migration gate and verifies the manifest and exact outcomes of the four isolated locked-dependency scenarios. The changed dependency and restored dependency ran under the same pinned lock. The checker refused the changed bytes before launching the compiler, and launched the compiler after verification of the restored bytes. [Offline observations](../p1-locked-dependency-offline/README.md) · [Trial log](verification.log)

| Criterion | Existing group retained | Candidate groups |
|---|---|---|
| NFR-020-A, correct hash accepted | Positive `crs:correct` | Changed bytes as negative. Changed/restored pair as boundary. |
| NFR-020-B, changed bytes rejected | Negative `crs:tamper` | Restored bytes as positive. Changed/restored pair as boundary. |

Both candidate policies satisfy the protected coverage predicate in memory. Removing any one of the three references for either criterion makes that criterion incomplete. Both unsigned results are PARTIAL. The 22 existing gate tests passed. The archived gate returned `APPROVAL BLOCKED`, exit 2. [Coverage predicate](../../conformance/atomic_gate.py#L22)

The trial uses criterion-specific local references. The existing CRS registry associates `correct`, `tamper` and `missing` with different criterion IDs. Register the reviewed oracles with the appropriate criterion identifiers before using the observations in a future gate binding. The paired boundary shares one observation with a polarity group in each row. That classification remains subject to review. [Case registry](../../conformance/CRS_CASES.json)

From the P1 worktree, run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-nfr020-coverage-trial/replay.py /path/to/migration-packet/gate` with the extracted migration evidence.
