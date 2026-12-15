"""Observe Linux task creation for a bounded sequential program."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

PROGRAM = (
    "fn bump(x:Int)->Int{return x+1}\n"
    "fn main(){var i=0;while i<3{i=bump(i)};print(i)}\n"
)


def observe(label, command, trace):
    result = subprocess.run(
        ["strace", "-f", "-qq", "-e", "trace=clone,clone3,fork,vfork",
         "-o", trace, "--", *command],
        capture_output=True, timeout=15,
    )
    calls = trace.read_text(encoding="utf-8")
    print(f"{label} exit={result.returncode} stdout={result.stdout!r} stderr={result.stderr!r}")
    print(f"{label} task creation trace={calls!r}")
    return result, calls


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-con001-") as directory:
        root = Path(directory)
        program = root / "main.aipp"
        program.write_text(PROGRAM, encoding="utf-8")
        result, calls = observe(
            "thread-control",
            [sys.executable, "-c",
             "from threading import Thread; t=Thread(target=lambda: None); t.start(); t.join()"],
            root / "control.trace",
        )
        created = any(
            "CLONE_THREAD" in line and line.rsplit(" = ", 1)[-1].strip().isdigit()
            for line in calls.splitlines()
        )
        if result.returncode != 0 or not created:
            raise SystemExit("Positive tracing control did not observe a successful thread creation")

        for mode in ("run", "run-mir"):
            result, calls = observe(mode, [binary, mode, program], root / f"{mode}.trace")
            if (result.returncode, result.stdout, result.stderr, calls) != (0, b"3\n", b"", ""):
                raise SystemExit(f"{mode}: unexpected execution or task creation")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
