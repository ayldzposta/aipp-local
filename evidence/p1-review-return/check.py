"""Report outstanding first-batch roles after the existing intake verifies signatures."""

import argparse
import csv
import io
import json
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


EVIDENCE = Path(__file__).resolve().parents[1]
TARGETS = EVIDENCE / "p1-first-review-batch/targets.csv"
BATCH_CHECK = EVIDENCE / "p1-review-batch-check/check.py"
INTAKE = EVIDENCE / "p1-archive-review-intake/check.py"


def call(checker, flags, expected_exit):
    result = subprocess.run(
        [sys.executable, str(checker), *map(str, flags)],
        capture_output=True, text=True, timeout=140,
    )
    if result.returncode != expected_exit:
        raise ValueError(result.stderr.strip() or result.stdout.strip() or f"exit {result.returncode}")
    return json.loads(result.stdout)


def checked_batch(archive):
    target_bytes = TARGETS.read_bytes()
    with TemporaryDirectory(prefix="aipp-p1-first-review-targets-") as folder:
        snapshot = Path(folder) / "targets.csv"
        snapshot.write_bytes(target_bytes)
        batch = call(BATCH_CHECK, ["--archive", archive, "--targets", snapshot], 0)
    records = csv.DictReader(io.StringIO(target_bytes.decode("utf-8"), newline=""))
    return batch, {(row["target"], row["role"]) for row in records}


def read_pairs(data, expected, binding):
    records = json.loads(data)
    if not isinstance(records, list):
        raise ValueError("approvals must be a JSON array")
    pairs = set()
    for record in records:
        statement = record["statement"]
        pair = (statement["target"], statement["role"])
        if statement["binding"] != binding or pair not in expected:
            raise ValueError(f"statement outside the first batch: {pair}")
        if pair in pairs:
            raise ValueError(f"duplicate statement: {pair}")
        pairs.add(pair)
    return pairs


def verified_pairs(args, expected, binding):
    data = args.approvals.read_bytes()
    pairs = read_pairs(data, expected, binding)
    with TemporaryDirectory(prefix="aipp-p1-first-review-return-") as folder:
        copy = Path(folder) / "approvals.json"
        copy.write_bytes(data)
        gate = call(INTAKE, [
            "--archive", args.archive, "--registry", args.registry,
            "--registry-pin", args.registry_pin, "--approvals", copy,
        ], 2)
    if gate["evidence_binding"] != binding or gate["gate"] != "APPROVAL BLOCKED":
        raise ValueError("unexpected signed intake status")
    complete = {target.split(":", 1)[1] for target, _ in expected
                if all(pair in pairs for pair in expected if pair[0] == target)}
    if complete != set(gate["review_approved_criteria"]):
        raise ValueError("signed intake and completed criterion roles differ")
    return pairs, sorted(complete)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", type=Path, required=True)
    parser.add_argument("--preflight", action="store_true")
    parser.add_argument("--registry", type=Path)
    parser.add_argument("--registry-pin")
    parser.add_argument("--approvals", type=Path)
    args = parser.parse_args()
    inputs = (args.registry, args.registry_pin, args.approvals)
    if (args.preflight and any(inputs)) or (not args.preflight and not all(inputs)):
        parser.error("use --preflight or provide --registry, --registry-pin and --approvals")
    try:
        batch, expected = checked_batch(args.archive)
        pairs, complete = (set(), []) if args.preflight else verified_pairs(args, expected, batch["binding"])
        print(json.dumps({
            "binding": batch["binding"], "gate": batch["gate"],
            "expected_assignments": len(expected), "verified_statements": len(pairs),
            "completed_criteria": complete,
            "missing_assignments": [{"target": target, "role": role} for target, role in sorted(expected - pairs)],
        }, indent=2))
        return 0
    except (OSError, ValueError, KeyError, TypeError, subprocess.TimeoutExpired) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    sys.exit(main())
