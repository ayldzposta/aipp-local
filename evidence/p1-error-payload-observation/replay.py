"""Replay preparation and diagnostic MIR observation with Rust 1.75.0."""

import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

subprocess.run(["cargo", "build", "--locked", "--offline", "--lib"], check=True)
with TemporaryDirectory(prefix="p1-error-payload-") as folder:
    root = Path(folder)
    binary = root / "probe"
    (root / "data.txt").write_text("fixture", encoding="ascii")
    subprocess.run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", binary,
    ], check=True)
    subprocess.run([binary, root], check=True, timeout=15)
