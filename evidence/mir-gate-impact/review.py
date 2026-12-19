"""Check the measured scope and map affected partial references without promotion."""
import hashlib
import json
from pathlib import Path
import re
import sys
import subprocess
import zipfile

ROOT = Path(__file__).resolve().parents[2]
P1 = ROOT / "evidence/p1-full-gate.fMvNkx7g/aiplus-evidence-29725119"
MIR = "src/mir.rs"


def read(p):
    return json.loads(p.read_text())


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def review(out):
    before = read(out / "results/parent.json")
    after = read(out / "results/candidate.json")
    assert after["conformance/vih.py"]["gate_line"] == 43
    assert len(before) == 58 and before.keys() == after.keys()
    assert all(not x["exit"] for x in before.values())
    passing = {name for name, row in after.items() if not row["exit"]}
    assert passing == {"formal/fnr_audit.py", "conformance/ecr4_assessment.py"}
    for name, row in after.items():
        if name not in passing:
            assert row["exit"] == 1 and row["stderr"].strip().endswith(" src/mir.rs")
    shared = sum('ecr5_assessment.py", line 40,' in row["stderr"] for row in after.values())
    assert shared == 29
    print("historical checks parent=58/58 candidate=2/58 MIR failures=56 shared ECR5 failures=29")
    prior = read(P1 / "gate/report.json")["source_sha256"][MIR]
    candidate = sha(ROOT / MIR)
    assert prior != candidate
    parent = subprocess.check_output(
        ["git", "--no-replace-objects", "show", "69c1ed0bf3ed2da537991595547f4d0a5b94d03a:" + MIR],
        cwd=ROOT)
    assert hashlib.sha256(parent).hexdigest() == prior
    current = (ROOT / MIR).read_bytes()
    # Compare the full files around the exact Lower::stmt edit.
    first, last = parent.splitlines(keepends=True), current.splitlines(keepends=True)
    assert first[:68] == last[:68] and first[69:] == last[70:]
    assert first[68].strip() == b"_=>return Err(unsupported())}Ok(())}"
    assert last[68].strip().startswith(b"//") and last[69].strip() == b"_=>{self.expr(n)?;}}Ok(())}"
    print("MIR outside Lower::stmt change identical, parent line 69 vs candidate lines 69-70")
    assert candidate == read(ROOT / "evidence/mir-expression-candidate/gate/report.json")["source_sha256"][MIR]
    archives = sorted((ROOT / "audit-history").glob("*.zip"))
    assert len(archives) == 55
    for path in archives:
        with zipfile.ZipFile(path) as archive:
            members = [s for s in archive.namelist() if s == "gate/report.json" or s.endswith("/gate/report.json")]
            assert len(members) == 1
            assert json.loads(archive.read(members[0]))["source_sha256"][MIR] == prior
    print("archives binding prior MIR", len(archives), prior)
    print("candidate MIR", candidate)
    for name in ("mcb", "ftc", "fts", "mcb_mio", "mcb_ecfr"):
        old = read(P1 / (name.replace("_", "-") + "-review.json"))
        new = read(out / "fresh" / (name + "-review.json"))
        assert old["sources"][MIR] == prior and new["sources"][MIR] == candidate
        assert all(sha(ROOT / k) == v for k, v in new["sources"].items())
        expected = dict(old, sources={**old["sources"], MIR: candidate})
        assert new == expected and new["production_approval"] == "BLOCKED"
        print(name, "only src/mir.rs digest changed", new["rows"], "rows")
    log = (out / "replay.log").read_text()
    assert log.splitlines()[-1] == "exit=0"
    suites = set(re.findall(r"Running (tests/\w+\.rs) ", log))
    assert len(suites) == 11
    assert sum(map(int, re.findall(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;", log))) == 85
    for witness in ("mcb", "mcb-mio", "mcb-ecfr", "ewr", "mit"):
        filename = witness + "-witness.tsv"
        digest = sha(P1 / filename)
        assert len(re.findall(r"^" + digest + r"  .*?/" + re.escape(filename) + "$", log, re.M)) == 2
    refs = read(ROOT / "conformance/FCR_2972585.json")["mappings"]
    refs += read(ROOT / "conformance/FCR2_29725103.json")
    assert len(refs) == len({r["theorem"] for r in refs}) == 43
    affected = []
    for row in refs:
        proof, source, test = row["references"]
        if source["path"] != MIR:
            continue
        assert row["status"] == "PARTIAL_MAPPING" and source["sha256"] == prior
        assert test["path"] in suites
        for ref in (proof, test):
            assert sha(ROOT / ref["path"]) == ref["sha256"]
            assert ref["anchor"] in (ROOT / ref["path"]).read_text()
        occurrences = current.count(source["anchor"].encode())
        assert parent.count(source["anchor"].encode()) == occurrences
        assert occurrences > 0
        affected.append((row["theorem"], source["anchor"], occurrences, test["path"]))
    assert len(affected) == 24
    assert sum(r[2] > 1 for r in affected) == 16
    print("nonunique anchor references=16")
    print("affected partial references", len(affected), "of", len(refs))
    print("theorem\tanchor\toccurrences\ttest")
    for item in affected:
        print(*item, sep="\t")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertions required")
    review(Path(sys.argv[1]))
