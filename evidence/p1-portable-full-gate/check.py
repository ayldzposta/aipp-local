"""Verify the recorded P1 Full Gate from its original archive bytes."""

import argparse
import hashlib
import io
import runpy
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile


RUN = Path(__file__).resolve().parents[1] / "p1-full-gate.fMvNkx7g"
PACKET = "aiplus-evidence-29725119"
ACCEPTED_SHA256 = "ef8fbad1dea94c80cedfe46e0f214bae986b5584940ca7fffb5688f4a053f48a"
FRESH_SHA256 = "eae82076a342587e0adf2b4ae1eca7905fb335b9609693a99005167c6994d212"
VERIFIER_SHA256 = "b1b63a2e1790f6d0f06d83e6402c5cd0a8806f3c97d36e3860fe3dac80a27c51"
EXIT_CODE_SHA256 = "9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa"


def read_pinned(path, expected, label):
    try:
        data = path.read_bytes()
    except OSError as error:
        raise SystemExit(f"Cannot read {label}: {path}: {error.strerror}") from error
    if hashlib.sha256(data).hexdigest() != expected:
        raise SystemExit(f"{label} SHA-256 mismatch: {path}")
    return data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--accepted-archive", type=Path, required=True)
    parser.add_argument("--gate-archive", type=Path, default=RUN / f"{PACKET}.zip")
    args = parser.parse_args()

    accepted = read_pinned(args.accepted_archive, ACCEPTED_SHA256, "Accepted evidence archive")
    fresh = read_pinned(args.gate_archive, FRESH_SHA256, "Fresh Full Gate archive")
    verifier = RUN / "check-result.py"
    read_pinned(verifier, VERIFIER_SHA256, "Recorded verifier")
    exit_code = read_pinned(RUN / "exit-code.txt", EXIT_CODE_SHA256, "Recorded exit code")

    verify = runpy.run_path(str(verifier))["main"]
    with TemporaryDirectory(prefix="aipp-p1-full-gate-") as directory:
        staging = Path(directory)
        accepted_path = staging / "accepted.zip"
        accepted_path.write_bytes(accepted)
        (staging / f"{PACKET}.zip").write_bytes(fresh)
        (staging / "exit-code.txt").write_bytes(exit_code)
        # Expand only the exact recorded archive after checking its digest.
        with ZipFile(io.BytesIO(fresh)) as zipped:
            zipped.extractall(staging)
        verify.__globals__.update(
            RUN=staging, PACKET=staging / PACKET, ACCEPTED_ARCHIVE=accepted_path
        )
        verify()


if __name__ == "__main__":
    main()
