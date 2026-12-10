import unittest,mit_audit as m
class TestMIT(unittest.TestCase):
 @classmethod
 def setUpClass(cls):cls.raw=m.baseline()['mcb-mio-witness.tsv']
 def test_runs(self):self.assertEqual(len(m.generate(self.raw)),3)
 def test_missing(self):
  with self.assertRaises(ValueError):m.generate(self.raw.split(b'\n',1)[1])
 def test_sequence(self):
  with self.assertRaises(ValueError):m.generate(self.raw.replace(b'0 1 0 1',b'0 9 0 1',1))
 def test_noncanonical(self):
  with self.assertRaises(ValueError):m.generate(self.raw.replace(b' ',b'  ',1))
