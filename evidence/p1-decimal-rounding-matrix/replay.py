"""Compare bounded Decimal arithmetic against a decimal128 Python context."""

import hashlib
import subprocess
import sys
from decimal import Context, Decimal, DivisionByZero, Overflow, ROUND_HALF_EVEN
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("sum-numeric", "1.25", "+", "2.25"),
    ("subtract-even", "1000000000000000000000000000000002", "-", "0.5"),
    ("subtract-odd", "1000000000000000000000000000000003", "-", "0.5"),
    ("multiply-even", "1000000000000000000000000000000001", "*", "2.5"),
    ("multiply-odd", "1000000000000000000000000000000003", "*", "2.5"),
    ("divide-even", "2000000000000000000000000000000005", "/", "2"),
    ("divide-odd", "2000000000000000000000000000000007", "/", "2"),
    ("divide-subnormal-odd", "3e-6176", "/", "2"),
    ("multiply-subnormal-below-half", "1e-6176", "*", "1.49"),
    ("multiply-subnormal-above-half", "1e-6176", "*", "1.51"),
    ("cross-normal-threshold", "1e-6143", "-", "1e-6176"),
    ("upper-rounds-finite", "9.999999999999999999999999999999999e6144", "+", "4e6110"),
    ("upper-tie-overflows", "9.999999999999999999999999999999999e6144", "+", "5e6110"),
    ("zero-divisor", "1", "/", "0"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    context = Context(prec=34, Emin=-6143, Emax=6144, rounding=ROUND_HALF_EVEN, clamp=1)
    operations = {
        "+": context.add, "-": context.subtract, "*": context.multiply, "/": context.divide,
    }
    mismatches = []
    with TemporaryDirectory(prefix="p1-decimal-rounding-") as folder:
        for name, left, operator, right in CASES:
            try:
                expected = operations[operator](Decimal(left), Decimal(right))
            except (Overflow, DivisionByZero) as failure:
                expected = type(failure).__name__
            path = Path(folder) / f"{name}.aipp"
            path.write_text(f"fn main(){{print({left}d {operator} {right}d)}}\n", encoding="ascii")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                lines = result.stdout.decode("ascii").splitlines()
                if isinstance(expected, Decimal):
                    valid = (result.returncode == 0 and not stderr and len(lines) == 1
                             and Decimal(lines[0]).is_finite() and Decimal(lines[0]) == expected)
                else:
                    valid = (result.returncode == 1 and not result.stdout
                             and stderr.endswith(b": RUN002: decimal overflow or division by zero\n"))
                print(f"{name} {mode} exit={result.returncode} expected={expected} "
                      f"stdout={result.stdout!r} stderr={stderr!r} match={valid}")
                if not valid:
                    mismatches.append(f"{name}:{mode}")
    print(f"mismatches={mismatches}")
    return int(bool(mismatches))


if __name__ == "__main__":
    raise SystemExit(main(Path(sys.argv[1]).resolve()))
