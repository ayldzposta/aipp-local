"""P1 protocol controls. Interval inputs are synthetic, builds are actual."""
from collections import Counter
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
import json
import subprocess
import sys

ROOT = Path.cwd()
EVIDENCE = ROOT / "evidence/p1-measurement-scope"
sys.path.insert(0, str(ROOT / "conformance"))
from atomic_gate import blocker_ready
from paired_gate import decision


def intervals():
    controls = [
        ("ab_tail_exceeds_limit", False, [[1, 2], [2, 4], [6, 8]], "FAIL", "PASS"),
        ("ab_tail_crosses_limit", False, [[1, 2], [2, 4], [4, 7]], "INCONCLUSIVE", "PASS"),
        ("ab_p95_exceeds_limit", False, [[1, 2], [6, 7], [2, 3]], "FAIL", "FAIL"),
        ("ab_all_inside_limit", False, [[1, 2], [3, 4], [4, 5]], "PASS", "PASS"),
        ("aa_tail_crosses_limit", True, [[-1, 1], [-1, 1], [1, 4]], "INCONCLUSIVE", "PASS"),
        ("aa_tail_outside_limit", True, [[-1, 1], [-1, 1], [4, 5]], "FAIL", "PASS"),
    ]
    result = []
    for label, aa, bounds, wanted_current, wanted_subset in controls:
        current = decision(bounds, aa)
        median_p95 = decision(bounds[:2], aa)
        assert (current, median_p95) == (wanted_current, wanted_subset)
        result.append(dict(
            case=label, calibration="A/A" if aa else "A/B", intervals_pct=dict(zip(("median","p95","p99"),bounds)),
            current_harness=current, median_p95_only_counterfactual=median_p95,
        ))
    return result


def build(target, label):
    assert not target.exists()
    command = ["cargo", "build", "--release", "--locked", "--offline", "--bin", "aiplus", "--target-dir", str(target)]
    run = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, timeout=180)
    (EVIDENCE / f"{label}.log").write_text("$ " + " ".join(command) + "\n" + run.stdout + run.stderr + f"EXIT_CODE={run.returncode}\n")
    assert run.returncode == 0
    binary = target / "release/aiplus"
    return dict(label=label, sha256=sha256(binary.read_bytes()).hexdigest(), size_bytes=binary.stat().st_size, exit_code=run.returncode)


def main():
    policy = next(r for r in json.loads((ROOT / "conformance/BLOCKER_EVIDENCE.json").read_text()) if r["id"] == "PERF")
    assert policy["requirements"] == []
    assert not blocker_ready({**policy, "complete": True}, {}), "empty blocker requirements accepted"
    with TemporaryDirectory(prefix="aipp-p1-build-repeat-") as temporary:
        base = Path(temporary)
        builds = [build(base / label, label) for label in ("clean-a", "clean-b")]
    equal = builds[0]["sha256"] == builds[1]["sha256"]
    data = dict(
        scope="P1 review only",
        rustc=subprocess.check_output(["rustc","-vV"],text=True),
        cargo=subprocess.check_output(["cargo","--version"],text=True).strip(),
        source_path=str(ROOT), builds=builds, byte_identical=equal,
        network_or_provider_observation="NOT RUN",
        performance_threshold_controls=intervals(),
        perf_blocker_required_ids=policy["requirements"],
        blocker_ready_with_empty_requirements=False,
    )
    (EVIDENCE / "observations.json").write_text(json.dumps(data,indent=2,ensure_ascii=False)+"\n")
    print("Two clean locked/offline builds:", builds, flush=True)
    print("Exact binary hash equality:", equal, flush=True)
    print("Six synthetic protocol controls:", Counter(row["current_harness"] for row in data["performance_threshold_controls"]))
    print("Empty PERF requirement registry rejected even with completion proposed.")
    print("P1_MEASUREMENT_SCOPE_EXIT_CODE=0")


if __name__ == "__main__":
    main()
