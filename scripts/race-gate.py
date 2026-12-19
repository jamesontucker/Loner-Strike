#!/usr/bin/env python3
"""race-gate.py [options] <log file or folder>...: Racing's progress gate for the mode regression runs.

Reads gm_race's per-round lines from server logs (cstrike/logs/L*.log, or a console log / qconsole.log with
mp_logecho 1 - anything with the lines in it):
  "Name<uid><id><TEAM>" triggered "race_result" (checkpoints "N") (of "M") (lap "L") (laps "K") (place "P") (time "T")
  World triggered "race_round" (racers "R") (finished "F") (checkpoints "M") (laps "K")
and prints, per round, each bot's checkpoints reached and whether (and when) it finished, then a summary.
Exit code 1 when the bots don't race (the gate's defaults are what a healthy he_kart-race / ka_kart-race run
does at 10 bots, with room for a bad round; see M-004 in the 2.0 smoke audit):
  --min-rounds 1       rounds with bots in them (a run shorter than one race says nothing: fails)
  --min-finish-rounds 0.5   share of rounds in which at least one bot finished
  --min-median 0.5     the median bot's share of the course reached, over every bot-round
  --min-finishers 0.1  share of bot-rounds that finished (gm_race_wait 30 ends the round 30 s after the winner)
One-winner maps (--one-winner, or --map he_kart-race / ka_kart-race, or such a map named in the log): the map's own finish
kills everyone 7 s after the winner, so a round has one finisher by design and the finisher share is capped at 1 / bots
(6.25% at 16 bots - the PC's 16-bot regression failed a far better brain on that alone). There, every round that ended
must have had a finisher (--min-finish-rounds 1.0) and the finisher share isn't asked.
Only bots count (STEAM ids of people are left out). --json prints the numbers as one JSON line too.
"""
import argparse, glob, json, os, re, statistics, sys

RES = re.compile(r'"(.+?)<\d+><([^>]*)><([^>]*)>" triggered "race_result" \(checkpoints "(\d+)"\) \(of "(\d+)"\) \(lap "(\d+)"\) \(laps "(\d+)"\) \(place "(\d+)"\) \(time "([\d.]+)"\)')
ONE_WINNER = {'he_kart-race', 'ka_kart-race'}
MAPRE = re.compile(r'(?:Started map|Loading map|Switching to \w+ on|Mapchange to) "?([\w.-]+?)"?(?:\.\.\.| |\(|$)')
RND = re.compile(r'World triggered "race_round" \(racers "(\d+)"\) \(finished "(\d+)"\) \(checkpoints "(\d+)"\) \(laps "(\d+)"\)')


def files(args):
    out = []
    for a in args:
        if os.path.isdir(a):
            out += sorted(glob.glob(os.path.join(a, 'L*.log'))) or sorted(glob.glob(os.path.join(a, '*.log')))
        else:
            out.append(a)
    return out


def maps_of(paths):
    out = set()
    for p in paths:
        with open(p, encoding='latin-1') as f:
            for line in f:
                m = MAPRE.search(line)
                if m:
                    out.add(m.group(1))
    return out


def rounds_of(paths):
    rounds, cur = [], []
    for p in paths:
        with open(p, encoding='latin-1') as f:
            for line in f:
                m = RES.search(line)
                if m:
                    cur.append(dict(name=m.group(1), bot=m.group(2) == 'BOT', team=m.group(3), cps=int(m.group(4)), of=int(m.group(5)),
                                    place=int(m.group(8)), time=float(m.group(9))))
                    continue
                if RND.search(line):
                    rounds.append(cur)
                    cur = []
    return rounds


def main():
    ap = argparse.ArgumentParser(description='Racing progress gate')
    ap.add_argument('logs', nargs='+')
    ap.add_argument('--min-rounds', type=int, default=1)
    ap.add_argument('--min-finish-rounds', type=float, default=0.5)
    ap.add_argument('--min-median', type=float, default=0.5)
    ap.add_argument("--min-finishers", type=float, default=0.1)
    ap.add_argument('--map', help='the map raced (he_kart-race / ka_kart-race: one winner a round)')
    ap.add_argument('--one-winner', action='store_true', help='a map with one finisher a round by design')
    ap.add_argument('--json', action='store_true')
    ap.add_argument('--quiet', action='store_true', help='summary only')
    a = ap.parse_args()
    paths = files(a.logs)
    one = a.one_winner or a.map in ONE_WINNER or bool(maps_of(paths) & ONE_WINNER)
    if one:
        a.min_finish_rounds = max(a.min_finish_rounds, 1.0)
    rounds = [[r for r in rd if r['bot']] for rd in rounds_of(paths)]
    rounds = [rd for rd in rounds if rd]
    share = [r['cps'] / max(1, r['of']) for rd in rounds for r in rd]
    fin_rounds = sum(1 for rd in rounds if any(r['place'] for r in rd))
    finishers = sum(1 for rd in rounds for r in rd if r['place'])
    if not a.quiet:
        for i, rd in enumerate(rounds, 1):
            print('round %d: %d bots, %d finished' % (i, len(rd), sum(1 for r in rd if r['place'])))
            for r in sorted(rd, key=lambda r: (-r['cps'], r['place'] or 99)):
                print('   %-24s %3d/%-3d %s' % (r['name'][:24], r['cps'], r['of'], 'finished %d in %.1f s' % (r['place'], r['time']) if r['place'] else ''))
    med = statistics.median(share) if share else 0.0
    s = dict(rounds=len(rounds), bot_rounds=len(share), median_share=round(med, 3), mean_share=round(sum(share) / max(1, len(share)), 3),
             rounds_with_finish=fin_rounds, finishers=finishers, finisher_share=round(finishers / max(1, len(share)), 3), one_winner=one)
    fails = []
    if len(rounds) < a.min_rounds:
        fails.append('%d rounds with bots (want %d)' % (len(rounds), a.min_rounds))
    if rounds and fin_rounds / len(rounds) < a.min_finish_rounds:
        fails.append('a bot finished in %d of %d rounds (want %.0f%%)' % (fin_rounds, len(rounds), 100 * a.min_finish_rounds))
    if share and med < a.min_median:
        fails.append('median bot got %.0f%% of the course (want %.0f%%)' % (100 * med, 100 * a.min_median))
    # (any map: a finisher in every round passes too - a map not in ONE_WINNER whose own finish also ends the round)
    if share and not one and finishers / len(share) < a.min_finishers and finishers < len(rounds):
        fails.append('%.0f%% of bot-rounds finished (want %.0f%%)' % (100 * finishers / len(share), 100 * a.min_finishers))
    s['gate'] = 'FAIL' if fails else 'PASS'
    print('race gate %s: %d rounds, %d bot-rounds, median %.0f%% of the course, mean %.0f%%, rounds with a finish %d, finishers %d (%.0f%%)%s%s'
          % (s['gate'], s['rounds'], s['bot_rounds'], 100 * med, 100 * s['mean_share'], fin_rounds, finishers, 100 * s['finisher_share'],
             ' [one winner a round]' if one else '',
             (' | ' + '; '.join(fails)) if fails else ''))
    if a.json:
        print(json.dumps(s))
    return 1 if fails else 0


if __name__ == '__main__':
    sys.exit(main())
