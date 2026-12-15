"""Exercise a candidate prospective point-estimate guard on synthetic summaries."""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

from paired_gate import decision

CASES = (
    ("ab-exact", False, 5, (4, 5), "PASS", "PASS"),
    ("ab-point-over", False, 6, (4, 5), "PASS", "INCONCLUSIVE"),
    ("ab-interval-crosses", False, 4, (4, 6), "INCONCLUSIVE", "INCONCLUSIVE"),
    ("ab-interval-fails", False, 7, (6, 8), "FAIL", "FAIL"),
    ("ab-improvement", False, -8, (-9, -7), "PASS", "PASS"),
    ("aa-exact-negative", True, -3, (-3, -2), "PASS", "PASS"),
    ("aa-exact-positive", True, 3, (2, 3), "PASS", "PASS"),
    ("aa-point-below", True, -4, (-3, -2), "PASS", "INCONCLUSIVE"),
    ("aa-point-above", True, 4, (2, 3), "PASS", "INCONCLUSIVE"),
    ("aa-interval-outside", True, -4, (-5, -4), "FAIL", "FAIL"),
)


def prospective(intervals, observed, aa, limit=5):
    status = decision(intervals, aa, limit)
    points_within_limit = (
        all(-3 <= point <= 3 for point in observed) if aa
        else all(point <= limit for point in observed)
    )
    return "INCONCLUSIVE" if status == "PASS" and not points_within_limit else status


def main():
    for index, (name, aa, point, interval, current, proposed) in enumerate(CASES, 1):
        intervals = [(-1, 1), (-1, 1), interval]
        observed = [0, 0, point]
        actual = (decision(intervals, aa), prospective(intervals, observed, aa))
        print(f"echo{index} {name} p99={point} interval={interval} "
              f"current={actual[0]} candidate={actual[1]}")
        if actual != (current, proposed):
            raise SystemExit(f"{name}: expected {(current, proposed)}")


if __name__ == "__main__":
    main()
