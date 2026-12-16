#!/usr/bin/env python3
"""analyze.py: an aibench.py run folder -> each exchange's hops, and their median and p95.

  analyze.py <run folder> <voices.ini> [--json out.json]

Orders: talk_end -> heard (ls-voice wrote the line) -> ask (the bots got it) -> [order model asked and
answered] -> understood (gm_botchat's trace) -> act (a bot's first move, aitime) ; and the first answer
heard or read (a bot's voice or chat).
Questions: talk_end -> heard -> ask -> chat request (the bot decided to answer) -> reply text -> live line
asked -> audio ready -> the bot's voice reaches the player.
"""
import json
import re
RUN = ''
import statistics
import sys


def read_tsv(path):
    rows = []
    for line in open(path, encoding='utf-8', errors='replace'):
        f = line.rstrip('\n').split('\t')
        if f and f[0].isdigit():
            rows.append([int(f[0])] + f[1:])
    return rows


def pct(v, p):
    v = sorted(v)
    if not v:
        return None
    k = (len(v) - 1) * p
    lo = int(k)
    hi = min(lo + 1, len(v) - 1)
    return v[lo] + (v[hi] - v[lo]) * (k - lo)


def norm(s):
    return re.sub(r'[^a-z0-9]+', ' ', s.lower()).strip()


def main():
    global RUN
    run, voices = sys.argv[1], sys.argv[2]
    RUN = run
    vid = {}
    for l in open(voices, encoding='utf-8', errors='replace'):
        f = l.split()
        if len(f) >= 5 and not l.startswith((';', '#')):
            vid[f[0]] = int(f[4])
    # (several runs, comma separated, read as one: the same setup run twice for more answers)
    ev, cl = [], []
    for n, r1 in enumerate(run.split(',')):
        for r in read_tsv(r1 + '/events.tsv'):
            if r[1] in ('pintent', 'pchat', 'ptts') and len(r) >= 4:
                r[2] = '%d.%s' % (n, r[2])
            ev.append(r)
        cl += read_tsv(r1 + '/client.tsv')
    plays = [(r[0], r[3], r[4]) for r in ev if r[1] == 'run' and r[2] == 'play']
    # proxy connections: who -> conn -> {open, req_first, resp_first, resp_end, req, resp}
    conns = {}
    for r in ev:
        if r[1] in ('pintent', 'pchat', 'ptts') and len(r) >= 4:
            c = conns.setdefault((r[1], r[2]), {'who': r[1]})
            c[r[3]] = c.get(r[3], r[0]) if r[3] in ('open', 'req_first', 'resp_first') else r[0]
            if r[3] == 'close':
                c['req'] = r[4] if len(r) > 4 else ''
                c['resp'] = r[5] if len(r) > 5 else ''
    conns = sorted(conns.values(), key=lambda c: c.get('open', 0))
    out = []
    for k, (t_play, kind, clip) in enumerate(plays):
        t_next = plays[k + 1][0] if k + 1 < len(plays) else 10 ** 15
        tag = kind + ':' + clip
        x = {'kind': kind, 'clip': clip}
        end = next((r[0] for r in cl if r[1] == 'talk_end' and r[2] == tag and r[0] >= t_play), None)
        if end is None:
            out.append(x)
            continue
        x['talk_end'] = end
        win = lambda r, a: a <= r[0] < t_next
        heard = next((r for r in ev if r[1] == 'voice' and 'heard in' in r[2] and win(r, end)), None)
        if heard:
            x['heard'] = heard[0]
            m = re.search(r'heard in (\d+) ms\): (.*)', heard[2])
            if m:
                x['whisper_ms'], x['text'] = int(m.group(1)), m.group(2)
        ask = next((r for r in ev if r[1] == 'con' and r[2].startswith('[at] ask') and win(r, x.get('heard', end))), None)
        if ask:
            x['ask'] = ask[0]
        # (the stand-in's own state when it spoke - aitime.amxx's "[at] teams ... alive=N" line: a dead person's
        # "follow me" has nobody to carry it out, so no ack is owed)
        tl = [r for r in ev if r[1] == 'con' and r[2].startswith('[at] teams') and r[0] <= (x.get('ask') or end) + 2000 and r[0] >= t_play - 15000]
        if tl:
            x['asker_dead'] = tl[-1][2].rstrip().endswith('alive=0')
            # (and nobody on its team left alive to take an order: "t=1+7 dead ct=0+7 dead asker team=2")
            m = re.search(r't=(\d+)\+\d+ dead ct=(\d+)\+\d+ dead asker team=(\d)', tl[-1][2])
            if m and m.group(3) in '12':
                x['team_dead'] = int(m.group(1) if m.group(3) == '1' else m.group(2)) == 0
        # (aitime's own ask mark now and then doesn't come: then from when ls-voice heard it)
        a0 = x.get('ask') or x.get('heard')
        if a0:
            oi = next((c for c in conns if c['who'] == 'pintent' and a0 - 50 <= c.get('open', 0) < min(a0 + 3000, t_next)), None)
            if oi:
                x['intent_req'], x['intent_resp'] = oi.get('open'), oi.get('resp_first')
                x['intent_answer'] = oi.get('resp', '')[:120]
            after = x.get('intent_resp') or a0
            bc = [r for r in ev if r[1] == 'con' and r[2].startswith('[bc]') and win(r, a0)]
            took = next((r for r in bc if r[2].startswith('[bc] orders took') and r[0] >= after), None)
            line = next((r for r in bc if r[2].startswith('[bc] "') and r[0] >= after), None)
            # (the trace of this line itself, by its words: the console can come in late, so a line after the
            # next one's start, or another line's trace in the window, isn't taken for it; the one after the
            # order model's answer, when there are two)
            if x.get('text'):
                want_t = norm(x['text'])
                mine = [r for r in ev if r[1] == 'con' and a0 <= r[0] < t_next + 30000 and (r[2].startswith('[bc] "') or r[2].startswith('[bc] orders took '))
                        and '"' in r[2] and norm(r[2].split('"', 2)[1]) == want_t and 'decision=order model' not in r[2]]
                if mine:
                    took = line = None
                    # (the one that decided something: a line heard twice - the voice and its chat echo - is
                    # traced again with nothing left to do)
                    acted = [r for r in mine if 'decision=none' not in r[2]]
                    und = (acted or mine)[-1]
                else:
                    und = took or line
            else:
                und = took or line
            if und:
                x['understood'] = und[0]
                x['trace'] = und[2][:200]
            # the brain took the order (its own mark): the bot starts on it
            took = [r for r in ev if r[1] == 'con' and r[2].startswith('[at] took') and win(r, a0)]
            if took:
                x['act'] = took[0][0]
                x['act_n'] = len(took)
            # (a jump or crouch asked for: the first one, for "dance"/"jump" lines the brain doesn't mark)
            jd = [r for r in ev if r[1] == 'con' and (r[2].startswith('[at] act jump') or r[2].startswith('[at] act duck')) and win(r, a0)]
            if jd:
                x['jumpduck'] = jd[0][0]
            # the first answer the player gets: a bot saying a line on the mic (gm_botvoice_log: the moment
            # its first voice packet goes out), or a bot's chat line (botchat_ai.log's CHAT)
            bv = next((r for r in ev if r[1] == 'amx' and '[botvoice]' in r[2] and " says '" in r[2] and win(r, a0)), None)
            ch = next((r for r in ev if r[1] == 'amx' and ': CHAT ' in r[2] and 'Jamie>' not in r[2] and win(r, a0)), None)
            if bv:
                x['first_voice'] = bv[0]
            # the acknowledgement: the first line said (or typed) by a bot the order went to (the trace's target)
            tm = re.search(r'target=(.*?) section=', x.get('trace', '') or '')
            targets = [t for t in (tm.group(1).split(',') if tm else []) if t and t != 'none']
            if targets:
                # (typed: gm_botvoice's own "types" line has the whole name; the chat log cuts a name at " | ")
                short = lambda t: t.split(' | ')[0]
                by = lambda r, what: any(('[botvoice] %s (' % t) in r[2] for t in targets) if what == 'v' else (
                    any((' CHAT %s>' % short(t)) in r[2] or (' CHAT *DEAD* %s>' % short(t)) in r[2] for t in targets)
                    or (" types '" in r[2] and any(('[botvoice] %s (' % t) in r[2] for t in targets)))
                av = next((r for r in ev if r[1] == 'amx' and " says '" in r[2] and by(r, 'v') and win(r, a0)), None)
                at = next((r for r in ev if r[1] == 'amx' and (': CHAT ' in r[2] or " types '" in r[2]) and by(r, 't') and win(r, a0)), None)
                # (an order to everyone: another bot that took it may be the one answering - the trace names the
                # first; and the chat log shows the first word of a name. Any bot's line to the person counts then,
                # said when gm_botvoice says those words)
                name = x.get('asker', 'Jamie')
                if not av and not at:
                    to_me = next((r for r in ev if r[1] == 'amx' and (' CHAT ' in r[2]) and ('>%s: ' % name) in r[2] and win(r, a0)), None)
                    if to_me:
                        words = to_me[2].split(': ', 2)[-1].strip()
                        av = next((r for r in ev if r[1] == 'amx' and " says '" in r[2] and ("'%s'" % words) in r[2] and to_me[0] - 3000 <= r[0] <= to_me[0] + 6000), None)
                        if not av:
                            at = to_me
                if av:
                    x['ack_voice'] = av[0]
                if at and not av:
                    x['ack_typed'] = at[0]
            # the first answer, any taker: the first bot line to the person typed from the ask on (one typed before it
            # answers the order before, even when it's said after), said when gm_botvoice says those words; the
            # named bot's own answer (above) is kept apart
            name = x.get('asker', 'Jamie')
            firsts = []
            for r in ev:
                if r[1] == 'amx' and ' CHAT ' in r[2] and ('>%s: ' % name) in r[2] and (' CHAT %s>' % name) not in r[2] and win(r, a0):
                    words = r[2].split(': ', 2)[-1].strip()
                    sv = next((v for v in ev if v[1] == 'amx' and " says '" in v[2] and ("'%s'" % words) in v[2] and r[0] - 1000 <= v[0] <= r[0] + 8000), None)
                    firsts.append((sv[0], 'said') if sv else (r[0], 'typed'))
            if firsts:
                x['first_answer'], x['first_answer_how'] = min(firsts)
                x['answers'] = len(firsts)
                x['answers_said'] = sum(1 for f in firsts if f[1] == 'said')
            if ch:
                x['first_chat'] = ch[0]
            # AI Conversation: the first ask (not a warm-up) after the line, its answer, its live line, its sound
            cc = next((c for c in conns if c['who'] == 'pchat' and win((c.get('open', 0),), a0) and '"n_predict": 0' not in c.get('req', '')), None)
            if cc:
                x['chat_req'], x['chat_resp'] = cc.get('open'), cc.get('resp_end')
                m = re.search(r'"content"\s*:\s*"((?:[^"\\]|\\.)*)"', cc.get('resp', ''))
                x['reply'] = m.group(1) if m else ''
                if x['reply']:
                    want = norm(x['reply'].replace('\\n', ' '))
                    tt = next((c for c in conns if c['who'] == 'ptts' and win((c.get('open', 0),), cc.get('resp_end', 0))
                               and want and want in norm(c.get('req', '').split('\\t')[-1])), None)
                    if tt:
                        x['tts_req'], x['tts_resp'] = tt.get('open'), tt.get('resp_first')
                        x['tts_ok'] = tt.get('resp', '').startswith('OK')
                    # said on the mic (live, or a pack line that has those words): its first packet out
                    said = lambda r: r[1] == 'amx' and '[botvoice]' in r[2] and " says '" in r[2] and want and norm(r[2].split(" says '", 1)[1].rsplit("' (", 1)[0]) == want
                    pv = next((r for r in ev if said(r) and cc.get('resp_end', 0) <= r[0] < t_next + 8000), None)
                    if pv:
                        x['played'] = pv[0]
                        x['played_how'] = 'live' if '(live' in pv[2] else 'pack'
                    typed = next((r for r in ev if r[1] == 'amx' and ': CHAT ' in r[2] and want and norm(r[2].split(': ', 2)[-1]) == want
                                  and cc.get('resp_end', 0) <= r[0] < t_next + 8000 and 'Jamie>' not in r[2]), None)
                    if typed and not pv:
                        x['typed'] = typed[0]
        out.append(x)
    if '--json' in sys.argv:
        json.dump(out, open(sys.argv[sys.argv.index('--json') + 1], 'w'), indent=1)
    report(out, ev)


def report(out, ev):
    def hop(name, a, b, rows):
        v = [r[b] - r[a] for r in rows if r.get(a) is not None and r.get(b) is not None and r[b] >= r[a]]
        if v:
            print('  %-34s n=%2d  median %5d ms  p95 %5d ms' % (name, len(v), pct(v, 0.5), pct(v, 0.95)))
        return v
    orders = [r for r in out if r['kind'] == 'order']
    qs = [r for r in out if r['kind'] == 'question']
    print('orders: %d (heard %d, asked the order model %d, a bot moved %d)' % (len(orders), sum('heard' in r for r in orders),
          sum('intent_req' in r for r in orders), sum('act' in r for r in orders)))
    hop('talk end -> text ready', 'talk_end', 'heard', orders)
    hop('text ready -> bots have it', 'heard', 'ask', orders)
    hop('bots have it -> order model asked', 'ask', 'intent_req', orders)
    hop('order model asked -> answered', 'intent_req', 'intent_resp', orders)
    hop('bots have it -> order understood', 'ask', 'understood', orders)
    hop('order understood -> a bot takes it', 'understood', 'act', orders)
    hop('TOTAL talk end -> order understood', 'talk_end', 'understood', orders)
    hop('TOTAL talk end -> a bot moves', 'talk_end', 'act', orders)
    hop('(understood -> first jump/crouch, any bot)', 'understood', 'jumpduck', orders)
    hop('talk end -> first bot voice', 'talk_end', 'first_voice', orders)
    alive = [r for r in orders if 'heard' in r and not r.get('asker_dead') and not r.get('team_dead')]
    print('acks (orders heard while the stand-in and a teammate were alive: %d; %d more with nobody to take them): said %d, typed %d, none %d' % (len(alive),
          sum(1 for r in orders if 'heard' in r and (r.get('asker_dead') or r.get('team_dead'))), sum('ack_voice' in r for r in alive),
          sum('ack_typed' in r and 'ack_voice' not in r for r in alive), sum('ack_voice' not in r and 'ack_typed' not in r for r in alive)))
    fa = [r for r in alive if 'first_answer' in r]
    print('first answer, any taker (the same %d orders): said %d, typed %d, none %d; answers to the person an order: median %s, most %s (said: median %s)' % (
          len(alive), sum(r['first_answer_how'] == 'said' for r in fa), sum(r['first_answer_how'] == 'typed' for r in fa), len(alive) - len(fa),
          pct([r['answers'] for r in fa], 0.5), max([r['answers'] for r in fa] or [0]), pct([r['answers_said'] for r in fa], 0.5)))
    hop('TOTAL talk end -> first answer (any)', 'talk_end', 'first_answer', fa)
    hop('  (said ones)', 'talk_end', 'first_answer', [r for r in fa if r['first_answer_how'] == 'said'])
    hop('  (typed ones)', 'talk_end', 'first_answer', [r for r in fa if r['first_answer_how'] == 'typed'])
    print('the named bot (the trace\'s target):')
    hop('TOTAL talk end -> ack heard (said)', 'talk_end', 'ack_voice', orders)
    hop('talk end -> ack typed (typed ones)', 'talk_end', 'ack_typed', orders)
    hop('talk end -> first bot chat', 'talk_end', 'first_chat', orders)
    print('questions: %d (heard %d, AI asked %d, replied %d, live line %d, said out loud %d (pack %d), typed %d)' % (len(qs), sum('heard' in r for r in qs),
          sum('chat_req' in r for r in qs), sum(bool(r.get('reply')) for r in qs), sum('tts_req' in r for r in qs), sum('played' in r for r in qs),
          sum(r.get('played_how') == 'pack' for r in qs), sum('typed' in r for r in qs)))
    hop('talk end -> text ready', 'talk_end', 'heard', qs)
    hop('text ready -> bots have it', 'heard', 'ask', qs)
    hop('bots have it -> reply asked', 'ask', 'chat_req', qs)
    hop('reply asked -> reply text', 'chat_req', 'chat_resp', qs)
    hop('reply text -> live line asked', 'chat_resp', 'tts_req', qs)
    hop('live line asked -> audio ready', 'tts_req', 'tts_resp', qs)
    hop('audio ready -> playing to player', 'tts_resp', 'played', qs)
    hop('(reply text -> typed, when typed)', 'chat_resp', 'typed', qs)
    hop('TOTAL talk end -> answer out loud', 'talk_end', 'played', qs)
    hop('talk end -> first bot voice (any)', 'talk_end', 'first_voice', qs)
    hop('TOTAL talk end -> answer typed (typed ones)', 'talk_end', 'typed', qs)
    # the machine
    cpu = [float(r[2]) for r in ev if r[1] == 'cpu']
    st = [r for r in ev if r[1] == 'stats']
    fps = []
    for r in st:
        f = r[2].split()
        if len(f) >= 6:
            try:
                fps.append(float(f[5]))
            except ValueError:
                pass
    if cpu:
        print('cpu total: median %.0f%%, p95 %.0f%%' % (pct(cpu, 0.5), pct(cpu, 0.95)))
    if fps:
        print('server fps: median %.0f, p5 %.0f' % (pct(fps, 0.5), pct(fps, 0.05)))
    for r in ev:
        if r[1] == 'run' and r[2] == '@end':
            print('process cpu (%% of one core): %s' % r[4])
    # the card, between the first line and the last (nvidia-smi every 250 ms)
    spans = []
    for r in ev:
        if r[1] == 'run' and r[2] == '@start':
            spans.append([r[0], None])
        elif r[1] == 'run' and r[2] == '@end' and spans:
            spans[-1][1] = r[0]
    t0 = t1 = None
    util, mem = [], []
    try:
        import datetime
        for line in (l for r1 in RUN.split(',') for l in open(r1 + '/gpu.csv')):
            f = [x.strip() for x in line.split(',')]
            if len(f) < 3:
                continue
            try:
                t = datetime.datetime.strptime(f[0], '%Y/%m/%d %H:%M:%S.%f').timestamp() * 1000
            except ValueError:
                continue
            if any(a <= t <= (z or 1e18) for a, z in spans):
                util.append(float(f[1]))
                mem.append(float(f[2]))
    except OSError:
        pass
    if util:
        print('card: busy median %.0f%%, p95 %.0f%%; memory used median %.0f MB, most %.0f MB' % (pct(util, 0.5), pct(util, 0.95), pct(mem, 0.5), max(mem)))


if __name__ == '__main__':
    main()
