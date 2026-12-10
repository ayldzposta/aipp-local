import unittest,copy
import fcr_assessment as f
class FCR(unittest.TestCase):
    @classmethod
    def setUpClass(cls): cls.fnr,cls.m=f.load()
    def test_valid(self): self.assertEqual(len(f.review(self.fnr,self.m)['rows']),187)
    def test_missing(self):
        m=copy.deepcopy(self.m); m['mappings'].pop()
        with self.assertRaises(ValueError): f.review(self.fnr,m)
    def test_forged_hash(self):
        m=copy.deepcopy(self.m); m['mappings'][0]['references'][1]['sha256']='0'*64
        with self.assertRaises(ValueError): f.review(self.fnr,m)
    def test_promotion(self):
        m=copy.deepcopy(self.m); m['mappings'][0]['status']='PROVEN'
        with self.assertRaises(ValueError): f.review(self.fnr,m)
    def test_missing_limitation(self):
        m=copy.deepcopy(self.m); m['mappings'][0]['limitation']=''
        with self.assertRaises(ValueError): f.review(self.fnr,m)
    def test_unknown_root(self):
        m=copy.deepcopy(self.m); m['mappings'][0]['theorem']='AIpp.fake'
        with self.assertRaises(ValueError): f.review(self.fnr,m)
