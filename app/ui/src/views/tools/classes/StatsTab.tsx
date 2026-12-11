// Stats: how tough, fast and high-jumping it is, against a normal player.

import { useEffect, useState } from "react";
import { Segmented } from "../../../ui";
import { StatCompare } from "./ClassCharts";
import { plain, vizClass, type Class, type Viz } from "./classesApi";
import { BUILDS, buildOf } from "./presets";
import { More, Problems, Slide } from "./parts";
import type { TabProps } from "./Editor";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

/** The numbers behind the charts, worked out by the server for the class as it is now. */
export function useViz(c: Class): { viz: Viz | null; error: string | null } {
  const [got, setGot] = useState<{ viz: Viz | null; error: string | null }>({ viz: null, error: null });
  const bad = [...Object.values(c), ...c.abilities.flatMap((a) => [a.cd, a.uses])].some((v) => typeof v === "number" && !Number.isFinite(v));
  const key = JSON.stringify(plain(c));
  useEffect(() => {
    if (bad) return;
    let on = true;
    const id = setTimeout(async () => {
      const r = await vizClass(plain(c));
      if (on) setGot(r.error ? { viz: null, error: serverText(r) } : { viz: r, error: null });
    }, 250);
    return () => {
      on = false;
      clearTimeout(id);
    };
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  return got.viz && got.viz.stats.name !== c.name ? { viz: null, error: null } : got;
}

export function Chart({ c, of: Of }: { c: Class; of: (p: { viz: Viz }) => JSX.Element | null }) {
  const { viz, error } = useViz(c);
  if (error) return <p className="cs-error">{error}</p>;
  if (!viz)
    return (
      <p className="muted" role="status">
        <span className="spinner" aria-hidden="true" /> {tx("vizWorking")}
      </p>
    );
  return <Of viz={viz} />;
}

const pct = (v: number, more: string, less: string) => {
  const d = Math.round(100 * v) - 100;
  return !Number.isFinite(d) ? "" : d === 0 ? tx("says.normal") : tx(`says.${d > 0 ? more : less}`, { pct: Math.abs(d) });
};

export function StatsTab({ c, set, change, p, limits }: TabProps) {
  const r = (k: string) => limits.ranges.find((x) => x.key === k) ?? { min: 0, max: 100, whole: false };
  const hp = Number.isFinite(c.health) ? c.health - 100 : 0;
  const same = (k: "gravity" | "knockback") => c[k] === 1;
  const times = (k: "speed" | "jump" | "gravity" | "knockback", says: string, top?: number) => <Slide label={tx(`key.${k}`)} value={c[k]} min={r(k).min} max={r(k).max} top={top} step={0.05} scale={100} unit="%" normal={1} says={says} problems={p(k)} onChange={(v) => set(k, v)} />;
  return (
    <>
      <div className="cl-block">
        <Segmented label={tx("build.label")} values={BUILDS.map((b) => b.id)} labels={BUILDS.map((b) => tx(`build.${b.id}`))} current={buildOf(c)} onPick={(v) => change({ ...c, ...BUILDS.find((b) => b.id === v)!.stats })} />
      </div>
      <Slide label={tx("key.health")} value={c.health} min={r("health").min} max={r("health").max} top={300} normal={100} says={hp === 0 ? tx("says.normal") : tx(hp > 0 ? "says.moreHp" : "says.lessHp", { n: Math.abs(hp) })} problems={p("health")} onChange={(v) => set("health", v)} />
      <Slide label={tx("key.armor")} value={c.armor} min={r("armor").min} max={r("armor").max} top={200} says={c.armor > 0 ? "" : tx("says.noArmor")} problems={[]} onChange={(v) => set("armor", v)} />
      <label className="tl-check cl-sub">
        <input type="checkbox" checked={c.helmet >= 1} onChange={(e) => set("helmet", e.target.checked ? 1 : 0)} /> {tx("note.helmet")}
      </label>
      <Problems list={p("armor", "helmet")} />
      {times("speed", pct(c.speed, "faster", "slower"))}
      {times("jump", [pct(c.jump / Math.max(0.1, c.gravity), "higher", "lower"), same("gravity") ? "" : tx("says.withGravity")].filter(Boolean).join(" "))}
      <p className="cl-legend">
        <i aria-hidden="true" /> {tx("legend")}
      </p>
      {(c.speed !== 1 || c.jump !== 1 || c.gravity !== 1) && <p className="cl-note">{tx("note.lag")}</p>}
      <More open={p("gravity", "knockback").length > 0} hint={[same("gravity") ? "" : tx("key.gravity"), same("knockback") ? "" : tx("key.knockback")].filter(Boolean).join(", ") || tx("moreHints.stats")}>
        {times("gravity", pct(c.gravity, "heavier", "floatier"))}
        {times("knockback", pct(c.knockback, "pushedMore", "pushedLess"), 2)}
        <Chart c={c} of={StatCompare} />
      </More>
    </>
  );
}

