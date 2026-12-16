"""Create and verify a source-bound P1 ADR review input."""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
SRS = "conformance/baseline/REQ_v1.0.0-rc.1.md"
PROPOSALS = "docs/P1_REVIEW_PACKET.md"
INDEX = "evidence/p1-adr-decision-inputs/README.md"
IDS = tuple(f"ADR-{number:03}" for number in range(1, 13))
DECISION_FIELDS = ("disposition", "profile_scope", "rationale", "alternatives", "risk_owner", "reviewer")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


def pin(path):
    return {"path": path, "sha256": hashlib.sha256((ROOT / path).read_bytes()).hexdigest()}


def table(path, columns):
    results = {}
    for line in read(path).splitlines():
        if not re.match(r"^\| ADR-\d{3} \|", line):
            continue
        key, *fields = (cell.strip() for cell in line.strip("|").split("|"))
        require(key not in results and len(fields) == columns and all(fields), f"invalid ADR row: {key}")
        results[key] = fields
    require(set(results) == set(IDS), f"ADR inventory differs in {path}")
    return results


def reference(raw):
    relative, _, fragment = raw.partition("#")
    path = ((ROOT / INDEX).parent / relative).resolve()
    require(path.is_relative_to(ROOT) and path.is_file(), f"invalid evidence path: {raw}")
    entry = pin(path.relative_to(ROOT).as_posix())
    if fragment:
        entry["fragment"] = fragment
    return entry


def packet():
    srs = read(SRS)
    require("ADR-001–012 require individual accept/reject/defer records" in srs,
            "SRS individual decision requirement missing")
    proposals = table(PROPOSALS, 3)
    index = table(INDEX, 2)
    rows = []
    for key in IDS:
        rationale, alternatives, role = proposals[key]
        links, question = index[key]
        evidence = [reference(link) for link in re.findall(r"\]\(([^)]+)\)", links)]
        require(evidence, f"missing proposal evidence: {key}")
        rows.append({
            "id": key,
            "proposal": {"rationale": rationale, "alternatives": alternatives, "risk_role": role,
                         "question": question, "evidence": evidence},
            "decision": dict.fromkeys(DECISION_FIELDS),
        })
    return {"kind": "P1_ADR_REVIEW_INPUT", "inputs": [pin(path) for path in (SRS, PROPOSALS, INDEX)],
            "records": rows}


def verify(candidate, expected):
    require(isinstance(candidate, dict) and candidate.keys() == expected.keys(), "invalid packet fields")
    require(candidate["kind"] == expected["kind"] and candidate["inputs"] == expected["inputs"],
            "packet provenance differs")
    rows = candidate["records"]
    require(isinstance(rows, list) and all(isinstance(row, dict) for row in rows), "invalid ADR records")
    by_id = {row.get("id"): row for row in rows}
    require(len(rows) == len(by_id) and set(by_id) == set(IDS), "missing, duplicate or unknown ADR")
    filled = 0
    for original in expected["records"]:
        key = original["id"]
        row = by_id[key]
        require(row.keys() == original.keys() and row["proposal"] == original["proposal"],
                f"proposal evidence differs: {key}")
        decision = row["decision"]
        require(isinstance(decision, dict) and decision.keys() == original["decision"].keys(),
                f"invalid decision fields: {key}")
        if all(value is None for value in decision.values()):
            continue
        require(decision["disposition"] in ("ACCEPT", "REJECT", "DEFER"), f"invalid disposition: {key}")
        require(all(isinstance(value, str) and value.strip() for value in decision.values()),
                f"incomplete decision: {key}")
        filled += 1
    return {"records": len(rows), "filled_decision_records": filled, "pending_records": len(rows) - filled,
            "approval_authority": "NONE"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify", type=Path, help="check a prepared packet against the checkout")
    args = parser.parse_args()
    try:
        expected = packet()
        content = expected if args.verify is None else verify(
            json.loads(args.verify.read_text(encoding="utf-8")), expected,
        )
        print(json.dumps(content, ensure_ascii=False, indent=2))
    except (OSError, ValueError, TypeError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
