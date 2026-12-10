"""Check that unresolved worker and message calls fail before user output."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("worker-relay", "", "worker()", "", 19),
    ("message-relay", "", "send(1)", "", 18),
    ("worker-user-function", "fn worker(){print(1)}\n", "worker()", "1\n", None),
    ("message-user-function", "fn send(x:Int){print(x)}\n", "send(1)", "1\n", None),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-con001-boundary-") as folder:
        for name, declarations, call, output, diagnostic_end in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(
                declarations + f'fn relay(){{{call}}}\nfn main(){{print("started");relay()}}\n',
                encoding="ascii",
            )
            for mode in ("check", "run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                stderr = result.stderr.replace(str(path).encode(), b"<source>")
                actual = (result.returncode, result.stdout, stderr)
                if diagnostic_end is None:
                    stdout = "semantic OK\n" if mode == "check" else "started\n" + output
                    expected = (0, stdout.encode(), b"")
                else:
                    diagnostic = f"<source>:11..{diagnostic_end}: SEM001: unknown function\n"
                    expected = (1, b"", diagnostic.encode())
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
