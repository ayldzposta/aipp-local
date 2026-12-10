"""Compare the R1 API call forms on interpreter and MIR CLI paths."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = {
    "abs-literal": ('print(abs(-3))', [b"3\n", "MIR001"]),
    "abs-subtraction": ('print(abs(0-3))', [b"3\n", b"3\n"]),
    "math-qualified": ('print(std.math.abs(0-3))', ["SEM009", "SEM009"]),
    "nested-lists": ('print(length([[1],[2]]))', [b"2\n", b"2\n"]),
    "bool-list": ('print(length([true,false]))', [b"2\n", b"2\n"]),
    "unicode-counts": (
        'print(byte_length("é"));print(len("é"));print(byte_length("e\u0301"));print(len("e\u0301"))',
        [b"2\n1\n3\n2\n", b"2\n1\n3\n2\n"],
    ),
}


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    subprocess.run([binary, "--version"], check=True)
    with TemporaryDirectory(prefix="p1-api-call-forms-") as directory:
        for name, (body, expectations) in CASES.items():
            path = Path(directory) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="utf-8")
            for mode, expected in zip(("run", "run-mir"), expectations):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                print(f"{name} {mode} exit={result.returncode} stdout={result.stdout!r} stderr={stderr!r}")
                if isinstance(expected, bytes):
                    valid = (result.returncode, result.stdout, stderr) == (0, expected, b"")
                else:
                    valid = (result.returncode, result.stdout) == (1, b"") and (
                        f": {expected}: ".encode() in stderr
                    )
                if not valid:
                    raise SystemExit(f"{name} {mode}: unexpected result")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
