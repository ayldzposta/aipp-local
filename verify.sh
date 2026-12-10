#!/bin/sh
set -eu
cd "$(dirname "$0")"
exec python3 conformance/release_gate.py "$@"
