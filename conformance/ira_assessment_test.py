import unittest,json
from ira_assessment import scope,ROOT
class IRA(unittest.TestCase):
    def test_scope(self):
        m=json.loads((ROOT/'conformance/IRA_2972566.json').read_text());scope(m)
        for k,v in [('gaps_closed',1),('normative_promotion',1),('production_approval','PASS'),('formal_baseline',71),('requirements',[])]:
            with self.assertRaises(ValueError): scope(dict(m,**{k:v}))
