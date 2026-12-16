"""Check adjacent finite recursion inputs across the CLI and MIR entry points."""

import hashlib
import shlex
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory


def run(command):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, timeout=30)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


def check_cli(binary, path, mode, counter):
    command = [binary, mode, path]
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, capture_output=True, timeout=15)
    actual = (result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>"))
    print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}", flush=True)
    if counter == 62:
        assert actual == (0, b"1\n7\n", b"")
    else:
        span = "0..55" if mode == "run" else "45..54"
        assert actual == (1, b"1\n", f"<source>:{span}: RUN004: call depth limit\n".encode())


def main():
    run(["cargo", "build", "--locked", "--offline", "--bin", "aiplus", "--lib"])
    cli = Path("target/debug/aiplus").resolve()
    print(f"binary_sha256={hashlib.sha256(cli.read_bytes()).hexdigest()}", flush=True)
    with TemporaryDirectory(prefix="p1-scalar-depth-") as folder:
        directory = Path(folder)
        probe = directory / "probe"
        run([
            "rustc", "--edition=2021", str(Path(__file__).with_name("probe.rs")),
            "--extern", "aiplus=target/debug/libaiplus.rlib",
            "-L", "dependency=target/debug/deps", "-o", probe,
        ])
        for counter in (62, 63):
            path = directory / f"depth-{counter}.aipp"
            path.write_text(
                "fn down(n:Int)->Int{if n==0{return 7};return down(n-1)}\n"
                f"fn main(){{print(1);print(down({counter}))}}\n",
                encoding="ascii",
            )
            for mode in ("run", "run-mir"):
                check_cli(cli, path, mode, counter)
            run([probe, path, str(counter)])


if __name__ == "__main__":
    main()
