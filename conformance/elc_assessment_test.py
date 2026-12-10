import unittest,json
from elc_assessment import scope,ROOT
class ELC(unittest.TestCase):
    def test_scope(self):
        m=json.loads((ROOT/'conformance/ELC_2972568.json').read_text());scope(m)
        for k,v in [('gaps_closed',1),('normative_promotion',1),('production_approval','PASS'),('formal_baseline',82),('requirements',[])]:
            with self.assertRaises(ValueError): scope(dict(m,**{k:v}))
