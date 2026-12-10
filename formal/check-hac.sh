#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
log=$(mktemp); trap 'rm -f "$log"' EXIT
{ lean --version; python3 hac_audit.py emit | lean --stdin; } 2>&1 | tee "$log"
python3 hac_audit.py audit "$log"
