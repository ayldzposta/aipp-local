# v0.1.5 validation
Rust compilation and all Rust tests NOT-RUN (toolchain unavailable). RTM validation is structural only. Generic specialization, Decimal128, full GC roots and namespace resolution remain open.


## v0.1.5
Static specialization planning and canonical module graph discovery added. See docs/SPECIALIZATION_MODULES.md. Rust compilation and tests NOT-RUN. R1 approval BLOCKED.

`aiplus specializations examples/generic.aipp`

`aiplus modules examples/modules/main.aipp`

## v0.1.6
RTM structural validation 10/10 PASS; `sh -n verify.sh` PASS. Rust compiler unavailable; all Rust tests and product conformance NOT-RUN. Typed tree and function-only linking are experimental. Approval BLOCKED.

## v0.1.7
RTM structural validator and shell syntax check executed; Rust compiler unavailable. Seven MIR test functions NOT-RUN. No R1 approval, no EXE-001 closure. No SSA, optimizer, specialized call rewriting or full MIR semantics.

## v0.1.8
RTM structural check executed; Rust/Cargo unavailable. See evidence-r1/report.json for actual status. New Rust tests and differential cases NOT-RUN on product. R1 APPROVAL BLOCKED.

## v0.1.9
RTM structure 10/10 PASS; Python and shell syntax checks PASS. Actual release runner: 1 PASS, 28 BLOCKED, 0 FAIL; no Rust toolchain. New short-circuit lowering and exact diagnostic oracles uncompiled. R1 APPROVAL BLOCKED. See R1_RC.md.
