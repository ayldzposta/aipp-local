"""Verify cleanup order across an inner function and its caller."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

INNER = "defer{print(1)};defer{print(2)};"
OUTER = "defer{print(3)};defer{print(4)};"
CALLER = f"fn main(){{{OUTER}inner();print(6)}}"
CASES = (
    ("fallthrough", f"fn inner(){{{INNER}print(5)}}\n{CALLER}", b"5\n2\n1\n6\n4\n3\n", ""),
    ("return", f"fn inner()->Int{{{INNER}return 5}}\n"
     f"fn outer()->Int{{{OUTER}return inner()}}\nfn main(){{print(outer())}}", b"2\n1\n4\n3\n5\n", ""),
    ("propagated-err", f"fn inner()->Result[Int,Bool]{{{INNER}return Err(false)}}\n"
     f"fn outer()->Result[Int,Bool]{{{OUTER}let x=inner()?;print(x);return Ok(x)}}\n"
     "fn main(){outer();print(6)}", b"2\n1\n4\n3\n6\n", ""),
    ("panic", f'fn inner(){{{INNER}panic("first")}}\n{CALLER}', b"2\n1\n4\n3\n", "43..57"),
    ("double-panic", 'fn inner(){defer{print(1)};defer{print(2);panic("second")};panic("first")}\n'
     + CALLER, b"2\n", "42..57"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-nested-cleanup-") as directory:
        for index, (name, source, output, span) in enumerate(CASES):
            path = Path(directory) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            diagnostic = f"<source>:{span}: RUN006: explicit panic\n".encode() if span else b""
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
