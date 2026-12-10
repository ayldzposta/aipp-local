"""Check the interpreter and MIR boundary for well-typed prefix operators."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = {
    "int-negation": ("print(-3)", "-3", "MIR001"),
    "bool-not": ("print(!false)", "true", "MIR001"),
    "decimal-negation": ("print(-1.25d)", "-1.25", "MIR001"),
    "int-negation-overflow": (
        "let x = 0 - 9223372036854775807 - 1; print(-x)", "RUN002", "MIR001"
    ),
    "binary-control": ("print(0-3)", "-3", "-3"),
    "type-error-control": ("print(!0)", "SEM003", "SEM003"),
}
DIAGNOSTICS = {"MIR001", "RUN002", "SEM003"}


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    subprocess.run([binary, "--version"], check=True)
    with TemporaryDirectory(prefix="p1-unary-lowering-") as directory:
        for name, (body, interpreter, mir) in CASES.items():
            path = Path(directory) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="utf-8")
            check = "SEM003" if name == "type-error-control" else "semantic OK"
            for mode, expected in (("check", check), ("run", interpreter), ("run-mir", mir)):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                print(f"{name} {mode} exit={result.returncode} stdout={result.stdout!r} stderr={stderr!r}")
                if expected in DIAGNOSTICS:
                    valid = (result.returncode, result.stdout) == (1, b"") and (
                        f": {expected}: ".encode() in stderr
                    )
                else:
                    valid = (result.returncode, result.stdout, stderr) == (
                        0, f"{expected}\n".encode(), b""
                    )
                if not valid:
                    raise SystemExit(f"{name} {mode}: unexpected outcome")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
