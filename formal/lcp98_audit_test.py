import unittest,lcp98_audit as l
class LCP(unittest.TestCase):
 def test_baseline(self):l.baseline()
 def test_chain(self):
  raw=l.baseline()['mlr-witness.tsv'];states,steps=l.chain(raw);self.assertEqual(len(steps),11);self.assertEqual(states[-1],[False]*4);self.assertEqual([a for a,b,p in steps][1:],[b for a,b,p in steps][:-1])
 def test_mutations(self):
  raw=l.baseline()['mlr-witness.tsv']
  for a,b in [(b'3 5 1',b'3 7 1'),(b'4 0 3',b'4 0 2'),(b'2 1 3',b'2 0 3')]:
   with self.assertRaises(ValueError):l.generate(raw.replace(a,b,1))
 def test_truncation(self):
  with self.assertRaises(ValueError):l.generate(l.baseline()['mlr-witness.tsv'][:-10])
