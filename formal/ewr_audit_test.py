import unittest
import ewr_audit as e
class TestEWR(unittest.TestCase):
 @classmethod
 def setUpClass(cls):cls.raw=e.baseline()['mcb-ecfr-witness.tsv'];cls.rows=e.decode(cls.raw)
 def test_runs(self):self.assertGreater(len(e.generate(self.rows)),4)
 def test_missing(self):
  with self.assertRaises(ValueError):e.generate(self.rows[1:])
 def test_duplicate(self):
  with self.assertRaises(ValueError):e.generate(self.rows+self.rows[-1:])
 def test_wrong_dispatch(self):
  r=[x[:] for x in self.rows];r[0][3]=1
  with self.assertRaises(ValueError):e.generate(r)
 def test_encoding(self):
  with self.assertRaises(ValueError):e.decode(self.raw.replace(b' ',b'  ',1))
