"""Submit the recorded migration ZIP to the existing P1 review intake."""

import argparse
import hashlib
import io
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile


INTAKE = Path(__file__).resolve().parents[1] / "p1-portable-review-intake/check.py"
MIGRATION_SHA256 = "acd9f2a5ecbe130dc9025b8bc16a0961fff0f82c5be5a3e0dff27638894c955e"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--preflight", action="store_true")
    parser.add_argument("--registry", type=Path)
    parser.add_argument("--registry-pin")
    parser.add_argument("--approvals", type=Path)
    args = parser.parse_args()

    command = [sys.executable, str(INTAKE)]
    if args.preflight:
        command.append("--preflight")
    for flag, value in (
        ("--registry", args.registry),
        ("--registry-pin", args.registry_pin),
        ("--approvals", args.approvals),
    ):
        if value is not None:
            command.extend([flag, str(value)])

    try:
        archive = args.archive.read_bytes()
        if hashlib.sha256(archive).hexdigest() != MIGRATION_SHA256:
            raise ValueError("migration archive SHA-256 mismatch")
        with TemporaryDirectory(prefix="aipp-p1-migration-") as directory:
            # Only the independently recorded migration archive reaches extraction.
            with ZipFile(io.BytesIO(archive)) as zipped:
                zipped.extractall(directory)
            gate = Path(directory) / "aiplus-evidence-29725119" / "gate"
            return subprocess.run([*command, "--evidence", str(gate)]).returncode
    except (OSError, ValueError) as error:
        print(json.dumps({"intake": "INVALID", "reason": str(error)}))
        return 3


if __name__ == "__main__":
    sys.exit(main())
