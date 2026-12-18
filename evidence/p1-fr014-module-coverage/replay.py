"""Compare module resolution at the project root boundary and trial coverage."""

import hashlib
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
CONFORMANCE = ROOT / "conformance"
sys.path.insert(0, str(CONFORMANCE))

from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


MODES = ("check-project", "run-project", "run-project-mir")
ENTRY = b"import pkg.util\nfn main(){print(util.answer())}\n"
MODULE = b"fn answer()->Int{return 42}\n"


def replay(binary):
    cases = {
        "regular": b"",
        "in-root-link": b"",
        "out-of-root-link": b"0..0: MOD002: module outside project or not a file\n",
        "missing-export": b"0..0: MOD006: unknown module export\n",
    }
    with TemporaryDirectory(prefix="p1-fr014-coverage-") as directory:
        scratch = Path(directory)
        outside = scratch / "outside.aipp"
        outside.write_bytes(MODULE)
        for name, diagnostic in cases.items():
            project = scratch / name
            entry = project / "main.aipp"
            module = project / "pkg/util.aipp"
            module.parent.mkdir(parents=True)
            entry.write_bytes(ENTRY)
            if name == "in-root-link":
                inside = project / "inside.aipp"
                inside.write_bytes(MODULE)
                module.symlink_to(inside)
            elif name == "out-of-root-link":
                module.symlink_to(outside)
            elif name == "missing-export":
                module.write_bytes(b"fn different()->Int{return 42}\n")
            else:
                module.write_bytes(MODULE)
            for mode in MODES:
                command = [binary, mode, entry]
                result = subprocess.run(command, capture_output=True, timeout=15)
                actual = result.returncode, result.stdout, result.stderr
                expected = (1, b"", diagnostic) if diagnostic else (
                    0, b"project semantic OK\n" if mode == "check-project" else b"42\n", b""
                )
                print(f"+ {shlex.join(map(str, command))} [{name}]")
                print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                assert actual == expected, (name, mode, expected, actual)


def refs(*cases):
    return [f"trial:{name}:{mode}" for name in cases for mode in MODES]


def main(binary, gate_dir):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    replay(binary)

    policies = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))
    for ident, bound, additions in (
        ("FR-014-A", "runtime:fac_modules_linked_execution",
         {"negative": refs("missing-export"), "boundary": refs("in-root-link")}),
        ("FR-014-B", "runtime:fac_modules_escape",
         {"positive": refs("regular"), "boundary": refs("in-root-link", "out-of-root-link")}),
    ):
        policy = policies[ident]
        observed = dict(gate["criteria_details"][ident]["test_results"])
        assert observed == {bound: "PASS"}
        assert not coverage_complete(policy, list(observed), observed)
        assert all(not policy["groups"][group] for group in additions)
        candidate = dict(policy, groups=policy["groups"] | additions)
        observed.update(dict.fromkeys((ref for cases in additions.values() for ref in cases), "PASS"))
        assert coverage_complete(candidate, list(observed), observed)
        for ref in observed:
            remaining = {key: value for key, value in observed.items() if key != ref}
            assert not coverage_complete(candidate, list(observed), remaining), ref
        unsigned = criterion(list(observed.values()), approved=False)
        assert unsigned == "PARTIAL"
        print(f"{ident} candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
