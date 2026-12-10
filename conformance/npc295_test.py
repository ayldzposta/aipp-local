import unittest,sys
from npc295 import classify,summary,measure
class NPC(unittest.TestCase):
 def test_uncalibrated(self): self.assertEqual(classify([1.1]*30,[.5]*30),'INCONCLUSIVE')
 def test_pass(self): self.assertEqual(classify([1]*30,[1.04]*30),'CANDIDATE PASS')
 def test_fail(self): self.assertEqual(classify([1]*30,[1.06]*30),'CANDIDATE FAIL')
 def test_measure(self): self.assertGreater(measure([sys.executable,'-c','print(42)'],b'42\n')['rss_bytes'],0)
 def test_oracle(self):
  with self.assertRaises(RuntimeError): measure([sys.executable,'-c','print(42)'],b'43\n')
if __name__=='__main__': unittest.main()
