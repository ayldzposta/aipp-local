"""Compare Optional and Result type boundaries in both execution modes."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("optional-control", "let x:Int?=Some(7);print(x??8)", b"7\n", ""),
    ("result-control", "let x:Result[Int,Bool]=Ok(7);print(1)", b"1\n", ""),
    ("result-to-optional", "let x:Result[Int,Bool]=Ok(7);let y:Int?=x;print(1)", b"", "50..51"),
    ("optional-to-result", "let x:Int?=Some(7);let y:Result[Int,Bool]=x;print(1)", b"", "52..53"),
    ("coalesce-wrong-type", "let x:Int?=Some(7);print(x??true)", b"", "38..42"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-option-result-types-") as directory:
        for index, (name, body, output, span) in enumerate(CASES):
            path = Path(directory) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
            diagnostic = f"<source>:{span}: SEM003: type mismatch\n".encode() if span else b""
            expected = (int(bool(span)), output, diagnostic)
            for offset, mode in enumerate(("run", "run-mir"), 1):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"echo{2*index+offset} {name} {mode} exit={actual[0]} "
                      f"stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
