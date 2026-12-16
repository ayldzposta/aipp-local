"""Replay Decimal range diagnostics and FR-032 coverage candidates."""

import hashlib
import json
import shlex
import subprocess
import sys
from pathlib import Path
from tempfile import TemporaryDirectory


ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from approval import criterion
from atomic_gate import coverage_complete, unique


MODES = ("run", "run-mir")
UNSUPPORTED = (1, b"", b"<source>:0..0: MIR001: unsupported MIR construct\n")


def success(line):
    return 0, line.encode("ascii") + b"\n", b""


def refusal(span, message, output=b""):
    return 1, output, f"<source>:{span}: {message}\n".encode("ascii")


RANGE_CASES = (
    ("max-finite", "print(9.999999999999999999999999999999999e6144d)",
     success("9999999999999999999999999999999999e6111"), None),
    ("normal-minimum", "print(1e-6143d)", success("1e-6143"), None),
    ("subnormal-minimum", "print(1e-6176d)", success("1e-6176"), None),
    ("rounds-to-zero", "print(1e-6177d)", success("0"), None),
    ("out-of-range", "print(1e6145d)",
     refusal("16..23", "RUN002: decimal range exceeded"), UNSUPPORTED),
    ("output-before-failure", "print(7);print(1e6145d)",
     refusal("25..32", "RUN002: decimal range exceeded", b"7\n"), UNSUPPORTED),
    ("untaken-branch", "if false{print(1e6145d)};print(7)", success("7"), UNSUPPORTED),
)

# Candidate group applicability remains subject to scope review.
FR032_CASES = {
    "frc_decimal_add": ("print(1.25d+2.25d)", success("3.5")),
    "decimal_zero": ("print(1d/0d)", refusal("16..21", "RUN002: decimal overflow or division by zero")),
    "mixed-add": ("print(1d + 1.0)", refusal("16..24", "SEM003: operand types differ")),
    "finite-addition-limit": ("print(9.999999999999999999999999999999999e6144d + 4e6110d)",
                              success("9999999999999999999999999999999999e6111")),
    "finite-division": ("print(3d/2d)", success("1.5")),
    "zero-at-subnormal": ("print(1e-6176d / 0d)",
                          refusal("16..29", "RUN002: decimal overflow or division by zero")),
    "nonzero-at-subnormal": ("print(1e-6176d / 1e-6176d)", success("1")),
}

GROUPS = {
    "FR-032-A": {
        "positive": ("frc_decimal_add",),
        "negative": ("mixed-add",),
        "boundary": ("finite-addition-limit",),
    },
    "FR-032-B": {
        "positive": ("finite-division",),
        "negative": ("decimal_zero",),
        "boundary": ("zero-at-subnormal", "nonzero-at-subnormal"),
    },
}


def run_case(binary, scratch, name, body, interpreter, mir=None):
    path = scratch / f"{name}.aipp"
    path.write_text(f"fn main(){{{body}}}\n", encoding="ascii")
    for mode, expected in zip(MODES, (interpreter, interpreter if mir is None else mir)):
        command = [binary, mode, path]
        result = subprocess.run(command, capture_output=True, timeout=15)
        actual = (result.returncode, result.stdout, result.stderr.replace(bytes(path), b"<source>"))
        print(f"+ {shlex.join(map(str, command))}", flush=True)
        print(f"exit={actual[0]} stdout={actual[1]!r} stderr={actual[2]!r}", flush=True)
        assert actual == expected, (name, mode, expected, actual)


def read_index(name):
    return unique(json.loads((ROOT / "conformance" / f"{name}.json").read_text()))


def check_coverage():
    policies = read_index("COVERAGE_POLICY")
    links = read_index("CRITERION_LINKS")
    original_cases = read_index("differential")
    for original in ("frc_decimal_add", "decimal_zero"):
        assert original_cases[original]["source"] == "fn main(){" + FR032_CASES[original][0] + "}"
    assert "differential:decimal_round:run" in links["FR-032-A"]["cases"]

    for ident, groups in GROUPS.items():
        policy = policies[ident]
        bound_refs = links[ident]["cases"]
        assert not coverage_complete(policy, bound_refs, dict.fromkeys(bound_refs, "PASS"))
        for group, expects_error in (("positive", False), ("negative", True)):
            assert all(bool(FR032_CASES[name][1][0]) == expects_error for name in groups[group])
        proposed = {
            group: [f"trial:{name}:{mode}" for name in names for mode in MODES]
            for group, names in groups.items()
        }
        candidate = dict(policy, groups=proposed)
        refs = [ref for members in proposed.values() for ref in members]
        observations = dict.fromkeys(refs, "PASS")
        assert coverage_complete(candidate, refs, observations)
        for ref in refs:
            missing = {key: value for key, value in observations.items() if key != ref}
            assert not coverage_complete(candidate, refs, missing), ref
        state = criterion(list(observations.values()), approved=False)
        assert state == "PARTIAL"
        print(f"{ident} candidate_groups_complete=true unsigned={state} missing_observation_controls={len(refs)}")


def main(binary):
    print(f"binary_sha256={hashlib.sha256(binary.read_bytes()).hexdigest()}", flush=True)
    with TemporaryDirectory(prefix="p1-rc01-decimal-") as directory:
        scratch = Path(directory)
        for case in RANGE_CASES:
            run_case(binary, scratch, *case)
        for name, (body, expected) in FR032_CASES.items():
            run_case(binary, scratch, name, body, expected)
    check_coverage()


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
