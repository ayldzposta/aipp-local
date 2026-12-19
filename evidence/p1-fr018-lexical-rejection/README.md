# FR-018-B lexical rejection

Run `bash evidence/p1-fr018-lexical-rejection/verify.sh` from the P1 root. At 2907918 this returned 0. Both CLI modes rejected ten malformed inputs each with empty stdout and exact LEX001 spans. Invalid third and fourth bytes and incomplete sequences at EOF exercise multi-byte error spans. Four valid scalar controls per mode preserved the original bytes. All 15 lexer and seven standard library tests passed. See [execution log](verification.log).

Only the registered negative fixture contributes to the bound criterion. Removing its result or changing it to FAIL prevents coverage. The extra observations do not change applicability or resolve the separate FR-018-A mapping question. Section 44 distinguishes conformance from acceptance. FR-018-B remains unsigned PARTIAL.

The [portable verifier](../p1-portable-full-gate/README.md) returned 0 with the accepted audit-history archive. Its [recorded packet results](integrity.log) describe the previous Full Gate. No new Full Gate was run. The atomic gate still returns 2 with eleven evidence-ready criteria and no signed criteria.
