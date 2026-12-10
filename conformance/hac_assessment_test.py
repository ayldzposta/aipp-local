import unittest,json
from hac_assessment import scope,ROOT
class HAC(unittest.TestCase):
    def test_scope(self):
        m=json.loads((ROOT/'conformance/HAC_2972567.json').read_text());scope(m)
        for k,v in [('gaps_closed',1),('normative_promotion',1),('production_approval','PASS'),('formal_baseline',75),('requirements',[])]:
            with self.assertRaises(ValueError): scope(dict(m,**{k:v}))
