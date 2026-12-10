#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
lean --version
lean FSS.lean
