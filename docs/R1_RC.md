# R1 release candidate — 0.1.9
Basis: v0.1.8 and REQ v1.0.0-rc.1 CTS-001–004, EXE-001, §51.

Remediation: scalar MIR short-circuit lowering uses branches and a shared Bool result slot. Three differential scenarios and one Rust test function added. Exact negative source diagnostic codes are proposed oracles, inferred from the current parser/checker, not verified on a compiled product. Release runner uses an isolated temporary Cargo target, checks binary version, records source hashes and removes stale source-results.json. The temporary binary is removed after the run; build separately for installation. Source hashes cover listed Rust and conformance inputs, not the entire environment.

Open P0: Rust compilation and regression; full monomorphization and generic aggregates; MIR calls; GC temporary roots and deterministic cleanup; namespace isolation and aggregate exports; Decimal R1/R8 decision; atomic API/oracle approval and independent review. EXE-001 remains open. No sandbox or production readiness claim. R1 approval remains blocked even if the limited executable tests pass.
