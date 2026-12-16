# Portable verification for the recorded P1 Full Gate

Run this from a P1 checkout with Python 3.9 or later. Provide the accepted migration ZIP as a separate local input. The fresh Full Gate ZIP is tracked in the repository and can also be supplied with `--gate-archive PATH`.

```sh
PYTHONDONTWRITEBYTECODE=1 python3 evidence/p1-portable-full-gate/check.py \
  --accepted-archive /path/to/accepted/aiplus-evidence-29725119.zip
```

| Input | SHA-256 |
|---|---|
| Accepted migration ZIP | `ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a` |
| Fresh P1 Full Gate ZIP | `eae82076a342587e0adf2b4ae1eca7905fb335b9609693a99005167c6994d212` |

The original verifier reads an expanded packet beside its script and locates the accepted archive at a fixed path. On the relocated source replica, running `python3 evidence/p1-full-gate.fMvNkx7g/check-result.py` failed at the missing inner manifest. The portable entry point checks the original input hashes, stages the exact fresh ZIP privately, and delegates to the original verifier. It checks the 303 evidence entries and compares the 852 protected source hashes with the checkout. It derives its output from the recorded inputs and the current protected source bytes.

Two positive controls against a replica containing the protected sources reproduced the recorded JSON byte for byte. Both used a separate working directory. Three negative controls rejected exchanged or missing archive inputs with exit 1. The first control harness incorrectly expected the entire `audit-history` directory to be absent. Protected inputs include older archives in that directory. The corrected harness checked for the absence of the accepted .119 archive and exited 0. [Verification log](verification.log)

The Full Gate ran against source snapshot `ea50ca4`. It exited 0 and recorded 780 Rust tests per configuration, 298 functional checks, 15 source fixtures, 148 public and 169 extended axiom records, and 4,202 production and 4,458 historical replay cases. This portability change revalidates that evidence. The fresh packet's atomic gate exited 2 with 11 evidence-ready criteria and zero signed approvals. Use the separately bound migration packet for the existing signed review batch. [Recorded gate summary](../p1-full-gate.fMvNkx7g/postgate-verification.json) · [Signed review batch](../p1-first-review-batch/README.md)
