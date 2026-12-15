"""Exercise CLI grant and per-read byte limits using ordinary fixture files."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CAP = 1_048_576
SOURCE = (
    'fn contents()->Result[Int,String]{let h=file_open("data.txt")?;'
    'defer{file_close(h)};let text=file_read(h)?;'
    'let bytes=byte_length(text);print(bytes);return Ok(bytes)}\n'
    'fn main(){contents();print("done")}\n'
)
CASES = (
    ("granted", 4, True, b"4\ndone\n"),
    ("without-grant", 4, False, b"done\n"),
    ("missing", None, True, b"done\n"),
    ("read-limit", CAP, True, b"1048576\ndone\n"),
    ("over-read-limit", CAP + 1, True, b"done\n"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    for index, (name, size, grant, output) in enumerate(CASES):
        with TemporaryDirectory(prefix="p1-cli-grant-") as directory:
            root = Path(directory)
            path = root / "main.aipp"
            path.write_text(SOURCE, encoding="ascii")
            if size is not None:
                (root / "data.txt").write_bytes(b"x" * size)
            grant_args = ["--allow-read", root] if grant else []
            for offset, mode in enumerate(("run", "run-mir"), 1):
                result = subprocess.run([binary, *grant_args, mode, path],
                                        cwd=root, capture_output=True, timeout=15)
                print(f"echo{2*index+offset} {name} {mode} exit={result.returncode} "
                      f"stdout={result.stdout!r} stderr={result.stderr!r}")
                if (result.returncode, result.stdout, result.stderr) != (0, output, b""):
                    raise SystemExit(f"{name} {mode}: unexpected result")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
