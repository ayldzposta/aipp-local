# Expression statement feasibility in verified MIR

At 45c2414 the [production comparison](production.log) still exits 1 with the same twelve MIR001 discrepancies in 78 observations. All 57 accompanying Rust tests passed. Reproduce with `bash evidence/p1-mir-expression-statements/verify.sh`.

The [probe](probe.rs) uses the twelve failing expression shapes and one additional loop with deferred list access. For each shape, replacing the six bytes of `let v=` with six spaces preserves diagnostic offsets. The interpreter executes that bare source. Direct MIR lowering rejects it. The probe lowers the bound source, removes only its unused binding copy in memory, retains the slot declaration and verifies the resulting program again. No source lowering change is installed.

Run `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-mir-discard-feasibility/replay.py`. The [replay](verification.log) exits 0. Across five configurations, all 65 variants matched the independent expected outputs and diagnostics through prepared dispatch and general execution. Cases include side effects, untaken branches, exact RUN002 spans and deferred cleanup. In each loop trace the discarded list was absent at the periodic collection and the cleanup list survived. The audit rejected five missing-survivor records. The verifier rejected five variants missing a required copy. The four default Rust suites passed 45 tests, some shared with the production comparison.

The [initial probe](initial.rs) [failed](initial.log) on tap()+1 because the callee also copies its return value. The revised selector requires two copies for that shape, excludes the return slot and checks that the remaining copy reads the binary result.

The evidence isolates the lowering decision for the tested examples. An unused slot remains in the variant, so this does not establish identical slot limits or resource behavior for a future compiler change. The managed loop covers periodic collection only. The production discrepancies and R1 scope decision remain open. No Full Gate was rerun.
