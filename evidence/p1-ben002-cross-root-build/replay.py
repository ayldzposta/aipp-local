"""Compare fresh release binaries for one source snapshot across two roots."""

import hashlib
import json
import os
import shutil
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inputs(root):
    files = [root / "Cargo.toml", root / "Cargo.lock", *(root / "src").rglob("*.rs")]
    return {file.relative_to(root).as_posix(): sha256(file) for file in sorted(files)}


def build(root, run_root, normalized):
    environment = dict(os.environ, RUSTUP_TOOLCHAIN="1.75.0", CARGO_BUILD_JOBS="2")
    for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER",
                 "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_TARGET"):
        environment.pop(name, None)

    mode = "normalized" if normalized else "default"
    target = run_root / "build" / root.name / mode
    environment["CARGO_TARGET_DIR"] = str(target)
    if normalized:
        environment["RUSTFLAGS"] = f"--remap-path-prefix={run_root}=/aipp-ben002 --remap-path-prefix={root}=/aipp-source"
    print(f"build source={root.name} mode={mode} flags={environment.get('RUSTFLAGS', '')!r}", flush=True)
    subprocess.run(["cargo", "build", "--release", "--locked", "--offline", "--bin", "aiplus"],
                   cwd=root, env=environment, check=True, timeout=240)
    binary = target / "release" / "aiplus"
    version = subprocess.check_output([binary, "--version"], timeout=15, text=True).strip()
    record = {"root": root.name, "mode": mode, "sha256": sha256(binary),
              "bytes": binary.stat().st_size, "version": version}
    print(json.dumps(record, sort_keys=True), flush=True)
    return record


def main():
    snapshot = inputs(ROOT)
    assert snapshot
    digest = hashlib.sha256(json.dumps(snapshot, sort_keys=True).encode()).hexdigest()
    print(f"build_inputs={len(snapshot)} aggregate_sha256={digest}", flush=True)

    with TemporaryDirectory(prefix="p1-ben002-") as directory:
        base = Path(directory).resolve()
        roots = [base / "build-source-A", base / "longer-build-source-B"]
        for root in roots:
            for relative in snapshot:
                destination = root / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / relative, destination)
            if inputs(root) != snapshot:
                raise SystemExit("Copied build inputs differ from the repository snapshot")

        for normalized in (False, True):
            left, right = (build(root, base, normalized) for root in roots)
            print(f"normalized={normalized} binary_match={left['sha256'] == right['sha256']}")


if __name__ == "__main__":
    main()
