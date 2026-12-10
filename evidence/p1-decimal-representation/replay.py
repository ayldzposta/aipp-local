"""Compile a public API probe against the pinned existing library."""

from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

subprocess.run(["cargo", "build", "--locked", "--offline", "--lib"], check=True)
with TemporaryDirectory(prefix="p1-decimal-representation-") as folder:
    probe = Path(folder) / "probe"
    subprocess.run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", probe,
    ], check=True)
    subprocess.run([probe], check=True)
