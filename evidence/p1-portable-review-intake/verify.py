"""Reproduce portable intake checks with the two existing unsigned packets."""

import json
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
FRESH = HERE.parent / "p1-full-gate.fMvNkx7g/aiplus-evidence-29725119/gate"


def run(cwd, path, *options):
    result = subprocess.run(
        [sys.executable, str(HERE / "check.py"), "--evidence", str(path), *options],
        cwd=cwd, capture_output=True, text=True, check=False, timeout=130,
    )
    return result.returncode, json.loads(result.stdout)


def main(packet):
    with TemporaryDirectory(prefix="p1-portable-intake-test-") as folder:
        root = Path(folder)
        relocated = root / "review packet"
        shutil.copytree(packet.parent, relocated)
        code, report = run(root, "review packet/gate", "--preflight")
        assert code == report["gate_exit_code"] == 2
        assert report["gate"] == "APPROVAL BLOCKED"
        assert len(report["evidence_ready"]) == 11 and not report["review_approved_criteria"]
        print("PASS relocated migration packet from an unrelated working directory")
        for name, path, flags, reason in (
            ("fresh packet", FRESH, ("--preflight",), "binding differs"),
            ("missing packet", root / "missing", ("--preflight",), "No such file"),
            ("missing signing inputs", packet, (), "requires registry"),
            ("ambiguous preflight", packet, ("--preflight", "--registry-pin", "0" * 64),
             "takes no signing inputs"),
        ):
            code, report = run(root, path, *flags)
            assert code == 3 and report["intake"] == "INVALID" and reason in report["reason"], report
            print(f"PASS {name} rejected with exit 3")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
