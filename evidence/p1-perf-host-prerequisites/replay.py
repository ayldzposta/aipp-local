"""Record read-only host readiness and test isolated thermal guard inputs."""

import json
import os
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "conformance"))

import paired_gate


def host_controls():
    allowed = sorted(os.sched_getaffinity(0))
    cpu = max(allowed)
    identity = paired_gate.profile_identity(cpu)
    print(json.dumps({"allowed_cpus": allowed, "selected_cpu": cpu,
                      "kernel": os.uname().release, "profile": identity}, sort_keys=True))
    try:
        before = paired_gate.guard(cpu)
        telemetry = paired_gate.telemetry(cpu)
        after = paired_gate.guard(cpu)
    except (OSError, RuntimeError) as error:
        print(json.dumps({"host_guard": "BLOCKED", "reason": str(error)}))
    else:
        print(json.dumps({
            "host_guard": "PASS" if before and before == after else "BLOCKED",
            "counter_entries": len(before), "counters_equal": before == after,
            "telemetry": telemetry,
        }, sort_keys=True))


def guard_controls():
    cases = (
        ("missing-sensor", None, True, "CPU package sensor missing"),
        ("below-limit", 74_999, True, "ready"),
        ("at-limit", 75_000, True, "ready"),
        ("above-limit", 75_001, True, "benchmark temperature exceeds 75 C"),
        ("missing-counters", 60_000, False, "thermal counters missing"),
    )
    for name, temperature, counters, expected in cases:
        with TemporaryDirectory(prefix="p1-perf-guard-") as directory:
            root = Path(directory)
            if temperature is not None:
                zone = root / "sys/class/thermal/thermal_zone0"
                zone.mkdir(parents=True)
                (zone / "type").write_text("x86_pkg_temp\n", encoding="ascii")
                (zone / "temp").write_text(str(temperature), encoding="ascii")
            if counters:
                counter = root / "sys/devices/system/cpu/cpu0/thermal_throttle/core_throttle_count"
                counter.parent.mkdir(parents=True)
                counter.write_text("0\n", encoding="ascii")

            def under_fixture(path):
                return root / str(path).lstrip("/")

            with patch.object(paired_gate, "pathlib", SimpleNamespace(Path=under_fixture)):
                try:
                    observed = "ready" if paired_gate.guard(0) else "thermal counters missing"
                except RuntimeError as error:
                    observed = str(error)
            print(f"{name}: {observed}")
            if observed != expected:
                raise SystemExit(f"{name}: expected {expected}")


if __name__ == "__main__":
    host_controls()
    guard_controls()
