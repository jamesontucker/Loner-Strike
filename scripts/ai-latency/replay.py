#!/usr/bin/env python3
"""replay.py: each helper alone (test only, scripts/ai-latency). The requests a whole-chain run sent to one
helper (its proxy's log in events.tsv), sent again one at a time to that helper with nothing else
running, and timed: the same work, without the game, the other models or the player.

  replay.py <run folder> <pintent|pchat|ptts> <port> [--n 40] [--skip-warm]

Prints each request's time and the median and p95 (ms). pchat requests that only warm a slot
("n_predict": 0) are skipped with --skip-warm.
"""
import socket
import sys
import time


def pct(v, p):
    v = sorted(v)
    k = (len(v) - 1) * p
    lo = int(k)
    hi = min(lo + 1, len(v) - 1)
    return v[lo] + (v[hi] - v[lo]) * (k - lo)


def unescape(x):
    """the proxy log's escapes (aibench.py): \\n, \\t and \\\\"""
    out, i = [], 0
    while i < len(x):
        c = x[i]
        if c == '\\' and i + 1 < len(x):
            out.append({'n': '\n', 't': '\t', '\\': '\\'}.get(x[i + 1], x[i + 1]))
            i += 2
            continue
        out.append(c)
        i += 1
    return ''.join(out)


def main():
    run, who, port = sys.argv[1], sys.argv[2], int(sys.argv[3])
    n = int(sys.argv[sys.argv.index('--n') + 1]) if '--n' in sys.argv else 40
    reqs = []
    for line in open(run + '/events.tsv', encoding='utf-8', errors='replace'):
        f = line.rstrip('\n').split('\t')
        if len(f) >= 5 and f[1] == who and f[3] == 'close':
            body = unescape(f[4])
            if who == 'pchat':
                if '--skip-warm' in sys.argv and '"n_predict": 0' in body:
                    continue
                # (the headers' line ends were \r\n: the log keeps only the \n)
                head, _, js = body.partition('\n\n')
                body = head.replace('\n', '\r\n') + '\r\n\r\n' + js
            reqs.append(body)
    reqs = reqs[:n]
    times = []
    for b in reqs:
        t0 = time.time()
        s = socket.create_connection(('127.0.0.1', port), timeout=30)
        s.sendall(b.encode('utf-8'))
        got = b''
        while True:
            d = s.recv(65536)
            if not d:
                break
            got += d
            if who != 'pchat' and got.endswith(b'\n'):
                break
        s.close()
        ms = (time.time() - t0) * 1000
        times.append(ms)
        print('%6.0f ms  %s' % (ms, got[:60].decode('utf-8', 'replace').replace('\n', ' ').replace('\r', '')), flush=True)
        time.sleep(0.3)
    if times:
        print('%s alone: n=%d median %.0f ms p95 %.0f ms' % (who, len(times), pct(times, 0.5), pct(times, 0.95)))


if __name__ == '__main__':
    main()
