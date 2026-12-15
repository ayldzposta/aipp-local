"""Replay the parser nesting boundary and record per-process peak RSS on Linux."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-rss13-") as directory:
        root = Path(directory)
        for depth in (61, 62):
            path = root / f"nesting-{depth}.aipp"
            path.write_text("fn main(){print(" + "(" * depth + "1" + ")" * depth + ")}\n",
                            encoding="ascii")
            for mode, output in (("check", b"semantic OK\n"), ("run", b"1\n"), ("run-mir", b"1\n")):
                rss_file = root / f"{depth}-{mode}.rss"
                result = subprocess.run(
                    ["/usr/bin/time", "-q", "-f", "%M", "-o", rss_file, binary, mode, path],
                    capture_output=True, timeout=15,
                )
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                expected = ((0, output, b"") if depth == 61 else
                            (1, b"", b"<source>:78..79: PAR001: expression nesting limit exceeded\n"))
                rss = int(rss_file.read_text().strip())
                print(f"depth={depth} mode={mode} exit={actual[0]} peak_rss_kib={rss} "
                      f"stdout={actual[1]!r} stderr={stderr!r}")
                if actual != expected or rss <= 0:
                    raise SystemExit(f"{depth} {mode}: expected {expected!r} and a positive RSS record")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
