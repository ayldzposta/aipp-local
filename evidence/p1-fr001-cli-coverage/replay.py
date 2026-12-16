"""Check FR-001 syntax, execution and candidate coverage on one CLI."""

import hashlib
import json
import re
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from approval import criterion
from atomic_gate import coverage_complete, unique


def invoke(cli, mode, path):
    command = [cli, mode, path]
    result = subprocess.run(command, capture_output=True, timeout=15)
    stderr = result.stderr.replace(bytes(path), b"<source>")
    print(f"+ {shlex.join(map(str, command))}", flush=True)
    print(f"exit={result.returncode} stdout={result.stdout!r} stderr={stderr!r}", flush=True)
    return result.returncode, result.stdout, stderr


def replay(cli, directory):
    trees = []
    end_positions = []
    for ending, newline in (("lf", b"\n"), ("crlf", b"\r\n")):
        prefix = newline.join((b"fn main(){", b"print(3)", b""))
        source = directory / f"no-final-newline-{ending}.aipp"
        source.write_bytes(prefix + b"}")
        for mode, output in (("syntax", b"syntax OK\n"), ("run", b"3\n"), ("run-mir", b"3\n")):
            assert invoke(cli, mode, source) == (0, output, b"")
        exit_code, ast, stderr = invoke(cli, "ast", source)
        assert exit_code == 0 and not stderr
        spans = re.findall(rb"(?m)^\s+end: (\d+),$", ast)
        assert spans
        end_positions.append(max(map(int, spans)))
        trees.append(re.sub(rb"(?m)^(\s+(?:start|end): )\d+,$", rb"\g<1>0,", ast))
        malformed = directory / f"missing-brace-{ending}.aipp"
        malformed.write_bytes(prefix)
        expected_stderr = (
            f"<source>:{len(prefix)}..{len(prefix)}: PAR001: expected statement separator\n"
        ).encode("ascii")
        for mode in ("syntax", "check", "run", "run-mir"):
            assert invoke(cli, mode, malformed) == (1, b"", expected_stderr)
    assert end_positions == [21, 23] and trees[0] == trees[1]
    print(f"ast_normalized_equal=true original_end_positions={end_positions}")

    invalid_type = directory / "well-formed-type-error.aipp"
    invalid_type.write_bytes(b'fn main(){let x:Int="a";print(x)}')
    assert invoke(cli, "syntax", invalid_type) == (0, b"syntax OK\n", b"")
    for mode in ("check", "run", "run-mir"):
        assert invoke(cli, mode, invalid_type) == (
            1, b"", b"<source>:20..23: SEM003: type mismatch\n",
        )


def check_candidate(evidence_zip):
    from zipfile import ZipFile

    with ZipFile(evidence_zip) as archive:
        gate = json.loads(archive.read("aiplus-evidence-29725119/REQUIREMENT_STATUS.json"))
    policies = unique(json.loads((ROOT / "conformance/COVERAGE_POLICY.json").read_text()))
    bound = gate["criteria_details"]["FR-001-A"]["test_results"]
    assert all(state == "PASS" for state in bound.values())
    policy = policies["FR-001-A"]
    assert not coverage_complete(policy, list(bound), bound)
    assert gate["criteria_details"]["FR-001-B"]["evidence_ready"]

    groups = {**policy["groups"], "boundary": ["trial:lf-eof", "trial:crlf-eof"]}
    alternative = dict(
        policy, required=["positive", "boundary"], groups=groups,
        applicability={**policy["applicability"], "negative": {
            "status": "NOT APPLICABLE",
            "reason": "Hypothetical split; FR-001-B owns parser rejection",
        }},
    )
    observed = {**bound, **dict.fromkeys(groups["boundary"], "PASS")}
    refs = list(observed)
    assert coverage_complete(alternative, refs, observed)
    for key in groups["boundary"]:
        assert not coverage_complete(alternative, refs, {k: v for k, v in observed.items() if k != key})
    assert criterion(list(observed.values()), approved=False) == "PARTIAL"
    print("FR-001-A bound_complete=false candidate_complete=true candidate_unsigned=PARTIAL")
    print("candidate depends on approval of negative group exclusion and both boundary observations")


if __name__ == "__main__":
    binary, archive = (Path(arg).resolve() for arg in sys.argv[1:])
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}", flush=True)
    with TemporaryDirectory(prefix="p1-fr001-cli-") as folder:
        replay(binary, Path(folder))
    check_candidate(archive)
