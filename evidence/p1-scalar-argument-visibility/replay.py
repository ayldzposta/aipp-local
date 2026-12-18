"""Compare diagnostic traces for two scalar call arguments."""

import os
import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, timeout=120)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


run(["rustc", "--version"])
run(["git", "rev-parse", "HEAD"])
run(["cargo", "build", "--locked", "--offline", "--lib"])
build = Path(os.environ.get("CARGO_TARGET_DIR", "target")) / "debug"
with TemporaryDirectory(prefix="p1-scalar-argument-") as directory:
    binary = Path(directory) / "probe"
    run([
        "rustc", "--edition=2021", Path(__file__).with_name("probe.rs"),
        "--extern", f"aiplus={build / 'libaiplus.rlib'}",
        "-L", f"dependency={build / 'deps'}", "-o", binary,
    ])
    run([binary])
run(["cargo", "test", "--locked", "--offline", "--test", "ctr2972565", "--test", "cpr2972571", "--test", "tcr2972575"])
