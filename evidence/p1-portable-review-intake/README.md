# P1 portable signed review intake

The intake accepts the exact migration gate directory at any local path. It resolves input paths from the caller's working directory and invokes the existing verifier from the P1 checkout. The reviewed binding and the eleven evidence-ready criteria come from the existing handoff index.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-portable-review-intake/check.py \
  --evidence /path/to/migration-packet/gate --preflight
```

For signed intake, replace `--preflight` with `--registry /path/to/reviewers.json --registry-pin VERIFIED_SHA256 --approvals /path/to/approvals.json`. The unchanged atomic gate checks the registry pin, signer role, independence, expiry, signature and packet binding. The helper returns the gate exit code after checking the handoff identity. Exit 2 is the current blocked state. Exit 3 indicates invalid intake.

The test relocated the migration packet to a temporary path with spaces. The fresh Full Gate packet was rejected when submitted to the migration intake. Its verification summary and source hashes passed independently. Both packets report identical criterion details and ten open blockers. The first review batch uses the migration binding. [First review batch](../p1-first-review-batch/README.md) · [Verification log](verification.log)
