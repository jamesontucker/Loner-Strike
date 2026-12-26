# jrun.py <outdir> <procs> <map>...: jumpfind for each map from the template's maps folder; log to <outdir>\jrun.log
import subprocess, sys, os, time
out, procs, maps = sys.argv[1], sys.argv[2], sys.argv[3:]
here = os.path.dirname(os.path.abspath(__file__))
md = r'S:\ls-agents\hns201\tpl\cstrike\maps'
os.makedirs(out, exist_ok=True)
with open(os.path.join(out, 'jrun.log'), 'a') as log:
    for m in maps:
        t = time.time()
        log.write('%s start %s\n' % (time.strftime('%H:%M:%S'), m)); log.flush()
        try:
            r = subprocess.run([sys.executable, os.path.join(here, 'jumpfind.py'), os.path.join(md, m + '.bsp'), os.path.join(md, m + '.nav'),
                                os.path.join(out, m + '.jmp'), '--procs', procs], capture_output=True, text=True, timeout=3600)
            log.write(r.stdout + r.stderr[-2000:])
        except subprocess.TimeoutExpired:
            log.write('%s timed out\n' % m)
        log.write('%s done %s in %.0f s\n' % (time.strftime('%H:%M:%S'), m, time.time() - t)); log.flush()
    log.write('ALL DONE\n')
