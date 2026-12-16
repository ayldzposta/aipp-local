# Validate the first P1 review batch

The first-batch CSV supplies 33 assignments for 11 criterion targets. The archive intake verifies the pinned migration evidence and criterion IDs. The batch check also verifies that the CSV contains exactly one row for each required role per criterion, with the migration binding and stage recorded on every row. The existing review batch and archive intake are read-only inputs. [Batch CSV](../p1-first-review-batch/targets.csv) · [Archive intake](../p1-archive-review-intake/README.md)

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-review-batch-check/check.py \
  --archive /path/to/migration/aiplus-evidence-29725119.zip
```

Use `--targets PATH` to check a relocated copy of the CSV. The positive controls verified the tracked CSV and a reordered copy. The checker rejected a missing row, a duplicate row, an incorrect binding, a substituted role and the later Full Gate ZIP. Exit 0 indicates the assignment list matches the verified archive. The unsigned archive preflight still returns exit 2 with APPROVAL BLOCKED and zero signatures. [Executed controls](verification.log)
