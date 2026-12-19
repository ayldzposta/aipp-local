"""Compare discarded expressions with unused bindings under identical cleanup."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

PREFIX = "fn tap()->Int{print(4);return 2}\nfn main(){defer{print(7)};print(3);"
SUFFIX = ";print(9)}"
TRAPS = {"1/0": "integer overflow or division by zero", "[1][1]": "index out of bounds"}
EXPRESSIONS = ("1", "true", '"x"', "1d", "1+2", "[1]", "[1][0]", "tap()", "tap()+1", *TRAPS)


def expected(expr, prefix, reachable):
    if not reachable:
        return 0, b"3\n9\n7\n", b""
    if expr in TRAPS:
        span = f"{len(prefix)}..{len(prefix) + len(expr)}"
        return 1, b"3\n7\n", f"<source>:{span}: RUN002: {TRAPS[expr]}\n".encode()
    return 0, b"3\n" + (b"4\n" if "tap()" in expr else b"") + b"9\n7\n", b""


def main(binary):
    print("binary_sha256", hashlib.sha256(binary.read_bytes()).hexdigest())
    failures = []
    with TemporaryDirectory() as directory:
        path = Path(directory) / "probe.aipp"
        probes = [(expr, True) for expr in EXPRESSIONS] + [("tap()+1", False), ("1/0", False)]
        for expr, reachable in probes:
            for form, binding in (("bare", ""), ("bound", "let v=")):
                if not reachable:
                    form = "untaken-" + form
                prefix = PREFIX + ("" if reachable else "if false{") + binding
                suffix = ("" if reachable else "}") + SUFFIX
                path.write_bytes((prefix + expr + suffix).encode("ascii"))
                for mode in ("check", "run", "run-mir"):
                    result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                    actual = result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>")
                    oracle = (0, b"semantic OK\n", b"") if mode == "check" else expected(expr, prefix, reachable)
                    print(form, expr, mode, actual)
                    if actual != oracle:
                        failures.append((form, expr, mode))
                        print("FAIL expected", oracle)
    print("mismatches", len(failures), failures)
    if failures:
        raise SystemExit(1)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
