import unittest
import gld_audit as g
class GLD(unittest.TestCase):
 def test_baseline(self): self.assertIn('lrc-witness.tsv',g.baseline())
 def test_framing(self): self.assertEqual(g.bounded(b'A 0 -\n'),b'A 0 -\n')
 def test_invalid(self):
  for b in [b'',b'A 0 -',b'\xff\n',b'x'*257+b'\n',b'x\n'*257]:
   with self.assertRaises(ValueError): g.bounded(b)
