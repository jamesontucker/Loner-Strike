# hnsan.py <res dir> <label>... : Hide and Seek sim numbers from hns_probe (HNSP) lines and the server log.
# Per run: rounds, seeker wins, catches (CT knife kills of Ts) a round, falls to death a round by team,
# hiders that ever got 500+ units from their spawn point (and 1000+), median time to get 300 away,
# hiders still within 400 of spawn at their end (death or round end), stuck bot-seconds a round
# (4 s with under 40 units moved, not held by gm_botnav, after the hide time; seekers and hiders apart),
# ladder hangs (on a ladder 3 s+ with under 24 units of height change), chase stats when a seeker is near.
import sys, os, re, glob, collections, math, statistics as st

HIDE = 10.0  # hns_hidetime

def parse(files):
    rounds = []; cur = None
    for f in files:
        for line in open(f, encoding='latin-1'):
            if 'HNSP_NEWROUND' in line:
                cur = dict(t0=None, samples=collections.defaultdict(list), kills=0, falls=collections.Counter(), win=None, hider_end={}, tk=0)
                rounds.append(cur); continue
            if cur is None: continue
            if 'HNSP_ROUND' in line:
                cur['t0'] = float(line.split('HNSP_ROUND')[1].split()[0]); continue
            m = re.search(r'HNSP ([\d.]+) (\d+) (\d) (-?\d+) (-?\d+) (-?\d+) (\d+) (\d) (-?\d+) (-?\d+)', line)
            if m:
                t, i, tm, x, y, z, mt, og, hp, s = m.groups()
                cur['samples'][(int(i), int(tm))].append((float(t), float(x), float(y), float(z), int(mt), int(og), int(hp), int(s)))
                continue
            if 'triggered "Terrorists_Win"' in line: cur['win'] = 'T'
            elif 'triggered "CTs_Win"' in line: cur['win'] = 'CT'
            elif 'committed suicide with "world"' in line:
                cur['falls']['T' if '<TERRORIST>' in line else 'CT'] += 1
            elif ' killed ' in line and '<CT>" killed' in line and '<TERRORIST>"' in line.split(' killed ')[1]:
                cur['kills'] += 1
    return [r for r in rounds if r['win'] and r['t0'] is not None]

def d3(a, b): return math.sqrt((a[1]-b[1])**2 + (a[2]-b[2])**2 + (a[3]-b[3])**2)

def analyze(lab, rounds):
    n = len(rounds); cw = sum(r['win'] == 'CT' for r in rounds)
    hiders = left500 = left1000 = endnear = 0; t300 = []
    stuck = {1: 0.0, 2: 0.0}; ladder_hangs = {1: 0, 2: 0}; ladder_hang_s = {1: 0.0, 2: 0.0}
    held = 0.0; hidersamples = 0
    near_s = 0; near_cnt = 0
    for r in rounds:
        t0 = r['t0']
        samp_ct = {k: v for k, v in r['samples'].items() if k[1] == 2}
        for (i, tm), ss in r['samples'].items():
            ss = [s for s in ss if s[0] >= t0 - 0.6]
            if len(ss) < 3: continue
            sp = ss[0]
            if tm == 1:
                hiders += 1
                md = max(d3(s, sp) for s in ss)
                left500 += md >= 500; left1000 += md >= 1000
                tt = next((s[0] - t0 for s in ss if d3(s, sp) >= 300), None)
                if tt is not None: t300.append(tt)
                endnear += d3(ss[-1], sp) < 400
                for s in ss:
                    if s[0] > t0 + HIDE:
                        hidersamples += 1; held += s[7] == 5
            # stuck: 4 s windows (8 samples) under 40 units, not held, after the hide time
            k = 0
            while k + 8 < len(ss):
                a, b = ss[k], ss[k + 8]
                if a[0] > t0 + HIDE and b[0] - a[0] < 4.6 and d3(a, b) < 40 and all(s[7] != 5 for s in ss[k:k + 9]) and b[6] > 0:
                    stuck[tm] += 4.0; k += 8
                else:
                    k += 1
            # ladder hangs
            k = 0
            while k < len(ss):
                if ss[k][4] == 5:
                    j = k
                    while j + 1 < len(ss) and ss[j + 1][4] == 5: j += 1
                    dur = ss[j][0] - ss[k][0]
                    if dur >= 3.0 and abs(ss[j][3] - ss[k][3]) < 24:
                        ladder_hangs[tm] += 1; ladder_hang_s[tm] += dur
                    k = j + 1
                else:
                    k += 1
    # chase numbers (Ts): moving share after the hide time, survival, chases (a CT within 400) and escapes (then
    # no CT within 900 for 5 s, alive)
    mov = movn = 0; surv = []; chases = escapes = 0; neard = []
    for r in rounds:
        t0 = r['t0']
        cts = {k: {round(s[0], 1): s for s in v} for k, v in r['samples'].items() if k[1] == 2}
        tend = max((s[0] for v in r['samples'].values() for s in v), default=t0)
        for (i, tm), ss in r['samples'].items():
            if tm != 1: continue
            ss = [s for s in ss if s[0] >= t0 + HIDE]
            if len(ss) < 2: continue
            for a, b in zip(ss, ss[1:]):
                if b[0] - a[0] < 0.7:
                    movn += 1; mov += math.hypot(b[1] - a[1], b[2] - a[2]) / (b[0] - a[0]) > 150
            surv.append(ss[-1][0] - t0)
            inchase = False; farsince = None
            for s in ss:
                t = round(s[0], 1); dmin = 99999
                for v in cts.values():
                    c = v.get(t)
                    if c and c[6] > 0: dmin = min(dmin, d3(s, c))
                if dmin < 99999: neard.append(dmin)
                if not inchase and dmin < 400: inchase = True; chases += 1; farsince = None
                elif inchase:
                    if dmin > 900:
                        farsince = farsince or s[0]
                        if s[0] - farsince >= 5: escapes += 1; inchase = False
                    else: farsince = None
    chase_line = ('           chase: T moving>150 %.0f%% of samples, median T alive after hide %.0f s, chases/rd %.1f escaped %.0f%%, median T-to-nearest-CT %.0f' % (
        100 * mov / max(movn, 1), st.median(surv) if surv else 0, chases / max(n, 1), 100 * escapes / max(chases, 1), st.median(neard) if neard else 0))
    kills = sum(r['kills'] for r in rounds); fT = sum(r['falls']['T'] for r in rounds); fC = sum(r['falls']['CT'] for r in rounds)
    p = cw / max(n, 1); se = math.sqrt(p * (1 - p) / max(n, 1)) * 100
    print('%-10s rounds %3d  seekers win %3.0f%% +- %2.0f  catches/rd %.2f  falls-to-death/rd T %.2f CT %.2f' % (lab, n, 100 * p, se, kills / max(n, 1), fT / max(n, 1), fC / max(n, 1)))
    print('           hiders %d: left spawn 500+ %.0f%%, 1000+ %.0f%%, median t to 300 away %s s, ended within 400 of spawn %.0f%%, held(hidden) share after hide time %.0f%%' % (
        hiders, 100 * left500 / max(hiders, 1), 100 * left1000 / max(hiders, 1), ('%.1f' % st.median(t300)) if t300 else '-', 100 * endnear / max(hiders, 1), 100 * held / max(hidersamples, 1)))
    print('           stuck bot-s/rd: seekers %.1f hiders %.1f | ladder hangs/rd seekers %.2f (%.0f s) hiders %.2f (%.0f s)' % (
        stuck[2] / max(n, 1), stuck[1] / max(n, 1), ladder_hangs[2] / max(n, 1), ladder_hang_s[2], ladder_hangs[1] / max(n, 1), ladder_hang_s[1]))
    print(chase_line)
    return dict(n=n, cw=cw)

if __name__ == '__main__':
    R = sys.argv[1]
    for lab in sys.argv[2:]:
        files = sorted(glob.glob(os.path.join(R, lab, 'L*.log')))
        analyze(lab, parse(files))
