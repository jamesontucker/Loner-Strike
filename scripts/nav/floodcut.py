"""floodcut.py <flood.json> <out.json> "x0,y0,z0,x1,y1,z1;...": spots in the boxes left out of a flood (flood.py), with every
move to or from them - pits and lava a body falls into and the nav mustn't send anyone through (he_kart-race's lower course)."""
import sys, json
F = json.load(open(sys.argv[1])); C = F['cells']; M = F['moves']
boxes = [tuple(map(float, b.split(','))) for b in filter(None, sys.argv[3].split(';'))]
gone = {i for i, c in enumerate(C) if any(b[0] <= c[0] <= b[3] and b[1] <= c[1] <= b[4] and b[2] <= c[2] <= b[5] for b in boxes)}
keep = [i for i in range(len(C)) if i not in gone]
new = {o: n for n, o in enumerate(keep)}
out = dict(cells=[C[i] for i in keep], moves=[[new[a], new[b], k] for a, b, k in M if a in new and b in new],
           seeds=[new[s] for s in F.get('seeds', []) if s in new])
json.dump(out, open(sys.argv[2], 'w'))
print('%d spots left out, %d kept, %d moves' % (len(gone), len(keep), len(out['moves'])))
