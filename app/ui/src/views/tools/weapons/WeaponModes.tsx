// The modes a custom weapon is on in: all of the game's, yours first, several at once. In each it's bought
// at its own price by either side (its own "who can buy it"), unless changed here.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { useToast } from "../../../ui";
import { errorText } from "../common/api";
import { keepInGraph } from "../common/modeGraph";
import { PickSheet } from "../common/PickSheet";
import { listGraphs } from "../studio/studioApi";
import { saveModeOffers, type ModesStatus, type Offer, type Weapon } from "./weaponsApi";
import { modeName } from "../../../gameText";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** How a mode hands one out: bought or given, its price, who gets it (an empty one: the weapon's own). */
export function Tune({ o, cost, name, onChange }: { o: Offer; cost: number; name: string; onChange: (o: Offer) => void }) {
  return (
    <span className="ps-tune">
      <select value={o.give === "spawn" ? "spawn" : "buy"} aria-label={tx("modes.howFor", { name })} onChange={(e) => onChange({ ...o, give: e.target.value })}>
        <option value="buy">{tx("give.buy")}</option>
        <option value="spawn">{tx("give.spawn")}</option>
      </select>
      {o.give !== "spawn" && <input className="search" type="number" min={0} max={16000} step={50} placeholder={`$${cost}`} aria-label={tx("modes.priceFor", { name })} value={o.price ?? ""} onChange={(e) => onChange({ ...o, price: e.target.value === "" ? null : Math.max(0, Math.min(16000, Math.round(Number(e.target.value)))) })} />}
      <select value={o.team ?? ""} aria-label={tx("modes.sideFor", { name })} onChange={(e) => onChange({ ...o, team: e.target.value || null })}>
        <option value="">{tx("modes.ownSide")}</option>
        <option value="any">{tx("team.any")}</option>
        <option value="t">{tx("team.t")}</option>
        <option value="ct">{tx("team.ct")}</option>
      </select>
    </span>
  );
}

export function WeaponModes({ w, status, onClose }: { w: Weapon; status?: ModesStatus; onClose: () => void }) {
  const toast = useToast();
  const qc = useQueryClient();
  const graphs = useQuery({ queryKey: ["tools", "studio", "graphs"], queryFn: () => listGraphs(), staleTime: 30_000, retry: false });
  const mine = new Set((Array.isArray(graphs.data?.graphs) ? graphs.data.graphs : []).map((g) => g.id));
  const modes = status?.modes ?? [];
  const on = modes.filter((m) => m.offers.some((o) => o.weapon === w.name && o.give !== "off")).map((m) => m.id);
  // (one that's nowhere yet starts with the modes it says it's made for)
  const made = w.modes.split(/[\s,]+/).filter((id) => modes.some((m) => m.id === id));
  const start = on.length ? on : made;
  const [tuned, setTuned] = useState<Record<string, Offer>>({});
  const offerIn = (id: string): Offer => {
    const o = tuned[id] ?? modes.find((m) => m.id === id)?.offers.find((x) => x.weapon === w.name);
    return o && o.give !== "off" ? o : { weapon: w.name, price: o?.price ?? null, team: o?.team ?? null, give: "buy" };
  };
  const name = (id: string) => modeName({ id, name: modes.find((m) => m.id === id)?.name ?? id });
  const save = async (picked: string[]) => {
    const changed: string[] = [], kept: string[] = [];
    for (const m of modes) {
      const now = picked.includes(m.id), was = m.offers.find((o) => o.weapon === w.name);
      const want = now ? offerIn(m.id) : undefined;
      if (JSON.stringify(want) === JSON.stringify(was && was.give !== "off" ? was : undefined)) continue;
      // (in its place in the list, or at the end)
      const offers = want ? (was ? m.offers.map((o) => (o.weapon === w.name ? want : o)) : [...m.offers, want]) : m.offers.filter((o) => o.weapon !== w.name);
      const r = await saveModeOffers(m.id, offers, !offers.length).catch((e) => ({ error: errorText(e) }) as Awaited<ReturnType<typeof saveModeOffers>>);
      if (r.error) {
        toast(tx("where.failed", { mode: name(m.id), why: serverText(r) }), true);
        await qc.invalidateQueries({ queryKey: ["tools", "weapons", "modes"] });
        return false;
      }
      const g = await keepInGraph(m.id, { weapons: offers.length ? offers : null });
      if (g) kept.push(g);
      changed.push(m.id);
    }
    if (changed.length) await qc.invalidateQueries({ queryKey: ["tools", "weapons", "modes"] });
    if (kept.length) toast(kept[0], true);
    else if (changed.length) toast(picked.length ? tx(picked.every((id) => offerIn(id).give === "spawn") ? "where.savedSpawn" : "where.saved", { name: w.display || w.name }) : tx("where.savedOff", { name: w.display || w.name }));
    return true;
  };
  return (
    <PickSheet
      title={tx("where.title", { name: w.display || w.name })}
      intro={tx("where.intro")}
      items={[...modes].sort((a, b) => Number(mine.has(b.id)) - Number(mine.has(a.id))).map((m) => ({ id: m.id, name: name(m.id), group: tr(`toolsCommon:kit.${mine.has(m.id) ? "yourModes" : "gameModes"}`) }))}
      start={start}
      empty={tx("modes.none")}
      busyLabel={tx("busy.saving")}
      row={(id) => <Tune o={offerIn(id)} cost={w.cost} name={name(id)} onChange={(o) => setTuned({ ...tuned, [id]: o })} />}
      onSave={save}
      onClose={onClose}
    />
  );
}
