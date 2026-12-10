import unittest, pathlib, json, copy
from source_inventory import release_stage,source_hashes
from ctr_fix1 import check
class Fix(unittest.TestCase):
    def test_stages(self):
        for n in range(50,66): self.assertEqual(release_stage('0.1.29-rc.7.2.5.'+str(n)),n)
        for v in ('65.1','065','0','x'):
            with self.assertRaises(ValueError): release_stage('0.1.29-rc.7.2.5.'+v)
    def test_inventory(self):
        h=source_hashes(pathlib.Path(__file__).resolve().parents[1]); self.assertTrue({'formal/CTR.lean','formal/ctr_audit.py','formal/ctr-manifest.json','formal/check-ctr.sh','docs/PCR2972558.md'}<=set(h))
    def test_exit(self):
        ids=list(map(str,range(298))); r={'gate':'APPROVAL BLOCKED','results':[{'id':i,'status':'PASS'} for i in ids]}; a={'gate':'APPROVAL BLOCKED','exit_code':2,'evidence_integrity_checked':True,'counts':{'BLOCKED':22,'PARTIAL':43,'SCOPE REVIEW':380,'NOT RUN':5},'blockers':[{'evaluated_status':'OPEN'}]*10}; check(r,a,1,2,ids)
        for rc,code in [(0,2),(3,2),(1,3)]:
            with self.assertRaises(ValueError): check(r,a,rc,code,ids)
        for key,val in [('evidence_integrity_checked',False),('counts',{})]:
            with self.assertRaises(ValueError): check(r,dict(a,**{key:val}),1,2,ids)
        r['results'][0]['status']='FAIL'
        with self.assertRaises(ValueError): check(r,a,1,2,ids)
