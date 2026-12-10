import pathlib,tempfile,unittest
from mic2951 import launcher,measure,decision,crosscheck,verify_baseline
class MIC(unittest.TestCase):
 def test_pass(self):self.assertEqual(decision([1]*100,[1.04]*100)['status'],'CANDIDATE PASS')
 def test_fail(self):self.assertEqual(decision([1]*100,[1.06]*100)['status'],'CANDIDATE FAIL')
 def test_uncalibrated(self):self.assertEqual(decision([1.1]*100,[.5]*100)['status'],'INCONCLUSIVE')
 def test_native(self):
  with tempfile.TemporaryDirectory() as td:
   t=pathlib.Path(td);exe=launcher(t/'launcher');self.assertGreater(measure(exe,['/bin/echo','42'],b'42\n',t)['ns'],0)
   with self.assertRaises(RuntimeError):measure(exe,['/bin/echo','42'],b'43\n',t)
   with self.assertRaises(RuntimeError):measure(exe,['/bin/false'],b'',t)
   r=crosscheck(exe,['/bin/echo','42'],b'42\n',t);self.assertGreaterEqual(r['gnu_time'],0)
 def test_baseline_missing(self):
  with tempfile.TemporaryDirectory() as td:
   with self.assertRaises(OSError):verify_baseline(pathlib.Path(td))
if __name__=='__main__':unittest.main()
