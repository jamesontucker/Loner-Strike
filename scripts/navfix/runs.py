# runs.py <res dir>... [--pairs map=pairs.txt ...]: what a test run on a nav shows - rounds and who won, Zombie Escape's
# round ends and escapes (gm_ze_debug 1), deaths to the world (falls, traps, hurts), and stuck: the brain's link cuts
# (bot_ls_stuck_log 3: ls_stuck_cut) - and how many were on the links the clean took out - and bots still 30 s and more
# (ls_stuck_still, logged every 10 s a bot stays so)
import sys, os, re, glob, collections
args = [a for a in sys.argv[1:] if not a.startswith('--pairs=')]
pairs = {}
for a in sys.argv[1:]:
    if a.startswith('--pairs='):
        m, f = a[8:].split('=', 1)
        pairs[m] = {tuple(map(int, l.split())) for l in open(f) if l.strip()}
print('| run | minutes | rounds | CT / T wins | ZE humans / zombies won, escapes, humans lasted (mean s) | world deaths | stuck cuts (on taken-out links) | bots still 30 s+ (lines) |')
print('|---|---|---|---|---|---|---|---|')
for d in args:
    txt = ''
    for f in sorted(glob.glob(os.path.join(d, 'L*.log'))):
        txt += open(f, encoding='latin-1', errors='replace').read()
    lab = os.path.basename(d.rstrip('/')); mp = lab.split('_', 1)[1] if '_' in lab else lab
    ts = re.findall(r'^L \d\d/\d\d/\d{4} - (\d\d):(\d\d):(\d\d):', txt, re.M)
    mins = 0
    if ts:
        s = [int(h) * 3600 + int(m) * 60 + int(x) for h, m, x in ts]; mins = (max(s) - min(s)) / 60
    rounds = len(re.findall(r'World triggered "Round_End"', txt))
    ct = len(re.findall(r'Team "CT" triggered "', txt)); tt = len(re.findall(r'Team "TERRORIST" triggered "', txt))
    zh = len(re.findall(r'ze: round over, humans win', txt)); zz = len(re.findall(r'ze: round over, zombies win', txt))
    esc = len(re.findall(r'ze: the escape went off', txt))
    lasted = [int(x) for x in re.findall(r'ze: round over, .*? (\d+) s in', txt)]
    last = ', %.0f' % (sum(lasted) / len(lasted)) if lasted else ''
    world = len(re.findall(r'committed suicide with "(world|worldspawn|trigger_hurt)"', txt)) + len(re.findall(r'killed .* with "(trigger_hurt|world)"', txt))
    cuts = re.findall(r'ls_stuck_cut (\d+) (\d+)', txt)
    on = sum(1 for a, b in cuts if (int(a), int(b)) in pairs.get(mp, set()))
    still = len(re.findall(r'ls_stuck_still', txt))
    print('| %s | %.0f | %d | %d / %d | %d / %d, %d%s | %d | %d (%d) | %d |' % (lab, mins, rounds, ct, tt, zh, zz, esc, last, world, len(cuts), on, still))
