"""Replay TYP-006 list checks and isolate the current MIR iteration boundary."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("homogeneous", "let x=[4,5];print(x[1])", "5\n", ""),
    ("heterogeneous", "let x=[4,true];print(1)", "", "19..23: SEM003: type mismatch"),
    ("empty", "let x=[];print(1)", "", "16..18: SEM005: empty list requires type context"),
    ("typed-empty", "let x:List[Int]=[];print(length(x))", "0\n", ""),
    ("below", "let x=[4,5];print(x[0-1])", "", "28..34: RUN002: index out of bounds"),
    ("above", "let x=[4,5];print(x[2])", "", "28..32: RUN002: index out of bounds"),
    ("bool-index", "let x=[4,5];print(x[true])", "", "30..34: SEM003: type mismatch"),
)
ITERATION = (
    ("exclusive", "for x in 1..3{print(x)}", "1\n2\n"),
    ("inclusive", "for x in 1..=3{print(x)}", "1\n2\n3\n"),
    ("reverse", "for x in 3..1{print(x)}", ""),
    ("list", "for x in [4,5]{print(x)}", "4\n5\n"),
    ("int-max", "for x in 9223372036854775807..=9223372036854775807{print(x)}",
     "9223372036854775807\n"),
)


def verify(binary, path, body, mode, output, diagnostic):
    path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
    result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
    stderr = result.stderr.replace(str(path).encode(), b"<source>")
    actual = (result.returncode, result.stdout, stderr)
    expected = ((1, b"", f"<source>:{diagnostic}\n".encode()) if diagnostic
                else (0, output.encode(), b""))
    print(f"{path.stem} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
    if actual != expected:
        raise SystemExit(f"{path.stem} {mode}: expected {expected!r}")


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-typ006-") as folder:
        root = Path(folder)
        for name, body, output, diagnostic in CASES:
            for mode in ("run", "run-mir"):
                verify(binary, root / f"{name}.aipp", body, mode, output, diagnostic)
        for name, body, output in ITERATION:
            path = root / f"{name}.aipp"
            verify(binary, path, body, "run", output, "")
            verify(binary, path, body, "run-mir", "", "0..0: MIR001: unsupported MIR construct")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
