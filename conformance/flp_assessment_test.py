import unittest,json
from flp_assessment import scope,ROOT
class FLP(unittest.TestCase):
    def test_scope(self):
        m=json.loads((ROOT/'conformance/FLP_2972569.json').read_text());scope(m)
        for k,v in [('gaps_closed',1),('normative_promotion',1),('production_approval','PASS'),('formal_baseline',88),('requirements',[])]:
            with self.assertRaises(ValueError): scope(dict(m,**{k:v}))
