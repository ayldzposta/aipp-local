"""Replay a right-associative coalescing witness against the production library."""

import os
import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command):
    print(f"+ {shlex.join(map(str, command))}", flush=True)
    result = subprocess.run(command, timeout=120)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


run(["rustc", "--version"])
run(["git", "rev-parse", "HEAD"])
run(["cargo", "build", "--locked", "--offline", "--lib"])
build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
with TemporaryDirectory(prefix="p1-syn003-coalesce-") as scratch:
    probe = Path(scratch) / "probe"
    run(["rustc", "--edition=2021", Path(__file__).with_name("probe.rs"),
         "--extern", f"aiplus={build / 'libaiplus.rlib'}", "-L", f"dependency={build / 'deps'}", "-o", probe])
    run([probe])
run(["cargo", "test", "--locked", "--offline", "--test", "parser", "--test", "mir"])
