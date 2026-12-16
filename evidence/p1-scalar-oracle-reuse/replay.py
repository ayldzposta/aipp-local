"""Replay the existing independent Rust oracles on the narrow scalar witnesses."""

import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, timeout=30)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


run(["cargo", "build", "--locked", "--offline", "--lib"])
with TemporaryDirectory(prefix="p1-scalar-oracle-") as directory:
    binary = Path(directory) / "probe"
    run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", binary,
    ])
    run([binary])
