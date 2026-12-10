"""Collect actual evidence. Never approve R1 based on the limited executable suite."""
import os, argparse, hashlib, json, pathlib, platform, re, shutil, subprocess, tempfile
P=pathlib.Path(__file__).resolve().parents[1]
a=argparse.ArgumentParser();a.add_argument('--out',default='evidence-r1');a=a.parse_args();out=pathlib.Path(a.out).resolve();out.mkdir(parents=True,exist_ok=True)
rows=[]
build_dir=tempfile.TemporaryDirectory(prefix='aiplus-rc-build-')
env=dict(os.environ,CARGO_TARGET_DIR=build_dir.name)
from source_inventory import source_hashes as collect_source_hashes, release_version
VERSION=release_version(P)
source_hashes=collect_source_hashes(P)
(out/'source-results.json').unlink(missing_ok=True)
def execute(name,cmd,timeout=180):
    try:
        x=subprocess.run(cmd,cwd=P,env=env,capture_output=True,text=True,errors='replace',timeout=timeout)
        r=dict(id=name,status='PASS' if x.returncode==0 else 'FAIL',exit=x.returncode,stdout=x.stdout,stderr=x.stderr)
    except (OSError,subprocess.TimeoutExpired) as e:r=dict(id=name,status='BLOCKED',error=str(e))
    rows.append(r);return r
execute('runtime:heap_cycle_roots',['cargo','test','--locked','--offline','--test','rsc294','heap_cycle_roots','--','--exact'])
execute('runtime:byte_budget',['cargo','test','--locked','--offline','--test','rsc294','byte_budget','--','--exact'])
execute('runtime:invalid_root_atomic',['cargo','test','--locked','--offline','--test','rsc294','invalid_root_atomic','--','--exact'])
for case in json.loads((P/'conformance/RUNTIME_CASES.json').read_text()):
    if case.get('suite'): execute('runtime:'+case['id'],['cargo','test','--locked','--offline','--test',case['suite'],case['test'],'--','--exact'])
execute('ecv29723',['cargo','test','--locked','--offline','--test','ecv29723'])
execute('rsp29724',['cargo','test','--locked','--offline','--test','rsp29724'])
execute('uce29725',['cargo','test','--locked','--offline','--test','uce29725'])
execute('eam297253',['cargo','test','--locked','--offline','--test','eam297253'])
execute('psv297254',['cargo','test','--locked','--offline','--test','psv297254'])
execute('dcr297256',['cargo','test','--locked','--offline','--test','dcr297256'])
execute('rtw2972514',['cargo','test','--locked','--offline','--test','rtw2972514'])
execute('lpc2972515',['cargo','test','--locked','--offline','--test','lpc2972515'])
execute('rle2972516',['cargo','test','--locked','--offline','--test','rle2972516'])
execute('elr2972517',['cargo','test','--locked','--offline','--test','elr2972517'])
execute('rir2972518',['cargo','test','--locked','--offline','--test','rir2972518'])
execute('roc2972521',['cargo','test','--locked','--offline','--test','roc2972521'])
execute('mac2972522',['cargo','test','--locked','--offline','--test','mac2972522'])
execute('ifp2972528',['cargo','test','--locked','--offline','--lib','ifp_'])
execute('pac2972546',['cargo','test','--locked','--offline','--lib','pac_'])
execute('prc29725461',['cargo','test','--locked','--offline','--lib','prc_'])
execute('tac2972547',['cargo','test','--locked','--offline','--lib','tac_'])
execute('ipv2972548',['cargo','test','--locked','--offline','--lib','ipv_'])
execute('fallback29725451',['cargo','test','--locked','--offline','--lib','frc_fallback_'])
execute('rrf2972545',['cargo','test','--locked','--offline','--lib','rrf_'])
execute('dlc2972544',['cargo','test','--locked','--offline','--lib','dlc_'])
execute('its2972543',['cargo','test','--locked','--offline','--lib','its_'])
execute('ecp2972541',['cargo','test','--locked','--offline','--lib','ecp_'])
execute('aca2972540',['cargo','test','--locked','--offline','--lib','aca_'])
execute('hda29725391',['cargo','test','--locked','--offline','--lib','hda_'])
execute('ich2972539',['cargo','test','--locked','--offline','--lib','ich_'])
execute('nci2972538',['cargo','test','--locked','--offline','--lib','nci_'])
execute('rta29725371',['cargo','test','--locked','--offline','--lib','rta_'])
execute('pva2972537',['cargo','test','--locked','--offline','--lib','pva_'])
execute('rca2972535',['cargo','test','--locked','--offline','--lib','rca_'])
execute('cpi2972534',['cargo','test','--locked','--offline','--lib','cpi_'])
execute('hsr2972533',['cargo','test','--locked','--offline','--lib','hsr_'])
execute('eca2972532',['cargo','test','--locked','--offline','--lib','eca_'])
execute('efp2972531',['cargo','test','--locked','--offline','--lib','efp_'])
execute('mfp2972530',['cargo','test','--locked','--offline','--lib','mfp_'])
execute('cfp2972529',['cargo','test','--locked','--offline','--lib','cfp_'])
execute('afc2972527',['cargo','test','--locked','--offline','--lib','afc_'])
execute('slr2972526',['cargo','test','--locked','--offline','--lib','slr_'])
execute('frs2972525',['cargo','test','--locked','--offline','--lib','frs_'])
execute('fcs2972524',['cargo','test','--locked','--offline','--lib','fcs_'])
execute('cfr2972523',['cargo','test','--locked','--offline','--lib','cfr_'])
execute('olf2972520',['cargo','test','--locked','--offline','--test','olf2972520'])
execute('tor2972519',['cargo','test','--locked','--offline','--test','tor2972519'])
execute('tcl2972513',['cargo','test','--locked','--offline','--test','tcl2972513'])
execute('tef2972512',['cargo','test','--locked','--offline','--test','tef2972512'])
execute('esl2972511',['cargo','test','--locked','--offline','--test','esl2972511'])
execute('usc_pressure',['cargo','test','--locked','--offline','--lib','usc_actual_pressure_pair_removal'])
execute('usc2972510',['cargo','test','--locked','--offline','--test','usc2972510'])
execute('ies297259',['cargo','test','--locked','--offline','--test','ies297259'])
execute('ehp297258',['cargo','test','--locked','--offline','--test','ehp297258'])
execute('ils297257',['cargo','test','--locked','--offline','--test','ils297257'])
execute('erh2972551',['cargo','test','--locked','--offline','--test','erh2972551'])
execute('tsr297255',['cargo','test','--locked','--offline','--test','tsr297255'])
execute('ecs297252',['cargo','test','--locked','--offline','--test','ecs297252'])
execute('ucv297251',['cargo','test','--locked','--offline','--test','ucv297251'])
execute('rcs29722',['cargo','test','--locked','--offline','--test','rcs29722'])
execute('fac296_selftest',['python3','conformance/fac296_test.py'])
execute('rsh2972_selftest',['python3','-O','conformance/rsh2972_test.py'])
execute('tbc2971_selftest',['python3','conformance/tbc2971_test.py'])
execute('mic2951_selftest',['python3','conformance/mic2951_test.py'])
execute('sec2952_selftest',['python3','conformance/sec2952_test.py'])
execute('rsc294',['cargo','test','--locked','--offline','--test','rsc294'])
execute('frc_decimal_corpus',['cargo','test','--locked','--offline','--test','frc293'])
execute('stb_freeze',['python3','conformance/stb_check.py'])
execute('atomic_gate_selftest',['python3','conformance/atomic_gate_test.py'])
execute('rsc281',['cargo','test','--locked','--offline','--test','rsc281'])
execute('sra282',['cargo','test','--locked','--offline','--test','sra282'])
execute('rss285',['cargo','test','--locked','--offline','--test','rss285'])
execute('ecf284',['cargo','test','--locked','--offline','--test','ecf284'])
execute('fsa283',['cargo','test','--locked','--offline','--test','fsa283'])
execute('stb28',['cargo','test','--locked','--offline','--test','stb28'])
execute('rtm_structure',['python3','conformance/validate_suite.py'])
execute('rust_version',['rustc','--version']);execute('cargo_version',['cargo','--version'])
for name,cmd in [('cargo_check',['cargo','check','--locked','--offline']),('cargo_test',['cargo','test','--locked','--offline']),('cargo_build',['cargo','build','--release','--locked','--offline'])]:execute(name,cmd)
built=rows[-1]['status']=='PASS';binary=pathlib.Path(build_dir.name)/'release/aiplus'
built=built and binary.is_file()
if built:
    v=execute('binary_version',[str(binary),'--version']);built=v.get('exit')==0 and v.get('stdout')=='aiplus '+VERSION+'\n'
    if not built:v['status']='FAIL'
else:rows.append(dict(id='binary_version',status='BLOCKED',error='fresh release build unavailable'))
if built:
    execute('fac_cli_determinism',['python3','conformance/fac_cli.py',str(binary)])
    for case in ['grammar_valid','grammar_invalid','missing','correct','tamper','direct']:
        execute('crs:'+case,['python3','-O','conformance/crs_cli.py',case,str(binary)])
    execute('tbc2971_locked_cli',['python3','conformance/tbc_cli.py',str(binary)])
    execute('source_acceptance',[ 'python3','conformance/run_r1.py',str(binary),'--out',str(out/'source-results.json')])
else:rows.append(dict(id='source_acceptance',status='BLOCKED',error='fresh release build unavailable'))
execute('resource_language',['cargo','test','--locked','--offline','--test','resource_language'])
execute('qualified_modules',['cargo','test','--locked','--offline','--test','modules'])
execute('resource_security',['cargo','test','--locked','--offline','--test','resource_security'])
execute('wp01',['cargo','test','--locked','--offline','--test','wp01'])
execute('debt27',['cargo','test','--locked','--offline','--test','debt27'])
execute('lifecycle26',['cargo','test','--locked','--offline','--test','lifecycle26'])
execute('precise_gc',['cargo','test','--locked','--offline','--test','precise_gc'])
execute('memory_budget',['cargo','test','--locked','--offline','--test','memory_budget'])
execute('core_closure',['cargo','test','--locked','--offline','--test','core_closure'])
execute('runtime_safety',['cargo','test','--locked','--offline','--test','runtime_safety'])
execute('hardening',['cargo','test','--locked','--offline','--test','hardening'])
execute('mir_resources',['cargo','test','--locked','--offline','--test','mir_resources'])
with tempfile.TemporaryDirectory() as td:
    for c in json.loads((P/'conformance/differential.json').read_text()):
        for mode in ('run','run-mir'):
            name=c['id']+':'+mode
            if not built:rows.append(dict(id=name,status='BLOCKED',error='fresh release build unavailable'));continue
            f=pathlib.Path(td)/'case.aipp';f.write_text(c['source'])
            r=execute(name,[str(binary),*(['--allow-read',str(P)] if c['id'].startswith('file_') else []),mode,str(f)],10)
            if 'exit' in r:
                codes=re.findall(r'\b(?:LEX|PAR|SEM|RUN|MIR|GEN|MOD)\d{3}\b',r['stderr'])
                r['status']='PASS' if r['exit']==c['exit'] and r['stdout']==c['stdout'] and codes==([c['diagnostic']] if c['diagnostic'] else []) and (c['diagnostic'] or not r['stderr']) else 'FAIL'
for c in json.loads((P/'conformance/differential.json').read_text()):
    if c['diagnostic']:
        pair=[r for r in rows if r['id'] in (c['id']+':run',c['id']+':run-mir')]
        if len(pair)==2 and all(r['status']=='PASS' for r in pair) and pair[0]['stderr']!=pair[1]['stderr']:
            pair[1]['status']='FAIL';pair[1]['error']='diagnostic source span/message mismatch'
report=dict(version=VERSION,source_sha256=source_hashes,platform=platform.platform(),binary_sha256=hashlib.sha256(binary.read_bytes()).hexdigest() if built else None,results=rows,gate='APPROVAL BLOCKED',reason='Full R1 scope, independent approval and atomic evidence remain open')
# Link supplementary atomic cases to actual differential execution evidence.
by_id={r['id']:r for r in rows}
atomic=[]
for case in json.loads((P/'conformance/managed_atomic.json').read_text()):
    key=case['evidence'].removeprefix('report.json:')
    result=by_id.get(key)
    atomic.append(dict(id=case['id'],requirement=case['requirement'],evidence=key,status=result['status'] if result else 'NOT-RUN'))
report['supplementary_atomic_evidence']=atomic
(out/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps({s:sum(r['status']==s for r in rows) for s in ('PASS','FAIL','BLOCKED')},indent=2));print(report['gate']);build_dir.cleanup();raise SystemExit(1)
