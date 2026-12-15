#!/usr/bin/env python3
"""mkplan.py: an aibench.py config (test only).

  mkplan.py <base.json> <out.json> <run name> <n each> [key=value ...]

base.json holds the paths (server copy, clips, helpers); key=value sets or drops parts for this run:
chat.model=..., chat.ngl=99, chat=off, intent.model=..., tts=off, voice.threads=4 ... (values are JSON
when they parse as JSON). The plan: two warm-up lines (not counted), then orders and questions in turn.
"""
import json
import random
import sys

ORDERS = ['o_come_dance', 'o_dance_jump', 'o_everybody_come', 'o_bomb', 'o_bomb3', 'o_m4', 's_follow', 's_holdb', 's_ak',
          's_rush_a', 's_cover', 's_mid', 's_flash', 's_stack']
QUESTIONS = ['q_whatsup', 'q_team', 'q_cool', 'q_whobomb', 's_q_map', 's_q_where', 's_q_long', 's_q_awp', 's_q_dinner', 's_q_tips',
             's_q_music', 's_q_day']


def main():
    base = json.load(open(sys.argv[1]))
    out, name, n = sys.argv[2], sys.argv[3], int(sys.argv[4])
    for kv in sys.argv[5:]:
        k, v = kv.split('=', 1)
        try:
            v = json.loads(v)
        except ValueError:
            pass
        parts = k.split('.')
        d = base
        for p in parts[:-1]:
            d = d[p]
        if v == 'off':
            d.pop(parts[-1], None)
        else:
            d[parts[-1]] = v
    base['out'] = base['runs'] + '\\' + name
    rnd = random.Random(7)
    o = (ORDERS * (n // len(ORDERS) + 1))[:n]
    q = (QUESTIONS * (n // len(QUESTIONS) + 1))[:n]
    rnd.shuffle(o)
    rnd.shuffle(q)
    plan = [['warm', 's_follow', 12], ['warm', 's_q_map', 14]]
    for a, b in zip(o, q):
        # (only=question: more questions, for runs short of answers said out loud)
        if base.get('only') != 'question':
            plan.append(['order', a, base.get('gap_order', 13)])
        if base.get('only') != 'order':
            plan.append(['question', b, base.get('gap_question', 15)])
    base['plan'] = plan
    json.dump(base, open(out, 'w'), indent=1)
    print('%s: %d steps, about %d min' % (out, len(plan), sum(p[2] for p in plan) / 60 + 2))


if __name__ == '__main__':
    main()
