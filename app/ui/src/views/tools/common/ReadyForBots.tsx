// 2.0 (UX audit C, P5): "Ready for bots": one compact checklist of what bots have for a map (nav,
// place names, map knowledge, radar, tactics, a simulated match), each row with the one tool that
// does it. On the Map doctor's report and in Library › Maps' map sheet; the facts come from
// tools/doctor.rs bot_readiness (the same ones Publish's map checks use).

import { useQuery } from "@tanstack/react-query";
import { useNav } from "../../../store";
import { fmtDate, tr, type Vars } from "../../../i18n";
import { Info } from "../../../ui";
import { botReadiness, type BotReadiness } from "../doctor/doctorApi";
import "./readyForBots.css";
const tx = (k: string, v?: Vars) => tr(`doctor:ready.${k}`, v);

type Row = { id: string; ok: boolean; optional?: boolean; label: string; state: string; action?: { label: string; run: () => void; title?: string } };

export function readyRows(r: BotReadiness, open: (address: string) => void, teach?: () => void): Row[] {
  const map = r.map;
  const nav = r.nav.ok;
  const k = r.knowledge;
  return [
    {
      id: "nav",
      ok: nav,
      label: tx("nav"),
      state: nav ? tx("navOk", { count: r.nav.areas ?? 0 }) : tx(`navProblem.${r.nav.problem ?? "missing"}`),
      action: nav ? undefined : { label: tx("teach"), run: teach ?? (() => open(`doctor:${map}`)) },
    },
    {
      id: "places",
      ok: nav && r.places > 0,
      label: tx("places"),
      state: !nav ? tx("needsNav") : r.places > 0 ? tx("placesOk", { count: r.places }) : tx("placesNone"),
      action: nav && r.places === 0 ? { label: tx("callouts"), run: () => open(`callouts:${map}`) } : undefined,
    },
    {
      id: "knowledge",
      ok: k === "done",
      label: tx("knowledge"),
      state: !nav ? tx("needsNav") : tx(`knowledgeState.${k}`),
      action: nav && k !== "done" ? { label: tx("simulate"), run: () => open(`health:${map}`), title: tx("knowledgeHow") } : undefined,
    },
    {
      id: "radar",
      ok: r.radar,
      label: tx("radar"),
      state: r.radar ? tx("radarOk") : tx("radarNone"),
      action: r.radar ? undefined : { label: tx("radarMaker"), run: () => open(`radar:${map}`) },
    },
    {
      id: "tactics",
      ok: r.tactics > 0,
      optional: true,
      label: tx("tactics"),
      state: r.tactics > 0 ? tx("tacticsOk", { count: r.tactics }) : tx("tacticsNone"),
      action: nav && r.tactics === 0 ? { label: tx("tacticsOpen"), run: () => open(`tactics:${map}`) } : undefined,
    },
    {
      id: "sim",
      ok: !!r.sim,
      label: tx("sim"),
      state: r.sim ? tx("simOk", { when: fmtDate(r.sim.when * 1000, { dateStyle: "medium" }) }) : tx("simNone"),
      action: nav ? { label: r.sim ? tx("simReport") : tx("simRun"), run: () => open(`health:${map}`) } : undefined,
    },
  ];
}

/** The checklist. `teach`: the page's own Teach bots (the Map doctor's); otherwise it opens the doctor.
 *  `onOpen`: before a row's tool opens (the Maps sheet closes itself). */
export function ReadyForBots({ map, teach, onOpen, refresh }: { map: string; teach?: () => void; onOpen?: () => void; refresh?: number }) {
  const q = useQuery({ queryKey: ["ready-for-bots", map, refresh ?? 0], queryFn: () => botReadiness(map), staleTime: 15_000 });
  const r = q.data;
  if (!r || r.error || !r.nav) return null;
  const open = (address: string) => {
    onOpen?.();
    useNav.getState().go("tools", address);
  };
  const rows = readyRows(r, open, teach);
  const needed = rows.filter((x) => !x.optional);
  const done = needed.filter((x) => x.ok).length;
  return (
    <section className="ready-bots" aria-label={tx("title")} data-testid="ready-for-bots">
      <h3 className="ready-bots-head">
        {tx("title")}
        <span className="muted small-note">{done === needed.length ? tx("allSet") : tx("count", { done, total: needed.length })}</span>
        <Info text={tx("knowledgeHow")} />
      </h3>
      <ul className="ready-bots-rows">
        {rows.map((x) => (
          <li key={x.id} className={x.ok ? "ok" : x.optional ? "opt" : "no"} data-row={x.id}>
            <span className="ready-bots-label">
              {x.label}
              {x.optional && <span className="muted"> {tx("optional")}</span>}
            </span>
            <span className="ready-bots-state muted">{x.state}</span>
            {x.action && (
              <button type="button" className="link inline ready-bots-do" title={x.action.title} onClick={x.action.run}>
                {x.action.label}
              </button>
            )}
          </li>
        ))}
      </ul>
    </section>
  );
}
