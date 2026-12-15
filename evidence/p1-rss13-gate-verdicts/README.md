# P1 RSS-13 producer and source-runner verdict comparison

Ten isolated controls exercise the existing runner logic. The first five invoke the actual release producer's execute function in an isolated namespace without initiating a Full Gate. Its generic process verdict is PASS for zero, FAIL for a diagnostic exit, internal panic exit or signal, and BLOCKED for timeout. Its differential-oracle layer separately evaluates expected diagnostics.

The remaining five invoke an unchanged copy of run_r1.py with a synthetic one-row manifest and stand-in compiler processes. A valid success and a matching expected diagnostic pass. Wrong diagnostic, ICE001 and signal termination fail. This confirms that neither abnormal outcome tested can satisfy an expected source rejection. No fault is injected into the actual compiler.

The runners retain exit information but do not expose all of the distinct categories in the [candidate classifier](../p1-rss13-crash-oracles/README.md). NFR-019-B has no bound cases. A reviewed threshold for declaring a crash, any live compiler fault evidence and the approved gate fixture registration remain separate work.

Run `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-rss13-gate-verdicts/replay.py` from the P1 worktree.
