"""Export a local, source-identified copy of the first P1 review batch."""

import argparse
import hashlib
import json
import subprocess
import sys
from pathlib import Path
from zipfile import ZipFile, ZipInfo


ROOT = Path(__file__).resolve().parents[2]
TARGETS = "evidence/p1-first-review-batch/targets.csv"
ARCHIVE = "migration/aiplus-evidence-29725119.zip"
CHECKER = ROOT / "evidence/p1-review-batch-check/check.py"
DOCUMENTS = (
    "docs/P1_FIRST_REVIEWER_BRIEFS.md",
    "docs/P1_CRITERION_REVIEW_QUEUE.md",
    "evidence/p1-first-review-batch/README.md",
    TARGETS,
    "evidence/p1-review-handoff/review-ready-index.json",
    "evidence/p1-review-batch-check/README.md",
    "evidence/p1-archive-review-intake/README.md",
    "conformance/approval.py",
)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args], timeout=15)


def pack(archive, output):
    commit = git("rev-parse", "HEAD").decode().strip()
    changed = git("status", "--porcelain", "--untracked-files=all", "--", "conformance", *DOCUMENTS)
    if changed:
        raise ValueError("review inputs have local edits; export a clean snapshot")
    archive_bytes = archive.read_bytes()
    check = subprocess.run(
        [sys.executable, str(CHECKER), "--archive", str(archive), "--targets", str(ROOT / TARGETS)],
        cwd=ROOT, capture_output=True, text=True, timeout=130,
    )
    if check.returncode:
        raise ValueError(check.stderr.strip() or f"batch check exit {check.returncode}")
    gate = json.loads(check.stdout)
    if archive_bytes != archive.read_bytes():
        raise ValueError("migration archive changed during verification")
    entries = {name: git("show", f"{commit}:{name}") for name in DOCUMENTS}
    entries[ARCHIVE] = archive_bytes
    guide = (
        f"# AI++ P1 first review batch\n\n"
        f"Review checkout: `{commit}`. Start with [reviewer briefs](docs/P1_FIRST_REVIEWER_BRIEFS.md). "
        f"Use the matching source checkout for independent execution and source links.\n\n"
        f"The exact migration ZIP is `{ARCHIVE}`. Its SHA-256 is `{sha(archive_bytes)}`. "
        f"The criterion review binding is `{gate['binding']}`.\n\n"
        "From the extracted directory, run `sha256sum -c SHA256SUMS`. "
        "From the source checkout, run the [batch check](evidence/p1-review-batch-check/README.md) "
        "with the extracted migration ZIP and the included targets CSV. "
        "The archive preflight is unsigned and remains blocked.\n"
    )
    entries["README.md"] = guide.encode("utf-8")
    entries["SHA256SUMS"] = "".join(
        f"{sha(data)}  {name}\n" for name, data in sorted(entries.items())
    ).encode("ascii")
    with ZipFile(output, "x") as zipped:
        for name, data in sorted(entries.items()):
            zipped.writestr(ZipInfo(name), data)
    print(json.dumps({"source_commit": commit, **gate, "files": len(entries),
                      "package_sha256": sha(output.read_bytes()), "output": str(output)}, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        pack(args.archive.resolve(), args.output.resolve())
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
