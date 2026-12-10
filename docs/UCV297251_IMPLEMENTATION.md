# UCV v0.1.29.7.2.5.1 — partial development candidate

Source: UCE29725_AUDIT.md (user-provided prior audit, sections 7 and 11). Baseline local execution evidence is archived, not attributed to this binary. No Rust toolchain was available for this implementation. All Rust changes and 13 new tests are NOT RUN. No normative promotion or independent approval.

| Package | Finding | Implementation / remaining work |
|---|---|---|
| UCV-01 | F02 | Typed frame-local CleanupContinuation with identity, optional instruction site and reason; unverified |
| UCV-02 | F02 | Explicit Return/ResultPropagation dispatch variant, Normal and Unwind runtime reasons. Result branch provenance not certified. |
| UCV-03 | F03 | Additional instruction-level diagnostic edges and cleanup dispatch/resume summaries. Conditional exceptional edges and dynamic unwind matching remain incomplete. |
| UCV-04 | F05 | Independent normal-edge region partition, cross-region edge and call-entry rejection; not a proof against arbitrary simultaneous mutations. |
| UCV-05 | F02/F05 | Exit-chain reason and payload checks; runtime CleanupEnd identity and originating dispatch check. No complete path proof. |
| UCV-06 | F03/F04 | Call-site return/unwind summaries, typed unwind continuation in existing frame-stack dispatcher. No context-sensitive interprocedural proof. |
| UCV-07 | F04 | Recursive cleanup, nested cleanup and double panic tests added; NOT RUN. |
| UCV-08 | F06 | Payload operand liveness and rejection of same-frame payload writes in nested cleanup regions; conservative existing root retention. Combined pressure tests NOT RUN; universal root completeness OPEN. |
| UCV-09 | F05 | Mutation tests for invalid exit reason, payload slot, payload overwrite, interior entry, illegal region exit; NOT RUN. |
| UCV-10 | F03/F05/F06 | ECF OPEN, Report.complete=false; RSS-13 deferred. |

All 63 baseline test files (including fixture data) byte-identical; 348 baseline tests are expected per configuration, not rerun. New suite has 13 tests; expected 361 per configuration if all compile and execute. Existing GC algorithms, heap feature selection, historical evidence, acceptance policies and blocker statuses unchanged. No new dependencies. The flow-resource change only handles the new dispatch variant using existing conservative transfer; no RSS-13 closure work. Runtime ownership is recomputed on general-engine entry, with possible performance cost. No current performance claim. The diagnostic graph retains the legacy block-level projection for compatibility; instruction edges and call-site summaries must not be interpreted as a certified executable graph. No complete AST/MIR equivalence claim.

## Local verification

`bash verify-local297251.sh` runs five MSRV configurations, functional gate and atomic evidence replay. Evidence goes to ~/Desktop/aiplus-evidence-297251. Approval remains blocked; inspect logs rather than treating a nonzero approval exit as a test failure. Review all new tests and source before relying on the candidate. Independent review remains mandatory.
