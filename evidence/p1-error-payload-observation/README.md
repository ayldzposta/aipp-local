# P1 FR-013-B and FR-040-B error payload observations

Two source programs execute through the production interpreter and MIR library entry points on a temporary fixture. Both print only the caller's continuation marker. One propagates a closed-file read error. The other propagates an explicit string Err from a callee.

The probe adds a Print immediately after each Err extraction in the lowered MIR and verifies the modified program before execution. The executed error edges print the exact values `resource closed` and `exact failure` before the caller resumes. The interpreter's open-file and closed-file behavior is observable through program output. Its closed-file Err string is corroborated by the FileRead implementation in the source. Dynamic payload observation here covers the instrumented MIR path.

These results support the pending FR-013-B and FR-040-B oracle decisions. Acceptance still requires an approved observation method and fixture mapping.

Run `RUSTUP_TOOLCHAIN=1.75.0 python3 evidence/p1-error-payload-observation/replay.py` from the P1 worktree.
