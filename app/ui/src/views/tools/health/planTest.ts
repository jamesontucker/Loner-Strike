// Testing a map's plans (Tactics) in the Map simulator: what Tactics' Test button asks for, and
// the report's numbers.

import type { PlanReport, PlanSide } from "./healthApi";

/** A plan's name, "book" or "none" for each side: taken by the simulator's form as it opens. */
export const planTest: { ask: { map: string; t: string; ct: string } | null } = { ask: null };

/** A plan that ended for one of these went as far as it's meant to. */
const FINE = ["planted", "after the plant: on to it", "another was called"];
export const broke = (s: PlanSide) => !!s.drop && !FINE.includes(s.drop);

export function tally(r: PlanReport, side: "t" | "ct") {
  const played = r.rounds.map((x) => ({ x, s: x[side] })).filter((y): y is { x: PlanReport["rounds"][number]; s: PlanSide } => !!y.s);
  const bad = played.filter((y) => broke(y.s));
  const why = new Map<string, number>();
  for (const y of bad) why.set(y.s.drop!, (why.get(y.s.drop!) ?? 0) + 1);
  return {
    played: played.length,
    won: played.filter((y) => y.x.winner === side).length,
    synced: played.filter((y) => y.s.sync.length > 0).length,
    throws: played.reduce((n, y) => n + y.s.throws, 0),
    missed: played.reduce((n, y) => n + y.s.missed, 0),
    broke: bad.length,
    why: [...why].sort((a, b) => b[1] - a[1]),
    spots: bad.map((y) => y.s),
  };
}
