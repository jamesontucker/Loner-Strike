// What the game left out in the last game (E5): models and sounds a weapon, a class or a mode's
// effect asked for that weren't loaded, so the stock ones were used. Plugins log these as
// "[left out]" (plugins/scripting/include/ls_fx.inc); gm_content puts them in
// content_status.json's left_out with the game's map, mode and time, which /api/servercontent
// passes on (without the ones changed since: servercontent.rs drop_stale). Here: which game it
// was, each one in plain words, why it was left out and what to do about it. Dismissed, it stays
// away until another game leaves something out.
import { useQuery } from "@tanstack/react-query";
import { getJson, getJsonAt, targetKey } from "../api";
import { modeNameOf } from "../gameText";
import { crossGo } from "../hubs";
import { fmtDate, useT } from "../i18n";
import { useState } from "react";
import { useConfirm } from "../ui";

export type LeftOutItem = { for: string; kind: "model" | "sound" | string; file: string; why: "broken" | "full" | string; map_models?: number };
type Slots = { map?: string; mode?: string; models?: number; sounds?: number; time?: number; left_out?: LeftOutItem[] };
/** /api/servercontent: `server` when the game is a dedicated server (its last map, not "your last game") */
type Content = { slots?: Slots | null; server?: boolean };

/** "weapon Plasma Rifle (plasma_rifle)" -> the studio it came from and its name */
function whose(f: string): { studio: "weapons" | "classes" | null; name: string } {
  const m = f.match(/^(weapon|class) (.+?)(?: \(([^)]*)\))?$/);
  if (!m) return { studio: null, name: f };
  return { studio: m[1] === "weapon" ? "weapons" : "classes", name: m[2] };
}

/** the game it was, for the dismissed note: a later game's list shows again */
const gameKey = (s: Slots) => `${s.map ?? ""}:${s.time ?? 0}`;
const DISMISS = (own?: boolean) => `ls.left-out.dismissed:${own ? "local" : targetKey()}`;
function dismissedGame(own?: boolean) {
  try {
    return localStorage.getItem(DISMISS(own));
  } catch {
    return null;
  }
}

/** "9:10 PM" today, "Dec 17, 9:10 PM" before */
function gameTime(unix: number) {
  const d = new Date(unix * 1000);
  const today = new Date().toDateString() === d.toDateString();
  return fmtDate(d, today ? { hour: "numeric", minute: "2-digit" } : { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
}

/** The list for one game: `own` reads the game Play starts (the studios'), otherwise the
 *  server picked at the top. `only` keeps one studio's (Weapon Studio shows its weapons'). */
export function LeftOutNotice({ own, only, open }: { own?: boolean; only?: "weapons" | "classes"; /** the list shown at first (the studios'); otherwise one line opens it */ open?: boolean }) {
  const { t } = useT("getMore");
  const ask = useConfirm();
  const [dismissed, setDismissed] = useState(() => dismissedGame(own));
  // (the studios ask again now and then, so a fix or a new game shows soon; a server's page when it's
  // looked at again: its file may be on another computer)
  const q = useQuery({
    queryKey: ["servercontent", "left-out", own ? "local" : targetKey()],
    queryFn: ({ signal }) => (own ? getJsonAt<Content>("/api/servercontent", null, signal) : getJson<Content>("/api/servercontent")),
    refetchInterval: own ? 20_000 : false,
    refetchOnWindowFocus: true,
  });
  const slots = q.data?.slots ?? null;
  const items = (slots?.left_out ?? []).filter((it) => !only || whose(it.for).studio === only);
  if (!slots || !items.length || dismissed === gameKey(slots)) return null;
  const studioName = (s: "weapons" | "classes") => (s === "weapons" ? t("leftOut.weaponStudio") : t("leftOut.classStudio"));
  const dismiss = () => {
    const k = gameKey(slots);
    try {
      localStorage.setItem(DISMISS(own), k);
    } catch {
      /* (only for this visit then) */
    }
    setDismissed(k);
  };
  // "Zombie Escape on ze_dustwood_lb, 9:10 PM"
  const map = slots.map ?? "";
  const when = slots.time ? gameTime(slots.time) : "";
  const game = slots.mode ? t("leftOut.gameModeMap", { mode: modeNameOf(slots.mode), map, time: when }) : t("leftOut.gameMap", { map, time: when });
  const title = !map || !when ? t("leftOut.title", { count: items.length }) : only === "classes" ? t("leftOut.lastGameClasses", { count: items.length, game }) : only === "weapons" ? t("leftOut.lastGameWeapons", { count: items.length, game }) : q.data?.server ? t("leftOut.lastMap", { count: items.length, game }) : t("leftOut.lastGame", { count: items.length, game });
  return (
    <section className="banner left-out" aria-labelledby="left-out-title">
      <div className="left-out-head">
        <div className="left-out-top">
          <b id="left-out-title">{title}</b>
          <button type="button" className="btn small" onClick={dismiss}>
            {t("leftOut.dismiss")}
          </button>
        </div>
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
                {/* (not in the studio it's already in) */}
                {w.studio && w.studio !== only && (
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
