"""Compare checked Int arithmetic and contextual numeric type boundaries."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

OVERFLOW = "RUN002: integer overflow or division by zero"
UNSUPPORTED = "0..0: MIR001: unsupported MIR construct"
CASES = (
    ("min-div", "let x=0-9223372036854775807-1;print(x/(0-1))", "", f"46..53: {OVERFLOW}"),
    ("max-add", "let x=9223372036854775807;print(x+1)", "", f"42..45: {OVERFLOW}"),
    ("min-sub", "let x=0-9223372036854775807-1;print(x-1)", "", f"46..49: {OVERFLOW}"),
    ("round-neg", "print((0-7)/3);print(7/(0-3))", "-2\n-2\n", ""),
    ("zero-divisor", "print(1/0)", "", f"16..19: {OVERFLOW}"),
    ("byte-context", "let b:Byte=255;print(b)", "255\n", ""),
    ("byte-overflow", "let b:Byte=256;print(b)", "", "21..24: SEM010: byte literal out of range"),
    ("int-to-float", "let x=1;let y:Float64=x;print(y)", "", "32..33: SEM003: type mismatch"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-typ005-") as folder:
        for name, body, output, diagnostic in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                expected_error = UNSUPPORTED if (name, mode) == ("byte-context", "run-mir") else diagnostic
                expected = ((1, b"", f"<source>:{expected_error}\n".encode()) if expected_error
                            else (0, output.encode(), b""))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
