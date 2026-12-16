# First P1 review batch return check

The return check reports the missing target and role pairs for the first review batch. It derives assignments from the verified CSV and original migration ZIP. For signed input, it uses the existing archive intake to verify the exact statement bytes, registry pin, scope, reviewer role and signatures before counting any record. The input is limited to the 33 assignments in this batch. [Review assignment check](../p1-review-batch-check/README.md) · [Existing signature intake](../p1-archive-review-intake/README.md)

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-review-return/check.py \
  --archive /path/to/migration/aiplus-evidence-29725119.zip --preflight
```

When the independent records arrive, replace `--preflight` with `--registry /path/to/reviewers.json --registry-pin VERIFIED_SHA256 --approvals /path/to/signed-approvals.json`. The report lists verified statements, criteria with all three roles complete, and missing assignments. Exit 0 means the check produced a report. The gate status remains a separate field.

The actual unsigned archive preflight reported 33 missing assignments and zero verified statements. The controls rejected a later archive, missing options, a bad registry pin, a release target, a repeated assignment, and a different evidence binding. Authorized signed records were unavailable for a successful signed-input test. [Verification log](verification.log)
