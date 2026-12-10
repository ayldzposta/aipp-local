"""R1 CLI observations; no AOT or network isolation claim."""
import pathlib,subprocess,tempfile,sys,re,json

def run(binary):
    with tempfile.TemporaryDirectory() as t:
        p=pathlib.Path(t)/'main.aipp'
        def call(mode,source):
            p.write_bytes(source)
            return subprocess.run([str(binary),mode,str(p)],capture_output=True,timeout=10)
        def triple(mode,source):
            x=call(mode,source);return x.returncode,x.stdout,x.stderr
        a=b'fn main(){print(1)}'; b=b'fn main(){print(2)}'
        first=triple('ast',a); second=triple('ast',a); changed=triple('ast',b)
        if first[0]!=0 or first[2] or first!=second or changed[0]!=0 or changed[2] or changed[1]==first[1]: raise ValueError('AST determinism/change oracle')
        bad=b'fn main(){'; x=triple('check',bad); y=triple('check',bad)
        if x!=y or x[0]!=1 or x[1] or not re.search(rb'\bPAR001\b',x[2]): raise ValueError('diagnostic determinism oracle')
        for mode in ('run','run-mir'):
            if triple(mode,a)!=(0,b'1\n',b'') or triple(mode,b)!=(0,b'2\n',b''):raise ValueError('stale output oracle')
        print(json.dumps({'ast_repeat':'PASS','diagnostic_repeat':'PASS','changed_input':'PASS','scope':'R1 CLI only'}))
if __name__=='__main__':run(pathlib.Path(sys.argv[1]).resolve())
