"""Locate Decimal range rejection across the actual CLI entry points."""

import hashlib
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


def ok(output):
    return 0, output, b""


def error(message, output=b""):
    return 1, output, b"<source>:" + message + b"\n"


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    cases = (
        ("finite", "print(1e6144d)", ok(b"1e6144\n"), True),
        ("direct", "print(1e6145d)", error(b"16..23: RUN002: decimal range exceeded"), False),
        ("after-output", "print(7);print(1e6145d)",
         error(b"25..32: RUN002: decimal range exceeded", b"7\n"), False),
        ("untaken", "if false{print(1e6145d)};print(7)", ok(b"7\n"), False),
    )
    unsupported = error(b"0..0: MIR001: unsupported MIR construct")
    with TemporaryDirectory(prefix="p1-decimal-stage-") as scratch:
        path = Path(scratch) / "main.aipp"
        for name, body, interpreted, finite in cases:
            path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
            mir = interpreted if finite else unsupported
            modes = {
                "syntax": ok(b"syntax OK\n"),
                "check": ok(b"semantic OK\n"),
                "check-project": ok(b"project semantic OK\n"),
                "verify-mir": ok(b"MIR verified\n") if finite else unsupported,
                "run": interpreted,
                "run-project": interpreted,
                "run-mir": mir,
                "run-project-mir": mir,
            }
            for mode, expected in modes.items():
                command = [binary, mode, path]
                result = subprocess.run(command, capture_output=True, timeout=15)
                actual = result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>")
                if "project" in mode and expected[2]:
                    expected = expected[0], expected[1], expected[2].removeprefix(b"<source>:")
                print(f"+ {shlex.join(map(str, command))} [{name}]")
                print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                assert actual == expected, (name, mode, expected, actual)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
