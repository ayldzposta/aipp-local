"""Check an offline dependency boundary and trial the AIR-005 coverage groups."""

import os
import runpy
import shlex
import shutil
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
NETWORK = runpy.run_path(str(ROOT / "evidence/p1-air005-network-namespace/replay.py"))
MODES = ("check-project", "run-project", "run-project-mir")


def dependency_boundary(binary, strace):
    with TemporaryDirectory(prefix="p1-air005-dependency-") as directory:
        project = Path(directory)
        example = ROOT / "examples/linked"
        entry = project / "main.aipp"
        shutil.copyfile(example / entry.name, entry)
        trace = project / "network.log"
        for dependency in ("missing", "restored"):
            if dependency == "restored":
                shutil.copyfile(example / "util.aipp", project / "util.aipp")
            for mode in MODES:
                print(f"dependency={dependency} mode={mode}")
                result, events = NETWORK["traced"](strace, trace, [binary, mode, entry])
                expected = (1, b"", b"0..0: MOD001: module not found\n") if dependency == "missing" else (
                    0, b"project semantic OK\n" if mode == "check-project" else b"42\n", b""
                )
                assert result == expected and not events, (dependency, mode, result, events)


def trial_coverage(gate_dir):
    sys.path.insert(0, str(ROOT / "conformance"))
    from approval import criterion
    from atomic_gate import coverage_complete, evaluate, load, unique

    def cases(*names):
        return [f"trial:{name}:{mode}" for name in names for mode in MODES]

    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"recorded_binding={gate['binding']} gate={gate['gate']} exit={gate['exit_code']}")
    policies = unique(load(ROOT / "conformance" / "COVERAGE_POLICY.json"))
    additions = {
        "AIR-005-A": {"positive": cases("linked"), "negative": cases("ai-module", "ai-call")},
        "AIR-005-B": {"positive": cases("restored"), "boundary": cases("missing", "restored")},
    }
    for ident, groups in additions.items():
        policy = policies[ident]
        observed = dict(gate["criteria_details"][ident]["test_results"])
        assert observed == ({"crs:missing": "PASS"} if ident.endswith("-B") else {})
        assert not coverage_complete(policy, list(observed), observed)
        candidate = dict(policy, groups=policy["groups"] | groups)
        references = set().union(*map(set, groups.values()))
        observed.update(dict.fromkeys(references, "PASS"))
        complete = coverage_complete(candidate, list(observed), observed)
        assert complete == ident.endswith("-B")
        controls = 0
        if complete:
            for ref in sorted(references):
                reduced = {key: value for key, value in observed.items() if key != ref}
                assert not coverage_complete(candidate, list(observed), reduced), ref
                controls += 1
        missing = [key for key in candidate["required"] if not candidate["groups"][key]]
        unsigned = criterion(list(observed.values()), approved=False)
        assert unsigned == "PARTIAL"
        print(f"{ident} candidate_complete={complete} missing={missing} unsigned={unsigned} removal_controls={controls}")


if __name__ == "__main__":
    binary, gate_dir = (Path(arg).resolve() for arg in sys.argv[1:3])
    if len(sys.argv) == 3:
        strace = shutil.which("strace")
        assert strace is not None
        command = [
            "unshare", "--user", "--map-root-user", "--net", sys.executable, "-I", "-u",
            Path(__file__).resolve(), binary, gate_dir, os.readlink("/proc/self/ns/net"), strace,
        ]
        print(f"+ {shlex.join(map(str, command))}", flush=True)
        completed = subprocess.run(command, env=NETWORK["ENVIRONMENT"], timeout=120)
        print(f"namespace_replay_exit={completed.returncode}")
        completed.check_returncode()
        trial_coverage(gate_dir)
    else:
        NETWORK["inside"](binary, sys.argv[3], sys.argv[4])
        dependency_boundary(binary, sys.argv[4])
