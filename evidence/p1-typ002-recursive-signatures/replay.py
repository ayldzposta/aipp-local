"""Compare explicitly typed recursion and omitted signature components."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

UNIT_BODY = "if n==0{return};f(n-1)"
CALLER = "\nfn main(){f(3);print(7)}"
CASES = (
    ("explicit-int", "fn f(n:Int)->Int{if n==0{return 0};return f(n-1)+1}\nfn main(){print(f(3))}",
     b"3\n", b""),
    ("implicit-unit", f"fn f(n:Int){{{UNIT_BODY}}}" + CALLER, b"7\n", b""),
    ("explicit-unit", f"fn f(n:Int)->Unit{{{UNIT_BODY}}}" + CALLER, b"7\n", b""),
    ("value-without-return-type", "fn f(n:Int){if n==0{return 1};return f(n-1)}\nfn main(){f(3)}",
     b"", b"<source>:27..28: SEM003: type mismatch\n"),
    ("untyped-parameter", "fn f(n)->Int{if n==0{return 0};return f(n-1)}\nfn main(){print(f(3))}",
     b"", b"<source>:6..7: PAR001: unexpected token\n"),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-recursive-signature-") as directory:
        for index, (name, source, output, diagnostic) in enumerate(CASES):
            path = Path(directory) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            expected = (int(bool(diagnostic)), output, diagnostic)
            for offset, mode in enumerate(("run", "run-mir"), 1):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout,
                          result.stderr.replace(str(path).encode(), b"<source>"))
                print(f"echo{2*index+offset} {name} {mode} exit={actual[0]} "
                      f"stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
