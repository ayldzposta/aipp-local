import unittest
import lrc_audit as l
class LRC(unittest.TestCase):
 def test_baseline(self):self.assertIn('fcr2-review.json',l.baseline())
 def test_chain(self):
  s=l.replay(l.FIXTURE);self.assertEqual(len(s),5);self.assertEqual(s[-1][1],[True,True,False,True]);self.assertIn('lrcWitness',l.generate(l.FIXTURE))
 def test_mutations(self):
  for raw in [l.FIXTURE.replace(b'C 1 0 1',b'C 1 1 2'),l.FIXTURE.replace(b'A 3 -',b'A 2 -'),l.FIXTURE.replace(b'A 1 0',b'A 1 -'),l.FIXTURE[:-1],l.FIXTURE.replace(b'C 1 0 1\n',b'',1),l.FIXTURE.replace(b'C 1 0 1\n',b'C 1 0 1\nC 1 0 1\n',1),l.FIXTURE.replace(b'C 1 0 1\n',b'')]:
   with self.assertRaises(ValueError):l.replay(raw)
