# v4chain.py <deadline HH:MM> <step> [<step>...]: runs voices4's steps one after another at the lowest priority, each
# again while it stops for the card (exit 75: someone else wanted it), waiting while the card is taken; until the
# deadline. A step: "vx|cb script args..." (the venv, then the script and its arguments). Log: chain.log.
import os, sys, time, subprocess, datetime
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from v4lib import *
low()
dl = datetime.datetime.combine(datetime.date.today(), datetime.time(*map(int, sys.argv[1].split(':'))))
PY = {'vx': W + '/vx/Scripts/python.exe', 'cb': W + '/cb/Scripts/python.exe'}
for step in sys.argv[2:]:
    venv, *args = step.split()
    while True:
        if datetime.datetime.now() > dl or stop_asked():
            log('deadline or STOP: chain ends before', step); sys.exit(0)
        why = (game() or foreign_lock() or integration_gpu() or gpu_wanted() or others_busy() or (card_free_mb()[1] > int(os.environ.get('V4_BASE_MB', '3200')) and 'card in use')
               or (commit_gb() > float(os.environ.get('V4_COMMIT_GB', '55')) and 'memory: %.0f GB committed' % commit_gb()))
        if why:
            log('waiting for the card:', why); time.sleep(60); continue
        log('step', step)
        r = subprocess.run([PY[venv], '-u', W + '/' + args[0]] + args[1:], creationflags=0x40 | 0x08000000)
        log('step', step, 'exit', r.returncode)
        if r.returncode == 75:
            time.sleep(90); continue
        break
log('CHAIN DONE')
