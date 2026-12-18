"""Replay linked-project commands inside an isolated Linux network namespace."""

import hashlib
import os
import runpy
import shlex
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
ENVIRONMENT = {"LC_ALL": "C"}


def traced(strace, trace, command):
    traced_command = [strace, "-f", "-qq", "-e", "trace=%network", "-o", trace, *command]
    print(f"+ {shlex.join(map(str, traced_command))}")
    result = subprocess.run(traced_command, env=ENVIRONMENT, capture_output=True, timeout=15)
    events = trace.read_text().splitlines()
    print(f"exit={result.returncode} stdout={result.stdout!r} stderr={result.stderr!r} network_trace={events!r}")
    return (result.returncode, result.stdout, result.stderr), events


def inside(binary, host_namespace, strace):
    namespace = os.readlink("/proc/self/ns/net")
    interfaces = [line.split(":", 1)[0].strip() for line in Path("/proc/net/dev").read_text().splitlines()[2:]]
    routes = Path("/proc/net/route").read_text().splitlines()[1:]
    assert namespace != host_namespace and interfaces == ["lo"] and not routes
    assert os.environ.get("LC_ALL") == "C"
    print(f"host_namespace={host_namespace} replay_namespace={namespace} interfaces={interfaces} ipv4_routes={len(routes)}")
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    provider = runpy.run_path(str(ROOT / "evidence/p1-provider-applicability/replay.py"))
    with TemporaryDirectory(prefix="p1-air005-netns-") as directory:
        scratch = Path(directory)
        trace = scratch / "network.log"
        result, events = traced(strace, trace, [sys.executable, "-I", "-c", "import socket; socket.socket().close()"])
        assert result == (0, b"", b"") and any("socket(AF_INET" in line for line in events)
        cases = [
            ("linked", ROOT / "examples/linked/main.aipp", None),
        ]
        for name, source, diagnostic in provider["CASES"]:
            if diagnostic is not None:
                path = scratch / f"{name}.aipp"
                path.write_text(source + "\n", encoding="ascii")
                cases.append((name, path, diagnostic))
        for name, path, diagnostic in cases:
            for mode in ("check-project", "run-project", "run-project-mir"):
                print(f"case={name} mode={mode}")
                result, events = traced(strace, trace, [binary, mode, path])
                expected = (1, b"", diagnostic) if diagnostic else (
                    0, b"project semantic OK\n" if mode == "check-project" else b"42\n", b""
                )
                assert result == expected and not events, (name, mode, expected, result, events)


if __name__ == "__main__":
    if len(sys.argv) == 2:
        strace = shutil.which("strace")
        assert strace is not None
        command = [
            "unshare", "--user", "--map-root-user", "--net", sys.executable, "-I", "-u",
            Path(__file__).resolve(), Path(sys.argv[1]).resolve(), os.readlink("/proc/self/ns/net"), strace,
        ]
        print(f"+ {shlex.join(map(str, command))}", flush=True)
        completed = subprocess.run(command, env=ENVIRONMENT, timeout=120)
        print(f"namespace_replay_exit={completed.returncode}")
        completed.check_returncode()
    else:
        inside(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
