# jcheck.py <slot> <map>: every jump link of jumps\out\<map>.jmp tried in the engine, twice (botnav_jumptest, best skill,
# no noise); the links that made it both times to jumps\checked\<map>.jmp with the engine's count. One test server
# (own slot, -nomaster, sv_lan 1, 127.0.0.1), with a hard time limit.
import sys, os, subprocess, json, re, glob, shutil, time
R = r'S:\ls-agents\hns201'; slot = sys.argv[1]; mp = sys.argv[2]
src = R + r'\jumps\out\%s.jmp' % mp
links = [l for l in open(src) if l.strip() and not l.startswith('#')]
D = R + '\\s%s' % slot
shutil.copy(src, D + r'\cstrike\maps\%s.jmp' % mp)
cmds = [[0, 'botnav_debug 1'], [0.5, 'hns_bot_jumps 0']]
t = 2.0
for k in range(len(links)):
    for rep in range(2):
        cmds.append([t, 'botnav_jumptest 1 %d' % k]); t += 3.0
cj = R + r'\jumps\jc_%s.json' % mp
json.dump(cmds, open(cj, 'w'))
lad = open(R + r'\ladtest.py').read().replace(r"R+r'\lad.out'", r"R+r'\lad_%s.out'%mp")
lp = R + r'\jumps\jc_lad_%s.py' % mp
open(lp, 'w').write(lad)
subprocess.run([sys.executable, lp, slot, mp, str(t + 5), cj], timeout=t + 200)
ok = {}; bad = {}
for f in glob.glob(R + r'\res\lad_%s\L2026*.log' % mp):
    for line in open(f, errors='replace'):
        m = re.search(r'JUMP (ok|missed) (\d+) ', line)
        if m:
            d = ok if m.group(1) == 'ok' else bad
            d[int(m.group(2))] = d.get(int(m.group(2)), 0) + 1
os.makedirs(R + r'\jumps\checked', exist_ok=True)
kept = 0
with open(R + r'\jumps\checked\%s.jmp' % mp, 'w', newline='\n') as f:
    f.write(open(src).readline())
    for k, l in enumerate(links):
        if ok.get(k, 0) >= 2 and bad.get(k, 0) == 0:
            f.write(l if l.endswith('\n') else l + '\n'); kept += 1
open(R + r'\jumps\checked\%s.txt' % mp, 'w').write('%s: %d links, %d made it twice in the engine, %d missed at least once, %d never jumped\n' % (
    mp, len(links), kept, len(bad), len(links) - len(set(ok) | set(bad))))
