# P1 TYP-004 and ERR-001 candidate oracles

The six source cases produce twelve observations on the same pinned interpreter and MIR binary. A marker distinguishes evaluating the right side of Optional coalescing for None from skipping it for Some. The Result control changes only the returned variant of the source function. Ok reaches the continuation with value 7. Err skips the continuation and returns to the caller. Incompatible error type and a non-Result return context fail with SEM006 at their respective propagation expressions.

The paired result observations establish branch behavior in these cases. Exact Err payload and destination identity require the separate PO-09 transition correspondence. Review these fixtures against the candidate FR-012, FR-013 and FR-035 links before any gate change. The existing parser test independently covers right-associative coalescing syntax.

Reproduce with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus` and `python3 evidence/p1-option-result-oracles/replay.py target/debug/aiplus`.
