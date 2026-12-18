"""Trial FR-018-A coverage at UTF-8 byte-width boundaries."""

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


def refs(prefix, case):
    return [f"{prefix}:{case}:{mode}" for mode in MODES]


def main(binary, gate_dir):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}")
    gate = evaluate(gate_dir)
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    print(f"gate_binding={gate['binding']} gate_exit={gate['exit_code']}")
    registered = unique(load(CONFORMANCE / "differential.json"))["frc_utf8"]
    original = registered["source"].encode("utf-8")
    assert registered["stdout"] == "2\n" and original.count(b"\xc3\xa9") == 1
    start = original.index(b"\xc3\xa9")
    invalid = original.replace(b"\xc3\xa9", b"\xc3a")

    scalars = (0x007F, 0x0080, 0x07FF, 0x0800, 0xFFFF, 0x10000, 0x10FFFF)
    width_source = ("fn main(){" + ";".join(f'print(byte_length("{chr(value)}"))' for value in scalars) + "}")
    cases = {
        "registered-e-acute": (original, (0, b"2\n", b"")),
        "same-literal-invalid-continuation": (
            invalid, (1, b"", f"<source>:{start}..{start + 1}: LEX001: invalid UTF-8\n".encode()),
        ),
        "width-transition": (width_source.encode("utf-8"), (0, b"1\n2\n2\n3\n3\n4\n4\n", b"")),
    }
    with TemporaryDirectory(prefix="p1-fr018-utf8-") as directory:
        path = Path(directory) / "case.aipp"
        for name, (source, expected) in cases.items():
            path.write_bytes(source + b"\n")
            for mode in MODES:
                command = [binary, mode, path]
                result = subprocess.run(command, capture_output=True, timeout=15)
                actual = result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>")
                print(f"+ {shlex.join(map(str, command))} [{name}]")
                print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}")
                assert actual == expected, (name, mode, expected, actual)

    policy = unique(load(CONFORMANCE / "COVERAGE_POLICY.json"))["FR-018-A"]
    observed = dict(gate["criteria_details"]["FR-018-A"]["test_results"])
    assert observed == dict.fromkeys(refs("differential", "frc_utf8"), "PASS")
    assert not coverage_complete(policy, list(observed), observed)
    groups = dict(policy["groups"], negative=refs("trial", "same-literal-invalid-continuation"),
                  boundary=refs("trial", "width-transition"))
    observed.update(dict.fromkeys(groups["negative"] + groups["boundary"], "PASS"))
    candidate = dict(policy, groups=groups)
    assert coverage_complete(candidate, list(observed), observed)
    for ref in observed:
        remaining = {key: value for key, value in observed.items() if key != ref}
        assert not coverage_complete(candidate, list(observed), remaining), ref
    unsigned = criterion(list(observed.values()), approved=False)
    assert unsigned == "PARTIAL"
    print(f"FR-018-A candidate_complete=true unsigned={unsigned} removal_controls={len(observed)}")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
