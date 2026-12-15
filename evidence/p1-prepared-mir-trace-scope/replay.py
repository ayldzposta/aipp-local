"""Build and run a standalone probe linked to the unchanged aiplus library."""

import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

subprocess.run(["cargo", "build", "--locked", "--offline", "--lib"], check=True)
with TemporaryDirectory(prefix="p1-prepared-mir-") as directory:
    binary = Path(directory) / "probe"
    subprocess.run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", binary,
    ], check=True)
    subprocess.run([binary], check=True)
