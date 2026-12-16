# Review intake from the original migration archive

The first P1 review batch targets the original migration evidence binding. The existing intake requires the expanded migration `gate` directory. If a reviewer has only the ZIP, passing it as `--evidence` fails because the atomic gate expects report files within a directory. This entry point verifies the ZIP's identity, expands it in temporary storage and calls the existing intake. [Review batch](../p1-first-review-batch/README.md) · [Directory intake](../p1-portable-review-intake/README.md)

Run the unsigned preflight from the P1 checkout.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-archive-review-intake/check.py \
  --archive /path/to/migration/aiplus-evidence-29725119.zip --preflight
```

The migration ZIP SHA-256 is `acd9f2a5ecbe130dc9025b8bc16a0961fff0f82c5be5a3e0dff27638894c955e`. Its gate binding is `5772d97f2dfb54402611a5848c6685c63b0f884dd1c5c177714a03f1e53248a4`. The renamed ZIP and expanded directory produced identical reports with exit 2, eleven evidence-ready criteria and zero approved criteria. The accepted historical ZIP, the later P1 Full Gate ZIP, a missing archive and invalid signing arguments were rejected with exit 3. [Migration decision](../fca-29725120/independent-migration-review.md) · [Verification log](verification.log)

After independent material is available, replace `--preflight` with `--registry /path/to/reviewers.json --registry-pin VERIFIED_SHA256 --approvals /path/to/signed-approvals.json`. Signer authority, independence, validity and exact binding are evaluated by the existing atomic gate. No signing material was available during testing.
