"""Inspect the default Cargo graph and sample AI-facing project entry points."""

import hashlib
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CASES = (
    ("ai-module", 'import std.ai\nfn main(){print("started")}',
     b"0..0: MOD001: unknown standard module\n"),
    ("ai-call", 'fn main(){print("started");ai("test")}',
     b"27..37: SEM001: unknown function\n"),
    ("math-control", 'import std.math\nfn main(){print(abs(0-3))}', None),
)


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--format-version", "1"]
    ))
    packages = metadata["packages"]
    nodes = metadata["resolve"]["nodes"]
    if len(packages) != 1 or len(nodes) != 1 or packages[0]["name"] != "aiplus":
        raise SystemExit("Unexpected default Cargo package graph")
    package = packages[0]
    print(json.dumps({
        "version": package["version"], "dependencies": package["dependencies"],
        "declared_features": package["features"], "active_features": nodes[0]["features"],
    }, sort_keys=True))
    if package["dependencies"] or nodes[0]["dependencies"] or nodes[0]["features"]:
        raise SystemExit("Unexpected dependency or enabled feature")

    with TemporaryDirectory(prefix="p1-provider-applicability-") as folder:
        for name, source, diagnostic in CASES:
            path = Path(folder) / f"{name}.aipp"
            path.write_text(source + "\n", encoding="ascii")
            for mode in ("check-project", "run-project", "run-project-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout, result.stderr)
                if diagnostic is None:
                    output = b"project semantic OK\n" if mode == "check-project" else b"3\n"
                    expected = (0, output, b"")
                else:
                    expected = (1, b"", diagnostic)
                print(f"{name} {mode} exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                if actual != expected:
                    raise SystemExit(f"{name} {mode}: expected {expected!r}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
