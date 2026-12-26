// Career's page parts (the tabs' sections), used by Career.tsx and the tab files.
import { JoinWays } from "./more/JoinWays";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { getJson, postJson, useActions } from "../../api";
import { fmtDate, hasText, tr, useT } from "../../i18n";
import { BusyButton, Info, SectionHead, SexPick, useConfirm, useToast } from "../../ui";
import { NumBox } from "../../numberSlider";
import { CARD_STATS, failed, type Career as CareerData, type Clock, type Fail, type Fate, type Memorial, type Moment, type Night, type Player, type Talked, type View } from "./types";
import { FriendRecruits } from "./CareerFriends";
import "../botfriends/botfriends.css";
import "./career.css";
import type { MoreTab } from "./more/pages";
import { TrailSwitch } from "../TrailSwitch";
import { NumInput } from "../../numInput";
import { Crest } from "./art";
import { Portrait } from "./models";
import "./rooms.css";


export type Tab = "tryouts" | "lineup" | "week" | "team" | "league" | "practice" | "scouting" | "locker" | "clan" | "result" | "settings" | "overlay" | "night" | "why" | "browser" | "coop" | "coop-rules" | "help" | "fund" | "past" | "m-news" | MoreTab;

export type StartWith = NewClan | { roster: string } | { takeover: string; /** the region whose Open it's in (regions.rs; none: North America) */ region?: string };
export type TakeOption = { id: string; name: string; tag: string; strength: number; rank: number; goal: string; style: string; premade: boolean; stars: { id: string; name: string; pos: string; aim: number; age: number }[] };
export type StartOpts = { consequences: string; pace: string; nights?: number[]; minute?: number; women?: number; rivals?: string; seed?: string; role?: string; pos?: string; caller?: string; /** the Living world preset (events.rs) and a Custom world (budget.rs; never Hardcore) */ world?: string; custom_world?: boolean; /** the start year (2003-2007) and season length (length.rs); left out: 2004, normal */ start_year?: number; length?: string; /** the Match simulation level (season.rs; careerux: More options); left out: Balanced */ level?: string ; /** a league of your own (league/, career/custom.rs; a Custom world only) */ league?: unknown };
export type NewClan = { name: string; tag: string; style: string; region: string; colors: string[] };
export const TAG_STYLES = ["[tag]", "tag|", "-=tag=-", "tag.", "(tag)"];
export const REGIONS = ["us", "uk", "de", "se", "fi", "pl", "fr", "nl", "dk", "br", "ru", "au", "ca", "es", "ar", "cl", "ua", "kr", "cn", "jp", "za", "tr", "eg", "nz"];

export const gk = (key: string, g?: unknown, off?: unknown) =>
  // (after your season ended: "next season" where the line says "sunday"; deck.rs season_over_words)
  off === true && hasText(`${key}_off`, "career") ? `${key}_off` : g === "f" && (hasText(`${key}_f`, "career") || hasText(`${key}_f_other`, "career")) ? `${key}_f` : key;

/** Rival skill: Gentle / Normal / Steep (curve.rs) */
export function RivalPick({ value, set, disabled }: { value: string; set: (v: string) => void; disabled?: boolean }) {
  const { t } = useT("career");
  return (
    <div className="career-levels" role="radiogroup" aria-label={t("rivals.title")}>
      {["gentle", "normal", "steep"].map((r) => (
        <button key={r} type="button" role="radio" aria-checked={value === r} className="panel career-level" disabled={disabled} onClick={() => value !== r && set(r)}>
          <b>{t(`rivals.${r}.name`)}</b>
          <span>{t(`rivals.${r}.text`)}</span>
        </button>
      ))}
    </div>
  );
}

/** A weekday's name in the page's language (0 Sunday) */
export const weekday = (d: number) => fmtDate(new Date(Date.UTC(2026, 10, 1 + d, 12)), { weekday: "long", timeZone: "UTC" });
/** A night's time in the page's language, local time */
export const when = (at: number) => fmtDate(at * 1000, { weekday: "long", month: "long", day: "numeric", hour: "numeric", minute: "2-digit" });
/** How long until a time: "2 d 3 h", "45 min" */
export function until(at: number, now: number) {
  const s = Math.max(0, at - now);
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.ceil((s % 3600) / 60);
  return d > 0 ? tr("career:clock.inDays", { d, h }) : h > 0 ? tr("career:clock.inHours", { h, m: m % 60 }) : tr("career:clock.inMinutes", { m });
}


// ---- This week ---------------------------------------------------------------------------

/** A practice match's sparring clan and how it plays, as a sentence: "Hiisi on AWPs",
 *  "Hiisi playing like your rival (Rampage Gaming)" (U-063: the picker's labels stay labels) */
export function sparLine(n: Night, c?: CareerData) {
  const name = (id: string) => (id === c?.clan.id ? c.clan.name : c?.others.find((o) => o.id === id)?.name);
  const clan = (n.vs && name(n.vs)) || tr("career:practice.sparClan");
  const rival = c?.league?.rival ? name(c.league.rival) ?? "" : "";
  const style = n.style && hasText(`practice.sparLine.${n.style}`, "career") ? n.style : "plain";
  return style === "rival" && !rival ? tr("career:practice.sparLine.rivalNone", { clan }) : tr(`career:practice.sparLine.${style}`, { clan, rival });
}

export function rulesLine(n: Night, c?: CareerData) {
  if (n.kind === "dryrun") return tr("career:practice.dryRunRules", { rounds: n.maxrounds });
  if (n.style) return tr("career:practice.sparRules", { rounds: n.maxrounds, line: sparLine(n, c) });
  return n.playall ? tr("career:night.rulesScrim", { rounds: n.maxrounds }) : tr("career:night.rulesMatch", { rounds: n.maxrounds, win: n.maxrounds / 2 + 1 });
}

export function Bar({ label, value, info }: { label: string; value: number; info?: string }) {
  return (
    <div className="career-stat">
      <span className="career-stat-name">{label}{info && <Info text={info} />}</span>
      <span className="career-stat-bar" role="meter" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={value}>
        <span style={{ width: `${Math.max(0, Math.min(100, value))}%` }} />
      </span>
      <b>{value}</b>
    </div>
  );
}

export function Mood({ feel }: { feel: number }) {
  const { t } = useT("career");
  const v = Math.max(-5, Math.min(5, feel));
  return <span className={`career-mood ${v > 0 ? "good" : v < 0 ? "bad" : ""}`}>{t(`lineup.moods.${v}`)}</span>;
}

/** Form from the last three nights' ratings (people.rs form_word) */
export function formWord(p: Player) {
  const f = p.form ?? [];
  const avg = f.length ? f.reduce((a, b) => a + b, 0) / f.length : 1;
  return avg >= 1.15 ? "hot" : avg <= 0.85 ? "cold" : "steady";
}

/** A player and their numbers; `infos`: what each number does (on the first card of a row only) */
export function PlayerCard({ p, you, pos = "anchor", infos, ours }: { p?: Player; you?: boolean; pos?: string; infos?: boolean; ours?: boolean }) {
  const { t } = useT("career");
  if (you || !p) {
    return (
      <div className="panel career-player you">
        <div className="career-player-top">
          <h4>{t("lineup.you")}</h4>
          <span className="career-pos">{t(`lineup.pos.${pos}`)}<Info text={t(`lineup.posInfo.${pos}`)} /></span>
        </div>
        <p className="muted">{t("lineup.youNote")}</p>
      </div>
    );
  }
  return (
    <div className={`panel career-player${p.bench ? " bench" : ""}`}>
      <div className="career-player-top">
        <h4>{p.name}{p.ringer && <> <span className="bf-mark">{tr("botfriends:career.ringerTitle")}</span></>}</h4>
        <span className="career-pos">{t(`lineup.pos.${p.pos}`)}<Info text={t(`lineup.posInfo.${p.pos}`)} /></span>
      </div>
      <p className="muted career-player-who">{t("lineup.age", { age: p.age, region: t(`regions.${p.region}`) })}</p>
      {CARD_STATS.map((s) => <Bar key={s} label={t(`lineup.${s}`)} value={p.stats[s]} info={infos ? t(`lineup.statInfo.${s}`) : undefined} />)}
      {p.form && p.form.length > 0 && (
        <p className="career-player-feel">
          <span>{t("lineup.form")}{infos && <Info text={t("lineup.formInfo")} />}</span> <span className={`career-mood ${formWord(p) === "hot" ? "good" : formWord(p) === "cold" ? "bad" : ""}`}>{t(`lineup.forms.${formWord(p)}`)}</span>
        </p>
      )}
      {ours && (
        <p className="career-player-feel">
          <span>{t("lineup.feel")}</span> <Mood feel={p.feel} />
        </p>
      )}
    </div>
  );
}

export function Lineup({ c, home, away, vs, youPos, youPlay }: { c: CareerData; home: string[]; away: string[]; vs: string; youPos: string; youPlay: boolean }) {
  const { t } = useT("career");
  const by = (id: string) => c.players.find((p) => p.id === id);
  // (watching or skipping, the bench player in your place is one of the five)
  const bench = c.players.filter((p) => p.clan === c.clan.id && p.bench && !home.includes(p.id));
  const theirs = c.others.find((o) => o.id === vs);
  return (
    <>
      <section>
        <SectionHead title={t("lineup.title")} />
        <div className="career-players">
          {youPlay && <PlayerCard you pos={youPos} />}
          {home.map((id, i) => <PlayerCard key={id} p={by(id)} infos={i === 0} ours />)}
        </div>
        {bench.length > 0 && (
          <p className="muted career-bench">
            {t("lineup.bench")}: {bench.map((p) => p.name).join(", ")}
          </p>
        )}
      </section>
      <section>
        <SectionHead title={`${t("lineup.theirs")}: ${theirs?.name ?? vs}`} />
        <div className="career-players">
          {away.map((id, i) => <PlayerCard key={id} p={by(id)} infos={i === 0} />)}
        </div>
      </section>
    </>
  );
}

// ---- Locker room ------------------------------------------------------------------------

export const slug = (name: string) => name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
/** A made-up evening clock for the log: the IRC look, not a real time */
export const clockOf = (n: number) => {
  const m = (20 * 60 + 40 + n * 2) % (24 * 60);
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
};

export function nickOf(c: CareerData, who: string) {
  if (who === "you") return tr("career:locker.you");
  return c.players.find((p) => p.id === who)?.name ?? who;
}

/** a key in the career namespace unless it names its own (the Locker room deck's "lockerroom:ev.x.say.0") */
export const careerKey = (k: string) => (k.includes(":") ? k : `career:${k}`);

export function memoryText(m: { key: string; args: Record<string, unknown>; count: number }) {
  const text = tr(careerKey(m.key), m.args as Record<string, string>);
  return m.count > 1 ? tr("career:locker.times", { text, count: m.count }) : text;
}

/** the guns a promise can name (lockermem.rs GUNS), as people write them */
const GUN_NAMES: Record<string, string> = { awp: "AWP", ak47: "AK-47", m4a1: "M4A1", deagle: "Deagle", scout: "Scout", mp5: "MP5", famas: "FAMAS", galil: "Galil" };

/** What a bot remembers from the Locker room (lockermem.rs), in the reader's language: a written
 *  choice by its key, something typed by its kind and what it's about */
export function talkedText(m: Talked) {
  const map = m.map.replace(/^[a-z]+_/, "");
  const args: Record<string, string> = { ...(m.args as Record<string, string>), what: m.what.length <= 2 ? m.what.toUpperCase() : m.what, gun: GUN_NAMES[m.what] ?? m.what, note: m.note, map };
  if (m.key) return tr(careerKey(m.key), args);
  const key = hasText(`lockermem.typed.${m.kind}.${m.act}`, "career") ? `lockermem.typed.${m.kind}.${m.act}` : `lockermem.typed.${m.kind}.other`;
  const text = tr(`career:${key}`, args);
  return map && (m.kind === "promise" || m.kind === "plan") ? tr("career:lockermem.onMap", { text, map }) : text;
}

/** How it went, when the game judged it ("Kept: held it 3 of 4 rounds") */
export function talkedState(m: Talked) {
  if (!m.state || !hasText(`lockermem.state.${m.state}`, "career")) return "";
  const s = tr(`career:lockermem.state.${m.state}`);
  const o = m.outcome ?? {};
  if (typeof o.held === "number" && typeof o.of === "number") return tr("career:lockermem.held", { state: s, held: o.held, of: o.of });
  return s;
}

// ---- Tryouts -----------------------------------------------------------------------------

/** Your own clan's tryouts: who you've signed, and the candidates from #findclan with what you
 *  know of them (ranges, a report, or their real numbers after a tryout night) */
export function Tryouts({ view, setView, openTab }: { view: View; setView: (v: View) => void; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const info = view.tryouts!;
  const coach = view.role?.kind === "coach";
  const mine = c.players.filter((p) => p.clan === c.clan.id);
  const cands = c.players.filter((p) => p.clan === "trial");
  const tryoutOn = c.nights.find((n) => n.kind === "tryout" && n.state !== "done");
  const bring = (text: string, into: "candidates" | "rival") =>
    run(`career:import:${c.id}`, async () => {
      const r = await postJson<(View & { imported?: { candidates?: number } }) | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/import`, { as: into, text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("make.brought", { count: r.imported?.candidates ?? 0 }));
    }, t("night.saving"));
  const act = (who: Player, what: "report" | "night" | "sign") =>
    run(`career:tryout:${who.id}:${what}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/tryout`, { player: who.id, what }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      if (what === "sign") toast(t("tryouts.signed", { name: who.name }));
      if (what === "night") {
        toast(t("tryouts.nightOn", { name: who.name }));
        openTab("week");
      }
    }, what === "night" ? t("tryouts.settingUp") : t("night.saving"));
  return (
    <div className="stack career-tryouts">
      {/* (Recruit with Tryouts open, once the clan has its five: the other ways too; UX-d P4) */}
      {info.ready && <JoinWays view={view} openTab={openTab} here="tryouts" />}
      <section>
        <SectionHead title={t("tryouts.title")} note={t(coach ? "tryouts.noteCoach" : "tryouts.note", { tag: info.tag })} />
        <p className={`panel ${info.ready ? "" : "career-warn"}`}>
          {info.ready ? t("tryouts.ready", { count: info.signed, max: info.max }) : t("tryouts.needLeft", { count: Math.max(1, info.need - info.signed), signed: info.signed, need: info.need })}
        </p>
        {mine.length > 0 && (
          <div className="career-players">
            {mine.map((p) => <PlayerCard key={p.id} p={p} ours />)}
          </div>
        )}
      </section>
      {/* (your bot friends first: they're your first recruits) */}
      <FriendRecruits view={view} setView={setView} />
      <section>
        <SectionHead title={t("tryouts.candidates")} note={t("tryouts.candidatesNote")} />
        {cands.length ? (
          <div className="career-cands">
            {cands.map((p) => {
              const known = (p.known ?? "unknown") as "unknown" | "report" | "seen";
              const cond = p.cond ?? "";
              const busyAny = (w: string) => busy(`career:tryout:${p.id}:${w}`);
              return (
                <article key={p.id} className="panel career-cand" aria-label={p.name}>
                  <div className="career-player-top">
                    <h4>{p.name}{p.friend && <> <span className="bf-mark">{tr("botfriends:career.mark")}</span></>}</h4>
                    <span className="career-pos">{t(`lineup.pos.${p.pos}`)}<Info text={t(`lineup.posInfo.${p.pos}`)} /></span>
                  </div>
                  <p className="muted career-player-who">{t("lineup.age", { age: p.age, region: t(`regions.${p.region}`) })}</p>
                  <p className="career-cand-line">&ldquo;{t(`tryouts.lines.${p.line ?? 0}`)}&rdquo;</p>
                  {cond && <p className="career-cand-cond">{t(gk(`tryouts.cond.${cond}`, p.g), { fee: info.fee })}</p>}
                  {known === "seen" ? (
                    CARD_STATS.map((s) => <Bar key={s} label={t(`lineup.${s}`)} value={p.stats[s]} />)
                  ) : (
                    CARD_STATS.map((s) => {
                      const r = p.range?.[s] ?? [0, 100];
                      return <RangeBar key={s} label={t(`lineup.${s}`)} lo={r[0]} hi={r[1]} />;
                    })
                  )}
                  {known === "report" && p.report && <p className="muted">{t("tryouts.reportLine", { best: t(`lineup.${p.report.best}`).toLowerCase(), worst: t(`lineup.${p.report.worst}`).toLowerCase() })}</p>}
                  {p.tryout && <p className="career-cand-tryout">{t("tryouts.tryoutLine", { k: p.tryout.k, d: p.tryout.d, us: p.tryout.score[0], them: p.tryout.score[1] })}</p>}
                  <p className="muted career-cand-known">{t(gk(`tryouts.known.${known}`, p.g))}</p>
                  <div className="row">
                    {known === "unknown" && <BusyButton className="btn" busy={busyAny("report")} label={t("tryouts.report")} busyLabel={t("night.saving")} onClick={() => act(p, "report")} />}
                    {known !== "seen" && <BusyButton className="btn" busy={busyAny("night")} label={t("tryouts.night")} busyLabel={t("tryouts.settingUp")} disabled={!!tryoutOn} onClick={() => act(p, "night")} />}
                    <BusyButton className="btn primary" busy={busyAny("sign")} label={t(gk("tryouts.sign", p.g))} busyLabel={t("night.saving")} disabled={mine.length >= info.max} onClick={() => act(p, "sign")} />
                  </div>
                </article>
              );
            })}
          </div>
        ) : (
          <p className="panel muted">{t("tryouts.none")}</p>
        )}
        {tryoutOn && <p className="muted">{t("tryouts.oneOn")}</p>}
      </section>
      <section>
        <SectionHead title={t("make.bringTitle")} note={t("make.bringNote")} />
        <div className="row">
          <FilePick label={t("make.import")} accept=".lsplayer,.lsroster,.json" disabled={busy(`career:import:${c.id}`)} onText={(text) => bring(text, "candidates")} />
        </div>
        <MakePlayer onAdd={(text) => bring(text, "candidates")} busy={busy(`career:import:${c.id}`)} />
      </section>
    </div>
  );
}

/** A stat you don't know exactly yet: its range */
export function RangeBar({ label, lo, hi }: { label: string; lo: number; hi: number }) {
  return (
    <div className="career-stat career-range">
      <span className="career-stat-name">{label}</span>
      <span className="career-stat-bar" role="meter" aria-label={label} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((lo + hi) / 2)} aria-valuetext={`${lo}-${hi}`}>
        <span style={{ marginLeft: `${lo}%`, width: `${Math.max(2, hi - lo)}%` }} />
      </span>
      <b>{lo}-{hi}</b>
    </div>
  );
}

// ---- The clan fund -----------------------------------------------------------------------

// ---- Players and rosters as files ----------------------------------------------------------

/** Picks a file and hands over its text */
/** Calls during your night, from the phone or the overlay (role.rs): a suggestion to your caller,
 *  or a call (an overrule when a bot calls) */
/** Your clan's plans tonight, each side's (/api/career/:id/trail: the plays the night's plan files give your clan
 *  on its map - a new clan's era book too - the ones a call can run) */
export function useNightPlans(careerId: string, night?: string): { t: string[]; ct: string[] } | null {
  const [plans, setPlans] = useState<{ t: string[]; ct: string[] } | null>(null);
  useEffect(() => {
    if (!night) return setPlans(null);
    let gone = false;
    getJson<{ ok: boolean; t?: string[]; ct?: string[] }>(`/api/career/${encodeURIComponent(careerId)}/trail?night=${encodeURIComponent(night)}`)
      .then((d) => !gone && setPlans(d.ok ? { t: d.t ?? [], ct: d.ct ?? [] } : null))
      .catch(() => !gone && setPlans(null));
    return () => {
      gone = true;
    };
  }, [careerId, night]);
  return plans;
}

export function CallBox({ c, plans: known, caller, down, night, side }: { c: CareerData; /** the plans your players know (knows.rs), when tonight's aren't to be had */ plans: string[]; caller: string; /** the bot caller is dead this round: gm_tactics holds a suggestion till the next one (PL-1, TAC_CALLER_DOWN) */ down?: boolean; /** tonight's night: its plans for your side are the list */ night?: string; /** your side now ("T"/"CT"), from the live feed */ side?: string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const tonight = useNightPlans(c.id, night);
  // (your side's plays tonight; both sides' before the feed says which; what your players know without them)
  const sidePlans = tonight ? (side === "T" ? tonight.t : side === "CT" ? tonight.ct : [...tonight.t, ...tonight.ct]) : [];
  const plans = sidePlans.length ? sidePlans : known;
  const [plan, setPlan] = useState(plans[0] ?? "");
  // (the list came in after the box opened, or the side changed at half-time: its first play, unless one was typed)
  const first = plans[0] ?? "";
  const [seeded, setSeeded] = useState(first);
  if (first !== seeded) {
    setSeeded(first);
    if (!plan || plan === seeded) setPlan(first);
  }
  const botCalls = caller !== "you";
  const name = c.players.find((p) => p.id === caller)?.name ?? "";
  const key = `career:call:${c.id}`;
  const send = (how: "suggest" | "call") =>
    run(key, async () => {
      const r = await postJson<{ ok: boolean } | Fail>(`/api/career/${encodeURIComponent(c.id)}/call`, { how, plan }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(how === "suggest" ? t(down ? "calls.suggestedDown" : "calls.suggested", { name, plan }) : t("calls.called", { plan }));
    }, t("calls.sending"));
  return (
    <form className="career-calls" onSubmit={(e) => { e.preventDefault(); if (plan.trim()) send(botCalls ? "suggest" : "call"); }}>
      {botCalls && down && <p className="career-warn career-calls-down" data-caller-down>{t("calls.down", { name })}</p>}
      <label>
        <span>{t("calls.label")}</span>
        <input list="career-plan-names" value={plan} maxLength={40} onChange={(e) => setPlan(e.target.value)} aria-label={t("calls.label")} />
        <datalist id="career-plan-names">{plans.map((p) => <option key={p} value={p} />)}</datalist>
      </label>
      <div className="row">
        {botCalls && <BusyButton type="submit" className="btn" busy={busy(key)} label={t(down ? "calls.suggestNext" : "calls.suggest", { name })} busyLabel={t("calls.sending")} disabled={!plan.trim()} />}
        <button type="button" className={botCalls ? "btn danger" : "btn primary"} disabled={busy(key) || !plan.trim()} onClick={() => send("call")}>{botCalls ? t("calls.overrule") : t("calls.call")}</button>
      </div>
    </form>
  );
}

/** Your role (role.rs): Player-captain or Manager-coach, your starting position, who calls */
export function RolePanel({ view, setView, compact, line }: { view: View; setView: (v: View) => void; /** Get ready's Lineup: your spot and who calls only */ compact?: boolean; /** one line (Captain · Anchor · You call), the panel opening in place under Change... (CAREER-IA M6): Team and Lineup */ line?: boolean }) {
  const { t } = useT("career");
  const [open, setOpen] = useState(false);
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const r = view.role!;
  const key = `career:role:${c.id}`;
  const set = (body: object) =>
    run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/role`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("role.saved"));
    }, t("night.saving"));
  const mine = c.players.filter((p) => p.clan === c.clan.id);
  const ask = useConfirm();
  // (one AWPer a team: taking the AWP, yours takes your old spot, asked first; K-30)
  const pickPos = async (pos: string) => {
    const awper = mine.find((p) => !p.bench && p.pos === "awp");
    if (pos === "awp" && r.pos !== "awp" && awper && !(await ask(t("role.awpSwapAsk", { name: awper.name, pos: t(`lineup.pos.${r.pos}`) }), { ok: t("role.awpSwapOk") }))) return;
    set({ pos });
  };
  const callerName = r.caller === "you" ? t("role.youCall") : t("role.lineCaller", { name: mine.find((p) => p.id === r.caller)?.name ?? r.caller });
  if (line) {
    return (
      <section className={`wk-box role-line${open ? " open" : ""}`} aria-label={t("role.title")} data-role-line>
        <div className="role-line-row">
          <span className="hm-lbl">{t("role.title")}</span>
          <b>{t(`role.kinds.${r.kind}.name`)}</b>
          {r.kind !== "coach" && <span>{t(`lineup.pos.${r.pos}`)}</span>}
          <span>{callerName}</span>
          <button type="button" className="wk-btn wk-small" aria-expanded={open} onClick={() => setOpen(!open)}>{open ? t("role.done") : t("role.change")}</button>
        </div>
        {open && (
          <>
            <p className="wk-dim wk-sm">{t("role.note")}</p>
            {body()}
          </>
        )}
      </section>
    );
  }
  return (
    <section>
      <SectionHead title={t("role.title")} note={t("role.note")} />
      {body()}
    </section>
  );
  function body() {
    return (
      <div className="career-role">
        {!compact && <div className="career-levels" role="radiogroup" aria-label={t("role.kindLabel")}>
          {r.kinds.map((k) => (
            <button key={k} type="button" role="radio" aria-checked={r.kind === k} className="panel career-level" disabled={busy(key)} onClick={() => r.kind !== k && set({ kind: k })}>
              <b>{t(`role.kinds.${k}.name`)}</b>
              <span>{t(`role.kinds.${k}.text`)}</span>
            </button>
          ))}
        </div>}
        <div className="row career-role-picks">
          {r.kind !== "coach" && (
            <label>
              <span>{t("role.pos")}<Info text={t("role.posInfo")} /></span>
              <select value={r.pos} aria-label={t("role.pos")} disabled={busy(key)} onChange={(e) => void pickPos(e.target.value)}>
                {r.positions.map((p) => <option key={p} value={p}>{t(`lineup.pos.${p}`)}</option>)}
              </select>
              {/* (careerux: each choice says what it does, right where you choose it) */}
              <small className="career-role-why">{t(`rooms.newc.posText.${r.pos}.text`).replace(/<\/?\d>/g, "")} {r.pos === "anchor" && t("role.easiest")}</small>
            </label>
          )}
          <label>
            <span>{t("role.caller")}<Info text={t("role.callerInfo")} /></span>
            <select value={r.caller} aria-label={t("role.caller")} disabled={busy(key)} onChange={(e) => set({ caller: e.target.value })}>
              <option value="you">{t("role.youCall")}</option>
              {/* (the bot caller is a bot: not the bench, nor a co-op friend's player; STAB-C2) */}
              {mine.filter((p) => (!p.bench && !(p as { coop?: string }).coop) || p.id === r.caller).map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
            <small className="career-role-why">{t(r.caller === "you" ? (r.kind === "coach" ? "rooms.newc.callerText.youCoach" : "rooms.newc.callerText.you") : r.kind === "coach" ? "rooms.newc.callerText.botCoach" : "rooms.newc.callerText.bot")} {r.caller !== "you" && t("role.recommendedBot")}</small>
            {/* (how the bot caller reads the game and calls, as the brain plays him: together.rs calling) */}
            {r.caller !== "you" && r.reads?.[r.caller] && (
              <small className="career-role-why" data-calling-read>
                {t("role.readsGame")}: <b>{t(`role.reads.${r.reads[r.caller].read}`)}</b> · {t("role.callStyle")}: <b>{t(`role.styles.${r.reads[r.caller].style}`)}</b>
                <Info text={t("role.readInfo")} />
              </small>
            )}
          </label>
          {busy(key) && <span className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("night.saving")}</span>}
        </div>
        {r.kind !== "coach" && !compact && (
          <div className="career-role-trail">
            <TrailSwitch career />
            <small className="career-role-why">{t("role.trailWhy")}</small>
          </div>
        )}
        {r.kind === "coach" && !mine.some((p) => p.bench) && <p className="career-warn wk-sm" data-coach-bench>{t("role.coachNoBench")}</p>}
        {r.caller !== "you" && <p className="muted">{t(gk("role.howToCall", mine.find((p) => p.id === r.caller)?.g), { name: mine.find((p) => p.id === r.caller)?.name ?? "" })}</p>}
      </div>
    );
  }
}

/** Real time, one night: the bots play it at the time, or ask the other clan to move it */
export function ClockControls({ c, n, clock, setView }: { c: CareerData; n: Night; clock: Clock; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [moving, setMoving] = useState(false);
  const [to, setTo] = useState(() => local(n.at! + 86400));
  const post = (body: object, key: string, done?: (v: View & { agreed?: boolean }) => void) =>
    run(key, async () => {
      const v = await postJson<(View & { agreed?: boolean }) | Fail>(`/api/career/${encodeURIComponent(c.id)}/pace`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      done?.(v);
    }, t("night.saving"));
  const autoKey = `career:auto:${c.id}`;
  const moveKey = `career:move:${c.id}`;
  return (
    <div className="career-clock">
      <label className="check-row career-auto">
        <input type="checkbox" checked={!!n.auto} disabled={busy(autoKey)} onChange={(e) => { const on = e.target.checked; void post({ what: "auto", night: n.id, on }, autoKey, () => toast(on ? t("clock.autoOn") : t("clock.autoOff"))); }} />
        <span>{t("clock.auto")}</span>
        {busy(autoKey) && <span className="spinner" aria-hidden="true" />}
      </label>
      {/* (a move is asked three days ahead, pace.rs ASK_AHEAD: inside that it can only fail, so it says why; K-33) */}
      {!moving && n.at && n.at - clock.now < 3 * 86400 ? (
        <p className="muted" data-move-late>{t("clock.moveTooLate")}</p>
      ) : !moving ? (
        <button type="button" className="link inline" disabled={clock.asked >= clock.asks} onClick={() => setMoving(true)}>
          {t("clock.askMove", { left: clock.asks - clock.asked })}
        </button>
      ) : (
        <form className="row career-clock-move" onSubmit={(e) => { e.preventDefault(); void post({ what: "reschedule", night: n.id, at: Math.floor(new Date(to).getTime() / 1000) }, moveKey, (v) => { toast(v.agreed ? t("clock.moveYes") : t("clock.moveNo"), !v.agreed); setMoving(false); }); }}>
          <label>
            <span>{t("clock.moveTo")}</span>
            <input type="datetime-local" value={to} onChange={(e) => setTo(e.target.value)} />
          </label>
          <BusyButton type="submit" className="btn" busy={busy(moveKey)} label={t("clock.ask")} busyLabel={t("clock.asking")} />
          <button type="button" className="btn" onClick={() => setMoving(false)}>{t("first.cancel")}</button>
        </form>
      )}
      <p className="muted">{t("clock.moveRules")}</p>
    </div>
  );
}

/** A unix time as a datetime-local value (local time) */
export function local(at: number) {
  const d = new Date(at * 1000);
  const p = (x: number) => String(x).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** Real time for the career: your nights, a vacation, reminders on Discord */
export function RealTime({ c, clock, setView }: { c: CareerData; clock: Clock; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const day = (at: number) => local(at).slice(0, 10);
  const [from, setFrom] = useState(() => day(clock.now + 3 * 86400));
  const [to, setTo] = useState(() => day(clock.now + 10 * 86400));
  const [hook, setHook] = useState("");
  const post = (body: object, key: string, ok: string) =>
    run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/pace`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      setHook("");
      toast(ok);
    }, t("night.saving"));
  const time = fmtDate(new Date(2026, 0, 1, Math.floor(clock.minute / 60), clock.minute % 60), { hour: "numeric", minute: "2-digit" });
  const vKey = `career:vacation:${c.id}`;
  const dKey = `career:discord:${c.id}`;
  return (
    <section>
      <SectionHead title={t("clock.title")} note={t("clock.yourNights", { days: clock.days.map(weekday).join(", "), time })} />
      <div className="career-realtime">
        <div className="panel">
          <h4>{t("clock.vacation")}</h4>
          <p className="muted">{t("clock.vacationNote", { left: clock.vacationMax - clock.vacationDays })}</p>
          {clock.vacations.map((v) => <p key={v.from}>{t("clock.vacationLine", { from: fmtDate(v.from * 1000, { month: "long", day: "numeric" }), to: fmtDate(v.to * 1000, { month: "long", day: "numeric" }) })}</p>)}
          <form className="row" onSubmit={(e) => { e.preventDefault(); void post({ what: "vacation", from: Math.floor(new Date(`${from}T00:00`).getTime() / 1000), to: Math.floor(new Date(`${to}T23:59`).getTime() / 1000) }, vKey, t("clock.vacationSet")); }}>
            <label><span>{t("clock.from")}</span><input type="date" value={from} onChange={(e) => setFrom(e.target.value)} /></label>
            <label><span>{t("clock.to")}</span><input type="date" value={to} onChange={(e) => setTo(e.target.value)} /></label>
            <BusyButton type="submit" className="btn" busy={busy(vKey)} label={t("clock.takeVacation")} busyLabel={t("night.saving")} />
          </form>
        </div>
        <div className="panel">
          <h4>{t("clock.reminders")}</h4>
          <p className="muted">{t("clock.remindersNote")}</p>
          {clock.discord ? (
            <div className="row">
              <span>{t("clock.discordOn")}</span>
              <BusyButton className="btn" busy={busy(dKey)} label={t("clock.discordOff")} busyLabel={t("night.saving")} onClick={() => void post({ what: "discord", url: "" }, dKey, t("clock.discordRemoved"))} />
            </div>
          ) : (
            <form className="row" onSubmit={(e) => { e.preventDefault(); if (hook.trim()) void post({ what: "discord", url: hook }, dKey, t("clock.discordSaved")); }}>
              <label className="grow"><span>{t("clock.discordLink")}</span><input type="password" autoComplete="off" value={hook} placeholder="https://discord.com/api/webhooks/…" onChange={(e) => setHook(e.target.value)} /></label>
              <BusyButton type="submit" className="btn" busy={busy(dKey)} label={t("clock.discordSave")} busyLabel={t("night.saving")} disabled={!hook.trim()} />
            </form>
          )}
        </div>
      </div>
      {clock.noShows > 0 && <p className="career-warn">{t("clock.noShows", { count: clock.noShows })}</p>}
    </section>
  );
}

/** Ask the coach about a round (coach.rs why): what happened in it, in order of weight, and with AI
 *  Conversation on, the coach saying it his way */
/** The Hall of Fame: every career's legacy and fallen Hardcore clan on this computer (era.rs) */
export function HallOfFame() {
  const { t } = useT("career");
  const [hall, setHall] = useState<(Memorial & { clan?: string; career?: string })[] | null>(null);
  useEffect(() => {
    getJson<{ hall: (Memorial & { clan?: string })[] }>("/api/career/hall").then((r) => setHall(Array.isArray(r?.hall) ? r.hall : [])).catch(() => setHall([]));
  }, []);
  if (!hall || !hall.length) return null;
  return (
    <section className="career-hall">
      <SectionHead title={t("era.hall")} note={t("era.hallNote")} />
      <ul className="career-hall-list">
        {hall.map((h, i) => (
          <li key={i} className={`panel career-hall-entry ${h.how === "finale" ? "legacy" : "fell"}`}>
            <b>{h.clan}</b>
            <span>{h.how === "finale" ? t("era.hallLegacy", { year: h.year }) : t(`fate.how.${h.how}.short`)}</span>
            <span className="muted">{t("era.legacyLine", { seasons: h.seasons, won: h.won, lost: h.lost, titles: h.titles, best: h.best ? t("fate.bestLine", { division: t(`ladder.divisions.${h.best.division}`), place: h.best.place }) : "-" })}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** A fallen clan's five and its best moments, as the Hall of Fame's memorial shows them: the
 *  Careers page's card and the career's own memorial page (U-067). `children` go under the moments. */
export function MemorialBody({ players, moments, moment, game, max, children, coach }: { players: { id: string; name: string; pos: string }[]; moments: Moment[]; moment: (m: Moment) => string; game: string; max?: number; children?: ReactNode; /** a Coach's career: the five are five players, no "You" (K-34) */ coach?: boolean }) {
  const { t } = useT("career");
  return (
    <div className="rooms-start rooms-mcols">
      <div>
        <h3>{t("rooms.careers.theFive")}</h3>
        <ul className="rooms-five">
          {!coach && <li><Portrait id="you" name={t("lineup.you")} game={game} size={48} className="rooms-gsb" /><span><b>{t("lineup.you")}</b></span></li>}
          {players.slice(0, coach ? 5 : 4).map((p) => (
            <li key={p.id}><Portrait id={p.id} name={p.name} game={game} size={48} className="rooms-gsb" /><span><b>{p.name}</b><small>{t(`lineup.pos.${p.pos}`)}</small></span></li>
          ))}
        </ul>
      </div>
      <div>
        <h3>{t("rooms.careers.bestMoments")}</h3>
        {moments.length ? (
          <ul className="rooms-moments">
            {moments.slice(0, max ?? moments.length).map((m, i) => <li key={i}><span className="rooms-pin">{i + 1}</span><span>{moment(m)}{m.map && <small className="rooms-dim">{m.map}</small>}</span></li>)}
          </ul>
        ) : (
          <p className="rooms-dim rooms-small">{t("rooms.careers.noMoments")}</p>
        )}
        {children}
      </div>
    </div>
  );
}

/** A dead Hardcore clan's memorial: how it ended, the record, the players, the moments; then the
 *  end, or going on as Standard */
export function MemorialPage({ c, m, setView }: { c: CareerData; m: NonNullable<Fate["dead"]>; setView: (v: View) => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const goOn = async () => {
    if (!(await ask(t("fate.goOnAsk"), { ok: t("fate.goOn") }))) return;
    await run(`career:goon:${c.id}`, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/go-on`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      toast(t("fate.wentOn"));
      setView(v);
    }, t("night.saving"));
  };
  const moment = (x: Moment) => t(`fate.moments.${x.key}`, { ...x, who: x.who === "you" ? t("lineup.you") : x.who });
  return (
    <div className="stack career-memorial">
      <section className="panel career-memorial-hero">
        <Crest clan={c.clan} size={96} className="rooms-gs career-memorial-crest" />
        <p className="career-sub">{t("fate.memorial")}</p>
        <h1>{c.clan.name}</h1>
        <p className="career-memorial-years">{t("fate.ended", { season: t(`seasons.${m.season || "spring"}`), year: m.year })}</p>
        <p>{t(`fate.how.${m.how}.text`, { clan: c.clan.name, place: m.place, clans: m.clans })}</p>
        {m.why && hasText(`career:fate.why.${m.how}`) && <p className="career-memorial-why">{t(`fate.why.${m.how}`, m.why as Record<string, string | number>)}</p>}
      </section>
      <section className="career-memorial-record">
        <div className="panel"><span>{t("fate.seasons")}</span><b>{m.seasons}</b></div>
        <div className="panel"><span>{t("fate.record")}</span><b>{m.won} - {m.lost}</b></div>
        <div className="panel"><span>{t("fate.titles")}</span><b>{m.titles}</b></div>
        <div className="panel"><span>{t("fate.best")}</span><b>{m.best ? t("fate.bestLine", { division: t(`ladder.divisions.${m.best.division}`), place: m.best.place }) : "-"}</b></div>
      </section>
      <section className="rooms-box rooms-memo">
        <MemorialBody players={m.players} moments={m.moments} moment={moment} game={c.game} coach={m.coach} />
      </section>
      <section className="panel career-memorial-choice">
        <h2>{t("fate.whatNow")}</h2>
        <p>{t("fate.whatNowText")}</p>
        <div className="row">
          <BusyButton className="btn" busy={busy(`career:goon:${c.id}`)} label={t("fate.goOn")} busyLabel={t("night.saving")} onClick={goOn} />
        </div>
        <p className="muted">{t("fate.restInPeace")}</p>
      </section>
    </div>
  );
}

/** `onFile`: the file itself (a career file is a zip that can be gigabytes: never read as text) */
export function FilePick({ label, accept, disabled, onText, onFile, link, children }: { label?: string; accept: string; disabled?: boolean; onText?: (text: string) => void; onFile?: (f: File) => void; link?: boolean; children?: ReactNode }) {
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <button type="button" className={link ? "link inline" : "btn"} disabled={disabled} onClick={() => input.current?.click()}>{children ?? label}</button>
      <input
        ref={input}
        type="file"
        accept={accept}
        hidden
        onChange={async (e) => {
          const f = e.target.files?.[0];
          e.target.value = "";
          if (f && onFile) onFile(f);
          else if (f && onText) onText(await f.text());
        }}
      />
    </>
  );
}

/** Saves text as a file the person keeps. `compact`: no indenting (career and transfer files,
 *  which grow with every season: indenting alone can double them, R-003) */
export function saveFile(name: string, data: unknown, compact = false) {
  const blob = new Blob([compact ? JSON.stringify(data) : JSON.stringify(data, null, 1)], { type: "application/json" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

export const BUDGET = 340;
export const SKILLS = ["aim", "reflexes", "nerve", "teamwork", "utility"] as const;

/** A made player's form state and his .lsplayer file (MakePlayer here, and Team > Make a player
 *  in more/MakePage.tsx). `each`: every skill's starting value. `voice`: a voice pack name ("" none). */
export type MadePlayer = { name: string; country: string; age: number; pos: string; gun: string; gender: string; bio: string; voice: string; stats: { aim: number; reflexes: number; nerve: number; teamwork: number; utility: number; aggression: number } };
export function useMakePlayer(each = 68) {
  const [p, setP] = useState<MadePlayer>({ name: "", country: "us", age: 20, pos: "entry", gun: "ak47", gender: "", bio: "", voice: "", stats: { aim: each, reflexes: each, nerve: each, teamwork: each, utility: each, aggression: 50 } });
  const used = SKILLS.reduce((n, k) => n + p.stats[k], 0);
  const setStat = (k: keyof MadePlayer["stats"], v: number) => setP((x) => ({ ...x, stats: { ...x.stats, [k]: v } }));
  const file = () => ({ format: "lsplayer", version: 1, name: p.name.trim(), country: p.country, age: p.age, pos: p.pos, gun: p.gun, traits: "", bio: p.bio, pitch: 100, stats: p.stats, gender: p.gender, voice: p.voice });
  const fileName = () => `${p.name.trim().replace(/[^A-Za-z0-9_-]/g, "") || "player"}.lsplayer`;
  return { p, setP, used, setStat, file, fileName };
}

/** Make a player from a point budget and save it as a .lsplayer file to share, or bring him into
 *  your tryouts */
export function MakePlayer({ onAdd, busy }: { onAdd?: (text: string) => void; busy?: boolean }) {
  const { t } = useT("career");
  const { p, setP, used, setStat, file, fileName } = useMakePlayer();
  const left = BUDGET - used;
  const ok = p.name.trim().length >= 2 && left >= 0;
  return (
    <section className="panel career-make">
      <h3>{t("make.title")}</h3>
      <p className="muted">{t("make.note", { budget: BUDGET })}</p>
      <div className="career-own">
        <label><span>{t("make.name")}</span><input value={p.name} maxLength={24} onChange={(e) => setP({ ...p, name: e.target.value })} /></label>
        <label><span>{t("first.region")}</span><select value={p.country} onChange={(e) => setP({ ...p, country: e.target.value })}>{REGIONS.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}</select></label>
        <label><span>{t("make.age")}</span><NumInput min={13} max={60} whole value={p.age} onChange={(age) => setP({ ...p, age })} /></label>
        <label><span>{t("make.pos")}</span><select value={p.pos} onChange={(e) => setP({ ...p, pos: e.target.value, gun: e.target.value === "awp" ? "awp" : p.gun === "awp" ? "ak47" : p.gun })}>{["entry", "awp", "support", "lurk", "anchor"].map((x) => <option key={x} value={x}>{t(`lineup.pos.${x}`)}</option>)}</select></label>
        <label data-make="sex"><span>{tr("common:sexPick.label")}</span><SexPick value={p.gender} onChange={(gender) => setP({ ...p, gender })} /></label>
        <label><span>{t("make.gun")}</span><select value={p.gun} onChange={(e) => setP({ ...p, gun: e.target.value })}>{["ak47", "m4a1", "awp", "mp5", "galil", "famas", "deagle"].map((g) => <option key={g} value={g}>{g}</option>)}</select></label>
        <label className="career-make-bio"><span>{t("make.bio")}</span><input value={p.bio} maxLength={240} onChange={(e) => setP({ ...p, bio: e.target.value })} placeholder={t("make.bioPlaceholder")} /></label>
      </div>
      <p className="muted career-sex-help"><b>{tr("common:sexPick.label")}:</b> {tr("common:sexPick.helpCareer")}</p>
      <div className="career-make-stats">
        {[...SKILLS, "aggression" as const].map((k) => (
          <label key={k} className="career-make-stat">
            <span>{t(`lineup.${k}`)}</span>
            <input type="range" min={k === "aggression" ? 0 : 20} max={k === "aggression" ? 100 : 95} value={p.stats[k]} aria-label={t(`lineup.${k}`)} onChange={(e) => setStat(k, Number(e.target.value))} />
            <b><NumBox value={p.stats[k]} min={k === "aggression" ? 0 : 20} max={k === "aggression" ? 100 : 95} label={t(`lineup.${k}`)} onChange={(n) => setStat(k, n)} /></b>
          </label>
        ))}
      </div>
      <p className={left < 0 ? "career-warn" : "muted"}>{left < 0 ? t("make.over", { count: -left }) : t("make.left", { count: left })}</p>
      <div className="row">
        <button className="btn" disabled={!ok} onClick={() => saveFile(fileName(), file())}>{t("make.save")}</button>
        {onAdd && <BusyButton className="btn primary" busy={!!busy} label={t(gk("make.add", p.gender))} busyLabel={t("night.saving")} disabled={!ok} onClick={() => onAdd(JSON.stringify(file()))} />}
      </div>
    </section>
  );
}

// ---- Recordings --------------------------------------------------------------------------

/** How much of this career's recordings are kept: the last N nights (finals and big nights always),
 *  and a size cap */
export function RecordingsPanel({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const r = view.recordings!;
  const [keep, setKeep] = useState(r.keep);
  const [cap, setCap] = useState(r.cap_mb);
  const key = `career:recordings:${c.id}`;
  const save = () =>
    run(key, async () => {
      const v = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/recordings`, { keep, cap_mb: cap }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("recordings.saved"));
    }, t("night.saving"));
  return (
    <section className="panel career-recordings">
      <h3>{t("recordings.title")}</h3>
      <p className="muted">{t("recordings.now", { count: r.count, mb: r.mb })}</p>
      <div className="career-own">
        <label><span>{t("recordings.keep")}</span><NumInput min={1} max={200} whole value={keep} onChange={setKeep} /></label>
        <label><span>{t("recordings.cap")}</span><NumInput min={50} max={20000} step={50} whole value={cap} onChange={setCap} /></label>
      </div>
      <p className="muted">{t("recordings.note")}</p>
      <div className="row">
        <BusyButton className="btn" busy={busy(key)} label={t("recordings.save")} busyLabel={t("night.saving")} disabled={keep === r.keep && cap === r.cap_mb} onClick={save} />
      </div>
    </section>
  );
}
