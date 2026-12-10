import unittest,copy
import fnr_audit as f
class FNR(unittest.TestCase):
    @classmethod
    def setUpClass(cls): cls.g=f.baseline()
    def test_inventory(self):
        r=f.review(self.g); self.assertEqual(len(r),187); self.assertEqual(sum(x['review']=='UNREVIEWED' for x in r),172)
    def test_missing_stage(self):
        g=copy.deepcopy(self.g); del g['stages']['rtr']; self.assertRaises(ValueError,f.review,g)
    def test_missing_root(self):
        g=copy.deepcopy(self.g); del g['stages']['rtr']['roots']['AIpp.RTR.witness']; self.assertRaises(ValueError,f.review,g)
    def test_forged_axiom(self):
        g=copy.deepcopy(self.g); g['stages']['rtr']['roots']['AIpp.RTR.witness']['axioms']=['sorryAx']; self.assertRaises(ValueError,f.review,g)
