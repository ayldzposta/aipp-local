import hashlib,json,pathlib
p=pathlib.Path(__file__).resolve().parents[1]
for n,h in json.loads((p/'conformance/stb_freeze.json').read_text()).items():
 assert hashlib.sha256((p/n).read_bytes()).hexdigest()==h,n
s=(p/'Cargo.toml').read_text();assert 'default =' not in s and 'experimental-reserve = ["arena-backend"]' in s and 'experimental-all-dead = ["arena-backend"]' in s
print('GC freeze and feature isolation: PASS')
