# P1 full gate replay

The protected .119 verification script ran to completion against P1 source snapshot `ea50ca4`. The runner matches the migration replay wrapper and changes only the output root. Full Gate exited 0. The unsigned atomic gate exited 2 with APPROVAL BLOCKED.

| Check | Verified result |
| --- | --- |
| Rust 1.75.0 | 780 passed in each of default, arena, reserve, all_dead and combined |
| CLI and source fixtures | 298 functional results and 15 source fixtures passed |
| Lean 4.19.0 | 148 exact public and 169 exact extended axiom records |
| PRP | 15 Phase A bindings, 4,202 production cases and 4,458 historical cases |
| Integrity | 852 protected source hashes, 303 archive entries, ZIP CRC, freeze and temporary build cleanup |
| Signed readiness | 11 criteria evidence-ready, 0 signed criterion approvals, 10 open production blockers |

This fresh packet has binding `01ec04299c035b7dab227dd4517ef6b2816da0173a3c1ede8891076ae23c8691`. It differs from the migration packet used by the P1 signed-intake helper. State the exact evidence packet in any review. A signature is only applicable to its own binding. This run supplies current regression evidence and does not advance signed P1 or production acceptance.

The ZIP preserves the complete inner gate evidence. The expanded copy is retained locally beside the archive and is omitted from Git to avoid storing the same evidence twice. On another checkout, unpack the ZIP here before rerunning `PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-full-gate.fMvNkx7g/check-result.py` from the P1 worktree. The verifier also checks the accepted migration evidence archive in the project root.
