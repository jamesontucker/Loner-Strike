# jcheckall.py <slot0> <map>...: jcheck for each map in parallel, one slot each from slot0 up
import subprocess, sys
s0 = int(sys.argv[1]); ps = []
for i, m in enumerate(sys.argv[2:]):
    ps.append(subprocess.Popen([sys.executable, r'S:\ls-agents\hns201\jumps\jcheck.py', str(s0 + i), m]))
for p in ps:
    p.wait(timeout=4 * 3600)
open(r'S:\ls-agents\hns201\jumps\checked\ALLDONE', 'w').write('done\n')
