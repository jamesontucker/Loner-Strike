# table.py: per map, before (zb/hb, brain 461e2e94) and after (zf/hf, zpclimb) - the climb test and the human bots
import subprocess, os, re, sys
S = os.path.dirname(os.path.abspath(__file__)); R = sys.argv[1] if len(sys.argv) > 1 else S + '/res'	# (the results fetched from the PC, a folder per label)
maps = ['zm_ice_attack3', 'zm_deko2', 'zm_zod_labtest', 'zm_silent_hill', 'zm_tehina', 'de_dust2']
def run(tool, *a):
    try: return subprocess.run(['python3', S + '/' + tool] + list(a), capture_output=True, text=True).stdout
    except Exception: return ''
def climb(label):
    f = '%s/%s/zpc.log' % (R, label)
    if not os.path.exists(f): return '-'
    m = re.search(r'ALL: rounds (\d+); up to it (\d+) \((\d+)%, median ([^)]*)\)', run('zpcan.py', f))
    return '%s/%s (%s%%), %s' % (m.group(2), m.group(1), m.group(3), m.group(4)) if m else '-'
def human(label):
    d = '%s/%s' % (R, label)
    if not os.path.exists(d + '/zpc.log'): return '-'
    h = run('hman.py', d + '/zpc.log'); w = run('wins.py', *[d + '/' + x for x in os.listdir(d) if x.startswith('L') and x.endswith('.log')]); k = run('holdan.py', d + '/lstrace.csv')
    hg = re.search(r'high ground \(40\+ drop beside\) (\d+)%', h); rf = re.search(r'under a roof (\d+)%', h)
    ho = re.search(r'holding a holdout (\d+)%', k); wn = re.search(r'rounds (\d+): humans won (\d+)', w)
    return 'hold %s%%, high %s%%, roof %s%%, won %s/%s' % (ho.group(1) if ho else '?', hg.group(1) if hg else '?', rf.group(1) if rf else '?',
        wn.group(2) if wn else '?', wn.group(1) if wn else '?')
print('| map | zombies up to the climbed person, before | after | human bots before | after |')
print('|---|---|---|---|---|')
for m in maps:
    hb = 'hb_' + m if m not in ('zm_ice_attack3', 'zm_deko2') else {'zm_ice_attack3': 'hb_ice', 'zm_deko2': 'hb_deko'}[m]
    print('| %s | %s | %s | %s | %s |' % (m, climb('zb_' + m), climb('zf_' + m), human(hb), human('hf_' + m)))
