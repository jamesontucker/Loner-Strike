// What the game left out on the last map (E5): models and sounds a weapon, a class or a mode's
// effect asked for that weren't loaded, so the stock ones were used. Plugins log these as
// "[left out]" (plugins/scripting/include/ls_fx.inc); gm_content puts them in
// content_status.json's left_out, which /api/servercontent passes on. Here: each one in plain
// words, why it was left out and what to do about it.
import { useEffect, useState } from "react";
import { getJson, getJsonAt, isAbort } from "../api";
import { crossGo } from "../hubs";
import { useT } from "../i18n";
import { useConfirm } from "../ui";

export type LeftOutItem = { for: string; kind: "model" | "sound" | string; file: string; why: "broken" | "full" | string; map_models?: number };
type Slots = { map?: string; models?: number; sounds?: number; time?: number; left_out?: LeftOutItem[] };

/** "weapon Plasma Rifle (plasma_rifle)" -> the studio it came from and its name */
function whose(f: string): { studio: "weapons" | "classes" | null; name: string } {
  const m = f.match(/^(weapon|class) (.+?)(?: \(([^)]*)\))?$/);
  if (!m) return { studio: null, name: f };
  return { studio: m[1] === "weapon" ? "weapons" : "classes", name: m[2] };
}

/** The list for one game: `own` reads the game Play starts (the studios'), otherwise the
 *  server picked at the top. `only` keeps one studio's (Weapon Studio shows its weapons'). */
export function LeftOutNotice({ own, only, open }: { own?: boolean; only?: "weapons" | "classes"; /** the list shown at first (the studios'); otherwise one line opens it */ open?: boolean }) {
  const { t } = useT("getMore");
  const ask = useConfirm();
  const [slots, setSlots] = useState<Slots | null>(null);
  useEffect(() => {
    const ctl = new AbortController();
    const get = own ? getJsonAt<{ slots?: Slots | null }>("/api/servercontent", null, ctl.signal) : getJson<{ slots?: Slots | null }>("/api/servercontent");
    get.then((d) => setSlots(d?.slots ?? null)).catch((e) => !isAbort(e) && setSlots(null));
    return () => ctl.abort();
  }, [own]);
  const items = (slots?.left_out ?? []).filter((it) => !only || whose(it.for).studio === only);
  if (!items.length) return null;
  const studioName = (s: "weapons" | "classes") => (s === "weapons" ? t("leftOut.weaponStudio") : t("leftOut.classStudio"));
  return (
    <section className="banner left-out" aria-labelledby="left-out-title">
      <div className="left-out-head">
        <b id="left-out-title">{slots?.map ? t("leftOut.titleMap", { count: items.length, map: slots.map }) : t("leftOut.title", { count: items.length })}</b>
        <p className="muted">{t("leftOut.note")}</p>
      </div>
      <details className="left-out-more" open={open}>
        <summary>{t("leftOut.show", { count: items.length })}</summary>
      <ul className="left-out-list">
        {items.map((it, i) => {
          const w = whose(it.for);
          const what = w.studio === "weapons" ? t("leftOut.forWeapon", { name: w.name }) : w.studio === "classes" ? t("leftOut.forClass", { name: w.name }) : t("leftOut.forEffect");
          const why = it.why === "broken" ? t("leftOut.whyBroken") : it.kind === "sound" ? t("leftOut.whyFullSound") : t("leftOut.whyFullModel", { count: it.map_models ?? 0 });
          const fix = it.why === "broken" ? (w.studio ? t("leftOut.fixBroken", { studio: studioName(w.studio) }) : t("leftOut.fixBrokenMode")) : it.kind === "sound" ? t("leftOut.fixFullSound") : t("leftOut.fixFullModel");
          return (
            <li key={`${it.file}:${i}`}>
              <div>
                <b>{what}</b> <span className="muted mono small">{it.file}</span>
              </div>
              <p>{why}</p>
              <p className="muted">{fix}</p>
              {w.studio && (
                <button type="button" className="btn" onClick={() => void crossGo(`tools:${w.studio}`, ask)}>
                  {t("leftOut.open", { studio: studioName(w.studio) })}
                </button>
              )}
            </li>
          );
        })}
      </ul>
      </details>
    </section>
  );
}
