import unittest
import mlc_audit as m
class MLC(unittest.TestCase):
 def test_baseline(self): self.assertIn('lrc-witness.tsv',m.baseline())
 def test_framing(self):
  for b in (b'',b'x',b'\xff\n',b'x\r\n',b'x'*1024+b'\n'):
   with self.assertRaises(ValueError): m.bounded(b)
 def test_mutations(self):
  raw=m.baseline()['lrc-witness.tsv'];bad=m.mutations(raw)
  self.assertEqual(len(set(bad)),8);self.assertNotIn(raw,bad)
  for b in bad: m.bounded(b)
