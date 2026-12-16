# Scalar MIR call-depth boundary for P2 scope review

The replay lowers a finite scalar countdown and tests adjacent inputs through the interpreter CLI, MIR CLI, prepared dispatcher, general executor and diagnostic trace. The expected behavior at the observed depth boundary is success at counter 62 and a call-depth refusal at counter 63. The frame count includes the main frame and the base-case frame when reached.

| Input | Interpreter CLI | MIR CLI | General executor trace |
|---|---|---|---|
| Counter 62 | Exit 0, `1\n7\n`, empty stderr | Same | Maximum depth 64, 634 rows, 63 transfers of Int(7), terminal Finished |
| Counter 63 | Exit 1, `1\n`, RUN004 at `0..55` | Exit 1, `1\n`, RUN004 at `45..54` | Maximum depth 64, 509 rows, no transfers, RUN004 failure prefix at the rejected Invoke |

In both cases the prepared dispatch, explicit general path and traced path agree on stdout and full Rust diagnostic. The CLI paths differ at the failed call span. The interpreter constructs the diagnostic from the callee function node. MIR uses the invocation span carried by the instruction. Review whether an R1 equivalence oracle compares source spans on depth refusal and whether the first P2 slice includes depth-refusal prefixes. The recorded failure prefix has no normal terminal row. [Interpreter boundary](../../src/runtime.rs#L31) · [Scalar calls](../../src/mir.rs#L190) · [General calls](../../src/mir.rs#L293)

The 15 existing Rust CTR/CPR tests and both Lean 4.19.0 audits passed. CTR retained the recorded `propext` dependency on `forwardRun`. The audit and two finite traces leave PO-01, PO-02 and GAP-11 open. [Rust verification](verification.log) · [Lean and preserved Full Gate verification](lean-and-integrity.log)

From the P1 checkout, run `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-scalar-call-depth-boundary/replay.py`. The Full Gate evidence comparison reuses the recorded run covering `ea50ca4`.
