"""Evaluate proposed FR-035 fixture links using the current coverage function."""

import json
import runpy
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from approval import criterion
from atomic_gate import coverage_complete

GATE_PACKET = ROOT / "evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119"
MODES = ("run", "run-mir")


def read_index(name):
    path = ROOT / "conformance" / f"{name}.json"
    return {row["id"]: row for row in json.loads(path.read_text())}


def main(binary):
    nested_path = ROOT / "evidence/p1-fr035-nested-cleanup/replay.py"
    cases = {name: (source, output, span) for name, source, output, span
             in runpy.run_path(str(nested_path))["CASES"]}
    cases["return-in-defer"] = (
        "fn f()->Int{defer{print(1);return 9};return 5}\nfn main(){print(f())}", b"", "27..35"
    )
    proposals = {
        "FR-035-A": {"boundary": "return", "negative": "return-in-defer"},
        "FR-035-B": {"boundary": "panic"},
    }
    policies = read_index("COVERAGE_POLICY")
    links = read_index("CRITERION_LINKS")
    gate = json.loads((GATE_PACKET / "REQUIREMENT_STATUS.json").read_text())
    with TemporaryDirectory(prefix="p1-fr035-coverage-") as folder:
        for ident, proposal in proposals.items():
            policy = policies[ident]
            bound = links[ident]["cases"]
            recorded = gate["criteria_details"][ident]["test_results"]
            assert set(recorded) == set(bound) and set(recorded.values()) == {"PASS"}
            assert not coverage_complete(policy, bound, recorded)
            groups = dict(policy["groups"])
            observations = dict(recorded)
            for group, name in proposal.items():
                assert not groups[group], (ident, group)
                source, output, span = cases[name]
                path = Path(folder) / f"{name}.aipp"
                path.write_text(source + "\n", encoding="ascii")
                error = "SEM006: return inside defer" if name == "return-in-defer" else "RUN006: explicit panic"
                expected_stderr = f"<source>:{span}: {error}\n".encode() if span else b""
                assert group != "negative" or span
                groups[group] = [f"candidate:{name}:{mode}" for mode in MODES]
                for mode, ref in zip(MODES, groups[group]):
                    result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                    stderr = result.stderr.replace(str(path).encode(), b"<source>")
                    actual = (result.returncode, result.stdout, stderr)
                    assert actual == (int(bool(span)), output, expected_stderr), (ref, actual)
                    observations[ref] = "PASS"
                    print(f"{ident} {group} {ref} exit={actual[0]} stdout={actual[1]!r} stderr={stderr!r}")
            candidate = dict(policy, groups=groups)
            refs = list(observations)
            assert coverage_complete(candidate, refs, observations)
            for group in proposal:
                for ref in groups[group]:
                    incomplete = dict(observations)
                    del incomplete[ref]
                    assert not coverage_complete(candidate, refs, incomplete), ref
            state = criterion(list(observations.values()), approved=False)
            assert state == "PARTIAL"
            print(f"{ident}: bound_complete=false trial_complete=true unsigned={state}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
