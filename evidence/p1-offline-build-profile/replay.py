"""Check resolved package graphs and offline CLI observations across the gate builds."""

import json
import runpy
import shlex
import subprocess
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "evidence"
BUILDS = runpy.run_path(str(EVIDENCE / "p1-fr015-collector-scope/replay.py"))["MODES"]
EXPECTED_FEATURES = {
    "default": [],
    "arena": ["arena-backend"],
    "reserve": ["arena-backend", "experimental-reserve"],
    "all_dead": ["arena-backend", "experimental-all-dead"],
    "combined": ["arena-backend", "experimental-all-dead", "experimental-reserve"],
}


def run(command, *, capture=False):
    print(f"+ {shlex.join(map(str, command))}", flush=True)
    result = subprocess.run(command, cwd=ROOT, stdout=subprocess.PIPE if capture else None,
                            text=True, timeout=180)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()
    return result.stdout


def main():
    assert BUILDS.keys() == EXPECTED_FEATURES.keys()
    for mode, features in BUILDS.items():
        options = ["--features", features] if features else []
        graph = json.loads(run(["cargo", "metadata", "--locked", "--offline", "--format-version", "1",
                                *options], capture=True))
        package, = graph["packages"]
        node, = graph["resolve"]["nodes"]
        assert package["name"] == "aiplus" and node["id"] == package["id"]
        assert not package["dependencies"] and not node["deps"]
        assert sorted(node["features"]) == EXPECTED_FEATURES[mode]
        assert all(target["kind"] != ["custom-build"] for target in package["targets"])
        print(f"mode={mode} version={package['version']} packages=1 dependencies=0 build_scripts=0 "
              f"active_features={sorted(node['features'])}", flush=True)
        messages = run(["cargo", "build", "--locked", "--offline", "--bin", "aiplus",
                        "--message-format=json", *options], capture=True)
        binary, = [message["executable"] for line in messages.splitlines()
                   if (message := json.loads(line)).get("executable")]
        run([sys.executable, "-u", EVIDENCE / "p1-air005-network-namespace/replay.py", binary])


if __name__ == "__main__":
    main()
