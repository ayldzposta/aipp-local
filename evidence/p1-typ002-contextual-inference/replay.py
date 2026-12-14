"""Verify expected-type propagation for empty lists and generic aggregates."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ENUM = "enum Choice[T]{Yes(T),No}\n"
BOX = "struct Box[T]{value:T}\n"
CASES = (
    ("contextual-variant", ENUM + "fn main(){let x:Choice[Int]=Choice.No;print(7)}", b"7\n", ""),
    ("ambiguous-variant", ENUM + "fn main(){let x=Choice.No;print(7)}", b"",
     "42..51: SEM005: cannot infer aggregate parameter"),
    ("compatible-record", BOX + "fn main(){let x:Box[Int]=Box{value:7};print(x.value)}", b"7\n", ""),
    ("incompatible-record", BOX + "fn main(){let x:Box[Bool]=Box{value:7};print(x.value)}", b"",
     "59..60: SEM003: type mismatch"),
    ("contextual-list", "fn count(xs:List[Int])->Int{return length(xs)}\nfn main(){print(count([]))}",
     b"0\n", ""),
    ("ambiguous-list", "fn main(){print(length([]))}", b"",
     "23..25: SEM005: empty list requires type context"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-contextual-type-") as directory:
        for name, source, output, diagnostic in CASES:
            path = Path(directory) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            error = f"<source>:{diagnostic}\n".encode() if diagnostic else b""
            expected = (int(bool(diagnostic)), output, error)
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
