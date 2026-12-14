"""Verify adjacent specialization depth and instance-count boundaries."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

LIMIT = b"GEN001: specialization budget exceeded\n"


def verify(binary, path, mode, output, rejected):
    result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
    stderr = result.stderr.replace(str(path).encode(), b"<source>")
    prefix = b"" if mode == "specializations" else b"<source>:0..0: "
    expected = (1, b"", prefix + LIMIT) if rejected else (0, output, b"")
    print(f"{path.stem} {mode} exit={result.returncode} "
          f"stdout_lines={len(result.stdout.splitlines())} stderr={stderr!r}")
    if (result.returncode, result.stdout, stderr) != expected:
        raise SystemExit(f"{path.stem} {mode}: unexpected result")


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-specialization-budget-") as directory:
        root = Path(directory)
        for depth in (31, 32):
            path = root / f"list-depth-{depth}.aipp"
            operand = "[" * depth + "1" + "]" * depth
            path.write_text(f"fn id[T](x:T)->T{{return x}}\nfn main(){{id({operand})}}\n",
                            encoding="ascii")
            verify(binary, path, "check", b"semantic OK\n", depth == 32)
            verify(binary, path, "run-mir", b"", depth == 32)
        for count in (256, 257):
            path = root / f"instances-{count}.aipp"
            functions = "".join(f"fn id{i}[T](x:T)->T{{return x}}\n" for i in range(count))
            calls = ";".join(f"id{i}(1)" for i in range(count))
            path.write_text(functions + f"fn main(){{{calls}}}\n", encoding="ascii")
            verify(binary, path, "check", b"semantic OK\n", count == 257)
            listing = "".join(f"id{i} [Int]\n" for i in range(count)).encode("ascii")
            verify(binary, path, "specializations", listing, count == 257)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
