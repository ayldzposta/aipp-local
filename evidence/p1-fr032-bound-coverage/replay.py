"""Extend the actual FR-032 groups in memory, preserving every bound reference."""

import hashlib
import runpy
import sys
from pathlib import Path
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
previous = runpy.run_path(str(HERE.parent / "p1-rc01-decimal-oracles/replay.py"))
from approval import criterion
from atomic_gate import coverage_complete, evaluate

read = previous["read_index"]
success = previous["success"]
refusal = previous["refusal"]
cases = dict(previous["FR032_CASES"])
error = "RUN002: decimal overflow or division by zero"
cases["decimal_round"] = (
    "print(1d/3d);print(2d/3d)",
    success("0." + "3" * 34 + "\n0." + "6" * 33 + "7"),
)
cases["upper-tie"] = (
    cases["finite-addition-limit"][0].replace("4e6110d", "5e6110d"),
    refusal("16..67", error),
)
cleanup = "defer{print(7)};defer{print(8)};print(1d/0d);print(9)"
start = len("fn main(){") + cleanup.index("1d/0d")
cases["panic-cleanup"] = (cleanup, refusal(f"{start}..{start + 5}", error, b"8\n7\n"))
extensions = {
    "FR-032-A": {"negative": ["mixed-add"], "boundary": ["finite-addition-limit", "upper-tie"]},
    "FR-032-B": {"positive": ["finite-division"], "boundary": ["zero-at-subnormal", "nonzero-at-subnormal"]},
}


def main(binary, packet):
    gate = evaluate(packet)
    assert gate["exit_code"] == 2 and gate["evidence_integrity_checked"]
    print("binding", gate["binding"], "exit", gate["exit_code"])
    print("binary_sha256", hashlib.sha256(binary.read_bytes()).hexdigest())
    registered = read("differential")
    for name in ("decimal_round", "frc_decimal_add", "decimal_zero"):
        body, (code, output, diagnostic) = cases[name]
        fixture = registered[name]
        assert fixture["source"] == "fn main(){" + body + "}"
        assert (fixture["exit"], fixture["stdout"]) == (code, output.decode())
        assert fixture["diagnostic"] == ("RUN002" if diagnostic else None)

    replayed = set()
    with TemporaryDirectory() as directory:
        for name, (body, expected) in cases.items():
            previous["run_case"](binary, Path(directory), name, body, expected)
            replayed.update((name, mode) for mode in previous["MODES"])

    for key, additions in extensions.items():
        policy = read("COVERAGE_POLICY")[key]
        groups = policy["groups"].copy()
        observed = dict(gate["criteria_details"][key]["test_results"])
        bound = read("CRITERION_LINKS")[key]["cases"]
        assert observed == dict.fromkeys(bound, "PASS")
        assert {ref for group in groups.values() for ref in group} == set(bound)
        assert not coverage_complete(policy, bound, observed)
        for group, names in additions.items():
            assert not groups[group]
            groups[group] = [f"trial:{name}:{mode}" for name in names for mode in previous["MODES"]]
            observed.update(dict.fromkeys(groups[group], "PASS"))
        refs = list(observed)
        assert all(tuple(ref.split(":")[1:]) in replayed for ref in refs)
        candidate = dict(policy, groups=groups)
        assert coverage_complete(candidate, refs, observed)
        for ref in refs:
            altered = dict(observed)
            altered[ref] = "FAIL"
            assert not coverage_complete(candidate, refs, altered)
            del altered[ref]
            assert not coverage_complete(candidate, refs, altered)
        assert criterion(list(observed.values()), approved=False) == "PARTIAL"
        print(key, groups, "unsigned=PARTIAL controls=", 2 * len(refs))


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
