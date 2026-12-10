"""Read-only Linux topology and thermal snapshot. Never changes host settings."""
import os,json,pathlib
P=pathlib.Path('/sys/devices/system/cpu')
def read(p):
 try:return p.read_text().strip()
 except OSError:return None
def snapshot(cpu):
 p=P/f'cpu{cpu}'; return dict(cpu=cpu,allowed=sorted(os.sched_getaffinity(0)),siblings=read(p/'topology/thread_siblings_list'),core=read(p/'topology/core_id'),package=read(p/'topology/physical_package_id'),governor=read(p/'cpufreq/scaling_governor'),frequency=read(p/'cpufreq/scaling_cur_freq'),thermal=[dict(type=read(z/'type'),temp=read(z/'temp')) for z in pathlib.Path('/sys/class/thermal').glob('thermal_zone*')],load=os.getloadavg())
if __name__=='__main__':
 import sys
 print(json.dumps(snapshot(int(sys.argv[1])),indent=2))
