# par.py <jobs.json> <results.json> [workers]: evalsay.py over a jobs file in 1-2 processes on the card at once (the
# card sat at 20-40% with one: ls-tts + Whisper one line at a time). The jobs are dealt alternately; the second runs as
# evalsay's "worker" (no lock of its own, its own port), both leave the card for F:/gpu-want / the owner's game
# (YIELD_EXIT). Results merged into <results.json>; "PAR DONE" once every job is done.
import os, sys, json, subprocess
W = os.environ.get('VR_W', 'S:/ls-agents/voiceremake')
JF, RF = sys.argv[1], sys.argv[2]; N = int(sys.argv[3]) if len(sys.argv) > 3 else int(os.environ.get('VR_PAR', '2'))
J = json.load(open(JF, encoding='utf-8'))
load = lambda p: json.load(open(p, encoding='utf-8')) if os.path.exists(p) else {}
res = load(RF)
parts = [f'{os.path.splitext(RF)[0]}_p{i}.json' for i in range(N)]
for p in parts:
    res.update(load(p))
todo = [j for j in J['jobs'] if not (res.get(j['id']) or {}).get('done')]
print(len(todo), 'jobs to do of', len(J['jobs']), 'in', N, 'workers', flush=True)
procs = []; logs = []
os.environ['VR_KEEPLOCK'] = '1'
if todo:
    for i in range(N):
        mine = todo[i::N]
        if not mine:
            continue
        jf = f'{os.path.splitext(JF)[0]}_p{i}.json'
        json.dump(dict(J, jobs=mine, port=J['port'] + 10 * i, worker=i > 0), open(jf, 'w', encoding='utf-8'), ensure_ascii=False)
        lp = f'{os.path.splitext(RF)[0]}_p{i}.log'; logs.append((lp, os.path.getsize(lp) if os.path.exists(lp) else 0))
        log = open(lp, 'a', encoding='utf-8')
        procs.append(subprocess.Popen([sys.executable, '-u', W + '/evalsay.py', jf, parts[i]], stdout=log, stderr=subprocess.STDOUT, creationflags=0x4000))
        if i == 0:
            import time
            time.sleep(90)   # (the first takes the lock and loads its models before the second starts)
    for p in procs:
        p.wait()
for p in parts:
    res.update(load(p))
tmp = RF + '.tmp'; json.dump(res, open(tmp, 'w', encoding='utf-8'), ensure_ascii=False, indent=1); os.replace(tmp, RF)
left = [j for j in J['jobs'] if not (res.get(j['id']) or {}).get('done')]
print(len(left), 'jobs left;', sum(1 for j in J['jobs'] if (res.get(j['id']) or {}).get('ok')), 'pass', flush=True)
said = ''
for lp, at in logs:
    with open(lp, encoding='utf-8', errors='replace') as f:
        f.seek(at); said += f.read()
if not left:
    print('PAR DONE')
elif 'yielding' in said or 'STOP' in said or os.path.exists(W + '/STOP'):
    print('yielding (par)')
else:
    print('PAR INCOMPLETE: a worker ended without finishing (see', ', '.join(lp for lp, _ in logs) + ')')
