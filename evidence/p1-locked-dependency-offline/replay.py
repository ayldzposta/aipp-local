"""Observe the verified snapshot checker with one unchanged dependency lock."""

import hashlib
import json
import os
import shlex
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
ENV = {"LC_ALL": "C", "PATH": "/usr/bin:/bin"}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def trace_summary(trace):
    python_processes = set()
    compiler_processes = set()
    local_sockets = 0
    local_connects = 0
    for line in trace.read_text().splitlines():
        pid, event = line.split(maxsplit=1)
        if event.startswith(f'execve("{sys.executable}",'):
            python_processes.add(pid)
        elif event.startswith('execve("') and event.split('"')[1].endswith("/compiler"):
            assert event.endswith("= 0"), line
            compiler_processes.add(pid)
        elif pid in python_processes and event.startswith("socket(AF_UNIX, SOCK_STREAM|"):
            local_sockets += 1
        elif pid in python_processes and event.startswith("connect("):
            assert 'sun_path="/var/run/nscd/socket"' in event and "ENOENT" in event, line
            local_connects += 1
        else:
            raise AssertionError(f"unexpected process or network event: {line}")
    assert python_processes.isdisjoint(compiler_processes) and local_sockets == local_connects
    return len(compiler_processes), local_connects


def inside(binary, host_namespace, strace):
    namespace = os.readlink("/proc/self/ns/net")
    interfaces = [line.split(":", 1)[0].strip()
                  for line in Path("/proc/net/dev").read_text().splitlines()[2:]]
    assert namespace != host_namespace and interfaces == ["lo"]
    assert not Path("/proc/net/route").read_text().splitlines()[1:]
    print(f"namespace={namespace} host_namespace={host_namespace} interfaces={interfaces} ipv4_routes=0")

    entry = (ROOT / "examples/linked/main.aipp").read_bytes()
    dependency = (ROOT / "examples/linked/util.aipp").read_bytes()
    lock = json.dumps({"schema": 1, "entry": "main.aipp", "files": {
        "main.aipp": digest(entry), "util.aipp": digest(dependency),
    }}, sort_keys=True).encode()
    binary_pin = digest(binary.read_bytes())
    lock_pin = digest(lock)
    print(f"binary_sha256={binary_pin} lock_sha256={lock_pin}")
    success = (0, b"project semantic OK\n", b"")
    cases = (
        ("correct", dependency, success, 1),
        ("missing", None, (1, b"", b"TBC001: [Errno 2] No such file or directory: 'util.aipp'\n"), 0),
        ("modified", dependency.replace(b"42", b"43"),
         (1, b"", b"TBC001: dependency hash mismatch: util.aipp\n"), 0),
        ("restored", dependency, success, 1),
    )
    assert cases[2][1] != dependency
    with TemporaryDirectory(prefix="p1-locked-dependency-") as directory:
        project = Path(directory)
        (project / "main.aipp").write_bytes(entry)
        (project / "aiplus.lock.json").write_bytes(lock)
        target = project / "util.aipp"
        for name, content, expected, expected_execs in cases:
            if content is None:
                target.unlink()
            else:
                target.write_bytes(content)
            trace = project / f"trace-{name}.txt"
            command = [strace, "-f", "-qq", "-e", "trace=%network,execve", "-e", "signal=none", "-o", trace,
                       sys.executable, "-I", ROOT / "conformance/tbc2971.py", "check", "--binary", binary,
                       "--root", project, "--lock-sha256", lock_pin, "--binary-sha256", binary_pin]
            print(f"+ {shlex.join(map(str, command))} [{name}]")
            result = subprocess.run(command, env=ENV, capture_output=True, timeout=60)
            actual = result.returncode, result.stdout, result.stderr
            print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
            print(f"trace={trace.read_text().splitlines()!r}")
            compiler_execs, local_connects = trace_summary(trace)
            assert actual == expected and compiler_execs == expected_execs
            assert digest((project / "aiplus.lock.json").read_bytes()) == lock_pin
            print(f"case={name} compiler_execs={compiler_execs} launcher_nscd_refusals={local_connects} external_network_calls=0")


if __name__ == "__main__":
    if len(sys.argv) == 2:
        strace = shutil.which("strace")
        assert strace is not None
        command = ["unshare", "--user", "--map-root-user", "--net", sys.executable, "-I", "-u",
                   Path(__file__).resolve(), Path(sys.argv[1]).resolve(), os.readlink("/proc/self/ns/net"), strace]
        print(f"+ {shlex.join(map(str, command))}", flush=True)
        result = subprocess.run(command, env=ENV, timeout=240)
        print(f"namespace_replay_exit={result.returncode}")
        result.check_returncode()
    else:
        inside(Path(sys.argv[1]), sys.argv[2], sys.argv[3])
