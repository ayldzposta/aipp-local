# Discarded list returns and cleanup roots

Run `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-mir-discarded-roots/replay.py` at the P1 root. The [log](verification.log) records exit 0 against 8874200. The runner uses the existing [feature selections](../p1-fr015-collector-scope/replay.py).

Three supported source forms discard a list returned by make(), bind the return to an unused name, or bind a list literal to an unused name. Each program also registers a deferred read of a distinct list and runs 75 loop iterations. The interpreter, traced MIR and prepared general executor all printed 75 then 42.

Across default, arena, reserve, all_dead and combined builds, each of the 15 traces had one periodic collection. The first allocation was absent from the observed roots and survivors. The list used by deferred cleanup was the sole survivor. The safepoint audit accepted all traces and rejected all 15 copies with the survivor record removed. Both default Rust suites passed ten tests each.

This observation covers [periodic collection](../../src/mir.rs#L222) for these source forms. It establishes neither immediate release nor the behavior of pressure collection, unwinding or the [unsupported bare list expression](../p1-mir-expression-statements/README.md). The twelve execution discrepancies remain open. A future candidate should repeat the lifetime comparison using the bare list itself.

The [portable verifier](../p1-portable-full-gate/README.md) checked the accepted audit-history ZIP and the existing P1 Full Gate packet. Its [results](integrity.log) include 852 source hashes, 303 manifest entries and 15 Phase A bindings. The approval gate remains blocked. No new Full Gate was executed.
