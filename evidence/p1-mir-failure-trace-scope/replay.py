"""Compile the P1 failure-path probe against the production Rust library."""

import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

subprocess.run(["cargo", "build", "--locked", "--offline", "--lib"], check=True)
with TemporaryDirectory(prefix="p1-mir-failure-trace-") as directory:
    binary = Path(directory) / "probe"
    subprocess.run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", binary,
    ], check=True)
    subprocess.run([binary], check=True, timeout=30)
