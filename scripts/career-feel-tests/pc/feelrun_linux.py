# feelrun.py <scenario.json>: one Career-night test server for gm_careerfeel (F:\ls-feelp\srv).
# Below normal, 127.0.0.1 only. Stops if the user's own hl.exe runs, commit > 71 GB, or F:\ls-feelp\STOP.
import sys,os,json,time,socket,secrets,subprocess,glob,shutil,ctypes,re
Q=json.load(open(sys.argv[1])); DIR=Q.get('dir','srv')
R=os.path.expanduser('~/feel'); D=R+'/'+DIR; C=D+'/cstrike'; A=C+'/addons/amxmodx'; G=A+'/data/gamemodes'
LAB=Q['label']; OUT=R+'/res/'+LAB
os.makedirs(OUT,exist_ok=True)
for f in glob.glob(OUT+'/*'):
    if os.path.isfile(f): os.remove(f)
LOG=open(OUT+'/run.txt','a')
def say(*a):
    LOG.write(time.strftime('%H:%M:%S ')+' '.join(map(str,a))+'\n'); LOG.flush()
class MS(ctypes.Structure): _fields_=[('l',ctypes.c_ulong),('m',ctypes.c_ulong)]+[(n,ctypes.c_ulonglong) for n in ('tp','ap','tf','af','tv','av','ae')]
def commit_gb():
    m=dict(l.split(':',1) for l in open('/proc/meminfo')); return 64-int(m['MemAvailable'].split()[0])/2**20*0
def user_game(): return []
def rcon(port,pw,cmd):
    s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); s.settimeout(.8); a=('127.0.0.1',port)
    try:
        s.sendto(b'\xff\xff\xff\xffchallenge rcon\n',a); c=s.recv(1024).split()[2].strip(b'\x00\n').decode()
        s.sendto(b'\xff\xff\xff\xffrcon %s "%s" %s\n'%(c.encode(),pw.encode(),cmd.encode()),a); out=b''
        try:
            while True: out+=s.recv(8192)[5:]
        except socket.timeout: pass
        return out.decode('latin-1').replace('\x00','')
    except Exception as e: return 'rcon: '+type(e).__name__
    finally: s.close()
STOPF=R+'/STOP_'+DIR
if os.path.exists(STOPF): os.remove(STOPF)
if user_game(): say('USER GAME RUNNING: not now'); sys.exit(0)
if commit_gb()>67: say('commit %.1f GB: not now'%commit_gb()); sys.exit(0)
w=lambda p,t: open(p,'w',newline='\n').write(t)
# plugins and content
for f in Q.get('plugins',['gm_careerfeel','gm_scrim']):
    shutil.copy(R+'/out/%s.amxx'%f, A+'/plugins/%s.amxx'%f)
if os.path.isdir(R+'/game') and Q.get('content',1):
    for root,dirs,files in os.walk(R+'/game'):
        for fn in files:
            src=os.path.join(root,fn); rel=os.path.relpath(src,R+'/game')
            if rel.startswith('addons/amxmodx/data/lang') or rel.startswith('models') or rel.startswith('sound') or rel.startswith('sprites'):
                dst=os.path.join(C,rel); os.makedirs(os.path.dirname(dst),exist_ok=True); shutil.copy(src,dst)
for gp in Q.get('global_plugins',[]):
    pi=A+'/configs/plugins.ini'; t=open(pi,encoding='latin-1').read()
    if gp not in t: open(pi,'a',encoding='latin-1').write('\n'+gp+'\n')
mode=Q.get('mode','match')
for f in ('lastpreset.txt','premode.txt','crashmap.txt','career_result.json','career_live.json','career_feel_live.json','career_feel_result.json'):
    if os.path.exists(G+'/'+f) and not Q.get('keep_career_files'): os.remove(G+'/'+f)
w(G+'/current.txt',mode+'\n'); w(G+'/modestart.txt',mode+' x ok 0\n'); w(A+'/configs/gamemodes/mappresets.ini','')
pl=open(A+'/configs/gamemodes/%s.plugins.ini'%mode,encoding='latin-1').read()
w(A+'/configs/plugins-gamemode.ini','; feel test\n'+pl+'\n'+''.join(p+'\n' for p in Q.get('extra',[])))
pw=secrets.token_hex(8)
w(G+'/friends.cfg','\n'.join(['hostname "feeltest"','sv_lan 1','log on','mp_logdetail 0','bot_join_after_player 0','bot_quota 0','mp_timelimit 0','gm_rtv 0','gm_modevote 0','gm_empty 0','gm_churn 0','rcon_password '+pw]+Q.get('cvars',[]))+'\n')
if 'match_ini' in Q: w(G+'/career_match.ini','\n'.join(Q['match_ini'])+'\n')
elif os.path.exists(G+'/career_match.ini') and not Q.get('keep_career_files'): os.remove(G+'/career_match.ini')
if 'feel_ini' in Q: w(G+'/career_feel.ini','\n'.join(Q['feel_ini'])+'\n')
elif os.path.exists(G+'/career_feel.ini') and not Q.get('keep_career_files'): os.remove(G+'/career_feel.ini')
if Q.get('profile',1): shutil.copy(R+'/BotProfile_Career.db', C+'/BotProfile_Career.db')
for d in (A+'/logs',C+'/logs'):
    os.makedirs(d,exist_ok=True)
    for f in glob.glob(d+'/*.log'): os.remove(f)
port=Q.get('port',27720)
args=['./hlds_linux','-console','-game','cstrike','-insecure','-nomaster','-noipx','-ip','127.0.0.1','-port',str(port),'+ip','127.0.0.1','+sv_lan','1','+maxplayers','16','+sys_ticrate','100','+rcon_password',pw]
for k,v in Q.get('localinfo',{}).items(): args+=['+localinfo',k,v]
if Q.get('profile',1): args+=['+bot_profile_db','BotProfile_Career.db']
args+=Q.get('args',[])
p=subprocess.Popen(args+['+map',Q['map']],cwd=D,env=dict(os.environ,LD_LIBRARY_PATH='.'),stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,preexec_fn=lambda: os.nice(10))
open(R+'/'+DIR+'.pid','w').write(str(p.pid)); open(R+'/'+DIR+'.rcon','w').write('%d %s'%(port,pw))
t0=time.time(); say('started pid',p.pid,'port',port)
stopped=''
try:
    steps=Q.get('steps',[]); i=0; rt0=None
    while time.time()-t0<Q['secs'] and p.poll() is None:
        if user_game(): stopped='user game'; break
        if commit_gb()>71: stopped='commit'; break
        if os.path.exists(STOPF): stopped='STOP file'; break
        if rt0 is None and os.path.exists(G+'/career_result.json') and '"complete":1' in open(G+'/career_result.json',encoding='latin-1').read(): rt0=time.time(); say('result in')
        while i<len(steps) and ((len(steps[i])<3 and time.time()-t0>=steps[i][0]) or (len(steps[i])>2 and rt0 is not None and time.time()-rt0>=steps[i][0])):
            if steps[i][1].startswith('!del '):
                fn=G+'/'+steps[i][1][5:]
                if os.path.exists(fn): os.remove(fn)
                say('deleted',fn); i+=1; continue
            r=rcon(port,pw,steps[i][1]); say('rcon',steps[i][1],'->',r.strip()[-1500:].replace('\n',' / '))
            if Q.get('dump'): open(OUT+'/dump_%03d.txt'%int(steps[i][0]),'a',encoding='latin-1').write('>>> '+steps[i][1]+'\n'+r+'\n')
            i+=1
        uf=Q.get('until_file')
        if uf and os.path.exists(G+'/'+uf) and time.time()-t0>Q.get('min_secs',0):
            if not Q.get('after_until'): break
            time.sleep(Q['after_until']); Q['after_until']=0; break
        time.sleep(1)
    for c in Q.get('post',[]): say('post',c,'->',rcon(port,pw,c).strip()[-3000:].replace('\n',' / '))
finally:
    say('ran %.0f s'%(time.time()-t0),'stopped:'+stopped if stopped else '', 'alive' if p.poll() is None else 'DEAD rc %s'%p.poll())
    if p.poll() is None and not Q.get('kill'):
        rcon(port,pw,'quit')
        try: p.wait(10)
        except Exception: pass
    if p.poll() is None: p.terminate(); p.wait(15)
    time.sleep(1)
    for f in glob.glob(A+'/logs/*.log'): shutil.copy(f,OUT)
    with open(OUT+'/game.log','w') as o:
        for f in sorted(glob.glob(C+'/logs/*.log')): o.write(open(f,encoding='latin-1').read())
    for f in ('career_feel_live.json','career_feel_result.json','career_result.json','career_live.json'):
        if os.path.exists(G+'/'+f): shutil.copy(G+'/'+f,OUT)
    for f in (D+'/qconsole.log',C+'/qconsole.log'):
        if os.path.exists(f): shutil.copy(f,OUT)
    say('END')
