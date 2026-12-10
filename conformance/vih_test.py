import tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import vih
class VIH(unittest.TestCase):
 def test_baseline(self): vih.baseline()
 def test_cleanup(self):
  with tempfile.TemporaryDirectory(prefix='aiplus-vih-') as d:
   p=Path(d); (p/'arena').mkdir(); (p/'default').mkdir(); vih.cleanup(p,'arena'); self.assertFalse((p/'arena').exists()); self.assertTrue((p/'default').exists())
 def test_failure(self):
  with tempfile.TemporaryDirectory(prefix='aiplus-vih-') as d:
   with patch('vih.shutil.rmtree',side_effect=OSError('injected')):
    with self.assertRaises(OSError): vih.cleanup(d)
   self.assertTrue(Path(d).exists())
 def test_traversal(self):
  with tempfile.TemporaryDirectory(prefix='aiplus-vih-') as d:
   with self.assertRaises(ValueError): vih.cleanup(d,'../outside')
 def test_symlink(self):
  with tempfile.TemporaryDirectory(prefix='aiplus-vih-') as d, tempfile.TemporaryDirectory() as other:
   (Path(d)/'arena').symlink_to(other,target_is_directory=True)
   with self.assertRaises(ValueError): vih.cleanup(d,'arena')
   self.assertTrue(Path(other).exists())
 def test_low_space(self):
  with tempfile.TemporaryDirectory() as d:
   with self.assertRaises(ValueError): vih.preflight(d,10**9)
 def test_invalid_root(self):
  with tempfile.TemporaryDirectory() as d:
   with self.assertRaises(ValueError): vih.cleanup(d)
