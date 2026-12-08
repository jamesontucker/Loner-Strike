# shared stop rules: commit free under 7.5 GB, the game, STOP; 'late' blocks starting new long work 04:00-09:00
import os,ctypes,subprocess,datetime
class _M(ctypes.Structure): _fields_=[('n',ctypes.c_ulong),('load',ctypes.c_ulong)]+[(x,ctypes.c_ulonglong) for x in('tp','ap','tc','ac','tv','av','ax')]
def free():
    m=_M(); m.n=ctypes.sizeof(_M); ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(m)); return m.ac/2**30
def game(): return b'hl.exe' in subprocess.run(['tasklist','/FI','IMAGENAME eq hl.exe','/NH'],capture_output=True).stdout
def why(start=False):
    f=free()
    if f<(9.5 if start else 7.5): return f'commit free {f:.1f} GB'
    if os.path.exists('F:/ls-tts/STOP'): return 'STOP'
    if game(): return 'game'

import sys as _sys
try: _sys.stdout.reconfigure(encoding="utf-8",errors="replace"); _sys.stderr.reconfigure(encoding="utf-8",errors="replace")
except Exception: pass
