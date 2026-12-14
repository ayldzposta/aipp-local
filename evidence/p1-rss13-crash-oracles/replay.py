"""Test a candidate outcome classifier using real compiler and isolated controls."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


def classify(command, expected, timeout=10, source=None):
    try:
        result = subprocess.run(command, capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return "TIMEOUT"
    stderr = result.stderr
    if source is not None:
        stderr = stderr.replace(str(source).encode(), b"<source>")
    if result.returncode < 0:
        return "SIGNAL"
    if result.returncode == 101 and b"ICE001:" in stderr:
        return "COMPILER_CRASH"
    if (result.returncode, result.stdout, stderr) == expected:
        return "MATCH"
    if result.returncode in (0, 1):
        return "ORACLE_MISMATCH"
    return "UNEXPECTED_EXIT"


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    success = (0, b"semantic OK\n", b"")
    fixtures = (
        ("valid", "fn main(){}\n", success),
        ("non-bool-condition", "fn main(){if 1{print(1)}}\n",
         (1, b"", b"<source>:13..14: SEM003: type mismatch\n")),
        ("nesting-limit", "fn main(){print(" + "(" * 62 + "1" + ")" * 62 + ")}\n",
         (1, b"", b"<source>:78..79: PAR001: expression nesting limit exceeded\n")),
        ("specialization-limit", "fn id[T](x:T)->T{return x}\nfn main(){id("
         + "[" * 32 + "1" + "]" * 32 + ")}\n",
         (1, b"", b"<source>:0..0: GEN001: specialization budget exceeded\n")),
    )
    controls = (
        ("ice-exit", "import sys; sys.stderr.write('ICE001: internal compiler panic\\n'); sys.exit(101)",
         "COMPILER_CRASH", 10),
        ("signal", "import os, signal; os.kill(os.getpid(), signal.SIGTERM)", "SIGNAL", 10),
        ("timeout", "import time; time.sleep(2)", "TIMEOUT", 0.25),
        ("wrong-diagnostic", "import sys; sys.stderr.write('other diagnostic\\n'); sys.exit(1)",
         "ORACLE_MISMATCH", 10),
        ("unexpected-exit", "raise SystemExit(2)", "UNEXPECTED_EXIT", 10),
        ("wrong-success-output", "print('other output')", "ORACLE_MISMATCH", 10),
    )

    with TemporaryDirectory(prefix="p1-rss13-crash-oracles-") as directory:
        for index, (name, code, expected) in enumerate(fixtures, 1):
            path = Path(directory) / f"{name}.aipp"
            path.write_text(code, encoding="ascii")
            outcome = classify([binary, "check", path], expected, source=path)
            print(f"echo{index} compiler {name}: {outcome}")
            if outcome != "MATCH":
                raise SystemExit(f"{name}: expected MATCH")
    for index, (name, code, expected, timeout) in enumerate(controls, 5):
        outcome = classify([sys.executable, "-c", code], success, timeout=timeout)
        print(f"echo{index} isolated control {name}: {outcome}")
        if outcome != expected:
            raise SystemExit(f"{name}: expected {expected}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
