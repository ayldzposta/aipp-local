# QG-11 individual ADR review input

The SRS requires individual ADR-001 through ADR-012 decisions. The P1 review packet and decision index supply proposals and evidence. The current gate exposes 20 cross-profile design targets and zero individual ADR targets. This tool prepares the 12 individual records for local review, with a SHA-256 for each source and referenced evidence file. The proposals, roles and questions come from the existing records. The decision fields are initially empty. [Review protocol](../../conformance/baseline/REQ_v1.0.0-rc.1.md#L2669) · [Existing gate boundary](../p1-qg11-adr-binding/README.md)

Copy `review-input.json` to a review location. Complete each `decision` object with the authorized disposition, profile and scope, rationale, alternatives, risk owner and reviewer. The checker verifies complete field structure and exact proposal provenance against the checkout. It reports both filled and pending records. Authorized decisions and cryptographic attestations remain separate inputs to the project acceptance process.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-adr-review-packet/check.py \
  --verify evidence/p1-adr-review-packet/review-input.json
```

Running the script without `--verify` emits a fresh blank review input. A changed source or evidence hash requires reviewing the corresponding newer inputs. The tracked sample has 12 pending and zero filled decisions. The controls rejected a missing row, duplicate row, changed input hash, changed evidence hash and incomplete decision. The package does not create a new gate binding. [Verification log](verification.log)

QG-11 also depends on the FR-032-A and NFR-018-R1-A requirement states and approval of the eventual ADR binding and blocker policy. The existing gate preflight and the stored Full Gate verification against `ea50ca4` were rerun during this check.
