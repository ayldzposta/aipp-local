# P1 regression refresh

The Rust run used `cargo test --locked --offline -j 2` on the unchanged .119 source with Rust 1.75.0. Across 115 test-result summaries it recorded 780 passed, zero failed and zero ignored. The PRP baseline check and the three PRP Python tests exited successfully. The fresh Lean 4.19.0 extended audit exited 0 with all 169 expected axiom records, including the 148 public entries.

The integrity replay checked the archive SHA-256, all 303 accepted migration manifest entries, 852 protected source hashes and 37 earlier P1 manifests. The atomic gate preflight retained its existing binding and returned exit 2 with eleven evidence-ready criteria and zero signed approvals. The fresh regression checks are narrower than a G4 run. The accepted migration Full Gate is historical evidence.

The active P1 work remains scoped to evidence and decisions. See the [project checkpoint](../../PROJECT_NOW.MD) for pending independent reviews and recovery commands.
