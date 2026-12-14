"""Compare same-parameter and wrong-parameter generic value transfers."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

BOX = "struct Box[T]{value:T}\nfn main(){let a:Box[Int]=Box{value:1};"
FUNCTION = "fn count(xs:List[Int])->Int{return length(xs)}\n"
CASES = (
    ("same-list", "fn main(){let a:List[Int]=[1];let b:List[Int]=a;print(b[0])}", ""),
    ("mismatched-list", "fn main(){let a:List[Int]=[1];let b:List[Bool]=a;print(length(b))}", "47..48"),
    ("same-record", BOX + "let b:Box[Int]=a;print(b.value)}", ""),
    ("mismatched-record", BOX + "let b:Box[Bool]=a;print(b.value)}", "77..78"),
    ("same-argument", FUNCTION + "fn main(){let b:List[Int]=[7];print(count(b))}", ""),
    ("mismatched-argument", FUNCTION + "fn main(){let b:List[Bool]=[true];print(count(b))}", "93..94"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-invariance-") as directory:
        for name, source, span in CASES:
            path = Path(directory) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            diagnostic = f"<source>:{span}: SEM003: type mismatch\n".encode()
            expected = (1, b"", diagnostic) if span else (0, b"1\n", b"")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
