"""Replay inference and mutable binding cases, then trial their coverage groups."""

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


MODES = ("run", "run-mir")
CASES = {
    "inferred-max": ("fn main(){let x=9223372036854775807;let y:Int=x;print(y)}", b"9223372036854775807\n", b""),
    "wrong-inferred-use": ("fn main(){let x=1;let y:Bool=x;print(y)}", b"", b"<source>:29..30: SEM003: type mismatch\n"),
    "local-shadow": ("fn main(){var x=1;if true{var x=3;x=4;print(x)};print(x)}", b"4\n1\n", b""),
    "outer-assignment": ("fn main(){var x=1;if true{x=2};print(x)}", b"2\n", b""),
    "wrong-assignment-type": ('fn main(){var x=1;x="bad";print(x)}', b"", b"<source>:20..25: SEM003: type mismatch\n"),
}


def refs(prefix, *cases):
    return [f"{prefix}:{name}:{mode}" for name in cases for mode in MODES]


def replay(binary, cases):
    with TemporaryDirectory(prefix="p1-binding-coverage-") as directory:
        file = Path(directory) / "case.aipp"
        for name, (source, output, diagnostic) in cases.items():
            file.write_text(source + "\n", encoding="ascii")
            for mode in MODES:
                command = [binary, mode, file]
                result = subprocess.run(command, capture_output=True, timeout=15)
                stderr = result.stderr.replace(bytes(file), b"<source>")
                print(f"+ {shlex.join(map(str, command))} [{name}]")
                print(f"exit={result.returncode} stdout={result.stdout!r} stderr={stderr!r}")
                assert (result.returncode, result.stdout, stderr) == (int(bool(diagnostic)), output, diagnostic)


def main(binary, gate_dir):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    registered = unique(load(CONFORMANCE / "differential.json"))
    baseline = {name: (registered[name]["source"], registered[name]["stdout"].encode(), b"")
                for name in ("frc_infer", "frc_mutable")}
    replay(binary, baseline | CASES)

    policies = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))
    for ident, bound, negative, boundary in (
        ("FR-003-A", "frc_infer", "wrong-inferred-use", ("inferred-max",)),
        ("FR-004-A", "frc_mutable", "wrong-assignment-type", ("local-shadow", "outer-assignment")),
    ):
        policy = policies[ident]
        observed = dict(gate["criteria_details"][ident]["test_results"])
        assert observed == dict.fromkeys(refs("differential", bound), "PASS")
        assert not coverage_complete(policy, list(observed), observed)
        groups = dict(policy["groups"], negative=refs("trial", negative), boundary=refs("trial", *boundary))
        observed.update(dict.fromkeys(groups["negative"] + groups["boundary"], "PASS"))
        candidate = dict(policy, groups=groups)
        assert coverage_complete(candidate, list(observed), observed)
        for ref in observed:
            remaining = {key: value for key, value in observed.items() if key != ref}
            assert not coverage_complete(candidate, list(observed), remaining), ref
        unsigned = criterion(list(observed.values()), approved=False)
        assert unsigned == "PARTIAL"
        print(f"{ident} candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
