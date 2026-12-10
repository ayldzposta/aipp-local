import unittest,tempfile,pathlib,subprocess,json,hashlib,base64,datetime
from approval import Reviews,canonical,criterion,aggregate,release
class State(unittest.TestCase):
 def test_empty(self): self.assertEqual(criterion([],True),'NOT RUN')
 def test_unapproved(self): self.assertEqual(criterion(['PASS'],False),'PARTIAL')
 def test_pass(self): self.assertEqual(criterion(['PASS','PASS'],True),'PASS')
 def test_fail(self): self.assertEqual(criterion(['PASS','FAIL'],True),'FAIL')
 def test_missing(self): self.assertEqual(criterion(['PASS','NOT RUN'],True),'PARTIAL')
 def test_aggregate(self): self.assertEqual(aggregate(['PASS','NOT RUN']),'PARTIAL')
 def test_release(self):
  self.assertEqual(release(['PASS'],[True],True),('APPROVED',0));self.assertEqual(release(['FAIL'],[True],True)[1],1);self.assertEqual(release(['PASS'],[False],True)[1],2)
 def test_signed_review(self):
  with tempfile.TemporaryDirectory() as d:
   p=pathlib.Path(d); key=p/'private'; pub=p/'public'; registry=p/'registry'; records=p/'records'
   subprocess.run(['openssl','genpkey','-algorithm','ED25519','-out',str(key)],check=True,capture_output=True)
   subprocess.run(['openssl','pkey','-in',str(key),'-pubout','-out',str(pub)],check=True,capture_output=True)
   data={'producer_ids':['dev'],'reviewers':[{'id':'qa','role':'QA','public_key':pub.read_text()}]}
   registry.write_text(json.dumps(data)); pin=hashlib.sha256(registry.read_bytes()).hexdigest()
   now=datetime.datetime.now(datetime.timezone.utc); msg={'reviewer_id':'qa','role':'QA','target':'criterion:X','binding':'abc','decision':'APPROVE','issued_at':(now-datetime.timedelta(minutes=1)).isoformat(),'expires_at':(now+datetime.timedelta(minutes=1)).isoformat()}
   (p/'msg').write_bytes(canonical(msg));subprocess.run(['openssl','pkeyutl','-sign','-inkey',str(key),'-rawin','-in',str(p/'msg'),'-out',str(p/'sig')],check=True,capture_output=True)
   rec={'statement':msg,'signature':base64.b64encode((p/'sig').read_bytes()).decode()};records.write_text(json.dumps([rec]))
   self.assertTrue(Reviews(registry,pin,records,'abc').has('criterion:X',['QA']))
   self.assertFalse(Reviews(registry,pin,records,'abc').has('criterion:X',['QA','TECHNICAL']))
   with self.assertRaises(ValueError): Reviews(registry,pin,records,'changed')
   with self.assertRaises(ValueError): Reviews(registry,'wrong',records,'abc')
   msg['target']='criterion:Y';records.write_text(json.dumps([rec]))
   with self.assertRaises(ValueError): Reviews(registry,pin,records,'abc')
   msg['target']='criterion:X';records.write_text(json.dumps([rec]));data['producer_ids']=['qa'];registry.write_text(json.dumps(data))
   with self.assertRaises(ValueError): Reviews(registry,hashlib.sha256(registry.read_bytes()).hexdigest(),records,'abc')
if __name__=='__main__': unittest.main()
