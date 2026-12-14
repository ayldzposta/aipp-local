# P1 first independent review batch

Assign independent reviewers for TECHNICAL, QA and SECURITY. Use the [ready index](../p1-review-handoff/review-ready-index.json) to inspect each criterion and the [target list](targets.csv) to identify the 11 criteria and their 33 target/role combinations. Review the migration packet identified by the binding in the CSV. The later Full Gate replay has a different binding.

The appointing authority supplies a JSON registry with `producer_ids` and `reviewers`. Each reviewer entry contains `id`, `role` and an Ed25519 PEM `public_key`. Confirm the exact registry SHA-256 through an independent trusted channel. Each reviewer retains their private key.

Approve only conclusions supported by the evidence. Submit approval records as a JSON array. Each record contains a `statement` object with `reviewer_id`, `role`, `binding`, `target`, `issued_at`, `expires_at` and `decision` set to `APPROVE`, plus a Base64 `signature` over the canonical UTF-8 JSON statement. Use timezone-aware ISO 8601 times. The [verifier](../../conformance/approval.py) defines canonicalization and signature checks. Record any objections in the review notes.

Return the registry, its independently confirmed SHA-256 and the approval array for [signed intake](../p1-approval-intake/README.md). This batch covers existing evidence-ready criteria. Scope decisions and production acceptance remain open.
