# Full Gate v2 for the MIR expression candidate

Run from the clean verification branch with the locked offline toolchains and the accepted .119-Fix1 evidence ZIP available locally. Use a fresh directory outside the checkout. The runner requires at least 25 GiB free in the temporary filesystem.

```bash
export PATH="$HOME/.elan/bin:$PATH"
export RUSTUP_TOOLCHAIN=1.75.0 ELAN_TOOLCHAIN=leanprover/lean4:v4.19.0
python3 -B scripts/test_full_gate.py
python3 -B scripts/full_gate.py "$archive" "$out"
python3 -B scripts/verify_gate.py "$out" "$trusted_manifest_sha256"
```

The digest for a saved packet must come from a trusted record outside that packet. A checksum alone cannot authenticate the reviewer or grant acceptance.

* The historical lane exports the P1 snapshot, checks the archived Full Gate and its 303 entries, runs PRP unit tests and executes 58 prerequisites on that snapshot. It reuses the preserved historical run. It does not regenerate every historical build.
* The candidate lane binds the 853 source hashes to the reviewed MIR fix and its added regression test. It checks five Rust configurations by test identity, freeze checks, affected witnesses, reference paths, parser observations and the functional inventory. Another compiler change needs a new reviewed profile. The original PRP verifier still rejects this candidate's changed MIR hash.
* The formal lane evaluates the pinned sources with Lean, audits public and private dependencies and compares the historical probe and both production paths. Finite comparisons leave universal Rust correspondence open.
* The legacy release producer returns 1 on blocked approval. G4 requires the atomic evaluator to return 2, evidence integrity to hold, all 298 functional IDs to pass and the precise blocked state to satisfy CTR Fix1. Other failures remain failures. G5 requires independent review and separate owner approval.

The packet records individual commands and exits in summary.json. Use the per-mode msrv logs for the test inventory. The matrix wrapper and its child share a progress log in the initial runner, which can repeat the last progress line. No progress line determines a test result.
