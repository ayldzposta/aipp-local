"""Compare source encoding and identifier boundary outcomes through both CLIs."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

VALID = 'fn main(){\nlet _x2="é🙂"\nprint(_x2)\n}\n'.encode("utf-8")
OUTPUT = "é🙂\n".encode("utf-8")
CASES = (
    ("lf", VALID, (0, OUTPUT, b"")),
    ("crlf", VALID.replace(b"\n", b"\r\n"), (0, OUTPUT, b"")),
    ("unicode-identifier", "fn main(){let café=1}\n".encode("utf-8"),
     (1, b"", b"<source>:17..19: LEX004: unexpected character\n")),
    ("invalid-byte-in-string", b'fn main(){print("\xff")}\n',
     (1, b"", b"<source>:17..18: LEX001: invalid UTF-8\n")),
    ("truncated-character", b"fn main(){}\n\xe2\x82",
     (1, b"", b"<source>:12..14: LEX001: invalid UTF-8\n")),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-source-bytes-") as directory:
        for index, (name, source, expected) in enumerate(CASES):
            path = Path(directory) / f"{name}.aipp"
            path.write_bytes(source)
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
