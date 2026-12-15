"""Exercise production benchmark workload and runner protocol controls."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from paired_gate import workloads


def main(cli, runner):
    for artifact in (cli, runner):
        print(f"{artifact.name}_sha256={hashlib.sha256(artifact.read_bytes()).hexdigest()}")
    assert len(workloads) == 8
    with TemporaryDirectory(prefix="p1-benchmark-functional-") as directory:
        root = Path(directory)
        expected = root / "expected.txt"
        for name, (source, output) in workloads.items():
            program = root / f"{name}.aipp"
            program.write_text(source, encoding="ascii")
            expected.write_text(output, encoding="ascii")
            direct = subprocess.run([cli, "run-mir", program], capture_output=True, timeout=15)
            assert (direct.returncode, direct.stdout, direct.stderr) == (0, output.encode(), b""), name
            result = subprocess.run([runner, program, expected], input=b"run\n16\nquit\n",
                                    capture_output=True, timeout=30)
            rows = result.stdout.splitlines()
            assert result.returncode == 0 and result.stderr == b"", (name, result)
            assert len(rows) == 2 and all(row.isdigit() and int(row) > 0 for row in rows), name
            print(f"{name}: CLI output matched; single and batch runner replies verified")

        source, _ = workloads["scalar"]
        program = root / "scalar.aipp"
        program.write_text(source, encoding="ascii")
        expected.write_text("wrong expected output\n", encoding="ascii")
        rejected = subprocess.run([runner, program, expected], input=b"run\nquit\n",
                                  capture_output=True, timeout=15)
        assert rejected.returncode != 0 and rejected.stdout == b""
        assert b"assertion `left == right` failed" in rejected.stderr
        print(f"wrong-output control: runner refused with exit {rejected.returncode}, no sample")


if __name__ == "__main__":
    main(*(Path(argument).resolve() for argument in sys.argv[1:]))
