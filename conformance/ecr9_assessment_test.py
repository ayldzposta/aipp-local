import unittest,copy,json
import ecr9_assessment as e
class ECR9(unittest.TestCase):
    def setUp(self):
        self.m=json.loads((e.ROOT/'conformance/ECR9_2972586.json').read_text()); self.old=json.loads((e.ROOT/'conformance/ECR8_2972582.json').read_text())
    def test_valid(self): e.scope(self.m,self.old)
    def test_promotion(self):
        for k,v in [('production_approval','APPROVED'),('independent_approval',True),('gaps_closed',1),('production_po_closed',1),('normative_promotion',1),('mechanized_linkage','PROVEN'),('universal_non_vacuity','PROVEN')]:
            m=copy.deepcopy(self.m); m[k]=v
            with self.assertRaises(ValueError): e.scope(m,self.old)
    def test_blocker_drift(self):
        self.m['blockers'].pop()
        with self.assertRaises(ValueError): e.scope(self.m,self.old)
    def test_archive(self): self.assertEqual(len(e.archive()),157)
