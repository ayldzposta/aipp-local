"""Verify nested Unit calls through the CLI and public MIR execution paths."""

import hashlib
import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command, expected=None):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, capture_output=expected is not None, timeout=30)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()
    if expected is not None:
        print(f"stdout={result.stdout!r} stderr={result.stderr!r}", flush=True)
        assert (result.stdout, result.stderr) == (expected, b"")


def main():
    run(["cargo", "build", "--locked", "--offline", "--bin", "aiplus", "--lib"])
    cli = Path("target/debug/aiplus").resolve()
    print(f"binary_sha256={hashlib.sha256(cli.read_bytes()).hexdigest()}", flush=True)
    with TemporaryDirectory(prefix="p1-unit-return-") as folder:
        folder = Path(folder)
        source = folder / "unit.aipp"
        source.write_text(
            "fn leaf(take_left:Bool)->Unit{if take_left{print(11);return};print(22)}\n"
            "fn relay(choice:Bool)->Unit{leaf(choice);print(33)}\n"
            "fn main(){relay(true);relay(false);print(44)}\n",
            encoding="ascii",
        )
        for mode in ("run", "run-mir"):
            run([cli, mode, source], b"11\n33\n22\n33\n44\n")
        probe = folder / "probe"
        run([
            "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
            "--extern", "aiplus=target/debug/libaiplus.rlib",
            "-L", "dependency=target/debug/deps", "-o", probe,
        ])
        run([probe, source])


if __name__ == "__main__":
    main()
