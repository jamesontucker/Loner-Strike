import socket,sys
import os
port,pw=open(os.path.expanduser('~/feel/%s.rcon')%os.environ.get('SRV','srv')).read().split()
s=socket.socket(socket.AF_INET,socket.SOCK_DGRAM); s.settimeout(1.0); a=('127.0.0.1',int(port))
s.sendto(b'\xff\xff\xff\xffchallenge rcon\n',a); c=s.recv(1024).split()[2].strip(b'\x00\n').decode()
for cmd in sys.argv[1:]:
    s.sendto(b'\xff\xff\xff\xffrcon %s "%s" %s\n'%(c.encode(),pw.encode(),cmd.encode()),a); out=b''
    try:
        while True: out+=s.recv(8192)[5:]
    except socket.timeout: pass
    print(out.decode('latin-1').replace('\x00',''))
