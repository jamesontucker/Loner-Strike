# ladtest.py <slot> <map> <secs> <cmds.json>: one test server (own slot, port 27840+slot, -nomaster sv_lan 1 127.0.0.1),
# 1-2 bots, hidenseek's bot driving off, then timed rcon commands [[t, "cmd"], ...]; logs copied to res\lad_<map>.
import sys,os,subprocess,time,json,secrets,glob,shutil
sys.path.insert(0,r'S:\ls-agents\hns201')
from hrun import rcon
R=r'S:\ls-agents\hns201'; slot=int(sys.argv[1]); mp=sys.argv[2]; secs=float(sys.argv[3]); cmds=json.load(open(sys.argv[4]))
D=R+'\\s%d'%slot; C=D+r'\cstrike'; A=C+r'\addons\amxmodx'; G=A+r'\data\gamemodes'; port=27840+slot
w=lambda p,t: open(p,'w',newline='\n').write(t)
pw=secrets.token_hex(8)
for k,v in json.load(open(R+'\\ladplug.json')).items(): shutil.copy(R+'\\'+v,A+'\\plugins\\'+k)
w(G+r'\current.txt','hns\n'); w(G+r'\modestart.txt','hns x ok 0\n')
w(G+r'\friends.cfg','\n'.join(['hostname "hns201lad"','sv_lan 1','log on','bot_join_after_player 0','bot_quota 2','mp_timelimit 0','gm_empty 0','gm_churn 0','rcon_password '+pw,'hns_bot_hide 0','hns_bot_seek 0','botnav_debug 2','mp_roundtime 9','hns_hidetime 0'])+'\n')
w(G+r'\global.cfg','bot_quota "2"\n')
for d in (A+r'\logs',C+r'\logs'):
    for f in glob.glob(d+r'\*.log'): os.remove(f)
si=subprocess.STARTUPINFO(); si.dwFlags=1; si.wShowWindow=0
p=subprocess.Popen([D+r'\hlds.exe','-console','-game','cstrike','-insecure','-nomaster','-noipx','-ip','127.0.0.1','-port',str(port),'+ip','127.0.0.1','+sv_lan','1','+maxplayers','8','+sys_ticrate','100','+rcon_password',pw,'+map',mp],cwd=D,startupinfo=si,creationflags=0x4000|0x10)
out=open(R+r'\lad.out','w')
try:
    time.sleep(35); t0=time.time()
    # (gamemodes.amxx sets the server's rcon password from its panel file at map start)
    for f in ('panel_rcon.ini','panel_rcon.txt'):
        if os.path.exists(G+'\\'+f): pw=open(G+'\\'+f).read().strip(); break
    for t,c in cmds:
        while time.time()-t0<t: time.sleep(0.5)
        out.write('%5.0f %s -> %s\n'%(time.time()-t0,c,rcon(port,pw,c).strip()[-500:])); out.flush()
    while time.time()-t0<secs: time.sleep(1)
finally:
    p.terminate(); p.wait(15)
    res=R+r'\res\lad_'+mp; os.makedirs(res,exist_ok=True)
    for d in (A+r'\logs',C+r'\logs'):
        for f in glob.glob(d+r'\*.log'): shutil.copy(f,res)
    out.write('done\n'); out.close()
