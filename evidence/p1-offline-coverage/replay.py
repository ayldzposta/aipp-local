"""Exercise locked-project controls and optionally record network syscalls."""
import argparse
from hashlib import sha256
import json
import re
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path.cwd()
BINARY = ROOT / "target/debug/aiplus"
EVIDENCE = ROOT / "evidence/p1-offline-coverage"
ENV = {"LANG": "C", "LC_ALL": "C", "PATH": "/usr/bin:/bin", "PYTHONDONTWRITEBYTECODE": "1"}
BASELINE = ROOT / "evidence/p1-api-observations/observations.json"
CRS = ("grammar_valid", "grammar_invalid", "missing", "correct", "tamper", "direct")


def run(name, command, cwd, expected_exit, expected_out, expected_diagnostic, trace):
    trace_file = cwd / "network.log"
    trace_file.unlink(missing_ok=True)
    if trace:
        command = ["/usr/bin/strace", "-f", "-qq", "-e", "trace=%network,execve", "-o", trace_file, "--", *command]
    proc = subprocess.run(command, cwd=cwd, env=ENV, capture_output=True, text=True, timeout=45)
    syscalls = trace_file.read_text() if trace and trace_file.is_file() else None
    matches = (
        proc.returncode == expected_exit and proc.stdout == expected_out and
        (expected_diagnostic in proc.stderr if expected_diagnostic else not proc.stderr)
    )
    result = dict(
        case=name, exit_code=proc.returncode, stdout=proc.stdout,
        stderr=proc.stderr.replace(str(cwd), "<project>"),
        network_trace=syscalls, matches=matches,
    )
    if trace:
        if syscalls is None:
            raise RuntimeError(f"trace unavailable for {name}")
        process = {}
        classified = {"python_nscd_attempts": 0, "python_nscd_socket_calls": 0, "compiler_network_calls": 0,
                      "compiler_execs": 0, "other_network_calls": 0}
        for line in syscalls.splitlines():
            pid, event = line.split(maxsplit=1)
            if event.startswith("execve("):
                executable = re.match(r'execve\("([^"]+)"', event).group(1)
                process[pid] = "python" if Path(executable).name.startswith("python") else "compiler"
                if process[pid] == "compiler":
                    classified["compiler_execs"] += 1
            elif event.startswith(("---", "+++")):
                continue
            elif process.get(pid) == "compiler":
                classified["compiler_network_calls"] += 1
            elif process.get(pid) == "python":
                if event.startswith("socket(AF_UNIX,") and "SOCK_STREAM" in event:
                    classified["python_nscd_socket_calls"] += 1
                elif event.startswith("connect(") and 'sun_path="/var/run/nscd/socket"' in event and "ENOENT" in event:
                    classified["python_nscd_attempts"] += 1
                else:
                    classified["other_network_calls"] += 1
            else:
                classified["other_network_calls"] += 1
        result["trace_summary"] = classified
        result["network_observation_matches"] = (
            classified["compiler_network_calls"] == classified["other_network_calls"] == 0 and
            classified["python_nscd_attempts"] == classified["python_nscd_socket_calls"]
        )
    return result


def snapshot_case(folder, scenario, pin, trace):
    dependent = b"fn f()->Int{return 42}\n"
    main = b"import util\nfn main(){print(util.f())}\n"
    (folder / "main.aipp").write_bytes(main)
    files = {"main.aipp": sha256(main).hexdigest(), "util.aipp": sha256(dependent).hexdigest()}
    if scenario != "locked-dependency-absent":
        (folder / "util.aipp").write_bytes(dependent)
    limits = {"inventory-256": 256, "inventory-257": 257}
    for index in range(limits.get(scenario, 2) - 2):
        name = f"extra_{index}.aipp"
        content = b"fn extra()->Int{return 1}\n"
        (folder / name).write_bytes(content)
        files[name] = sha256(content).hexdigest()
    lock = json.dumps(dict(schema=1, entry="main.aipp", files=files), sort_keys=True).encode()
    (folder / "aiplus.lock.json").write_bytes(lock)
    command = [
        sys.executable, ROOT / "conformance/tbc2971.py", "check", "--binary", BINARY,
        "--root", folder, "--lock-sha256", sha256(lock).hexdigest(), "--binary-sha256", pin,
    ]
    errors = {"locked-dependency-absent": "TBC001: [Errno 2]", "inventory-257": "TBC001: lock inventory"}
    error = errors.get(scenario, "")
    result = run(scenario, command, folder, int(bool(error)), "" if error else "project semantic OK\n", error, trace)
    result["lock_entries"] = len(files)
    result["lock_sha256"] = sha256(lock).hexdigest()
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--trace", action="store_true")
    args = parser.parse_args()
    pin = sha256(BINARY.read_bytes()).hexdigest()
    assert pin == json.loads(BASELINE.read_text())["binary_sha256"]
    results = []
    with TemporaryDirectory(prefix="aipp-p1-offline-") as temporary:
        parent = Path(temporary)
        if args.trace:
            folder = parent / "python-startup"
            folder.mkdir()
            results.append(run("python-startup", [sys.executable, "-O", "-c", "pass"], folder, 0, "", "", True))
        for case in CRS:
            folder = parent / case
            folder.mkdir()
            results.append(run(case, [sys.executable, "-O", ROOT / "conformance/crs_cli.py", case, BINARY],
                               folder, 0, f"CRS OK {case}\n", "", args.trace))
        for case in ("locked-dependency-absent", "inventory-256", "inventory-257"):
            folder = parent / case
            folder.mkdir()
            results.append(snapshot_case(folder, case, pin, args.trace))
    data = dict(binary_sha256=pin, traced=args.trace, observations=results)
    name = "host-traced.json" if args.trace else "observations.json"
    (EVIDENCE / name).write_text(json.dumps(data, indent=2) + "\n")
    for row in results:
        print(row["case"], row["exit_code"], row["matches"], row.get("trace_summary", ""), repr(row["stderr"]))
    return int(not all(row["matches"] and row.get("network_observation_matches", True) for row in results))


if __name__ == "__main__":
    raise SystemExit(main())
