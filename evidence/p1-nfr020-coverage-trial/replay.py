"""Trial dependency-integrity coverage against the recorded gate and offline trace."""

import hashlib
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
OFFLINE = ROOT / "evidence/p1-locked-dependency-offline"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def verified_observations():
    manifest = dict(reversed(line.split("  ", 1)) for line in (OFFLINE / "SHA256SUMS").read_text().splitlines())
    for name, sha256 in manifest.items():
        assert hashlib.sha256((OFFLINE / name).read_bytes()).hexdigest() == sha256
    lines = (OFFLINE / "verification.log").read_text().splitlines()
    expected = {
        "correct": ("exit=0 stdout=b'project semantic OK\\n' stderr=b''", 1),
        "missing": ("exit=1 stdout=b'' stderr=b\"TBC001: [Errno 2] No such file or directory: 'util.aipp'\\n\"", 0),
        "modified": ("exit=1 stdout=b'' stderr=b'TBC001: dependency hash mismatch: util.aipp\\n'", 0),
        "restored": ("exit=0 stdout=b'project semantic OK\\n' stderr=b''", 1),
    }
    seen = set()
    for index, line in enumerate(lines):
        if not line.startswith("case="):
            continue
        name = line.split()[0].removeprefix("case=")
        outcome, execs = expected[name]
        assert name not in seen and lines[index - 2] == outcome
        assert line.split()[1] == f"compiler_execs={execs}" and line.endswith("external_network_calls=0")
        seen.add(name)
    assert seen == expected.keys() and lines[-1] == "verification_exit=0"
    print(f"offline_cases_verified={len(seen)} manifest_entries_verified={len(manifest)}")
    return seen


def main(gate_dir):
    cases = verified_observations()
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"base_binding={gate['binding']} gate={gate['gate']} exit={gate['exit_code']}")
    policies = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))
    registry = unique(load(CONFORMANCE / "CRS_CASES.json"))
    assert registry["correct"]["criterion"] == "NFR-020-A"
    assert registry["tamper"]["criterion"] == "NFR-020-B"
    assert registry["missing"]["criterion"] == "AIR-005-B"

    additions = {
        "NFR-020-A": {"negative": ["modified"], "boundary": ["modified", "restored"]},
        "NFR-020-B": {"positive": ["restored"], "boundary": ["modified", "restored"]},
    }
    for ident, proposed in additions.items():
        policy = policies[ident]
        observed = dict(gate["criteria_details"][ident]["test_results"])
        bound = "crs:correct" if ident.endswith("-A") else "crs:tamper"
        assert observed == {bound: "PASS"}
        assert not coverage_complete(policy, list(observed), observed)
        groups = dict(policy["groups"])
        for name, members in proposed.items():
            assert not groups[name] and set(members) <= cases
            groups[name] = [f"trial:{ident}:{case}" for case in members]
            observed.update(dict.fromkeys(groups[name], "PASS"))
        candidate = dict(policy, groups=groups)
        assert coverage_complete(candidate, list(observed), observed)
        for ref in observed:
            reduced = {key: value for key, value in observed.items() if key != ref}
            assert not coverage_complete(candidate, list(observed), reduced)
        unsigned = criterion(list(observed.values()), approved=False)
        assert unsigned == "PARTIAL"
        print(f"{ident} local_groups_complete=true unsigned={unsigned} removal_controls={len(observed)} groups={groups}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
