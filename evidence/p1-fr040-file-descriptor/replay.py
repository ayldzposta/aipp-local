"""Run a Linux descriptor probe against the built production resource library."""

import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

subprocess.run(["cargo", "build", "--locked", "--offline", "--lib"], check=True)
with TemporaryDirectory(prefix="p1-fr040-fd-") as folder:
    root = Path(folder)
    (root / "payload.txt").write_text("resource fixture", encoding="ascii")
    executable = root / "probe"
    subprocess.run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", executable,
    ], check=True)
    subprocess.run([executable, root], check=True)
