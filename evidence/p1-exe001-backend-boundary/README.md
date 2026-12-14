# P1 EXE-001 backend boundary evidence

Five source controls compare equivalent small outputs across backend construct boundaries. The interpreter and MIR both run the Int while loop and print a Decimal value. The interpreter also runs the for-range loop and prints explicitly typed Float32 and Float64 values. MIR rejects those three sources before output with MIR001.

| Scope question | Evidence | Review decision |
| --- | --- | --- |
| Core loops | Both modes run while. Range and list iteration are rejected by MIR in the [list and range replay](../p1-typ006-list-range/README.md). | Establish whether for-loop parity is required for the selected shared profile. |
| Numeric execution | Decimal executes on both paths. Float32, Float64 and separately tested [Byte](../p1-typ005-integer-boundaries/README.md) expose MIR boundaries. | Define supported backend types for R1 evidence and R2 equivalence. One floating-point value does not establish IEEE arithmetic behavior. |
| Prefix operators | [Prefix lowering replay](../p1-unary-lowering/README.md) records disagreements for numeric minus and Boolean not. | Decide shared profile applicability before considering a correction. |

EXE-001 defines interpreter and native AOT equivalence. These experiments run the current MIR executor and supply P1 scope evidence. They do not run native AOT and do not authorize P2 or change an approved language contract.

Build with `RUSTUP_TOOLCHAIN=1.75.0 cargo build --locked --offline --bin aiplus`. Replay with `python3 evidence/p1-exe001-backend-boundary/replay.py target/debug/aiplus`.
