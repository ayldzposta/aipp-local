"""Reproduce inclusive threshold drift and test an in-memory arithmetic candidate."""

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from paired_gate import compare

CASES = (
    (False, 104, "PASS", "PASS"),
    (False, 105, "FAIL", "PASS"),
    (False, 106, "FAIL", "FAIL"),
    (True, 96, "FAIL", "FAIL"),
    (True, 97, "FAIL", "PASS"),
    (True, 98, "PASS", "PASS"),
    (True, 102, "PASS", "PASS"),
    (True, 103, "FAIL", "PASS"),
    (True, 104, "FAIL", "FAIL"),
)


def main():
    path = ROOT / "conformance/paired_gate.py"
    source = path.read_text()
    scalar = "100*(y/x-1)"
    vector = "   boot.extend((100*(q(bv)/q(av)-1)).tolist())"
    if source.count(scalar) != 2 or source.count(vector) != 1:
        raise SystemExit("Unexpected baseline percentage expressions")
    source = source.replace(scalar, "100*(y-x)/x")
    source = source.replace(
        vector, "   base, new = q(av), q(bv)\n   boot.extend((100*(new-base)/base).tolist())"
    )
    candidate = {"__name__": "candidate_paired_gate", "__file__": str(path)}
    exec(compile(source, str(path), "exec"), candidate)
    for aa, elapsed, original_state, candidate_state in CASES:
        observed = compare([100] * 32, [elapsed] * 32, seed=17, limit=5, aa=aa, reps=100)
        proposed = candidate["compare"](
            [100] * 32, [elapsed] * 32, seed=17, limit=5, aa=aa, reps=100
        )
        if (observed["status"], proposed["status"]) != (original_state, candidate_state):
            raise SystemExit(f"Unexpected result: AA={aa}, value={elapsed}")
        print(json.dumps({"aa": aa, "sample": elapsed, "observed": observed, "candidate": proposed}))


if __name__ == "__main__":
    main()
