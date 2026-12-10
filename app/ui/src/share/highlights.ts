// Highlights found in a recorded bot match (Replay): the best round (an ace when one player took
// five), with a picture of the 3D view for the card.
import { tr } from "../i18n";
import type { Replay } from "../views/tools/overlays";
import { b64, card, type Card, type Pair } from "./cards";

export type Best = { player: string; round: number; kills: number; headshots: number; seconds: number; weapon: string; victims: string[] };

/** The round where one player got the most kills (ties: the quicker one). */
export function bestRound(r: Replay): Best | null {
  const name = (id: number) => r.players.find((p) => p.id === id)?.name ?? `#${id}`;
  const rounds = r.rounds.length ? r.rounds : [{ start: r.start, end: r.end }];
  let best: Best | null = null;
  rounds.forEach((round, i) => {
    const inRound = r.kills.filter((k) => k.t >= round.start && k.t <= round.end && !k.teamKill && k.killer >= 0 && k.killer !== k.victim);
    const by = new Map<number, typeof inRound>();
    for (const k of inRound) by.set(k.killer, [...(by.get(k.killer) ?? []), k]);
    for (const [killer, ks] of by) {
      const seconds = ks.length > 1 ? ks[ks.length - 1].t - ks[0].t : 0;
      if (!best || ks.length > best.kills || (ks.length === best.kills && seconds < best.seconds)) {
        const weapons = new Map<string, number>();
        for (const k of ks) if (k.weapon) weapons.set(k.weapon, (weapons.get(k.weapon) ?? 0) + 1);
        const weapon = [...weapons].sort((a, b) => b[1] - a[1])[0]?.[0] ?? "";
        best = { player: name(killer), round: i + 1, kills: ks.length, headshots: ks.filter((k) => k.headshot).length, seconds, weapon, victims: ks.map((k) => name(k.victim)) };
      }
    }
  });
  return best;
}

/** A highlight card for a recording; `shot` is a picture of the 3D view (or none). */
export function replayCard(r: Replay, map: string, shot: Blob | null | string | undefined): Promise<Card> {
  const b = bestRound(r);
  const make = (main?: string): Card => {
    const kind = !b ? "best_round" : b.kills >= 5 ? "ace" : b.kills >= 3 ? "multikill" : "best_round";
    const stats: Pair[] = b ? [[tr("share:stats.headshots"), b.headshots], ...(b.seconds > 0 ? [[tr("share:replay.time"), `${b.seconds.toFixed(1)} s`] as Pair] : []), ...(b.weapon ? [[tr("share:replay.weapon"), b.weapon.toUpperCase()] as Pair] : [])] : [];
    return card(
      "highlight",
      {
        kicker: tr("share:replay.kicker"),
        kind,
        title: b ? tr(`share:replay.${kind}`, { name: b.player }) : tr("share:replay.title", { map }),
        map,
        round: b ? tr("share:replay.round", { n: b.round }) : undefined,
        big: b ? tr("share:replay.kills", { count: b.kills }) : undefined,
        big_label: b && b.seconds > 0 ? tr("share:replay.inSeconds", { s: b.seconds.toFixed(1) }) : undefined,
        stats,
      },
      main ? { images: { main } } : {},
    );
  };
  if (!shot) return Promise.resolve(make());
  if (typeof shot === "string") return Promise.resolve(make(shot));
  return new Promise((ok) => {
    const fr = new FileReader();
    fr.onload = () => ok(make(b64(String(fr.result))));
    fr.onerror = () => ok(make());
    fr.readAsDataURL(shot);
  });
}
