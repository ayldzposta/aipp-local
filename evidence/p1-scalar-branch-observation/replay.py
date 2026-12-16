"""Compare authentic scalar branch traces with the real CLI modes."""

import hashlib
import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command, expected_output=None):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, capture_output=expected_output is not None)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()
    if expected_output is not None:
        print(f"stdout={result.stdout!r} stderr={result.stderr!r}", flush=True)
        assert (result.stdout, result.stderr) == (expected_output, b"")


run(["cargo", "build", "--locked", "--offline", "--bin", "aiplus", "--lib"])
cli = Path("target/debug/aiplus").resolve()
print(f"binary_sha256={hashlib.sha256(cli.read_bytes()).hexdigest()}", flush=True)
with TemporaryDirectory(prefix="p1-scalar-branch-") as directory:
    directory = Path(directory)
    probe = directory / "probe"
    run([
        "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
        "--extern", "aiplus=target/debug/libaiplus.rlib",
        "-L", "dependency=target/debug/deps", "-o", probe,
    ])
    for predicate, output in (("true", b"11\n"), ("false", b"22\n")):
        source = directory / f"branch-{predicate}.aipp"
        source.write_text(
            "fn choose(take_left:Bool)->Int{if take_left{return 11}else{return 22}}\n"
            f"fn main(){{print(choose({predicate}))}}\n",
            encoding="utf-8",
        )
        for mode in ("run", "run-mir"):
            run([cli, mode, source], output)
        run([probe, source, predicate])
