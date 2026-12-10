import unittest,json,copy
import prb_assessment as a
class PRB(unittest.TestCase):
    def test_scope(self):
        m=json.loads((a.ROOT/'conformance/PRB_2972578.json').read_text()); a.scope(m)
        for k,v in [('production_approval','PASS'),('independent_approval',True),('gaps_closed',1),('normative_promotion',1),('production_correspondence','CLOSED')]:
            x=copy.deepcopy(m);x[k]=v
            with self.assertRaises(ValueError): a.scope(x)
