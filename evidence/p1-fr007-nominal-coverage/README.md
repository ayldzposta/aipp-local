# FR-007-A record access and nominal enum construction

The current positive fixture checks syntax and semantics for constructing `P { x: 1 }`. The candidate probe reads `p.x` and constructs `E.B(1)` in the same program. Typed HIR and verified MIR both identify `E` as the nominal result. The MIR payload operand has type `Int`. Both executors print `1\n` from the field access. [Current fixture](../../conformance/source/record_ok.aipp) · [Probe and observations](verification.log)

The payloadless boundary `E.A` also has nominal type `E` and lowers with zero payload operands. An enum `F` with the same variant declarations is rejected when used as `E`. The rejection is `SEM003: type mismatch` at bytes `52..58`, with empty output.

The local coverage trial retains the registered positive observation, adds the field and payload witness to positive coverage, and uses `E.A` and the `F` rejection for the boundary and negative groups. All four removal controls and 19 Rust tests passed. The unsigned candidate is PARTIAL. Technical review must approve these mappings before fixture registration. The archived gate remains `APPROVAL BLOCKED`, exit 2. [Coverage policy](../../conformance/COVERAGE_POLICY.json)

Reproduce from the P1 worktree with `RUSTUP_TOOLCHAIN=1.75.0 PYTHONDONTWRITEBYTECODE=1 python3 -u evidence/p1-fr007-nominal-coverage/replay.py /path/to/migration-packet/gate`.
