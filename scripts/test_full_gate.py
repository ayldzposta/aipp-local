"""Controls for the MIR candidate's technical gate."""
import os
import shutil
import tempfile
import unittest
from pathlib import Path

import full_gate as gate
import verify_gate


class GateControls(unittest.TestCase):
    def test_tac_profile(self):
        self.assertEqual(gate.candidate_sources(), gate.source_hashes(gate.ROOT))
        old = (gate.PROFILE / "msrv-default.txt").read_text()
        extra = "".join(f"\nRunning {suite} (test)\ntest {name} ... ok\n"
                        for suite, name in sorted(gate.TAC_CASES))
        self.assertEqual(gate.test_ids(old + extra, gate.TEST_COUNT),
                         gate.test_ids(old) | gate.TAC_CASES)
        with self.assertRaises(ValueError):
            gate.test_ids(old + extra.replace("inner_late", "inner_double"), gate.TEST_COUNT)

    def test_source_delta(self):
        old = gate.read(gate.HISTORY / "gate/report.json")["source_sha256"]
        new = gate.read(gate.PROFILE / "gate/report.json")["source_sha256"]
        gate.delta(old, new)
        for key in ("src/lib.rs", gate.TEST):
            changed = new.copy()
            changed[key] = "unexpected"
            if key == gate.TEST:
                changed["other"] = changed.pop(key)
            with self.assertRaises(ValueError):
                gate.delta(old, changed)

    def test_rust_inventory(self):
        log = (gate.PROFILE / "msrv-default.txt").read_text()
        expected = gate.test_ids(log)
        line = next(s for s in log.splitlines() if s.endswith(" ... ok") and s.startswith("test "))
        for broken in (log.replace(line, "", 1), log + "\n" + line,
                       log.replace("test result: ok.", "test result: FAILED.", 1)):
            with self.assertRaises(ValueError):
                gate.test_ids(broken)
        self.assertNotEqual(expected, gate.test_ids(log.replace(line, "test renamed ... ok", 1)))

    def test_approval_boundary(self):
        status = dict(gate="APPROVAL BLOCKED", exit_code=2, evidence_integrity_checked=True,
                      blockers=[dict(evaluated_status="OPEN")] * 10)
        gate.check_status(status)
        for change in (dict(gate="PASS"), dict(exit_code=0), dict(blockers=[]),
                       dict(evidence_integrity_checked=False)):
            with self.assertRaises(ValueError):
                gate.check_status({**status, **change})

    @unittest.skipUnless(os.getenv("GATE_PACKET"), "requires a completed replay")
    def test_formal_replay(self):
        packet = Path(os.environ["GATE_PACKET"])
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            files = ("lean.txt", "production.tsv", "discard.tsv", "history.tsv")
            for name in files:
                shutil.copyfile(packet / name, root / name)
            gate.gate_lean.compare(root)
            for name in files:
                with self.subTest(name=name):
                    path = root / name
                    original = path.read_bytes()
                    path.write_bytes(original.split(b"\n", 1)[1])
                    with self.assertRaises(ValueError):
                        gate.gate_lean.compare(root)
                    path.write_bytes(original)

    def test_manifest(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            log = root / "step.log"
            log.write_text("original")
            manifest = root / "manifest.json"
            gate.write(manifest, gate.inventory(root))
            pin = gate.sha(manifest)
            log.write_text("altered")
            with self.assertRaisesRegex(ValueError, "membership"):
                verify_gate.check_packet(root, pin)
            gate.write(manifest, gate.inventory(root))
            with self.assertRaisesRegex(ValueError, "manifest pin"):
                verify_gate.check_packet(root, pin)


if __name__ == "__main__":
    unittest.main()
