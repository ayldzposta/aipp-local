"""Check nominal types, binding mutability, and contextual inference."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

RECORDS = "struct A{x:Int}\nstruct B{x:Int}\n"
CASES = (
    ("nominal-match", RECORDS + "fn main(){let x:A=A{x:1};print(x.x)}", "1\n", ""),
    ("nominal-mismatch", RECORDS + "fn main(){let x:A=B{x:1};print(x.x)}", "",
     "50..56: SEM003: type mismatch"),
    ("bool-condition", "fn main(){if true{print(1)}}", "1\n", ""),
    ("int-condition", "fn main(){if 1{print(1)}}", "", "13..14: SEM003: type mismatch"),
    ("mutable", "fn main(){var x=1;x=2;print(x)}", "2\n", ""),
    ("immutable", "fn main(){let x=1;x=2;print(x)}", "", "18..21: SEM004: immutable binding"),
    ("default-unit", "fn f(){print(7)}\nfn main(){f()}", "7\n", ""),
    ("unit-return-mismatch", "fn f(){return 7}\nfn main(){f()}", "", "14..15: SEM003: type mismatch"),
    ("contextual-none", "fn main(){let x:Int?=none;print(x??7)}", "7\n", ""),
    ("untyped-none", "fn main(){let x=none;print(1)}", "", "16..20: SEM005: none requires optional context"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-static-types-") as directory:
        for name, source, output, error in CASES:
            path = Path(directory) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            expected_stderr = f"<source>:{error}\n".encode() if error else b""
            expected = (int(bool(error)), output.encode(), expected_stderr)
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
