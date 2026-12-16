"""Check SCOPE-CON evidence and the gate's conditional applicability boundary."""

import hashlib
import json
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from approval import aggregate, criterion
from atomic_gate import blocker_ready, coverage_complete, evaluate, unique


MODES = ("run", "run-mir")
PROVIDER = "CON-001-02"


def read_index(name):
    return unique(json.loads((ROOT / "conformance" / f"{name}.json").read_text()))


def replay_direct_refusals(binary):
    cases = read_index("differential")
    with TemporaryDirectory(prefix="p1-direct-con001-") as folder:
        for name in ("frc_worker", "frc_message"):
            case = cases[name]
            path = Path(folder) / f"{name}.aipp"
            path.write_text(case["source"] + "\n", encoding="ascii")
            source_span = f"10..{len(case['source']) - 1}"
            expected = (
                case["exit"], case["stdout"].encode(),
                f"<source>:{source_span}: {case['diagnostic']}: unknown function\n".encode(),
            )
            for mode in MODES:
                command = [binary, mode, path]
                print("+", shlex.join(map(str, command)), flush=True)
                result = subprocess.run(command, capture_output=True, timeout=15)
                actual = (result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>"))
                print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}", flush=True)
                assert actual == expected, (name, mode, expected, actual)


def check_gate(evidence):
    gate = evaluate(evidence)
    assert gate["exit_code"] == 2 and gate["evidence_integrity_checked"]
    assert gate["evidence_ready_count"] == 11
    assert not any(row["review_approved"] for row in gate["criteria_details"].values())
    assert gate["criteria_status"]["CON-001-01"] == "PARTIAL"
    assert gate["criteria_status"][PROVIDER] == "NOT RUN"
    assert gate["criteria_status"]["AIR-005-A"] == "NOT RUN"
    rows = unique(gate["results"])
    for key in ("NFR-018-R1-A", "NFR-018-R1-B"):
        assert rows[key]["scope"] == "R1_CANDIDATE" and rows[key]["status"] == "PARTIAL"
        assert gate["criteria_details"][key]["evidence_ready"]
    for key in ("NFR-018-A", "NFR-018-B"):
        assert rows[key]["scope"] == "R8_CANDIDATE" and rows[key]["status"] == "SCOPE REVIEW"
    blocker = unique(gate["blockers"])["SCOPE-CON"]
    assert blocker["evaluated_status"] == "OPEN"
    print(f"binding={gate['binding']} atomic_exit=2 ready=11 approved=0 SCOPE-CON=OPEN")
    print("NFR-018-R1-A/B=PARTIAL; NFR-018-A/B=R8_CANDIDATE; CON-001-02 and AIR-005-A=NOT RUN")

    policy = read_index("COVERAGE_POLICY")[PROVIDER]
    assert gate["criteria_details"][PROVIDER]["test_results"] == {}
    assert not coverage_complete(policy, [], {})
    trial = dict(policy, required=[], applicability={
        group: {"status": "NOT APPLICABLE", "reason": "Hypothetical whole-criterion exclusion"}
        for group in policy["groups"]
    })
    try:
        coverage_complete(trial, [], {})
    except ValueError as error:
        assert str(error) == "coverage policy incomplete"
        print(f"whole_criterion_exclusion_control={error}")
    else:
        raise AssertionError("whole-criterion exclusion unexpectedly accepted")

    no_observations = criterion([], approved=True)
    assert no_observations == "NOT RUN"
    assert aggregate(["PASS", "PASS", no_observations]) == "PARTIAL"
    blocker_policy = read_index("BLOCKER_EVIDENCE")["SCOPE-CON"]
    assert blocker_policy["complete"] is False
    assert not blocker_ready(blocker_policy, dict.fromkeys(blocker_policy["requirements"], "PASS"))
    print("hypothetical controls: approval without observations=NOT RUN; "
          "parent with two other PASS states=PARTIAL; incomplete blocker policy rejects PASS inputs")


def main(binary, gate_folder):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}", flush=True)
    replay_direct_refusals(binary)
    for package in ("p1-con001-coverage-trial", "p1-provider-applicability"):
        command = [sys.executable, "-u", ROOT / "evidence" / package / "replay.py", binary]
        print("+", shlex.join(map(str, command)), flush=True)
        result = subprocess.run(command, timeout=120)
        print(f"{package}_exit={result.returncode}", flush=True)
        result.check_returncode()
    check_gate(gate_folder)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
