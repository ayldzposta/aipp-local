"""Compare observable cleanup order and termination for five execution paths."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CLEANUP = "defer{print(1)};defer{print(2)};"
CASES = (
    ("fallthrough", "fn main(){" + CLEANUP + "print(3)}", b"3\n2\n1\n", ""),
    ("return", "fn f()->Int{" + CLEANUP + "return 7}\nfn main(){print(f())}", b"2\n1\n7\n", ""),
    ("err", "fn f()->Result[Int,Bool]{" + CLEANUP + "return Err(false)}\n"
     "fn main(){f();print(3)}", b"2\n1\n3\n", ""),
    ("panic", "fn main(){" + CLEANUP + 'panic("first")}', b"2\n1\n", "42..56"),
    ("double-panic", 'fn main(){defer{print(1)};defer{print(2);panic("second")};panic("first")}',
     b"2\n", "41..56"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-err003-") as folder:
        for name, source, stdout, span in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            stderr = f"<source>:{span}: RUN006: explicit panic\n".encode() if span else b""
            expected = (int(bool(span)), stdout, stderr)
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
