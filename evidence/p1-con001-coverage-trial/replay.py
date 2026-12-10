"""Test candidate CON-001-01 evidence grouping without modifying the gate."""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from approval import criterion
from atomic_gate import coverage_complete


def load(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def main(binary):
    index = load("evidence/p1-review-handoff/review-ready-index.json")
    ready = {row["id"]: row for row in index["evidence_ready"]}
    policy = next(row for row in load("conformance/COVERAGE_POLICY.json")
                  if row["id"] == "CON-001-01")
    bound = next(row["cases"] for row in load("conformance/CRITERION_LINKS.json")
                 if row["id"] == "CON-001-01")
    observed = {
        key: value
        for row_id in ("NFR-018-R1-A", "NFR-018-R1-B")
        for key, value in ready[row_id]["observed_references"].items()
    }
    if set(observed) != set(bound) or coverage_complete(policy, bound, observed):
        raise SystemExit("Unexpected bound CON-001-01 state")

    for package in ("p1-con001-thread-observation", "p1-con001-boundary"):
        subprocess.run(
            [sys.executable, ROOT / "evidence" / package / "replay.py", binary],
            check=True, timeout=90,
        )
    modes = ("run", "run-mir")
    groups = {
        "positive": [f"candidate:sequential-trace:{mode}" for mode in modes],
        "negative": list(policy["groups"]["negative"]),
        "boundary": [f"candidate:{case}:{mode}"
                     for case in ("worker-relay", "message-relay") for mode in modes],
    }
    candidate = dict(policy, groups=groups)
    for group in ("positive", "boundary"):
        observed.update(dict.fromkeys(groups[group], "PASS"))
    refs = [ref for group in groups.values() for ref in group]
    if not coverage_complete(candidate, refs, observed):
        raise SystemExit("Candidate grouping is incomplete")

    for group, members in groups.items():
        for ref in members:
            partial = dict(observed)
            del partial[ref]
            if coverage_complete(candidate, refs, partial):
                raise SystemExit(f"Omitting {ref} unexpectedly preserved completeness ({group})")

    state = criterion(list(observed.values()), approved=False)
    if state != "PARTIAL":
        raise SystemExit(f"Unexpected unsigned criterion state: {state}")
    print(json.dumps({
        "binding": index["replay_packet_binding"], "criterion": policy["id"],
        "groups": groups, "candidate_grouping_complete": True,
        "single_observation_removal_controls": len(refs), "unsigned_state": state,
    }, indent=2))


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
