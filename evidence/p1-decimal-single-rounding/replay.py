"""Distinguish a single Decimal rounding from two consecutive roundings."""

import hashlib
import shlex
import subprocess
import sys
from decimal import Context, Decimal, ROUND_HALF_EVEN
from pathlib import Path
from tempfile import TemporaryDirectory


def main(binary):
    decimal128 = Context(prec=34, Emin=-6143, Emax=6144, rounding=ROUND_HALF_EVEN, clamp=1)
    precision_only = Context(prec=34, Emin=-9999, Emax=9999, rounding=ROUND_HALF_EVEN)
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    cases = (
        ("above-half", "1e-6176", "0.6666666666666666666666666666666666", "2e-6176"),
        ("half", "3e-6176", "2", "2e-6176"),
        ("below-half", "1e-6176", "0.6666666666666666666666666666666667", "1e-6176"),
    )
    with TemporaryDirectory(prefix="p1-decimal-single-rounding-") as directory:
        path = Path(directory) / "case.aipp"
        for negative in (False, True):
            sign = "-" if negative else ""
            for name, dividend, divisor, magnitude in cases:
                numerator = f"(0d - {dividend}d)" if negative else f"{dividend}d"
                expected = Decimal(sign + magnitude)
                operands = Decimal(sign + dividend), Decimal(divisor)
                assert decimal128.divide(*operands) == expected
                rounded_twice = decimal128.create_decimal(precision_only.divide(*operands))
                assert rounded_twice == Decimal(sign + "2e-6176")
                assert (expected != rounded_twice) == (name == "below-half")
                path.write_text(f"fn main(){{print({numerator} / {divisor}d)}}\n", encoding="ascii")
                for mode in ("run", "run-mir"):
                    command = [binary, mode, path]
                    result = subprocess.run(command, capture_output=True, timeout=15)
                    print(f"+ {shlex.join(map(str, command))} [{sign or '+'}{name}: {numerator} / {divisor}d]")
                    print(f"exit={result.returncode} expected={expected} twice={rounded_twice} "
                          f"stdout={result.stdout!r} stderr={result.stderr!r}")
                    result.check_returncode()
                    assert not result.stderr and result.stdout.count(b"\n") == 1
                    assert result.stdout.endswith(b"\n")
                    observed = Decimal(result.stdout.decode("ascii").strip())
                    assert observed.is_finite() and observed == expected


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
