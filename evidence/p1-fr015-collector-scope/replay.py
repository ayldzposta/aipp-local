"""Run the same FR-015-A witness against every selected collector build."""

import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
MODES = {
    "default": "",
    "arena": "arena-backend",
    "reserve": "experimental-reserve",
    "all_dead": "experimental-all-dead",
    "combined": "experimental-reserve,experimental-all-dead",
}


def run(command):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, cwd=ROOT, timeout=180)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


def main():
    with TemporaryDirectory(prefix="p1-fr015-collector-") as folder:
        binary = Path(folder) / "probe"
        for mode, features in MODES.items():
            print(f"mode={mode} features={features or '(default)'}", flush=True)
            options = ["--features", features] if features else []
            run(["cargo", "test", "--locked", "--offline", *options, "--test", "rsc294"])
            run(["cargo", "build", "--locked", "--offline", *options, "--lib"])
            run([
                "rustc", "--edition=2021", Path(__file__).with_name("probe.rs"),
                "--extern", "aiplus=target/debug/libaiplus.rlib",
                "-L", "dependency=target/debug/deps", "-o", binary,
            ])
            run([binary])


if __name__ == "__main__":
    main()
