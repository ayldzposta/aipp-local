"""Probe the existing AI++ function boundary through the pinned CLI."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

SOURCES = {
    "internal-wrapper": (
        'fn id[T](x:T)->T{return x}\n'
        'fn wrapper(x:Int)->Int{return id(x)}\n'
        'fn main(){print(wrapper(42))}\n'
    ),
    "foreign-generic-probe": 'extern "C" fn id[T](x:T)->T{return x}\nfn main(){}\n',
    "foreign-scalar-probe": 'extern "C" fn wrapper(x:Int)->Int{return x}\nfn main(){}\n',
}


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    subprocess.run([binary, "--version"], check=True)
    with TemporaryDirectory(prefix="p1-typ003-abi-") as folder:
        for name, source in SOURCES.items():
            path = Path(folder) / f"{name}.aipp"
            path.write_bytes(source.encode("ascii"))
            for mode in ("check", "run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                if name == "internal-wrapper":
                    output = b"semantic OK\n" if mode == "check" else b"42\n"
                    expected = (0, output, b"")
                else:
                    expected = (1, b"", b"<source>:0..6: PAR001: expected declaration\n")
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
