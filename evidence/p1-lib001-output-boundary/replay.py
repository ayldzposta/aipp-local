"""Exercise the approved print(String) API with short writes and a closed pipe."""

import hashlib
import os
import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, check=False, timeout=30)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


def check_cli(cli, program, mode, expected_stderr):
    command = [cli, mode, program]
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, capture_output=True, timeout=15)
    print(f"exit={result.returncode} stdout={result.stdout!r} stderr={result.stderr!r}", flush=True)
    assert (result.returncode, result.stdout, result.stderr) == (0, "é\ntail\n".encode(), b"")

    reader, writer = os.pipe()
    os.close(reader)
    print("+", shlex.join(map(str, command)), "with closed stdout reader", flush=True)
    with os.fdopen(writer, "wb") as output:
        result = subprocess.run(command, stdout=output, stderr=subprocess.PIPE, timeout=15)
    stderr = result.stderr.replace(os.fsencode(program), b"<source>")
    print(f"exit={result.returncode} stderr={stderr!r}", flush=True)
    assert (result.returncode, stderr) == (1, expected_stderr)


run(["cargo", "build", "--locked", "--offline", "--bin", "aiplus", "--lib"])
cli = Path("target/debug/aiplus").resolve()
print(f"binary_sha256={hashlib.sha256(cli.read_bytes()).hexdigest()}", flush=True)
with TemporaryDirectory(prefix="p1-lib001-output-") as folder:
    folder = Path(folder)
    source = folder / "print.aipp"
    source.write_text('fn main(){print("é");print("tail")}\n', encoding="utf-8")
    check_cli(cli, source, "run", b"<source>:10..21: RUN005: output failed\n")
    check_cli(cli, source, "run-mir", b"<source>:0..0: RUN005: output failure\n")
    binary = folder / "probe"
    run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", binary,
    ])
    run([binary])
