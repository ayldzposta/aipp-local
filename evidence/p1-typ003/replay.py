"""Replay candidate R1 core specialization behavior through the CLI."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = {
    "concrete": (
        'fn id[T](x:T)->T{return x}\nfn main(){print(id(7));print(id("text"));print(id(8))}\n',
        {
            "check": b"semantic OK\n",
            "specializations": b"id [Int]\nid [String]\n",
            "run": b"7\ntext\n8\n",
            "run-mir": b"7\ntext\n8\n",
        },
        None,
    ),
    "unused-invalid-body": (
        "fn bad[T](x:T)->T{return x+x}\nfn main(){print(7)}\n",
        {},
        b"SEM003: invalid operator operands",
    ),
    "growing-specialization": (
        "fn grow[T](x:T){grow([x])}\nfn main(){grow(1)}\n",
        {},
        b"GEN001: specialization budget exceeded",
    ),
}


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    subprocess.run([binary, "--version"], check=True)
    with TemporaryDirectory(prefix="p1-typ003-") as workspace:
        for name, (source, outputs, diagnostic) in CASES.items():
            path = Path(workspace) / f"{name}.aipp"
            path.write_bytes(source.encode("ascii"))
            for mode in ("check", "specializations", "run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                if diagnostic is None:
                    expected = (0, outputs[mode], b"")
                else:
                    normalized = result.stderr.replace(str(path).encode(), b"<source>")
                    suffix = {
                        "SEM003": b"<source>:25..28: ",
                        "GEN001": b"<source>:0..0: ",
                    }[diagnostic[:6].decode()]
                    if mode == "specializations":
                        suffix = b""
                    expected = (1, b"", suffix + diagnostic + b"\n")
                    result.stderr = normalized
                actual = (result.returncode, result.stdout, result.stderr)
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
