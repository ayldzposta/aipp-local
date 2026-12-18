"""Build two normalized release binaries with Linux network isolation."""

import hashlib
import json
import os
import re
import runpy
import shlex
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
INPUTS = runpy.run_path(str(ROOT / "evidence/p1-ben002-cross-root-build/replay.py"))["inputs"]
ENV = {"LC_ALL": "C", "PATH": "/usr/bin:/bin"}


def execute(command, *, cwd=None, environment=ENV, timeout=180):
    print(f"+ {shlex.join(map(str, command))}", flush=True)
    result = subprocess.run(command, cwd=cwd, env=environment, timeout=timeout)
    print(f"exit={result.returncode}", flush=True)
    result.check_returncode()


def verify_local_ipc(events):
    pairs = set()
    eof_reads = 0
    for line in events:
        pid, event = line.split(maxsplit=1)
        pair = re.fullmatch(r"socketpair\(AF_UNIX, [A-Z_|]+, 0, \[(\d+), (\d+)\]\) = 0", event)
        if pair:
            pairs.update((pid, descriptor) for descriptor in pair.groups())
            continue
        receive = re.fullmatch(r'recvfrom\((\d+), "", \d+, 0, NULL, NULL\) = 0', event)
        assert receive and (pid, receive[1]) in pairs, line
        eof_reads += 1
    print(f"local_socket_pairs={len(pairs) // 2} local_eof_reads={eof_reads} external_network_calls=0")


def build(parent, name, snapshot, cargo, rustc, strace):
    source = parent / name
    target = parent / f"target-{name}"
    cargo_home = parent / f"cargo-{name}"
    for relative in snapshot:
        destination = source / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(ROOT / relative, destination)
    assert INPUTS(source) == snapshot and not target.exists() and not cargo_home.exists()
    trace = parent / f"network-{name}.txt"
    rustflags = f"--remap-path-prefix={parent}=/aipp-ben002 --remap-path-prefix={source}=/aipp-source"
    print(f"build={name} clean_target=true fresh_cargo_home=true normalized_flags={rustflags!r}")
    execute([strace, "-f", "-qq", "-e", "trace=%network", "-e", "signal=none", "-o", trace,
             cargo, "build", "--locked", "--offline", "--release", "--bin", "aiplus"], cwd=source,
            environment=dict(ENV, RUSTC=rustc, CARGO_HOME=str(cargo_home), CARGO_TARGET_DIR=str(target),
                             CARGO_BUILD_JOBS="2", RUSTFLAGS=rustflags))
    events = trace.read_text().splitlines()
    print(f"network_trace={events!r}")
    verify_local_ipc(events)
    binary = target / "release/aiplus"
    execute([binary, "--version"], timeout=15)
    digest = hashlib.sha256(binary.read_bytes()).hexdigest()
    print(f"build={name} binary_bytes={binary.stat().st_size} binary_sha256={digest}")
    return binary, digest


def isolated(cargo, rustc, host_namespace, strace):
    namespace = os.readlink("/proc/self/ns/net")
    interfaces = [line.split(":", 1)[0].strip()
                  for line in Path("/proc/net/dev").read_text().splitlines()[2:]]
    assert namespace != host_namespace and interfaces == ["lo"]
    assert not Path("/proc/net/route").read_text().splitlines()[1:]
    print(f"namespace={namespace} host_namespace={host_namespace} interfaces={interfaces} ipv4_routes=0")
    execute([cargo, "--version"])
    execute([rustc, "--version"])
    snapshot = INPUTS(ROOT)
    print(f"build_inputs={len(snapshot)} input_sha256={hashlib.sha256(json.dumps(snapshot, sort_keys=True).encode()).hexdigest()}")
    with TemporaryDirectory(prefix="p1-ben002-offline-") as directory:
        parent = Path(directory)
        trace = parent / "socket-control.txt"
        execute([strace, "-f", "-qq", "-e", "trace=%network", "-o", trace,
                 sys.executable, "-I", "-c", "import socket; socket.socket().close()"])
        assert "socket(AF_INET" in trace.read_text()
        print("socket_control_observed=true")
        left, right = (build(parent, name, snapshot, cargo, rustc, strace)
                       for name in ("source-a", "longer-source-b"))
        assert left[1] == right[1] and left[0].read_bytes() == right[0].read_bytes()
        print("clean_binaries_byte_identical=true external_network_calls=0")


if __name__ == "__main__":
    if len(sys.argv) == 1:
        cargo, rustc = (subprocess.check_output(["rustup", "which", "--toolchain", "1.75.0", tool],
                                               text=True, timeout=15).strip() for tool in ("cargo", "rustc"))
        strace = shutil.which("strace")
        assert strace is not None
        execute(["unshare", "--user", "--map-root-user", "--net", sys.executable, "-I", "-u",
                 Path(__file__).resolve(), cargo, rustc, os.readlink("/proc/self/ns/net"), strace], timeout=420)
    else:
        isolated(*sys.argv[1:])
