"""Distinguish Unicode String support from Rune literal and type support."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("rune-literal", "let ch:Rune='é';print(ch)", 1, b"",
     b"<source>:22..23: LEX004: unexpected character\n"),
    ("rune-type", 'let ch:Rune="é";print(ch)', 1, b"",
     b"<source>:17..21: SEM008: unknown or unsupported type\n"),
    ("unicode-string", 'let ch:String="é";print(ch)', 0, "é\n".encode(), b""),
    ("unicode-count", 'let ch:String="é";print(byte_length(ch));print(len(ch))',
     0, b"2\n1\n", b""),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-rune-string-") as directory:
        for name, body, code, output, diagnostic in CASES:
            path = Path(directory) / f"{name}.aipp"
            path.write_text(f"fn main(){{{body}}}\n", encoding="utf-8")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != (code, output, diagnostic):
                    raise SystemExit(f"{name} {mode}: unexpected result")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
