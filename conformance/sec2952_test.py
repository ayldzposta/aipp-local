import unittest,numpy as np
from sec2952 import estimate,q
class Tests(unittest.TestCase):
    def test_null(self):
        x=np.arange(100,200,dtype=float); self.assertEqual(estimate(np.stack([x,x,x],1),500)['status'],'CANDIDATE PASS')
    def test_regression(self):
        x=np.arange(100,200,dtype=float); self.assertEqual(estimate(np.stack([x,x,x*1.1],1),500)['status'],'CANDIDATE FAIL')
    def test_uncalibrated(self):
        x=np.arange(100,200,dtype=float); self.assertEqual(estimate(np.stack([x,x*1.1,x],1),500)['status'],'INCONCLUSIVE')
    def test_quantile(self):
        x=np.array([[1,2,1],[2,1,2]],float); self.assertEqual(q(x)[1,1]/q(x)[1,0],1)
if __name__=='__main__':unittest.main()
