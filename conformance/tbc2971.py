"""R1 local source lock and grammar artifact validation; no network resolver."""
import argparse, hashlib, json, pathlib, re, subprocess, tempfile, os, stat
P=pathlib.Path(__file__).resolve().parent
LIMIT=1048576

def require(ok,msg):
    if not ok: raise ValueError(msg)
def unique(pairs):
    d={}
    for k,v in pairs:
        require(k not in d,'duplicate JSON key'); d[k]=v
    return d
def decode(data): return json.loads(data,object_pairs_hook=unique)
def sha(data): return hashlib.sha256(data).hexdigest()
def validate(g):
    require(set(g)=={'schema','start','tokens','rules','notes'} and g['schema']==1,'grammar schema')
    rules=g['rules']; tokens=g['tokens']; require(isinstance(rules,dict) and 0<len(rules)<=128 and isinstance(tokens,list) and len(set(tokens))==len(tokens),'grammar inventory')
    require(g['start'] in rules and not set(tokens)&set(rules),'grammar start/token collision')
    refs={k:set() for k in rules}; work=0
    def visit(n,k,depth=0):
        nonlocal work
        work+=1; require(depth<=32 and work<=10000,'grammar limit')
        require(isinstance(n,list) and len(n)>=2,'grammar node'); op,*args=n
        if op in ('ref','token','lit'):
            require(len(args)==1 and isinstance(args[0],str) and bool(args[0]),'grammar leaf')
            if op=='ref': require(args[0] in rules,'undefined rule'); refs[k].add(args[0])
            if op=='token': require(args[0] in tokens,'undefined token')
        else:
            require(op in ('seq','alt','opt','star','plus') and (len(args)==1 if op in ('opt','star','plus') else len(args)>=2),'grammar operator')
            for a in args: visit(a,k,depth+1)
    for k,n in rules.items(): visit(n,k)
    seen=set(); todo=[g['start']]
    while todo:
        k=todo.pop()
        if k not in seen: seen.add(k); todo.extend(refs[k]-seen)
    require(seen==set(rules),'unreachable rule')
    def nullable(n,known):
        op,*a=n
        if op=='ref': return a[0] in known
        if op in ('opt','star'): return True
        if op in ('seq','plus'): return all(nullable(x,known) for x in a)
        if op=='alt': return any(nullable(x,known) for x in a)
        return False
    def productive(n,known):
        op,*a=n
        if op=='ref': return a[0] in known
        if op in ('lit','token','opt','star'): return True
        return (any if op=='alt' else all)(productive(x,known) for x in a)
    def fixed(fn):
        known=set()
        while True:
            new=known|{k for k,n in rules.items() if fn(n,known)}
            if new==known:return known
            known=new
    require(fixed(productive)==set(rules),'nonproductive rule'); null=fixed(nullable)
    def left(n):
        op,*a=n
        if op=='ref':return {a[0]}
        if op in ('lit','token'):return set()
        if op in ('opt','star','plus'):return left(a[0])
        out=set()
        for x in a:
            out|=left(x)
            if op=='seq' and not nullable(x,null):break
        return out
    def repeat(n):
        op,*a=n
        if op in ('star','plus'):require(not nullable(a[0],null),'nullable repetition')
        if op not in ('lit','token','ref'):
            for x in a:repeat(x)
    for k,n in rules.items():
        repeat(n); seen=set(); todo=list(left(n))
        while todo:
            x=todo.pop(); require(x!=k,'left recursion')
            if x not in seen:seen.add(x);todo.extend(left(rules[x])-seen)
    return True

def safe_name(n):
    require(isinstance(n,str) and re.fullmatch(r'[A-Za-z_][A-Za-z_0-9]*(?:/[A-Za-z_][A-Za-z_0-9]*)*\.aipp',n),'invalid source path')
    return n

TOTAL=16*LIMIT

def open_beneath(fd,name):
    import ctypes,platform,errno
    require(platform.system()=='Linux' and platform.machine() in ('x86_64','aarch64'),'openat2 unavailable')
    class How(ctypes.Structure):
        _fields_=[('flags',ctypes.c_uint64),('mode',ctypes.c_uint64),('resolve',ctypes.c_uint64)]
    how=How(os.O_RDONLY|os.O_CLOEXEC|os.O_NONBLOCK,0,0x01|0x02|0x04|0x08)
    libc=ctypes.CDLL(None,use_errno=True);libc.syscall.restype=ctypes.c_long
    result=libc.syscall(ctypes.c_long(437),ctypes.c_int(fd),ctypes.c_char_p(os.fsencode(name)),ctypes.byref(how),ctypes.c_size_t(ctypes.sizeof(how)))
    if result<0:
        err=ctypes.get_errno();raise OSError(err,os.strerror(err),name)
    return result


def read_at(root,name,limit):
    if name != "aiplus.lock.json": safe_name(name)
    require(0<=limit<=LIMIT,"read limit")
    fd=os.dup(root) if isinstance(root,int) else os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        dev=os.fstat(fd).st_dev
        f=open_beneath(fd,name)
        with os.fdopen(f,'rb') as stream:
            s=os.fstat(stream.fileno());require(stat.S_ISREG(s.st_mode) and s.st_nlink==1 and s.st_dev==dev,'not a private same-device regular file');data=stream.read(limit+1)
        require(len(data)<=limit,'file size limit');return data
    finally:os.close(fd)

def snapshot(root,lock,entry,pin):
    require(len(lock)<=LIMIT and re.fullmatch('[0-9a-f]{64}',pin or '') and sha(lock)==pin,'lock pin mismatch')
    obj=decode(lock);require(set(obj)=={'schema','entry','files'} and type(obj['schema']) is int and obj['schema']==1 and obj['entry']==entry,'lock schema/entry')
    files=obj['files'];require(isinstance(files,dict) and 1<=len(files)<=256 and entry in files,'lock inventory')
    fd=os.dup(root) if isinstance(root,int) else os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        out={};remaining=TOTAL
        for name,h in files.items():
            safe_name(name);require(isinstance(h,str) and re.fullmatch('[0-9a-f]{64}',h),'invalid hash')
            data=read_at(fd,name,min(LIMIT,remaining));remaining-=len(data)
            require(sha(data)==h,'dependency hash mismatch: '+name);out[name]=data
        return out
    finally:os.close(fd)

def locked_check(binary,root,entry,pin,binary_pin):
    safe_name(entry);require('/' not in entry,'entry must be at project root')
    require(re.fullmatch('[0-9a-f]{64}',binary_pin or ''),'compiler pin required')
    fd=os.open(root,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:files=snapshot(fd,read_at(fd,'aiplus.lock.json',LIMIT),entry,pin)
    finally:os.close(fd)
    # Copy exactly the verified executable bytes; never execute original path again.
    with os.fdopen(os.open(binary,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK),'rb') as f:
        require(stat.S_ISREG(os.fstat(f.fileno()).st_mode),'compiler must be regular file'); executable=f.read(64*LIMIT+1)
    require(len(executable)<=64*LIMIT and sha(executable)==binary_pin,'compiler hash mismatch')
    with tempfile.TemporaryDirectory(prefix='aiplus-locked-') as td:
        base=pathlib.Path(td);exe=base/'compiler';exe.write_bytes(executable);exe.chmod(0o500)
        for name,data in files.items():
            p=base/name;p.parent.mkdir(parents=True,exist_ok=True);p.write_bytes(data)
        return subprocess.run([str(exe),'check-project',str(base/entry)],cwd=base,env={'PATH':'/usr/bin:/bin','LANG':'C'},timeout=30).returncode

def main():
    p=argparse.ArgumentParser();s=p.add_subparsers(dest='cmd',required=True)
    g=s.add_parser('grammar');g.add_argument('file',type=pathlib.Path)
    c=s.add_parser('check');c.add_argument('--binary',required=True);c.add_argument('--root',required=True);c.add_argument('--entry',default='main.aipp');c.add_argument('--lock-sha256',required=True);c.add_argument('--binary-sha256',required=True)
    a=p.parse_args()
    try:
        if a.cmd=='grammar':
            with a.file.open('rb') as f:data=f.read(LIMIT+1)
            require(len(data)<=LIMIT,'grammar size limit');validate(decode(data));print('grammar OK');return 0
        return locked_check(a.binary,a.root,a.entry,a.lock_sha256,a.binary_sha256)
    except (ValueError,OSError,TypeError,KeyError,RecursionError,subprocess.TimeoutExpired) as e:print('TBC001: '+str(e),file=__import__('sys').stderr);return 1
if __name__=='__main__':raise SystemExit(main())
