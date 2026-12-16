"""Compare the historical Loop MIR and paired scalar workload oracles."""

import ast
import hashlib
import json
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from atomic_gate import blocker_ready, unique
from paired_gate import workloads


def historical_loop():
    source = ROOT / "conformance/mic2951.py"
    tree = ast.parse(source.read_text(encoding="utf-8"))
    calls = [
        node for node in ast.walk(tree)
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
        and node.func.attr == "write_text" and isinstance(node.func.value, ast.Name)
        and node.func.value.id == "loop"
    ]
    invocations = [
        node.elts for node in ast.walk(tree)
        if isinstance(node, ast.Tuple) and len(node.elts) == 3
        and isinstance(node.elts[0], ast.Constant) and node.elts[0].value == "loop_mir"
    ]
    assert len(calls) == len(invocations) == 1
    _, args, output = invocations[0]
    assert isinstance(args, ast.List) and ast.literal_eval(args.elts[0]) == "run-mir"
    assert isinstance(args.elts[1], ast.Name) and args.elts[1].id == "loop"
    return ast.literal_eval(calls[0].args[0]).encode("ascii"), ast.literal_eval(output)


def run(command, **kwargs):
    print("+", shlex.join(map(str, command)), flush=True)
    result = subprocess.run(command, capture_output=True, timeout=30, **kwargs)
    print(f"exit={result.returncode}", flush=True)
    return result


def check(cli, runner, probe, name, source, expected, directory):
    program = directory / f"{name}.aipp"
    output = directory / f"{name}.stdout"
    program.write_bytes(source)
    output.write_bytes(expected)
    print(f"{name} source_sha256={hashlib.sha256(source).hexdigest()} expected={expected!r}")
    for mode in ("run", "run-mir"):
        result = run([cli, mode, program])
        print(f"{name} {mode} stdout={result.stdout!r} stderr={result.stderr!r}")
        assert (result.returncode, result.stdout, result.stderr) == (0, expected, b"")
    result = run([runner, program, output], input=b"run\n16\nquit\n")
    replies = result.stdout.splitlines()
    assert result.returncode == 0 and not result.stderr
    assert len(replies) == 2 and all(reply.isdigit() and int(reply) > 0 for reply in replies)
    print(f"{name}: runner output oracle accepted single and batch requests")
    result = run([probe, program, output])
    assert (result.returncode, result.stderr) == (0, b"")
    print(result.stdout.decode().strip())
    return program, output


def main(cli, runner):
    for artifact in (cli, runner):
        print(f"{artifact.name}_sha256={hashlib.sha256(artifact.read_bytes()).hexdigest()}")
    historical_source, historical_expected = historical_loop()
    paired_source, paired_expected = (part.encode("ascii") for part in workloads["scalar"])
    assert historical_source != paired_source
    assert (historical_expected, paired_expected) == (b"1000\n", b"4000\n")
    with TemporaryDirectory(prefix="p1-loop-mir-") as folder:
        directory = Path(folder)
        probe = directory / "probe"
        result = run([
            "rustc", "--edition=2021", Path(__file__).with_name("probe.rs"),
            "--extern", f"aiplus={cli.parent / 'libaiplus.rlib'}",
            "-L", f"dependency={cli.parent / 'deps'}", "-o", probe,
        ])
        assert (result.returncode, result.stderr) == (0, b""), result
        historical_program, historical_output = check(
            cli, runner, probe, "loop_mir", historical_source, historical_expected, directory,
        )
        paired_program, paired_output = check(
            cli, runner, probe, "scalar", paired_source, paired_expected, directory,
        )
        for program, wrong_output in ((historical_program, paired_output), (paired_program, historical_output)):
            result = run([runner, program, wrong_output], input=b"run\nquit\n", cwd=directory)
            assert result.returncode == 101 and not result.stdout
            assert b"assertion `left == right` failed" in result.stderr
            print(f"{program.stem}: swapped workload oracle rejected before any runner reply")

    archive = json.loads((ROOT / "docs/SEC2952_REPLAY.json").read_text(encoding="utf-8"))
    historical = archive["workloads"]["loop_mir"]
    assert not historical["calibrated"] and historical["status"] == "INCONCLUSIVE"
    print(f"historical_loop_mir={historical['status']} samples={historical['n']} "
          f"aa_p95_ci_upper={historical['ci'][1][1][0]}")
    policy = unique(json.loads((ROOT / "conformance/BLOCKER_EVIDENCE.json").read_text()))["PERF"]
    assert policy["requirements"] == []
    assert not blocker_ready(dict(policy, complete=True), {})
    print("current_perf_requirements=0 empty_mapping_recognized_as_incomplete=true")


if __name__ == "__main__":
    main(*(Path(path).resolve() for path in sys.argv[1:]))
