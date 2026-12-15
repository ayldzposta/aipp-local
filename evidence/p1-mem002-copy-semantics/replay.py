"""Compare observable scalar copies, rebinding and persistent list operations."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("scalar-copy", "fn main(){var x=1;let y=x;x=2;print(y);print(x)}", b"1\n2\n"),
    ("list-rebinding", "fn main(){var x=[1];let y=x;x=[3];print(y[0]);print(x[0])}", b"1\n3\n"),
    ("persistent-list",
     "fn main(){let x=[1];let y=x;let z=push(y,2);print(length(x));print(length(y));print(z[1])}",
     b"1\n1\n2\n"),
    ("record-field", "struct Box{items:List[Int]}\n"
     "fn main(){let x=Box{items:[1]};let y=x;let z=push(y.items,2);"
     "print(length(x.items));print(length(y.items));print(z[1])}", b"1\n1\n2\n"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-mem002-") as folder:
        for name, source, output in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout, result.stderr)
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != (0, output, b""):
                    raise SystemExit(f"{name} {mode}: unexpected output")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
