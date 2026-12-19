"""Exercise the typed Rust emitter and independent dump decoder."""
from pathlib import Path
import tempfile
import unittest

from p2_projection import checked, decode
from p2_observe import ROOT, run


class ProjectionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pin = (ROOT / "scripts/p2_cases.expected").read_text()
        with tempfile.TemporaryDirectory() as folder:
            exe = Path(folder) / "cases"
            run(["cargo", "build", "--locked", "--offline", "--lib"], ROOT)
            args = ["rustc", "--edition=2021", "scripts/p2_cases.rs",
                    "--extern", "aiplus=target/debug/libaiplus.rlib",
                    "-L", "dependency=target/debug/deps", "-o", exe]
            run(args + ["--test"], ROOT)
            run([exe], ROOT)
            run(args, ROOT)
            cls.stdout, _ = run([exe], ROOT)

    def test_projection(self):
        programs = checked(self.stdout, self.pin)
        self.assertEqual(list(programs), ["add", "nested"])

    def test_invalid_mapping(self):
        for old, new in [
            ("projection 7", "projection 8"),
            (".call (some 6) 1 2 1", ".call (some 6) 1 1 2"),
            (".call none 2", ".call none 1"),
            (".branch 4 3 4", ".branch 4 4 3"),
            (".add 4 2 3", ".add 4 3 2"),
            ("[.jump 5]", "[]"),
            (".ret (some 5)", ".ret none"),
            (".print 6", ".print 6, .print 6"),
        ]:
            with self.subTest(old=old):
                self.assertIn(old, self.stdout)
                with self.assertRaisesRegex(ValueError, "projection mismatch"):
                    checked(self.stdout.replace(old, new, 1), self.pin)

    def test_pin(self):
        with self.assertRaisesRegex(ValueError, "fixture lowering"):
            checked(self.stdout.replace("Int(2)", "Int(1)"), self.pin)

    def test_unsupported(self):
        dump = self.pin.splitlines()[0].split(" ", 1)[1]
        for old, new in [('"+"', '"-"'), ("Some(Return)", "None"),
                         ("[(2, 1)]", "[]"), ("Print(6)", "Panic((0, 1))"),
                         ("slots: [Int", "slots: [String")]:
            with self.subTest(old=old):
                self.assertIn(old, dump)
                with self.assertRaises(ValueError):
                    decode(dump.replace(old, new, 1))


if __name__ == "__main__":
    unittest.main()
