# wins.py <L*.log>...: Zombie Plague rounds the humans held (won, or alive at the round clock) and the zombies won
# (a round run out on the clock is logged as the map's own end - Hostages_Not_Rescued, Target_Saved, Round_Draw - with
# humans still alive: theirs; Zombie Plague logs the zombies' win as Terrorists_Win only when no human is left)
import sys, collections
n = collections.Counter()
for p in sys.argv[1:]:
    for line in open(p, encoding='latin-1'):
        if 'triggered "CTs_Win"' in line: n['h'] += 1
        elif any(k in line for k in ('triggered "Hostages_Not_Rescued"', 'triggered "Target_Saved"', 'triggered "Round_Draw"', 'triggered "VIP_Not_Escaped"')): n['c'] += 1
        elif 'triggered "Terrorists_Win"' in line: n['z'] += 1
t = n['h'] + n['c'] + n['z']
print('rounds %d: humans held %d (%.0f%%; %d to the clock), zombies %d' % (t, n['h'] + n['c'], 100.0 * (n['h'] + n['c']) / max(1, t), n['c'], n['z']))
