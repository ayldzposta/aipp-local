"""Check FR-018-B rejection and byte spans without changing coverage policy."""

import hashlib
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

CONF = Path(__file__).resolve().parents[2] / "conformance"
sys.path.insert(0, str(CONF))
from approval import criterion
from atomic_gate import coverage_complete, evaluate, load, unique


def main(binary, gate_dir):
    print("binary_sha256", hashlib.sha256(binary.read_bytes()).hexdigest())
    gate = evaluate(gate_dir)
    print("binding", gate["binding"], "exit", gate["exit_code"])
    assert gate["evidence_integrity_checked"] and gate["exit_code"] == 2
    key = "FR-018-B"
    policy = unique(load(CONF / "COVERAGE_POLICY.json"))[key]
    observed = dict(gate["criteria_details"][key]["test_results"])
    print("bound", observed)
    assert policy["required"] == ["negative"]
    assert observed == {"source:frc_invalid_utf8": "PASS"}
    assert coverage_complete(policy, list(observed), observed)
    for missing in ({}, dict.fromkeys(observed, "FAIL")):
        assert not coverage_complete(policy, list(observed), missing)
    assert criterion(list(observed.values()), approved=False) == "PARTIAL"

    fixture = unique(load(CONF / "source_manifest.json"))["frc_invalid_utf8"]
    assert (fixture["requirement"], fixture["expected"], fixture["diagnostic"]) == (key, "reject", "LEX001")
    original = (CONF / fixture["path"]).read_bytes()
    assert original == b'fn main(){print("\xff")}'
    prefix, suffix = original.split(b"\xff")
    cases = {}
    for name, raw in {
        "registered": b"\xff", "isolated": b"\x80", "overlong": b"\xc0\x80",
        "surrogate": b"\xed\xa0\x80", "above-max": b"\xf4\x90\x80\x80",
        "bad-third": b"\xe1\x80A", "bad-fourth": b"\xf0\x90\x80A",
    }.items():
        width = {"bad-third": 2, "bad-fourth": 3}.get(name, 1)
        cases[name] = (prefix + raw + suffix, width)
    for width in range(1, 4):
        cases[f"eof-{width}"] = (prefix + b"\xf0\x90\x80"[:width], width)
    for scalar in (0x80, 0xD7FF, 0xE000, 0x10FFFF):
        cases[f"valid-{scalar:X}"] = (prefix + chr(scalar).encode() + suffix, 0)

    with TemporaryDirectory() as tmp:
        path = Path(tmp) / "source.aipp"
        for name, (source, width) in cases.items():
            path.write_bytes(source)
            if width:
                expected = (1, b"", f"<source>:17..{17 + width}: LEX001: invalid UTF-8\n".encode())
            else:
                expected = (0, source[len(prefix):-len(suffix)] + b"\n", b"")
            for mode in ("run", "run-mir"):
                result = subprocess.run([binary, mode, path], capture_output=True, timeout=15)
                actual = result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>")
                print(name, mode, actual)
                assert actual == expected, (name, mode, expected, actual)
    print("FR-018-B unsigned=PARTIAL controls=2 outcomes=", len(cases) * 2)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
