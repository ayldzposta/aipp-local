import unittest,mlr_audit as m
RAW=b'0 0 1 1 0\n0 0 2 3 0\n0 1 3 7 0\n1 4 3 5 1\n2 1 3 5 1\n0 0 4 13 0\n1 0 4 0 3\n1 0 4 0 0\n3 0 4 0 1\n'
class TestMLR(unittest.TestCase):
 def test_baseline(self):m.baseline()
 def test_replay(self):self.assertEqual(len(m.replay(RAW)),10)
 def test_mutations(self):
  for a,b in [(b'3 5 1',b'3 7 1'),(b'4 13 0',b'4 15 0'),(b'4 0 3',b'4 0 2'),(b'2 1 3',b'2 0 3')]:
   with self.assertRaises(ValueError):m.replay(RAW.replace(a,b,1))
 def test_truncated(self):
  with self.assertRaises(ValueError):m.replay(RAW[:-10])
