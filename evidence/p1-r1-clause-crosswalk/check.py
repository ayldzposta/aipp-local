"""Validate local R1 clause review links against the archived gate inventory."""

import argparse
import csv
import hashlib
import json
import re
import sys
from pathlib import Path
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
ARCHIVE_SHA256 = "eae82076a342587e0adf2b4ae1eca7905fb335b9609693a99005167c6994d212"
FIELDS = ["clause", "related_r1_rows", "profile_boundary_rows", "evidence"]
sys.path.insert(0, str(ROOT / "conformance"))

from atomic_gate import inventory, unique


def require(ok, message):
    if not ok:
        raise ValueError(message)


def read_gate(archive_path):
    require(hashlib.sha256(archive_path.read_bytes()).hexdigest() == ARCHIVE_SHA256,
            "unexpected Full Gate archive hash")
    with ZipFile(archive_path) as archive:
        return json.loads(archive.read("aiplus-evidence-29725119/REQUIREMENT_STATUS.json"))


def check(archive_path, mappings):
    gate = read_gate(archive_path)
    requirements = unique(gate["results"])
    registered = inventory()
    require(requirements.keys() == registered.keys(), "archive inventory differs from current sources")
    require(all(row["scope"] == registered[key]["scope"] for key, row in requirements.items()),
            "archive profile scope differs from current sources")
    require(gate["exit_code"] == 2, "unexpected archive approval state")
    review = (ROOT / "requirements/P1_SRS_CLAUSE_REVIEW.md").read_text(encoding="utf-8")
    clauses = set(re.findall(r"(?m)^\| ((?:SYN|TYP|ERR|MEM|EXE)-\d{3}) ", review))
    srs = (ROOT / "conformance/baseline/REQ_v1.0.0-rc.1.md").read_text(encoding="utf-8")
    definitions = set(re.findall(
        r"(?m)^(?:- )?\*\*((?:SYN|TYP|ERR|MEM|EXE)-\d{3}) (?:MUST|\(MUST\)):\*\*", srs,
    ))
    require(len(clauses) == 17 and clauses == definitions, "expected SRS clause inventory")
    parents = {row["parent"] for row in registered.values()}

    with mappings.open(newline="", encoding="utf-8") as stream:
        reader = csv.DictReader(stream)
        require(reader.fieldnames == FIELDS, "unexpected CSV columns")
        rows = list(reader)
    require(len(rows) == len(clauses) and {row["clause"] for row in rows} == clauses,
            "missing, duplicate or unknown clause")
    print(f"binding={gate['binding']} gate_exit=2")
    ready = set()
    reviewed_paths = set()
    for row in rows:
        key = row["clause"]
        links = row["related_r1_rows"].split()
        boundaries = row["profile_boundary_rows"].split()
        evidence = row["evidence"].split()
        require(links and evidence and len(set(links + boundaries)) == len(links + boundaries),
                f"missing or duplicate links: {key}")
        for target in links:
            require(requirements.get(target, {}).get("scope") == "R1_CANDIDATE",
                    f"non-R1 review link: {key} {target}")
            if gate["criteria_details"][target]["evidence_ready"]:
                ready.add(target)
        for target in boundaries:
            require(requirements.get(target, {}).get("scope") in ("R8_CANDIDATE", "FUTURE_PROPOSED"),
                    f"invalid future-profile boundary: {key} {target}")
        for package in evidence:
            require(re.fullmatch(r"p1-[a-z0-9-]+", package), f"invalid evidence package: {package}")
            path = ROOT / "evidence" / package / "README.md"
            require(path.is_file(), f"missing evidence package: {package}")
            reviewed_paths.add(path)
        outcomes = ", ".join(f"{target}={requirements[target]['status']}" for target in links)
        print(f"{key}: {outcomes}" + (f"; future scope={','.join(boundaries)}" if boundaries else ""))
    print(f"clauses={len(clauses)} direct_gate_parents={len(clauses & parents)} "
          f"linked_rows_evidence_ready={len(ready)} referenced_packages={len(reviewed_paths)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--archive", required=True, type=Path)
    parser.add_argument("--mappings", type=Path, default=HERE / "mappings.csv")
    args = parser.parse_args()
    try:
        check(args.archive, args.mappings)
    except (ValueError, OSError, KeyError) as error:
        parser.exit(1, f"{error}\n")


if __name__ == "__main__":
    main()
