// Living world and events (mockup v6 01, inside Settings): the Living world preset and its nine
// feature switches (events.rs FEATURES), how often things happen, the app-wide site music mute,
// Drama (the "drama" event kind) and a real week from this career, with nothing to click.
import { useT } from "../../../i18n";
import type { Night, Outcome } from "../types";
import type { TabProps } from "../tabProps";
import { clanName } from "../weekKit";
import { useMoreAct } from "./api";
import { Busy, Hdr, P } from "./peopleKit";
import GameFeel from "../feel/GameFeel";

/** events.rs: the features Standard turns on (the rest only Full) */
const STANDARD = ["site", "news", "hltv", "cups", "burnout"];
/** the feature an event kind needs (events.rs `on`) */
const KIND_FEATURE: Record<string, string> = { drama: "news", accuse: "claims", transfer: "transfers", life: "life", gear: "gear" };
// (careerux: Focused keeps the clan site and forums: the Browser is there at every level)
const presetOn = (preset: string, f: string) => (preset === "full" ? true : preset === "focused" ? f === "site" : STANDARD.includes(f));

export default function World({ view, setView }: TabProps) {
  const { t } = useT("career");
  const { act, busy } = useMoreAct(view, setView);
  const m = view.more;
  if (!m) return <section className="mp mp-box mp-off" data-more="World">{t(P("notHere"))}</section>;
  const w = m.world;
  const ev = m.events;
  const on = (f: string) => w.features.find((x) => x.id === f)?.on ?? false;
  const saving = t(P("saving"));
  // the kinds the person turned off (kinds off because their feature is off aren't theirs)
  const ownOff = ev.off.filter((k) => !KIND_FEATURE[k] || on(KIND_FEATURE[k]));
  const setPreset = (preset: string) => act({ do: "world", preset, features: {} }, "more:world", saving);
  const setFeature = (f: string, value: boolean) => {
    // (the route sets the preset and then the switches given: send each one that differs from it)
    const features: Record<string, boolean> = {};
    for (const x of w.features) {
      const want = x.id === f ? value : x.on;
      if (want !== presetOn(w.preset, x.id)) features[x.id] = want;
    }
    act({ do: "world", preset: w.preset, features }, `more:world:${f}`, saving);
  };
  const setEvents = (freq: string, off: string[]) => act({ do: "events", freq, off }, "more:events", saving);
  const worldBusy = busy("more:world") || w.features.some((x) => busy(`more:world:${x.id}`));
  const muted = !!m.site?.music?.muted;
  const dramaOn = on("news") && !ev.off.includes("drama");
  return (
    <div className="mp mp-world" data-more="World">
      <Hdr title={t(P("world.title"))} sub={t(P("world.sub"))} />
      <section className="mp-box" style={{ marginBottom: 14 }} aria-busy={worldBusy || undefined}>
        <div className="mp-row" style={{ justifyContent: "space-between" }}>
          <h2>{t(P("world.living"))}</h2>
          <Busy on={busy("more:world")} label={saving} />
        </div>
        <p className="mp-dim mp-sm mp-mt8">{t(P("world.core"))}</p>
        <div className="mp-preset mp-mt8" role="group" aria-label={t(P("world.living"))}>
          {w.presets.map((p) => (
            <button key={p} type="button" aria-pressed={w.preset === p} disabled={worldBusy} onClick={() => w.preset !== p && setPreset(p)} data-preset={p}>
              <PresetText p={p} />
            </button>
          ))}
        </div>
        <div className="mp-feat mp-mt8">
          {w.features.map((f) => (
            <label key={f.id} data-feature={f.id}>
              <input type="checkbox" checked={f.on} disabled={worldBusy} onChange={(e) => setFeature(f.id, e.target.checked)} />
              <span className="mp-ftxt">
                <b>{t(P(`world.features.${f.id}`))}</b>
                <span>{t(P(`world.featureText.${f.id}`))}</span>
              </span>
              {busy(`more:world:${f.id}`) ? <small><Busy on label={saving} /></small> : !STANDARD.includes(f.id) && <small>{t(P("world.fullTag"))}</small>}
            </label>
          ))}
        </div>
      </section>
      {/* (careerux: the match extras table is the preset's detail: behind Customize) */}
      <details className="mp-box mp-customize" style={{ marginBottom: 14 }}>
        <summary>{t(P("world.customizeExtras"))}</summary>
        <GameFeel view={view} setView={setView} />
      </details>
      <div className="mp-g2">
        <section className="mp-box" aria-busy={busy("more:events") || busy("more:siteMute") || undefined}>
          <div className="mp-row" style={{ justifyContent: "space-between" }}>
            <h2>{t(P("world.often"))}</h2>
            <Busy on={busy("more:events")} label={saving} />
          </div>
          <div className="mp-seg" role="group" aria-label={t(P("world.often"))}>
            {ev.freqs.map((f) => (
              <button key={f} type="button" className="btn" aria-pressed={ev.freq === f} disabled={busy("more:events")} onClick={() => ev.freq !== f && setEvents(f, ownOff)} data-freq={f}>
                {t(P(`world.freqs.${f}`))}{f === "normal" && <em className="mp-rec">{t(P("world.recommended"))}</em>}
              </button>
            ))}
          </div>
          <div className="mp-freq">
            {["few", "normal", "lots"].map((f) => (
              <div key={f}><b>{t(P(`world.freqCards.${f}.n`))}</b>{t(P(`world.freqCards.${f}.text`))}</div>
            ))}
          </div>
          <p className="mp-note mp-mt8">{t(P("world.oftenNote"), { n: ev.cooldown })}</p>
          <h2 className="mp-mt">{t(P("world.music"))}</h2>
          <div className="mp-tgl mp-mt8">
            <label data-toggle="siteMute">
              <input type="checkbox" checked={muted} disabled={busy("more:siteMute")} onChange={(e) => act({ do: "siteMute", on: e.target.checked }, "more:siteMute", saving)} />
              <b>{t(P("world.mute"))} <Busy on={busy("more:siteMute")} label={saving} /></b>
              <small>{t(P("world.muteText"))}</small>
            </label>
          </div>
          <h2 className="mp-mt">{t(P("world.drama"))}</h2>
          <div className="mp-tgl mp-mt8">
            <label data-toggle="drama" className={on("news") ? "" : "off"}>
              <input type="checkbox" checked={dramaOn} disabled={!on("news") || busy("more:events")} onChange={(e) => setEvents(ev.freq, e.target.checked ? ownOff.filter((k) => k !== "drama") : [...ownOff, "drama"])} />
              <b>{t(P("world.dramaLine"))}</b>
              <small>{on("news") ? t(P("world.dramaText")) : t(P("world.dramaNeedsSite"))}</small>
            </label>
          </div>
          <p className="mp-note mp-mt8">{t(P("world.dramaNote"))}</p>
        </section>
      </div>
      <NormalWeek {...{ view, setView }} />
    </div>
  );
}

/** "A normal week": this career's last full week (the nights since the match before it), real
 *  results only. Nothing played yet: the box doesn't show. */
function NormalWeek({ view }: Pick<TabProps, "view" | "setView">) {
  const { t } = useT("career");
  const c = view.career;
  const m = view.more!;
  const done = c.nights.filter((n) => n.state === "done");
  const matches = done.map((n, i) => ({ n, i })).filter(({ n }) => n.kind === "match" && n.result);
  if (!matches.length) return null;
  const last = matches[matches.length - 1];
  const from = matches.length > 1 ? matches[matches.length - 2].i + 1 : 0;
  const week = done.slice(from, last.i + 1);
  const ids = new Set(week.map((n) => n.id));
  const weekNo = Number(/(\d+)$/.exec(last.n.id)?.[1] ?? c.week);
  const asked = c.events.filter((e) => ids.has(e.night)).length;
  const kindOf = (n: Night) => n.kind as string;
  const line = (n: Night) => {
    const r = n.result as Outcome | null;
    const vs = clanName(c, n.vs);
    const kind = kindOf(n);
    if (kind === "rest") return { what: t(P("world.week.rest")), how: t(P("world.week.restHow")) };
    if (!r) return { what: t(P("world.week.noResult"), { vs }), how: "" };
    const res = r.score[0] > r.score[1] ? "won" : r.score[0] < r.score[1] ? "lost" : "tied";
    const viewers = (n as Night & { viewers?: number }).viewers;
    const k = kind === "match" ? "match" : kind === "cup" ? "cup" : kind === "lan" ? "lan" : "scrim";
    const what = t(P(`world.week.${k}.${res}`), { vs, us: r.score[0], them: r.score[1] }) + (viewers ? ` ${t(P("world.week.hltv"), { n: viewers })}` : "");
    return { what, how: [t(P(`world.week.kinds.${k}`)), r.map || n.map].filter(Boolean).join(" · ") };
  };
  return (
    <section className="mp-box mp-mt" data-normal-week>
      <h2>{t(P("world.normal"))}</h2>
      <p className="mp-dim mp-sm">
        {t(P("world.normalSub"), { season: t(`seasons.${c.season.toLowerCase()}`), year: c.year, week: weekNo, preset: t(P(`world.presets.${m.world.preset}.name`)), freq: t(P(`world.freqs.${m.events.freq}`)) })}
      </p>
      <ul className="mp-qlog mp-mt8">
        {week.map((n) => {
          const l = line(n);
          return (
            <li key={n.id}>
              <time>{t(P(`world.week.short.${["scrim", "match", "rest", "cup", "lan"].includes(kindOf(n)) ? kindOf(n) : "scrim"}`))}</time>
              <span>{l.what}{l.how && <span className="opt2">{l.how}</span>}</span>
            </li>
          );
        })}
      </ul>
      <p className="mp-note mp-mt8">{asked ? t(P("world.asked"), { count: asked }) : t(P("world.askedNone"))}</p>
    </section>
  );
}

/** A Living world preset, explained where you choose it (careerux): what you get, and the time it
 *  costs. Used here and in New career. */
const WHAT: Record<string, number> = { focused: 4, standard: 6, full: 6 };
export function PresetText({ p }: { p: string }) {
  const { t } = useT("career");
  const lines = Array.from({ length: WHAT[p] ?? 0 }, (_, i) => t(P(`world.what.${p}.${i}`)));
  return (
    <>
      <b>
        {t(P(`world.presets.${p}.name`))}
        {p === "standard" && <em className="mp-rec">{t(P("world.recommended"))}</em>}
      </b>
      {lines.length ? (
        <ul className="mp-what">{lines.map((l) => <li key={l}>{l}</li>)}</ul>
      ) : (
        <span>{t(P(`world.presets.${p}.text`))}</span>
      )}
      <small className="mp-time">{t(P(`world.time.${p}`))}</small>
    </>
  );
}
