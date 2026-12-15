"""Replay paired controls for loop and floating-point backend scope."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("while-loop", "var x=1;while x<3{print(x);x+=1}", b"1\n2\n", True),
    ("for-range", "for x in 1..3{print(x)}", b"1\n2\n", False),
    ("float32", "let x:Float32=1.5;print(x)", b"1.5\n", False),
    ("float64", "let x:Float64=1.5;print(x)", b"1.5\n", False),
    ("decimal", "let x:Decimal=1.5d;print(x)", b"1.5\n", True),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-exe001-") as directory:
        for index, (name, body, output, mir_supported) in enumerate(CASES):
            path = Path(directory) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
            for offset, mode in enumerate(("run", "run-mir"), 1):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                expected = (0, output, b"")
                if mode == "run-mir" and not mir_supported:
                    expected = (1, b"", b"<source>:0..0: MIR001: unsupported MIR construct\n")
                print(f"echo{2*index+offset} {name} {mode} exit={actual[0]} "
                      f"stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
