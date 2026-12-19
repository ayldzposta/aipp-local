"""Review two pinned Git snapshots without relying on local build artifacts."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys
from tempfile import TemporaryDirectory

PARENT = "69c1ed0bf3ed2da537991595547f4d0a5b94d03a"
CANDIDATE = "58bcae2b38dfe95baf5f3bfe180eaa44eff151f9"
GATE = "evidence/mir-expression-candidate"
MODEL = "evidence/mir-expression-correspondence"
PINS = {
    GATE: "6441b64327e1fbcf3d394815751a27269431a9f10da6385319ac43c85ce2abfa",
    MODEL: "d14174cb27a5efc07607cc81a901616546dbf93afa658879cce1943cdb5f3bbf",
}
REPO = Path(__file__).resolve().parents[2]
GIT = ["git", "--no-replace-objects"]
ENV = dict(os.environ, RUSTUP_TOOLCHAIN="1.75.0", CARGO_NET_OFFLINE="true",
           CARGO_BUILD_JOBS="4", PYTHONDONTWRITEBYTECODE="1")
for key in ("CARGO_TARGET_DIR", "PYTHONOPTIMIZE", "PYTHONPATH", "GIT_DIR", "GIT_WORK_TREE"):
    ENV.pop(key, None)


def require(ok, message):
    if not ok:
        raise ValueError(message)


def run(root, *command, expected=0):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, cwd=root, env=ENV, timeout=600)
    print("exit", result.returncode, flush=True)
    require(result.returncode == expected, f"unexpected status for {command}")
    return result.returncode


def export(commit, destination):
    destination.mkdir()
    archive = destination.with_suffix(".tar")
    run(REPO, *GIT, "archive", "--format=tar", "-o", archive, commit)
    run(destination, "tar", "-xf", archive)


def verify_packet(folder, pin):
    manifest = folder / "SHA256SUMS"
    require(hashlib.sha256(manifest.read_bytes()).hexdigest() == pin, "manifest identity")
    files = {p.relative_to(folder).as_posix(): p for p in folder.rglob("*") if p.is_file()}
    files.pop("SHA256SUMS")
    entries = {}
    for row in manifest.read_text().splitlines():
        digest, name = row.split("  ", 1)
        name = name.removeprefix("./")
        require(name not in entries, "duplicate member")
        entries[name] = digest
    require(entries.keys() == files.keys(), "packet membership")
    for name, path in files.items():
        require(not path.is_symlink() and hashlib.sha256(path.read_bytes()).hexdigest() == entries[name],
                f"packet digest {name}")
    print(folder.name, "verified files", len(files))


def review(base, candidate, scratch, archive):
    delta = subprocess.check_output(
        [*GIT, "diff", "--no-renames", "--name-status", PARENT, CANDIDATE],
        cwd=REPO, env=ENV, text=True).splitlines()
    expected = {"M\tPROJECT_NOW.MD", "M\tsrc/mir.rs", "A\ttests/mir_expression_statements.rs"}
    for folder, digest in PINS.items():
        verify_packet(candidate / folder, digest)
        expected.update("A\t" + p.relative_to(candidate).as_posix()
                        for p in (candidate / folder).rglob("*") if p.is_file())
    require(set(delta) == expected, "unexpected tracked delta")
    print("tracked changes", len(delta), "parent", PARENT, "candidate", CANDIDATE)
    py = sys.executable
    run(base, py, "evidence/p1-portable-full-gate/check.py", "--accepted-archive", archive)
    run(candidate, py, MODEL + "/review.py", base, MODEL)
    run(candidate, py, "conformance/stb_check.py")
    result = scratch / "atomic.json"
    code = run(candidate, py, "conformance/atomic_gate.py", "--evidence", GATE + "/gate",
               "--out", result, expected=2)
    recorded = json.loads((candidate / GATE / "REQUIREMENT_STATUS.json").read_text())
    require(json.loads(result.read_text()) == recorded, "atomic report mismatch")
    require(recorded["gate"] == "APPROVAL BLOCKED" and recorded["evidence_integrity_checked"],
            "unexpected approval or unchecked evidence")
    producer = (candidate / GATE / "release.log").read_text().splitlines()[-1]
    require(producer == "exit=1", "producer status")
    run(candidate, py, "conformance/ctr_fix1.py", GATE, producer.split("=")[1], str(code))
    run(candidate, "rustc", "-V")
    run(candidate, "cargo", "-V")
    run(candidate, "cargo", "test", "--locked", "--offline", "--test", "mir_expression_statements")
    run(candidate, "cargo", "build", "--locked", "--offline", "--bin", "aiplus")
    binary = "target/debug/aiplus"
    run(candidate, py, "evidence/p1-mir-expression-statements/replay.py", binary)
    run(candidate, py, "evidence/p1-nfr019-parser-replay/replay.py", binary, GATE + "/gate")
    run(candidate, "bash", MODEL + "/rust.sh", scratch)
    for witness in ("production.tsv", "discard.tsv"):
        require((scratch / witness).read_bytes() == (candidate / MODEL / witness).read_bytes(),
                f"candidate witness mismatch {witness}")
        print("exact witness", witness)
    print("review checks complete, candidate Full Gate unresolved, production BLOCKED")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("accepted_archive", type=Path)
    args = parser.parse_args()
    with TemporaryDirectory(prefix="mir-snapshot-review-") as tmp:
        scratch = Path(tmp)
        base, candidate = scratch / "parent", scratch / "candidate"
        export(PARENT, base)
        # The original witness script records HEAD. Preserve that provenance.
        run(REPO, *GIT, "clone", "--local", "--shared", "--no-checkout", REPO, candidate)
        run(candidate, *GIT, "checkout", "--detach", CANDIDATE)
        ENV["TMPDIR"] = str(scratch)
        review(base, candidate, scratch, args.accepted_archive.resolve(strict=True))
