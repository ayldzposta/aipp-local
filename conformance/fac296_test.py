import unittest,pathlib,json,tempfile,shutil
from fac296 import history
P=pathlib.Path(__file__).resolve().parents[1]
class FAC(unittest.TestCase):
 def test_history(self):
  r=history(P); self.assertEqual(r['observations'],18000); self.assertEqual(r['candidate_pass'],5); self.assertFalse(r['normative_pass'])
 def test_tamper(self):
  with tempfile.TemporaryDirectory() as t:
   p=pathlib.Path(t); (p/'conformance').mkdir(); shutil.copy(P/'conformance/FAC_HISTORY.json',p/'conformance'); shutil.copytree(P/'docs/historical-2951',p/'docs/historical-2951'); (p/'docs/historical-2951/mic2951.json').write_text('{}')
   with self.assertRaises(ValueError): history(p)
if __name__=='__main__':unittest.main()
