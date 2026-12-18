# mkq.py <out.json> <brain> <label prefix> <rounds per spot> [maps...]: zombie-chase jobs, the stand-in at each map's climb spots
import json, sys
SPOTS = {
 'zm_ice_attack3': ['563 375 118 0', '-42 450 105 0', '475 -650 146 0', '2450 63 -68 1', '2650 112 140 0', '1850 125 64 0'],
 'zm_deko2': ['-2588 -141 -132 0', '-1750 1450 -148 0', '-1250 -425 -94 0', '-458 -725 -110 0', '-120 825 -100 1', '-1200 -612 289 0'],
 'zm_zod_labtest': ['625 -275 32 0', '400 -50 96 0', '750 -300 404 0', '1075 100 324 0', '125 350 32 0', '492 -617 320 1'],
 'zm_silent_hill': ['438 349 320 0', '-1900 -1233 284 0', '-1508 1017 196 0', '-1464 -1103 46 1', '-1900 1800 160 0', '-117 -1200 336 0'],
 'zm_tehina': ['2225 -2133 98 0', '1175 -1600 39 0', '-1683 -612 111 0', '1100 337 128 0', '-533 -50 48 0', '200 -1837 12 0'],
 'de_dust2': ['-1825 2425 96 0', '1100 2325 128 0', '-1300 1225 96 1', '-1750 -333 192 0', '-925 2613 0 0', '625 2325 40 0'],
}
args = [a for a in sys.argv[1:] if not a.startswith('--')]
newnav = '--newnav' in sys.argv	# (the zm_ maps on the navs in navnew\, the shipped ones put back after)
humans = '--humans' in sys.argv	# (no stand-in: the bots alone, 12 of them, 14 min a map)
out, brain, pre, reps = args[0], args[1], args[2], int(args[3])
maps = args[4:] or list(SPOTS)
q = []
for m in maps:
    sp = SPOTS[m]
    if not sp: continue
    # (a round per spot, reps times; ~85 s a round at timescale 2, plus the map's start)
    q.append({'label': '%s_%s' % (pre, m), 'map': m, 'mode': 'zombie', 'quota': 10, 'standin': True, 'trace': True, 'brain': brain,
              'spots': ';'.join(sp), 'secs': 40 + 95 * len(sp) * reps,
              'cvars': ['mp_roundtime 2.5', 'zpc_endafter 8', 'zpc_allzombie 1'],
              'cmds': ['sys_timescale 2', 'zp_nem_enabled 0', 'zp_surv_enabled 0', 'zp_swarm_enabled 0', 'zp_plague_enabled 0', 'zp_multi_enabled 0', 'mp_roundtime 2.5', 'zpc_allzombie 1', 'zpc_spots']})
for j in q:
    j['poll'] = 'ls_mode zp status'	# (every minute: the climb searches stay bounded)
    if newnav and j['map'].startswith('zm_'):
        j['navs'] = [['navnew\\%s.nav' % j['map'], '%s.nav' % j['map']], ['navnew\\%s.lsv' % j['map'], '%s.lsv' % j['map']]]
        j['navs_restore'] = [['navbak\\%s.nav' % j['map'], '%s.nav' % j['map']], ['navbak\\%s.lsv' % j['map'], '%s.lsv' % j['map']]]
        j['keepnav'] = []
        if j['map'] == 'zm_tehina': j.pop('navs_restore', None)
    if humans:
        j.update(quota=12, standin=False, secs=840, spots='')
        j['cvars'] = ['mp_roundtime 3', 'zpc_on 0']
        j['cmds'] = ['sys_timescale 2', 'sys_timescale']
        j['endcmds'] = ['ls_mode zp spots', 'ls_mode zp status']
json.dump(q, open(out, 'w'))
print(len(q), 'jobs', sum(j['secs'] for j in q) // 60, 'min')
