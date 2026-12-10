import unittest,tempfile,pathlib,os,json
from tbc2971 import snapshot,sha,locked_check,LIMIT
class RSH(unittest.TestCase):
 def test_pinned_root(self):
  with tempfile.TemporaryDirectory() as td:
   p=pathlib.Path(td)/'root';p.mkdir();(p/'main.aipp').write_bytes(b'original');fd=os.open(p,os.O_DIRECTORY)
   try:
    p.rename(p.with_name('old'));p.mkdir();(p/'main.aipp').write_bytes(b'changed')
    lock=json.dumps({'schema':1,'entry':'main.aipp','files':{'main.aipp':sha(b'original')}}).encode()
    self.assertEqual(snapshot(fd,lock,'main.aipp',sha(lock))['main.aipp'],b'original')
   finally:os.close(fd)
 def test_total_budget(self):
  with tempfile.TemporaryDirectory() as td:
   p=pathlib.Path(td);data=b'x'*LIMIT;files={}
   for i in range(17):
    n=f'f{i}.aipp';(p/n).write_bytes(data);files[n]=sha(data)
   lock=json.dumps({'schema':1,'entry':'f0.aipp','files':files}).encode()
   with self.assertRaises(ValueError):snapshot(p,lock,'f0.aipp',sha(lock))
 def test_binary_pin(self):
  with tempfile.TemporaryDirectory() as td:
   p=pathlib.Path(td);(p/'main.aipp').write_bytes(b'x');lock=json.dumps({'schema':1,'entry':'main.aipp','files':{'main.aipp':sha(b'x')}}).encode();(p/'aiplus.lock.json').write_bytes(lock)
   with self.assertRaisesRegex(ValueError,'compiler hash mismatch'):locked_check('/bin/true',p,'main.aipp',sha(lock),'0'*64)
   self.assertEqual(locked_check('/bin/true',p,'main.aipp',sha(lock),sha(pathlib.Path('/bin/true').read_bytes())),0)
if __name__=='__main__':unittest.main()
