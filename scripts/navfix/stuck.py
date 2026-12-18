# stuck.py <lstrace.csv> [pairs json from navlinks.py --json]: stuck time from a bot_ls_trace 1 run - seconds a live bot
# meant to be going somewhere (not buying, hiding, holding, idle or fighting) moved less than 30 units in the last 5 s -
# per bot-minute, and the part of it within 250 of a link the clean took out (the floor under the wall it would climb)
import sys, json, math, collections
MOVING = {'Hunt', 'MoveTo', 'InvestigateNoise', 'FollowLeader', 'EscapeFromBomb', 'FetchBomb', 'PlantBomb', 'DefuseBomb', 'Rescue', 'Retreat'}
rows = collections.defaultdict(list)
for ln in open(sys.argv[1], encoding='latin-1', errors='replace'):
    if ln.startswith('#') or ',' not in ln: continue
    p = ln.rstrip('\n').split(',')
    try: t = float(p[0]); i = int(p[1]); st = p[3]; x, y, z, hp = float(p[-8]), float(p[-7]), float(p[-6]), float(p[-5])
    except (ValueError, IndexError): continue
    rows[i].append((t, st, x, y, z, hp))
spots = []
if len(sys.argv) > 2:
    for r in json.load(open(sys.argv[2])):
        if r['kind'] in ('none', 'fall-deadly'): spots.append(r['pa'])
stuck = near = alive = 0.0
for i, rs in rows.items():
    rs.sort()
    for k in range(1, len(rs)):
        t, st, x, y, z, hp = rs[k]; dt = t - rs[k - 1][0]
        if dt <= 0 or dt > 1.5 or hp <= 0: continue
        alive += dt
        if st not in MOVING: continue
        j = k
        while j > 0 and t - rs[j - 1][0] <= 5.0: j -= 1
        if t - rs[j][0] < 4.5: continue
        if math.dist((x, y, z), rs[j][2:5]) < 30:
            stuck += dt
            if any(math.hypot(x - s[0], y - s[1]) < 250 and abs(z - s[2]) < 80 for s in spots): near += dt
mins = alive / 60 or 1
print('bot-minutes %.0f, stuck %.0f s (%.1f s a bot-minute), by taken-out links %.0f s' % (alive / 60, stuck, stuck / mins, near))
