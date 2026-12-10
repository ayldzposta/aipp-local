"""Replay the neighboring zero and smallest finite Decimal divisor cases."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

binary = Path(sys.argv[1]).resolve()
print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
with TemporaryDirectory(prefix="p1-decimal-divisor-") as folder:
    path = Path(folder) / "main.aipp"
    for divisor in ("0d", "1e-6176d"):
        path.write_text(f"fn main(){{print(1e-6176d / {divisor})}}\n", encoding="ascii")
        for mode in ("run", "run-mir"):
            result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
            stderr = result.stderr.replace(str(path).encode(), b"<source>")
            print(f"{divisor} {mode} exit={result.returncode} stdout={result.stdout!r} stderr={stderr!r}")
            if divisor == "0d":
                valid = (result.returncode == 1 and not result.stdout
                         and stderr.endswith(b": RUN002: decimal overflow or division by zero\n"))
            else:
                valid = (result.returncode, result.stdout, stderr) == (0, b"1\n", b"")
            if not valid:
                raise SystemExit(f"Unexpected {divisor} outcome in {mode}")
