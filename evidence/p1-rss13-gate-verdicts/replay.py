"""Check protected runner verdicts with isolated subprocess controls."""

import ast
import json
import os
import shutil
import signal
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
CONTROL = {
    "success": ("print('semantic OK')", "PASS", 0),
    "diagnostic": ("import sys; print('PAR001: expected token', file=sys.stderr); sys.exit(1)", "FAIL", 1),
    "wrong-diagnostic": ("import sys; print('SEM003: type mismatch', file=sys.stderr); sys.exit(1)", "FAIL", 1),
    "ice": ("import sys; print('ICE001: internal compiler panic', file=sys.stderr); sys.exit(101)", "FAIL", 101),
    "signal": ("import os, signal; os.kill(os.getpid(), signal.SIGTERM)", "FAIL", -signal.SIGTERM),
    "timeout": ("import time; time.sleep(2)", "BLOCKED", None),
}


def release_controls():
    path = ROOT / "conformance/release_gate.py"
    tree = ast.parse(path.read_text())
    execute = next(node for node in tree.body if isinstance(node, ast.FunctionDef) and node.name == "execute")
    environment = {"P": ROOT, "env": os.environ.copy(), "rows": [], "subprocess": subprocess}
    exec(compile(ast.Module(body=[execute], type_ignores=[]), str(path), "exec"), environment)
    for index, name in enumerate(("success", "diagnostic", "ice", "signal", "timeout"), 1):
        code, status, exit_code = CONTROL[name]
        result = environment["execute"](name, [sys.executable, "-c", code],
                                        timeout=0.25 if name == "timeout" else 10)
        assert (result["status"], result.get("exit")) == (status, exit_code), result
        print(f"echo{index} release execute {name}: {status}, exit={exit_code}")


def source_controls():
    with TemporaryDirectory(prefix="p1-source-runner-verdicts-") as directory:
        root = Path(directory)
        runner = root / "run_r1.py"
        shutil.copyfile(ROOT / "conformance/run_r1.py", runner)
        (root / "fixture.aipp").write_text("fn main(){}\n", encoding="ascii")
        manifest = root / "source_manifest.json"
        adapter = root / "compiler-control"
        output = root / "result.json"
        cases = (
            ("success", "accept", "PASS", 0),
            ("diagnostic", "reject", "PASS", 1),
            ("wrong-diagnostic", "reject", "FAIL", 1),
            ("ice", "reject", "FAIL", 101),
            ("signal", "reject", "FAIL", -signal.SIGTERM),
        )
        for index, (name, expected, status, code) in enumerate(cases, 6):
            manifest.write_text(json.dumps([{
                "id": "isolated-control", "path": "fixture.aipp", "expected": expected,
                "diagnostic": "PAR001" if expected == "reject" else None,
            }]), encoding="ascii")
            adapter.write_text("#!/usr/bin/env python3\n" + CONTROL[name][0] + "\n", encoding="ascii")
            adapter.chmod(0o700)
            completed = subprocess.run(
                [sys.executable, runner, adapter, "--out", output],
                capture_output=True, timeout=15, check=False,
            )
            row = json.loads(output.read_text())["results"][0]
            assert (row["status"], row["exit"], completed.returncode) == (
                status, code, int(status != "PASS")
            ), (row, completed)
            print(f"echo{index} source runner {name}: {status}, exit={code}")


if __name__ == "__main__":
    release_controls()
    source_controls()
