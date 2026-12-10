#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
lean --version
{ cat FSS.lean CRP.lean; for t in initial writeRefines nonempty forward simulation observation; do printf '\n#print axioms AIpp.CRP.%s\n' "$t"; done; } | lean --stdin
