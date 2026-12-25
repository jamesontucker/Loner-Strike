import socket, sys
port, pw, cmd = int(sys.argv[1]), sys.argv[2], " ".join(sys.argv[3:])
P = b"\xff\xff\xff\xff"; s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM); s.settimeout(2)
s.sendto(P + b"challenge rcon\n", ("127.0.0.1", port)); ch = s.recv(4096)[4:].split()[2]
s.sendto(P + b"rcon " + ch + b' "' + pw.encode() + b'" ' + cmd.encode() + b"\n", ("127.0.0.1", port))
out = b""
try:
    while True: out += s.recv(65535)[5:]
except socket.timeout: pass
print(out.decode("latin-1"))
