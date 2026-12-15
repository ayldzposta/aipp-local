"""Check selected NUM-001-04 type and mixed-product boundaries."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("nan-name", "let x:Decimal=NaN;print(x)", "", "24..27: SEM001: undefined name"),
    ("infinity-name", "let x:Decimal=Infinity;print(x)", "", "24..32: SEM001: undefined name"),
    ("decimal-plus-float", "print(1d + 1.0)", "", "16..24: SEM003: operand types differ"),
    ("float-plus-decimal", "print(1.0 + 1d)", "", "16..24: SEM003: operand types differ"),
    ("decimal-times-float", "print(1d * 1.0)", "", "16..24: SEM003: operand types differ"),
    ("decimal-plus-int", "print(1d + 2)", "", "16..22: SEM003: operand types differ"),
    ("int-max", "print(1d * 9223372036854775807)", str(2**63 - 1), ""),
    ("int-min", "let x=0-9223372036854775807-1;print(1d*x)", str(-(2**63)), ""),
    ("int-first", "print(9223372036854775807 * 1d)", str(2**63 - 1), ""),
    ("fractional-product", "print(2.5d*9223372036854775807)", "23058430092136939517.5", ""),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-decimal-type-boundary-") as folder:
        for name, body, output, diagnostic in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                expected = ((1, b"", f"<source>:{diagnostic}\n".encode()) if diagnostic
                            else (0, f"{output}\n".encode(), b""))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
