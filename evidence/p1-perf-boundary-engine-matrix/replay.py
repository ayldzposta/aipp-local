"""Compare exact threshold decisions on both existing bootstrap engines."""

import builtins
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PATH = ROOT / "conformance/paired_gate.py"
CASES = (
    (False, 4, "PASS"), (False, 5, "PASS"), (False, 6, "FAIL"),
    (True, -4, "FAIL"), (True, -3, "PASS"), (True, -2, "PASS"),
    (True, 2, "PASS"), (True, 3, "PASS"), (True, 4, "FAIL"),
)


def load_comparator(source, engine):
    def import_for_engine(name, *args, **kwargs):
        if name == "numpy" and engine == "python":
            raise ImportError("exercise the existing Python fallback")
        return builtins.__import__(name, *args, **kwargs)

    namespace = {
        "__name__": "p1_paired_gate_probe",
        "__file__": str(PATH),
        "__builtins__": dict(vars(builtins), __import__=import_for_engine),
    }
    exec(compile(source, str(PATH), "exec"), namespace)
    return namespace["compare"]


def main():
    source = PATH.read_text(encoding="utf-8")
    scalar = "100*(y/x-1)"
    vector = "   boot.extend((100*(q(bv)/q(av)-1)).tolist())"
    assert source.count(scalar) == 2 and source.count(vector) == 1
    proposed = source.replace(scalar, "100*(y-x)/x").replace(
        vector, "   base, new = q(av), q(bv)\n   boot.extend((100*(new-base)/base).tolist())"
    )
    totals = Counter()
    for engine in ("numpy", "python"):
        baseline_compare = load_comparator(source, engine)
        candidate_compare = load_comparator(proposed, engine)
        for scale in (1, 10_000, 1_000_000_000):
            for shape, factors in (("constant", [1] * 32), ("varied", list(range(1, 33)))):
                for aa, delta, expected in CASES:
                    baseline = [100 * scale * n for n in factors]
                    trial = [(100 + delta) * scale * n for n in factors]
                    key = f"{engine} {shape} scale={scale} aa={aa} delta={delta}"
                    current = baseline_compare(baseline, trial, seed=17, limit=5, aa=aa, reps=100)
                    candidate = candidate_compare(baseline, trial, seed=17, limit=5, aa=aa, reps=100)
                    assert current["bootstrap_engine"] == candidate["bootstrap_engine"] == engine, key
                    assert candidate["delta_pct"] == [delta] * 3, (key, candidate)
                    assert candidate["ci95"] == [[delta, delta]] * 3, (key, candidate)
                    assert candidate["status"] == expected, (key, candidate)
                    totals["candidate_matches"] += 1
                    if current["status"] != expected:
                        totals["current_mismatches"] += 1
                    print(f"{key} expected={expected} current={current['status']} "
                          f"candidate={candidate['status']}")
    assert totals["candidate_matches"] == 108
    print(dict(totals))


if __name__ == "__main__":
    main()
