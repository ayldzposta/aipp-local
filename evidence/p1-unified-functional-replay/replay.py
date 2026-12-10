"""Replay the immutable .119 producer and run P1 candidate cases with its binary."""
from collections import Counter
from hashlib import sha256
from importlib.util import module_from_spec, spec_from_file_location
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import os
import shutil
import subprocess
import sys
import time

ROOT = Path.cwd()
EVIDENCE = ROOT / "evidence/p1-unified-functional-replay"
PROPOSAL = ROOT / "evidence/p1-api-fixture-proposal"
GATE = EVIDENCE / "legacy-producer"
sys.path.insert(0, str(ROOT / "conformance"))
from source_inventory import source_hashes


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text())


def run_legacy(temporary, captured):
    commands = ["bash", "verify.sh", "--out", str(GATE)]
    environment = {**os.environ, "TMPDIR": str(temporary)}
    print("$", " ".join(commands), flush=True)
    with (EVIDENCE / "legacy-producer.log").open("w") as output:
        with subprocess.Popen(
            commands, cwd=ROOT, env=environment, stdout=output, stderr=subprocess.STDOUT,
        ) as producer:
            while producer.poll() is None:
                if (GATE / "source-results.json").is_file() and not captured.exists():
                    binaries = list(temporary.glob("aiplus-rc-build-*/release/aiplus"))
                    if len(binaries) == 1 and binaries[0].is_file():
                        try:
                            with binaries[0].open("rb") as source, captured.open("xb") as snapshot:
                                shutil.copyfileobj(source, snapshot)
                            captured.chmod(0o700)
                        except FileNotFoundError:
                            pass
                time.sleep(0.1)
            return producer.returncode


def run_candidates(captured, proposal, folder):
    spec = spec_from_file_location("p1_proposal", PROPOSAL / "replay.py")
    module = module_from_spec(spec)
    spec.loader.exec_module(module)
    module.BINARY = captured
    outcomes = []
    for fixture in proposal["proposed_differential_cases"]:
        observations = module.run_case(fixture, folder)
        for mode, result in observations.items():
            outcomes.append(dict(id=f"{fixture['id']}:{mode}", **result))
    return outcomes


def main():
    proposal = load(PROPOSAL / "fixture-proposal.json")
    before = source_hashes(ROOT)
    with TemporaryDirectory(prefix="aipp-p1-unified-") as temporary:
        scratch = Path(temporary)
        captured = scratch / "producer-release-aiplus"
        status = run_legacy(scratch, captured)
        print(f"LEGACY_PRODUCER_EXIT_CODE={status}", flush=True)
        assert status == 1, (EVIDENCE / "legacy-producer.log").read_text()
        legacy = load(GATE / "report.json")
        source = load(GATE / "source-results.json")
        assert legacy["gate"] == "APPROVAL BLOCKED"
        assert before == legacy["source_sha256"] == source_hashes(ROOT) and len(before) == 852
        assert captured.is_file() and captured.stat().st_size > 0, "producer binary snapshot missing"
        binary_sha256 = digest(captured)
        assert binary_sha256 == legacy["binary_sha256"] == source["binary_sha256"]
        assert legacy["platform"] == source["platform"]
        assert all(row["status"] == "PASS" for row in source["results"])
        expected_legacy_ids = load(ROOT / "conformance/CTR_LOCAL_ACCEPTANCE_2972565.json")["functional_ids"]
        legacy_rows = legacy["results"]
        assert len(legacy_rows) == 298 and all(row["status"] == "PASS" for row in legacy_rows)
        assert Counter(row["id"] for row in legacy_rows) == Counter(expected_legacy_ids)

        candidates = run_candidates(captured, proposal, scratch)
        candidate_ids = [f"{case['id']}:{mode}" for case in proposal["proposed_differential_cases"]
                         for mode in ("run", "run-mir")]
        assert len(candidates) == 24 and not set(candidate_ids) & set(expected_legacy_ids)
        assert Counter(row["id"] for row in candidates) == Counter(candidate_ids)
        assert all(row["status"] == "PASS" for row in candidates)
        assert digest(captured) == binary_sha256 and source_hashes(ROOT) == before
        assert len({row["id"] for row in legacy_rows + candidates}) == 322
        result = dict(
            status="ASSESSMENT_CANDIDATE",
            production_approval=legacy["gate"],
            legacy_producer_exit_code=status,
            binary_sha256=binary_sha256,
            legacy_functional_checks=len(legacy_rows),
            source_check_count=len(source["results"]),
            additional_api_checks=len(candidates),
            observed_distinct_functional_ids=322,
            legacy_report_sha256=digest(GATE / "report.json"),
            source_report_sha256=digest(GATE / "source-results.json"),
            observations=candidates,
        )
        (EVIDENCE / "candidate-observations.json").write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n")
    print(f"Common release binary SHA-256: {binary_sha256}")
    print("298 historical producer results and 24 additional API outcomes passed on one binary.")
    print("The legacy producer report retains its APPROVAL BLOCKED decision.")
    print("P1_UNIFIED_FUNCTIONAL_REPLAY_EXIT_CODE=0")


if __name__ == "__main__":
    main()
