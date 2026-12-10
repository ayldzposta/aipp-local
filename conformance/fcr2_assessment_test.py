import unittest,copy
import fcr2_assessment as a
class FCR2(unittest.TestCase):
    @classmethod
    def setUpClass(cls): cls.f=a.baseline(); cls.m=a.mappings()
    def test_valid(self): self.assertEqual(a.review(self.f,self.m)['new_partial'],31)
    def test_missing(self):
        with self.assertRaises(ValueError): a.review(self.f,self.m[:-1])
    def test_duplicate(self):
        with self.assertRaises(ValueError): a.review(self.f,self.m[:-1]+self.m[:1])
    def test_mutations(self):
        for key,value in [('status','PROVEN'),('limitation',''),('theorem','AIpp.fake')]:
            m=copy.deepcopy(self.m); m[0][key]=value
            with self.assertRaises(ValueError): a.review(self.f,m)
    def test_hashes(self):
        for key in ('references','evidence'):
            m=copy.deepcopy(self.m); m[0][key][0]['sha256']='0'*64
            with self.assertRaises(ValueError): a.review(self.f,m)
