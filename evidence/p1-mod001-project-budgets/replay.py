"""Verify adjacent project discovery and checking limits."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

LIMITS = {"depth": 64, "files": 256, "bytes": 1_048_576}


def fixture(root, metric, size):
    entry = root / "main.aipp"
    if metric == "depth":
        entry.write_text("import m1\nfn main(){}\n", encoding="ascii")
        for i in range(1, size + 1):
            parent = f"import m{i+1}\n" if i < size else ""
            (root / f"m{i}.aipp").write_text(parent + "fn f(){}\n", encoding="ascii")
        order = [f"m{i}.aipp" for i in range(size, 0, -1)]
    elif metric == "files":
        entry.write_text("".join(f"import m{i}\n" for i in range(1, size)) + "fn main(){}\n",
                         encoding="ascii")
        order = [f"m{i}.aipp" for i in range(1, size)]
        for name in order:
            (root / name).write_text("fn f(){}\n", encoding="ascii")
    else:
        entry.write_text("import payload\nfn main(){}\n", encoding="ascii")
        (root / "payload.aipp").write_bytes(b"fn f(){}\n".ljust(size, b" "))
        order = ["payload.aipp"]
    return entry, [root / name for name in (*order, "main.aipp")]


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    for metric, limit in LIMITS.items():
        for size in (limit, limit + 1):
            with TemporaryDirectory(prefix="p1-project-budget-") as directory:
                root = Path(directory).resolve()
                entry, order = fixture(root, metric, size)
                for mode in ("modules", "check-project"):
                    result = subprocess.run([binary, mode, entry], capture_output=True, timeout=15)
                    if size == limit:
                        output = ("\n".join(map(str, order)) + "\n").encode()
                        expected = (0, output if mode == "modules" else b"project semantic OK\n", b"")
                    else:
                        prefix = b"" if mode == "modules" else b"0..0: "
                        message = b"module size limit" if metric == "bytes" else b"module graph limit"
                        expected = (1, b"", prefix + b"MOD005: " + message + b"\n")
                    print(f"{metric}={size} {mode} exit={result.returncode} "
                          f"stdout_lines={len(result.stdout.splitlines())} stderr={result.stderr!r}")
                    if (result.returncode, result.stdout, result.stderr) != expected:
                        raise SystemExit(f"Unexpected {metric}={size} {mode} outcome")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
