import unittest
import dcp_audit as d
class DCP(unittest.TestCase):
 def test_baseline(self): self.assertIn('gld-review.json',d.baseline())
 def test_framing(self): self.assertEqual(d.bounded(b'A 0 -\n'),b'A 0 -\n')
 def test_invalid(self):
  for b in [b'',b'A 0 -',b'\xff\n',b'x'*257+b'\n',b'x\n'*257]:
   with self.assertRaises(ValueError): d.bounded(b)
