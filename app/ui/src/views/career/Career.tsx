// Career (2.0.0): run a CS clan; its nights are real matches you play in the game
// (app/src-tauri/src/career). Three views: This week (the nights and tonight's five), the
// Locker room (the clan's IRC, events you answer, what people remember) and the last result.
import { useCallback, useEffect, useRef, useState } from "react";
import { getJson, isAbort, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { useNav } from "../../store";
import { fmtDate, gameLanguage, hasText, tr, useT } from "../../i18n";
import { Menu } from "../../menu";
import { useGameState } from "../../queries";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, useConfirm, useToast } from "../../ui";
import { FriendRecruits, Ringer } from "./CareerFriends";
import { CHOICES, failed, rating, STATS, type Scout, type Career as CareerData, type Clock, type RoleView, type Fail, type Fate, type Fixture, type Memorial, type Moment, type GameNow, type Note, type Sim, type Line, type Live, type Message, type Night, type Outcome, type Player, type Summary, type View } from "./types";
import "./career.css";

type Tab = "tryouts" | "week" | "league" | "locker" | "result";
const TABS: Tab[] = ["week", "league", "locker", "result"];

function saved(key: string, fallback: string) {
  try {
    return localStorage.getItem(key) ?? fallback;
  } catch {
    return fallback;
  }
}
function keep(key: string, v: string) {
  try {
    localStorage.setItem(key, v);
  } catch {
    /* private window */
  }
}

/** The Career page: your careers, and the open one. */
export default function Career() {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [list, setList] = useState<Summary[] | null>(null);
  const [error, setError] = useState("");
  const [id, setId] = useState(() => saved("ls.career", ""));
  const [view, setView] = useState<View | null>(null);
  const [tab, setTabState] = useState<Tab>(() => (TABS as string[]).includes(saved("ls.career.tab", "week")) ? (saved("ls.career.tab", "week") as Tab) : "week");
  const setTab = (v: Tab) => {
    keep("ls.career.tab", v);
    setTabState(v);
  };
  const loading = useRef(false);

  const loadList = useCallback(async () => {
    try {
      const r = await getJson<{ careers: Summary[] } | Fail>("/api/career");
      if (failed(r)) return setError(r.error);
      setError("");
      const careers = Array.isArray(r.careers) ? r.careers : [];
      setList(careers);
      // the one you had open, else the last played
      setId((cur) => (careers.some((c) => c.id === cur) ? cur : careers[0]?.id ?? ""));
    } catch (e) {
      if (!isAbort(e)) setError(t("errors.unreachable"));
    }
  }, []);

  const loadOne = useCallback(async () => {
    if (!id || loading.current) return;
    loading.current = true;
    try {
      const r = await getJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(id)}`);
      if (failed(r)) setError(r.error);
      else {
        setError("");
        setView(r);
      }
    } catch (e) {
      if (!isAbort(e)) setError(t("errors.unreachable"));
    } finally {
      loading.current = false;
    }
  }, [id]);

  useEffect(() => {
    void loadList();
  }, [loadList]);
  // (a new career started from another page part: open it)
  useEffect(() => {
    const open = (e: Event) => {
      const id = (e as CustomEvent<string>).detail;
      if (id) (setId(id), void loadList());
    };
    window.addEventListener("career-open", open);
    return () => window.removeEventListener("career-open", open);
  }, [loadList]);
  useEffect(() => {
    if (!id) return;
    keep("ls.career", id);
    setView(null);
    void loadOne();
  }, [id, loadOne]);
  // a night being played: its score and its result come in by themselves
  const playing = !!view?.career.nights.some((n) => n.state === "playing" || n.state === "simulating");
  useEffect(() => {
    const timer = setInterval(() => !document.hidden && void loadOne(), playing ? 3000 : 20000);
    return () => clearInterval(timer);
  }, [loadOne, playing]);
  // a result just came in: show it
  const lastDone = useRef<number | null>(null);
  useEffect(() => {
    if (!view) return;
    const done = view.career.nights.filter((n) => n.state === "done").length;
    if (lastDone.current !== null && done > lastDone.current) setTab("result");
    lastDone.current = done;
  }, [view]);

  /** a new career: the pre-made clan, or your own (the creation form's answers) */
  const start = (own?: StartWith, opts: StartOpts = { consequences: "standard", pace: "own" }) =>
    run("career:new", async () => {
      const body = { ...(!own ? {} : "roster" in own ? { kind: "roster", roster: own.roster } : "takeover" in own ? { kind: "takeover", clan: own.takeover } : { kind: "own", ...own }), ...opts };
      const r = await postJson<View | { ok: false; error: string }>("/api/career/new", body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("first.started"));
      setCreating(false);
      setView(r);
      setTab(r.tryouts ? "tryouts" : "week");
      setId(r.career.id);
      void loadList();
    }, t("first.starting"));
  const [creating, setCreating] = useState(false);
  /** a career file (Export this career) back into the app */
  const importCareer = (text: string) =>
    run("career:new", async () => {
      const r = await postJson<View | { ok: false; error: string }>("/api/career/import", { text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("first.imported"));
      setCreating(false);
      setView(r);
      setTab("week");
      setId(r.career.id);
      void loadList();
    }, t("first.starting"));

  if (!list) {
    return (
      <div className="stack career">
        <SectionHead title={t("title")} note={t("subtitle")} />
        {error ? <LoadError text={error} onRetry={() => (setError(""), void loadList())} /> : <Skeleton rows={6} />}
      </div>
    );
  }
  if (!list.length || creating) return <FirstTime start={start} importCareer={importCareer} busy={busy("career:new")} cancel={list.length ? () => setCreating(false) : undefined} fallen={list.filter((s) => s.dead)} open={(id) => (setCreating(false), setId(id))} />;
  if (!view) {
    return (
      <div className="stack career">
        <SectionHead title={t("title")} note={t("subtitle")} />
        {error ? <LoadError text={error} onRetry={() => (setError(""), void loadOne())} /> : <Skeleton rows={6} />}
      </div>
    );
  }
  const c = view.career;
  const waiting = view.waiting;
  const fate = view.consequences;
  const header = <Header c={c} fate={fate} clock={view.clock} seed={view.seed} list={list} pick={setId} start={() => setCreating(true)} setView={(v) => (setView(v), void loadList())} onDeleted={() => { setView(null); setId(""); void loadList(); }} />;
  // a dead Hardcore clan: its memorial; a career moved to another computer: locked
  if (fate?.dead) return <div className="career">{header}<MemorialPage c={c} m={fate.dead} setView={(v) => (setView(v), setTab("week"), void loadList())} /></div>;
  if (fate?.moved) return <div className="career">{header}<section className="panel career-moved"><h2>{t("fate.movedTitle")}</h2><p>{t("fate.movedText")}</p></section></div>;
  return (
    <div className="career">
      {header}
      <div className="chips career-tabs" role="tablist" aria-label={t("tabs.label")}>
        {(view.tryouts ? (["tryouts", ...TABS] as Tab[]) : TABS).map((id) => (
          <button key={id} type="button" role="tab" className="chip" aria-selected={tab === id} onClick={() => setTab(id)}>
            {t(`tabs.${id}`)}
            {id === "locker" && waiting > 0 && <span className="count" aria-label={t("night.waitingAnswers", { count: waiting })}>{waiting}</span>}
          </button>
        ))}
      </div>
      {tab === "tryouts" && view.tryouts && <Tryouts view={view} setView={setView} openTab={setTab} />}
      {tab === "week" && <Week view={view} setView={setView} openTab={setTab} />}
      {tab === "league" && <League view={view} setView={setView} />}
      {tab === "locker" && <Locker c={c} setView={setView} talk={!!view.talk} />}
      {tab === "result" && <Result c={c} fate={fate} setView={setView} openTab={setTab} />}
      {tab === "result" && view.recordings && <RecordingsPanel view={view} setView={setView} />}
    </div>
  );
}

type StartWith = NewClan | { roster: string } | { takeover: string };
type TakeOption = { id: string; name: string; tag: string; strength: number; rank: number; goal: string; style: string; premade: boolean; stars: { id: string; name: string; pos: string; aim: number; age: number }[] };
type StartOpts = { consequences: string; pace: string; nights?: number[]; minute?: number; women?: number; rivals?: string };
type NewClan = { name: string; tag: string; style: string; region: string; colors: string[] };
const TAG_STYLES = ["[tag]", "tag|", "-=tag=-", "tag.", "(tag)"];
const REGIONS = ["us", "uk", "de", "se", "fi", "pl", "fr", "nl", "dk", "br", "ru", "au"];

/** The first page: start with Basement Heroes, or make your own clan (name, tag and its style,
 *  home region, crest colors) and hold tryouts */
function FirstTime({ start: begin, importCareer, busy, cancel, fallen, open }: { start: (own?: StartWith, opts?: StartOpts) => void; importCareer: (text: string) => void; busy: boolean; cancel?: () => void; fallen: Summary[]; open: (id: string) => void }) {
  const { t } = useT("career");
  const [level, setLevel] = useState("standard");
  const [pace, setPace] = useState("own");
  const [nights, setNights] = useState<number[]>([0, 3]);
  const [time, setTime] = useState("19:30");
  const minute = (() => { const [h, m] = time.split(":").map(Number); return (h || 0) * 60 + (m || 0); })();
  const paceOk = pace === "own" || (nights.length >= 1 && nights.length <= 3);
  const [women, setWomen] = useState(10);
  const [rivals, setRivals] = useState("normal");
  const [code, setCode] = useState("");
  const [world, setWorld] = useState<TakeOption[] | null>(null);
  useEffect(() => {
    getJson<{ clans: TakeOption[] }>("/api/career/world").then((r) => setWorld(Array.isArray(r?.clans) ? r.clans : [])).catch(() => setWorld([]));
  }, []);
  const start = (own?: StartWith) => paceOk && begin(own, pace === "realtime" ? { consequences: level, pace, nights, minute, women, rivals, ...(code.trim() ? { seed: code.trim() } : {}) } : { consequences: level, pace, women, rivals, ...(code.trim() ? { seed: code.trim() } : {}) });
  const [own, setOwn] = useState<NewClan>({ name: "", tag: "", style: TAG_STYLES[0], region: "us", colors: ["#24395c", "#1a2740", "#d9cf8d"] });
  const set = (k: keyof NewClan, v: string) => setOwn((o) => ({ ...o, [k]: v }));
  const setColor = (i: number, v: string) => setOwn((o) => ({ ...o, colors: o.colors.map((c, j) => (j === i ? v : c)) }));
  const canMake = own.name.trim().length >= 2 && own.tag.trim().length > 0;
  return (
    <div className="career career-first">
      <div className="career-first-hero">
        <h1>{t("first.title")}</h1>
        <p className="career-sub">{t("subtitle")}</p>
        <p>{t("first.text")}</p>
      </div>
      <section className="career-first-fate">
        <SectionHead title={t("fate.title")} note={t("fate.note")} />
        <div className="career-levels" role="radiogroup" aria-label={t("fate.title")}>
          {["relaxed", "standard", "hardcore"].map((l) => (
            <button key={l} type="button" role="radio" aria-checked={level === l} className={`panel career-level fate-${l}`} disabled={busy} onClick={() => setLevel(l)}>
              <b>{t(`fate.levels.${l}.name`)}</b>
              <span>{t(`fate.levels.${l}.text`)}</span>
            </button>
          ))}
        </div>
        {level === "hardcore" && <p className="career-warn">{t("fate.hardcoreWarn")}</p>}
      </section>
      <section className="career-first-fate">
        <SectionHead title={t("clock.title")} note={t("clock.note")} />
        <div className="career-levels" role="radiogroup" aria-label={t("clock.title")}>
          {["own", "realtime"].map((p) => (
            <button key={p} type="button" role="radio" aria-checked={pace === p} className="panel career-level" disabled={busy} onClick={() => setPace(p)}>
              <b>{t(`clock.paces.${p}.name`)}</b>
              <span>{t(`clock.paces.${p}.text`)}</span>
            </button>
          ))}
        </div>
        {pace === "realtime" && (
          <div className="career-clock-pick">
            <div className="chips" role="group" aria-label={t("clock.nights")}>
              <span className="muted">{t("clock.nights")}</span>
              {[0, 1, 2, 3, 4, 5, 6].map((d) => (
                <button key={d} type="button" className="chip" aria-pressed={nights.includes(d)} disabled={busy || (!nights.includes(d) && nights.length >= 3)} onClick={() => setNights((x) => (x.includes(d) ? x.filter((y) => y !== d) : [...x, d].sort()))}>
                  {weekday(d)}
                </button>
              ))}
            </div>
            <label className="career-clock-time">
              <span>{t("clock.time")}</span>
              <input type="time" value={time} onChange={(e) => setTime(e.target.value)} />
            </label>
            {!paceOk && <p className="career-warn">{t("clock.pickNights")}</p>}
          </div>
        )}
      </section>
      <section className="career-first-fate">
        <SectionHead title={t("rivals.title")} note={t("rivals.note")} />
        <RivalPick value={rivals} set={setRivals} disabled={busy} />
      </section>
      <section className="career-first-fate career-people-pick">
        <SectionHead title={t("people.title")} note={t("people.note")} />
        <div className="career-slider">
          <span>{t("people.men")}</span>
          <input type="range" min={0} max={100} step={5} value={women} aria-label={t("people.slider")} aria-valuetext={t("people.value", { women, men: 100 - women })} onChange={(e) => setWomen(Number(e.target.value))} />
          <span>{t("people.women")}</span>
          <output className="muted">{t("people.value", { women, men: 100 - women })}</output>
        </div>
      </section>
      <section className="career-first-fate">
        <label className="career-code">
          <span>{t("era.code")}<Info text={t("era.codeInfo")} /></span>
          <input value={code} maxLength={40} onChange={(e) => setCode(e.target.value.replace(/[^A-Za-z0-9-]/g, ""))} placeholder={t("era.codePlaceholder")} aria-label={t("era.code")} />
        </label>
      </section>
      <div className="career-first-choices">
        <section className="panel career-first-choice">
          <h2>{t("first.premadeTitle")}</h2>
          <p>{t("first.clan")}</p>
          <p>{t("first.nights")}</p>
          <BusyButton className="btn primary career-big" busy={busy} label={t("first.start")} busyLabel={t("first.starting")} onClick={() => start()} />
          <p className="muted career-or">{t("first.orImport")}</p>
          <div className="row">
            <FilePick label={t("first.import")} accept=".lscareer,.json" disabled={busy} onText={importCareer} />
          </div>
        </section>
        <section className="panel career-first-choice">
          <h2>{t("first.ownTitle")}</h2>
          <p>{t("first.ownText")}</p>
          <form className="career-own" onSubmit={(e) => { e.preventDefault(); if (canMake) start(own); }}>
            <label>
              <span>{t("first.name")}</span>
              <input value={own.name} maxLength={24} onChange={(e) => set("name", e.target.value)} placeholder={t("first.namePlaceholder")} />
            </label>
            <label>
              <span>{t("first.tag")}</span>
              <input value={own.tag} maxLength={5} onChange={(e) => set("tag", e.target.value.replace(/\s/g, ""))} placeholder="MM" />
            </label>
            <label>
              <span>{t("first.style")}</span>
              <select value={own.style} onChange={(e) => set("style", e.target.value)}>
                {TAG_STYLES.map((st) => <option key={st} value={st}>{st.replace("tag", own.tag || "MM")}Player</option>)}
              </select>
            </label>
            <label>
              <span>{t("first.region")}</span>
              <select value={own.region} onChange={(e) => set("region", e.target.value)}>
                {REGIONS.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}
              </select>
            </label>
            <fieldset className="career-colors">
              <legend>{t("first.colors")}</legend>
              {own.colors.map((col, i) => (
                <label key={i}>
                  <span>{t(`first.color.${i}`)}</span>
                  <input type="color" value={col} onChange={(e) => setColor(i, e.target.value)} />
                </label>
              ))}
              <Crest tag={own.tag || "?"} colors={own.colors} />
            </fieldset>
            <div className="row">
              <BusyButton type="submit" className="btn primary career-big" busy={busy} label={t("first.ownStart")} busyLabel={t("first.starting")} disabled={!canMake} />
              {cancel && <button type="button" className="btn" onClick={cancel}>{t("first.cancel")}</button>}
            </div>
          </form>
          <p className="muted career-or">{t("first.orRoster")}</p>
          <div className="row">
            <FilePick label={t("first.roster")} accept=".lsroster,.json" disabled={busy} onText={(text) => start({ roster: text })} />
          </div>
        </section>
      </div>
      <section className="career-takeover">
        <SectionHead title={t("takeover.title")} note={t("takeover.note")} />
        {!world ? <Skeleton rows={3} /> : (
          <div className="career-take-list">
            {world.filter((o) => !o.premade).map((o) => (
              <article key={o.id} className={`panel career-take goal-${o.goal}`}>
                <div className="career-take-top">
                  <Crest tag={o.tag} />
                  <div>
                    <h3>{o.name}</h3>
                    <p className="muted">{t("takeover.rank", { rank: o.rank, strength: Math.round(o.strength) })} · {t(`takeover.styles.${o.style}`)}</p>
                  </div>
                </div>
                <p><b>{t(`takeover.goals.${o.goal}.label`)}</b> {t(`takeover.goals.${o.goal}.text`)}</p>
                <p className="muted">{t("takeover.stars", { stars: o.stars.map((p) => `${p.name} (${t(`lineup.pos.${p.pos}`)}, ${t("lineup.aim")} ${p.aim})`).join(", ") })}</p>
                <BusyButton className="btn" busy={busy} label={t("takeover.take", { name: o.name })} busyLabel={t("first.starting")} disabled={!paceOk} onClick={() => start({ takeover: o.id })} />
              </article>
            ))}
          </div>
        )}
      </section>
      <HallOfFame />
      {fallen.length > 0 && (
        <section className="career-graveyard">
          <SectionHead title={t("fate.graveyard")} note={t("fate.graveyardNote")} />
          <div className="career-graves">
            {fallen.map((s) => (
              <button key={s.id} type="button" className="panel career-grave" onClick={() => open(s.id)}>
                <b>{s.clan}</b>
                <span>{t(`fate.how.${s.dead?.how ?? "broke"}.short`)}</span>
                <span className="muted">{t("fate.ended", { season: t(`seasons.${s.dead?.season || "spring"}`), year: s.dead?.year ?? s.year })}</span>
              </button>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}

/** A text about one player, as he or she: the key's "_f" text for a woman, when it has one */
const gk = (key: string, g?: unknown) => (g === "f" && (hasText(`${key}_f`, "career") || hasText(`${key}_f_other`, "career")) ? `${key}_f` : key);

/** Rival skill: Gentle / Normal / Steep (curve.rs) */
function RivalPick({ value, set, disabled }: { value: string; set: (v: string) => void; disabled?: boolean }) {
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
const weekday = (d: number) => fmtDate(new Date(Date.UTC(2026, 10, 1 + d, 12)), { weekday: "long", timeZone: "UTC" });
/** A night's time in the page's language, local time */
const when = (at: number) => fmtDate(at * 1000, { weekday: "long", month: "long", day: "numeric", hour: "numeric", minute: "2-digit" });
/** How long until a time: "2 d 3 h", "45 min" */
function until(at: number, now: number) {
  const s = Math.max(0, at - now);
  const d = Math.floor(s / 86400), h = Math.floor((s % 86400) / 3600), m = Math.ceil((s % 3600) / 60);
  return d > 0 ? tr("career:clock.inDays", { d, h }) : h > 0 ? tr("career:clock.inHours", { h, m: m % 60 }) : tr("career:clock.inMinutes", { m });
}

function Crest({ tag, colors }: { tag: string; colors?: string[] }) {
  const style = colors && colors.length === 3 ? { background: colors[0], borderColor: colors[1], color: colors[2] } : undefined;
  return <span className="career-crest" style={style} aria-hidden="true">{tag}</span>;
}

function Header({ c, fate, clock, seed, list, pick, start, setView, onDeleted }: { c: CareerData; fate?: Fate; clock?: Clock; seed?: string; list: Summary[]; pick: (id: string) => void; start: () => void; setView: (v: View) => void; onDeleted: () => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const exportCareer = async () => {
    const r = await getJson<Record<string, unknown> | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/export`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
    if (failed(r)) return toast(r.error, true);
    saveFile(`${c.clan.tag.replace(/[^A-Za-z0-9_-]/g, "") || "career"}-${c.season}${c.year}.lscareer`, r);
    toast(t("header.exportedCareer"));
  };
  const exportRoster = async () => {
    const r = await getJson<Record<string, unknown> | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/roster`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
    if (failed(r)) return toast(r.error, true);
    saveFile(`${c.clan.tag.replace(/[^A-Za-z0-9_-]/g, "") || "clan"}.lsroster`, r);
    toast(t("header.exported"));
  };
  const level = fate?.level ?? "standard";
  const live = !fate?.dead && !fate?.moved;
  /** easier only: Hardcore goes for good */
  const ease = async (to: string) => {
    if (!(await ask(t(level === "hardcore" ? "fate.easeHardcoreAsk" : "fate.easeAsk", { level: t(`fate.levels.${to}.name`) }), { ok: t("fate.easeOk", { level: t(`fate.levels.${to}.name`) }), danger: level === "hardcore" }))) return;
    await run(`career:fate:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/consequences`, { level: to }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("fate.eased", { level: t(`fate.levels.${to}.name`) }));
      setView(r);
    }, t("night.saving"));
  };
  /** Real time to your own pace, for good */
  const toOwn = async () => {
    if (!(await ask(t("clock.toOwnAsk"), { ok: t("clock.toOwn"), danger: true }))) return;
    await run(`career:pace:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/pace`, { what: "own" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("clock.toOwnDone"));
      setView(r);
    }, t("night.saving"));
  };
  /** Hardcore: the one-way transfer file */
  const transfer = async () => {
    if (!(await ask(t("fate.transferAsk"), { ok: t("fate.transferOk"), danger: true }))) return;
    await run(`career:transfer:${c.id}`, async () => {
      const r = await postJson<{ ok: true; file: unknown } | Fail>(`/api/career/${encodeURIComponent(c.id)}/transfer`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      saveFile(`${c.clan.tag.replace(/[^A-Za-z0-9_-]/g, "") || "career"}-transfer.lscareer`, r.file);
      toast(t("fate.transferred"));
      const v = await getJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}`).catch(() => null);
      if (v && !failed(v)) setView(v);
    }, t("fate.transferring"));
  };
  const remove = async () => {
    if (!(await ask(t("header.deleteAsk", { name: c.clan.name }), { ok: t("header.deleteOk"), danger: true }))) return;
    await run("career:delete", async () => {
      const r = await postJson<{ ok: boolean; error?: string }>(`/api/career/${encodeURIComponent(c.id)}/delete`).catch(() => ({ ok: false, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("header.deleted"));
      onDeleted();
    }, t("header.deleting"));
  };
  return (
    <div className="career-head">
      <Crest tag={c.clan.tag} colors={c.clan.colors} />
      <div className="career-head-name">
        <h1>{c.clan.name}</h1>
        <p className="career-sub">
          {t("header.when", { season: t(`seasons.${c.season || "spring"}`), year: c.year, week: c.week })}
          <span className={`career-badge fate-${level}`}>{t(`fate.levels.${level}.name`)}<Info text={t(`fate.levels.${level}.text`)} /></span>
          {clock?.pace === "realtime" && <span className="career-badge fate-clock">{t("clock.paces.realtime.name")}<Info text={t("clock.paces.realtime.text")} /></span>}
          {clock?.lost && <span className="career-badge lost">{t("clock.badgeLost")}</span>}
          {fate?.badgeLost && <span className="career-badge lost" title={t("fate.badgeLostInfo", { season: t(`seasons.${fate.badgeLost.season || "spring"}`), year: fate.badgeLost.year })}>{t(fate.badgeLost.fell ? "fate.badgeFell" : "fate.badgeLost")}</span>}
        </p>
      </div>
      <div className="career-fund">
        <span>{t("header.fund")}<Info text={t("header.fundInfo")} /></span>
        <b>{c.fund < 0 ? `-$${-c.fund}` : `$${c.fund}`}</b>
      </div>
      <Menu
        label={t("header.switch")}
        ariaLabel={t("header.switch")}
        className="btn"
        groups={[
          { items: list.filter((s) => !s.dead).map((s) => ({ label: `${s.clan}: ${t("header.when", { season: t(`seasons.${s.season || "spring"}`), year: s.year, week: s.week })}`, pressed: s.id === c.id, on: () => pick(s.id) })) },
          ...(list.some((s) => s.dead) ? [{ title: t("fate.graveyard"), items: list.filter((s) => s.dead).map((s) => ({ label: `${s.clan}: ${t(`fate.how.${s.dead?.how ?? "broke"}.short`)}`, pressed: s.id === c.id, on: () => pick(s.id) })) }] : []),
          { items: [
            { label: t("header.newCareer"), on: start, busy: busy("career:new"), busyLabel: t("first.starting") },
            ...(live ? (["relaxed", "standard"] as const).filter((l) => l !== level).map((l) => ({ label: t("fate.easeTo", { level: t(`fate.levels.${l}.name`) }), on: () => void ease(l), busy: busy(`career:fate:${c.id}`), busyLabel: t("night.saving") })) : []),
            ...(live && clock?.pace === "realtime" ? [{ label: t("clock.toOwn"), on: () => void toOwn(), busy: busy(`career:pace:${c.id}`), busyLabel: t("night.saving") }] : []),
            ...(live ? [{ label: t("header.exportRoster"), on: () => void exportRoster() }] : []),
            ...(seed ? [{ label: t("era.copyCode", { code: seed }), on: () => void navigator.clipboard?.writeText(seed).then(() => toast(t("era.copied")), () => toast(seed)) }] : []),
            ...(level === "hardcore" && live ? [{ label: t("fate.transfer"), on: () => void transfer(), busy: busy(`career:transfer:${c.id}`), busyLabel: t("fate.transferring") }] : fate?.moved ? [] : [{ label: t("header.exportCareer"), on: () => void exportCareer() }]),
            { label: t("header.delete"), on: () => void remove(), danger: true, busy: busy("career:delete"), busyLabel: t("header.deleting") },
          ] },
        ]}
      />
    </div>
  );
}

// ---- This week ---------------------------------------------------------------------------

function Week({ view, setView, openTab }: { view: View; setView: (v: View) => void; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
  const c = view.career;
  const next = c.nights.find((n) => n.state !== "done");
  const warnings = view.consequences?.warnings ?? [];
  return (
    <div className="stack">
      {warnings.length > 0 && (
        <section className="panel career-warnings" role="status">
          {warnings.map((w) => (
            <p key={w.key} className={w.key === "leaving" ? "" : "career-warn"}>
              <b>{t(`warnings.${w.key}.title`)}</b> {t(`warnings.${w.key}.text`, w.args as Record<string, string | number>)}
            </p>
          ))}
        </section>
      )}
      <section>
        <SectionHead title={t("tabs.week")} />
        <div className="career-nights">
          {around(c.nights).map((n) => (
            <NightCard key={n.id} c={c} n={n} fate={view.consequences} clock={view.clock} role={view.role} plans={view.knows?.plans} isNext={n === next} live={n.state === "playing" || n.state === "simulating" ? view.live : null} sim={n.state === "simulating" ? view.sim ?? null : null} game={n.state === "playing" ? view.game ?? null : null} speed={view.speed ?? 3} waiting={view.waiting} setView={setView} openTab={openTab} />
          ))}
        </div>
        {!next && <p className="muted career-done">{t("night.allDone")}</p>}
      </section>
      {view.role && <RolePanel view={view} setView={setView} />}
      {view.knows && <Practice view={view} setView={setView} />}
      {view.next && next && <Lineup c={c} home={view.next.home} away={view.next.away} vs={next.vs} youPos={view.you_pos} youPlay={view.next.you_play !== false && view.role?.kind !== "coach"} />}
      {view.next && next && <Ringer view={view} setView={setView} />}
      {view.scout && <ScoutReport c={c} s={view.scout} />}
      {view.money && <Fund view={view} setView={setView} />}
      {view.clock?.pace === "realtime" && <RealTime c={c} clock={view.clock} setView={setView} />}
    </div>
  );
}

/** This week's nights: the last one played, the next, and the one after it */
function around(nights: Night[]) {
  const next = nights.findIndex((n) => n.state !== "done");
  if (next < 0) return nights.slice(-1);
  return nights.slice(Math.max(0, next - 1), next + 2);
}

function rulesLine(n: Night) {
  if (n.kind === "dryrun") return tr("career:practice.dryRunRules", { rounds: n.maxrounds });
  if (n.style) return tr("career:practice.sparRules", { rounds: n.maxrounds, style: tr(`career:practice.styles.${n.style}`) });
  return n.playall ? tr("career:night.rulesScrim", { rounds: n.maxrounds }) : tr("career:night.rulesMatch", { rounds: n.maxrounds, win: n.maxrounds / 2 + 1 });
}

function NightCard({ c, n, fate, clock, role, plans, isNext, live, sim, game, speed, waiting, setView, openTab }: { c: CareerData; n: Night; fate?: Fate; clock?: Clock; role?: RoleView; plans?: string[]; isNext: boolean; live: Live | null; sim: Sim | null; game: GameNow | null; speed: number; waiting: number; setView: (v: View) => void; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const { state } = useGameState();
  // the game itself, as the app sees it (hl.exe: CrossOver's launcher exits at once while the game
  // boots); "closed" only once it was seen and is gone, or nothing came up within five minutes
  const gameOpen = !!game?.running || (!!state && (state.online || !!state.game_open));
  const booting = !gameOpen && !game?.seen && (game?.since ?? Infinity) < 300;
  const vs = c.others.find((o) => o.id === n.vs);
  const key = `career:start:${c.id}`;
  const starting = busy(key);
  /** play or watch in the game, or skip (bots on a hidden server); a stopped night goes on or starts over */
  const start = (how: "play" | "watch" | "skip", resume = false) =>
    run(key, async () => {
      const path = how === "skip" ? "skip" : "play";
      const body = how === "skip" ? { night: n.id, resume } : { night: n.id, how, resume, lang: gameLanguage() };
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/${path}`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      // (Match simulation Quick: a skip is done at once, from the league report)
      const quick = how === "skip" && r.career.nights.find((x) => x.id === n.id)?.state === "done";
      toast(quick ? t("night.quickDone") : how === "skip" ? t("night.skipStarted") : how === "watch" ? t("night.watchStarted") : t("night.started"));
    }, how === "skip" ? t("night.skipStarting") : t("night.starting"));
  const declineKey = `career:decline:${c.id}`;
  const decline = () =>
    run(declineKey, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/decline`, { night: n.id }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("night.declined"));
    }, t("night.saving"));
  const stop = () =>
    run(`career:stop:${c.id}`, async () => {
      const r = await postJson<{ ok: boolean; error?: string }>(`/api/career/${encodeURIComponent(c.id)}/stop`).catch(() => ({ ok: false, error: t("errors.unreachable") }));
      if (failed(r)) toast(r.error, true);
      else toast(t("night.stopAsked"));
    }, t("night.stopping"));
  const startOver = async () => {
    if (!(await ask(t("night.startOverAsk"), { ok: t("night.startOver") }))) return;
    await start("play");
  };
  const r = n.result;
  const score = r ? { us: r.score[0], them: r.score[1] } : null;
  const outcome = score ? (score.us > score.them ? "won" : score.us < score.them ? "lost" : "tied") : null;
  // who plays in your place when you watch or skip
  const bench = c.players.find((p) => p.clan === c.clan.id && p.bench);
  const so = n.so_far;
  const soScore = so ? so.log.reduce((s, x) => (x.w === 0 ? [s[0] + 1, s[1]] : x.w === 1 ? [s[0], s[1] + 1] : s), [0, 0]) : null;
  // the Manager-coach watches or skips (role.rs)
  const coachRole = role?.kind === "coach";
  // Real time: a match night opens 15 minutes before its time
  const closed = clock?.pace === "realtime" && !!n.at && clock.now + clock.openEarly < n.at;
  /** Play, Watch and Skip (resume: going on from a stop) */
  const ways = (resume: boolean) => (
    <div className="row career-ways">
      {!(coachRole && n.kind !== "tryout") && <BusyButton className="btn primary career-big" busy={starting} label={resume ? t("night.goOnPlay") : t("night.playIt")} busyLabel={t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => start("play", resume)} />}
      <button className="btn" disabled={!ON_THIS_COMPUTER || starting} onClick={() => start("watch", resume)}>{t("night.watch")}</button>
      <button className="btn" disabled={!ON_THIS_COMPUTER || starting} onClick={() => start("skip", resume)}>{t("night.skip")}</button>
      {(n.kind === "scrim" || n.kind === "dryrun") && !resume && <BusyButton className="btn" busy={busy(declineKey)} label={n.practice ? t("practice.callOff") : t("night.decline")} busyLabel={t("night.saving")} disabled={starting} onClick={decline} />}
    </div>
  );
  return (
    <article className={`panel career-night ${n.state}${isNext ? " next" : ""}`} aria-label={`${t(`night.${n.kind}`)} ${t("night.vs", { clan: vs?.name ?? n.vs })}`}>
      <div className="career-night-top">
        <span className={`career-kind ${n.kind}`}>{t(`night.${n.kind}`)}</span>
        <span className="career-when">{n.state === "done" ? t("night.done") : isNext ? t("night.next") : t("night.later")}</span>
      </div>
      <div className="career-night-vs">
        {vs && <Crest tag={vs.tag} />}
        <div>
          <h3>{t("night.vs", { clan: vs?.name ?? n.vs })}</h3>
          <p className="muted">{t("night.map", { map: n.map })}</p>
        </div>
      </div>
      <p className="career-rules">{rulesLine(n)}</p>
      {clock?.pace === "realtime" && n.at && n.state !== "done" && (
        <p className="career-at">
          <b>{when(n.at)}</b> <span className="muted">{n.at > clock.now ? until(n.at, clock.now) : t("clock.onNow")}</span>
          {n.moved && <span className="muted"> {t("clock.moved")}</span>}
        </p>
      )}
      {clock?.pace === "realtime" && n.kind === "scrim" && n.state === "next" && <p className="muted">{t("clock.scrimAnyTime")}</p>}
      {n.state === "done" && n.how === "declined" && <p className="muted">{n.note === "fellThrough" ? t("clock.fellThrough") : t("night.declinedNote")}</p>}
      {n.state === "done" && score && outcome && (
        <>
          <p className={`career-score ${outcome}`}>{t(`night.${outcome}`, score)}</p>
          {r?.how && r.how !== "play" && <p className="muted">{t(`night.how.${r.how}`)}</p>}
          <button className="btn" onClick={() => openTab("result")}>{t("night.seeResult")}</button>
        </>
      )}
      {n.state === "playing" && (
        <div className="career-playing" aria-live="polite">
          <p className="career-live-tag">{n.how === "watch" ? t("night.watching") : t("night.playing")}</p>
          {live && live.phase === "live" ? <p className="career-live-score">{t("night.liveScore", { round: live.round + 1, max: live.maxrounds, us: live.score[0], them: live.score[1] })}</p> : live ? <p>{t("night.liveWarmup")}</p> : null}
          {game?.missed ? (
            <p className="career-warn" role="alert">{t("night.missed")}</p>
          ) : gameOpen ? (
            <p className="muted">{n.how === "watch" ? t("night.watchInGame") : t("night.playInGame")}</p>
          ) : booting ? (
            <p className="muted" aria-busy="true"><span className="spinner" aria-hidden="true" /> {t("night.gameStarting")}</p>
          ) : (
            <>
              <p className="career-warn">{t("night.noResult")}</p>
              <BusyButton className="btn primary" busy={starting} label={t("night.playAgain")} busyLabel={t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={() => start(n.how === "watch" ? "watch" : "play")} />
            </>
          )}
          {n.how === "play" && live?.phase === "live" && <CallBox c={c} plans={plans ?? []} caller={role?.caller ?? "you"} />}
        </div>
      )}
      {n.state === "simulating" && (
        <div className="career-playing" aria-live="polite">
          <p className="career-live-tag">{t("night.simulating", { speed })}</p>
          {live && live.phase === "live" ? (
            <p className="career-live-score">{t("night.liveScore", { round: live.round + 1, max: live.maxrounds, us: live.score[0], them: live.score[1] })}</p>
          ) : (
            <p>{sim?.run.detail || t("night.simPreparing")}</p>
          )}
          {sim && sim.active && (
            <div className="career-sim-bar" role="progressbar" aria-label={t("night.simulating", { speed })} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((sim.fraction ?? 0) * 100)}>
              <span style={{ width: `${Math.round((sim.fraction ?? 0) * 100)}%` }} />
            </div>
          )}
          <p className="muted">{t("night.simNote")}</p>
          <BusyButton className="btn" busy={busy(`career:stop:${c.id}`)} label={t("night.stop")} busyLabel={t("night.stopping")} onClick={stop} />
        </div>
      )}
      {n.state === "stopped" && so && soScore && (
        <div className="career-play">
          <p className="career-warn">{t("night.stoppedAt", { round: so.log.length, us: soScore[0], them: soScore[1] })}</p>
          {n.note && <p className="muted">{n.note}</p>}
          <p className="muted">{t("night.goOnNote")}</p>
          {fate?.level === "hardcore" && (n.how === "play" || n.how === "watch") && <p className="career-warn">{t("fate.lastStop")}</p>}
          {ways(true)}
          {(fate?.startOver ?? true) ? <button className="link inline" disabled={starting} onClick={startOver}>{t("night.startOver")}</button> : <p className="muted">{t("fate.noStartOver")}</p>}
        </div>
      )}
      {n.state === "next" && isNext && (
        <div className="career-play">
          {waiting > 0 ? (
            <>
              <p className="career-warn">{t("night.waitingAnswers", { count: waiting })}</p>
              <button className="btn primary" onClick={() => openTab("locker")}>{t("night.toLocker")}</button>
            </>
          ) : (
            <>
              {n.note && <p className="career-warn">{n.note}</p>}
              <p className="muted">{t("night.playNote")}</p>
              {closed ? <p className="career-warn">{t("clock.opensAt", { time: when(n.at! - clock!.openEarly) })}</p> : ways(false)}
              {clock?.pace === "realtime" && n.at && <ClockControls c={c} n={n} clock={clock} setView={setView} />}
              <p className="muted career-ways-note">{bench ? t("night.waysNote", { speed, bench: bench.name }) : t("night.waysNoteNoBench", { speed })}</p>
            </>
          )}
        </div>
      )}
    </article>
  );
}

function Bar({ label, value, info }: { label: string; value: number; info?: string }) {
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

function Mood({ feel }: { feel: number }) {
  const { t } = useT("career");
  const v = Math.max(-5, Math.min(5, feel));
  return <span className={`career-mood ${v > 0 ? "good" : v < 0 ? "bad" : ""}`}>{t(`lineup.moods.${v}`)}</span>;
}

/** Form from the last three nights' ratings (people.rs form_word) */
function formWord(p: Player) {
  const f = p.form ?? [];
  const avg = f.length ? f.reduce((a, b) => a + b, 0) / f.length : 1;
  return avg >= 1.15 ? "hot" : avg <= 0.85 ? "cold" : "steady";
}

/** A player and their numbers; `infos`: what each number does (on the first card of a row only) */
function PlayerCard({ p, you, pos = "anchor", infos, ours }: { p?: Player; you?: boolean; pos?: string; infos?: boolean; ours?: boolean }) {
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
      {STATS.map((s) => <Bar key={s} label={t(`lineup.${s}`)} value={p.stats[s]} info={infos ? t(`lineup.statInfo.${s}`) : undefined} />)}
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

function Lineup({ c, home, away, vs, youPos, youPlay }: { c: CareerData; home: string[]; away: string[]; vs: string; youPos: string; youPlay: boolean }) {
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

const slug = (name: string) => name.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");
/** A made-up evening clock for the log: the IRC look, not a real time */
const clockOf = (n: number) => {
  const m = (20 * 60 + 40 + n * 2) % (24 * 60);
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
};

function Locker({ c, setView, talk }: { c: CareerData; setView: (v: View) => void; talk?: boolean }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const clanChan = `#${slug(c.clan.name)}`;
  const pending = c.events.map((e, i) => ({ e, i })).filter(({ e }) => e.answer === null);
  // channels: the clan's, the scrim finder, then private messages
  const dms = [...new Set(c.messages.map((m) => m.chan).filter((ch) => !ch.startsWith("#")))];
  const chans = ["#clan", "#find-a-scrim", ...(c.messages.some((m) => m.chan === "#findclan") ? ["#findclan"] : []), ...dms];
  const [chan, setChan] = useState(() => pending[0]?.e.chan ?? "#clan");
  const [who, setWho] = useState<string | null>(null);
  useEffect(() => {
    if (!chans.includes(chan)) setChan("#clan");
  }, [chans.join(",")]);
  const label = (ch: string) => (ch === "#clan" ? clanChan : ch.startsWith("#") ? ch : c.players.find((p) => p.id === ch)?.name ?? ch);
  // Real IRC, not instant: lines that were here when the Locker room opened show at once; new ones
  // (replies to what you said) arrive one by one after a small human delay (about 1-2 s, a bit
  // more for a long line; someone sulking is away first). Your own lines show at once. Nothing
  // waits on them: you can switch conversations, and a line landing elsewhere gets its "!".
  const [shownUpTo, setShownUpTo] = useState(() => Math.max(0, ...c.messages.map((m) => m.n)));
  const [unread, setUnread] = useState<string[]>([]);
  const [away, setAway] = useState<{ n: number; chan: string; who: string } | null>(null);
  const chanRef = useRef(chan);
  chanRef.current = chan;
  const timers = useRef<number[]>([]);
  useEffect(() => () => timers.current.forEach((x) => window.clearTimeout(x)), []);
  useEffect(() => {
    const waiting = c.messages.filter((m) => m.n > shownUpTo).sort((a, b) => a.n - b.n);
    if (!waiting.length) return;
    timers.current.forEach((x) => window.clearTimeout(x));
    timers.current = [];
    let at = 0;
    for (const m of waiting) {
      if (m.who === "you" || m.who === "*") {
        at += m.who === "you" ? 0 : 400;
      } else {
        const text = tr(`career:${m.key}`, m.args as Record<string, string>);
        const sulking = (c.players.find((p) => p.id === m.who)?.morale ?? 0) <= -2;
        const jitter = ((m.n * 2654435761) >>> 0) % 600;
        let typing = Math.min(2600, 900 + text.length * 15) + jitter;
        if (sulking && at === 0) {
          // (away first, then back to it)
          const shown = at + 1200;
          timers.current.push(window.setTimeout(() => setAway({ n: m.n, chan: m.chan, who: m.who }), shown));
          typing += 3000;
        }
        at += typing;
      }
      const when = at;
      timers.current.push(
        window.setTimeout(() => {
          setShownUpTo((x) => Math.max(x, m.n));
          setAway((a) => (a && a.who === m.who ? null : a));
          if (m.chan !== chanRef.current) setUnread((u) => (u.includes(m.chan) ? u : [...u, m.chan]));
        }, when),
      );
    }
  }, [c.messages.length]);
  useEffect(() => setUnread((u) => u.filter((x) => x !== chan)), [chan]);
  const lines = c.messages.filter((m) => m.chan === chan && (m.n <= shownUpTo || m.who === "you"));
  const here = pending.find(({ e }) => e.chan === chan);
  const people = c.players.filter((p) => p.clan === c.clan.id);
  // (those who left or were kicked: greyed out at the bottom of the list)
  const former = c.players.filter((p) => p.clan !== c.clan.id && (p.left || (p.grudge && p.grudge.clan === c.clan.id)));
  const shown = c.players.find((p) => p.id === (who ?? here?.e.who ?? (chan.startsWith("#") ? people[0]?.id : chan)));
  const answer = (index: number, choice: number) =>
    run(`career:answer:${c.id}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/answer`, { event: index, choice }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      // (the conversation stays open: the reply shows here; others waiting keep their "!")
      setView(r);
    }, t("locker.sending"));
  const sending = busy(`career:answer:${c.id}`) || busy(`career:say:${c.id}`);
  // AI Conversation: keep the model up while the Locker room is open
  useEffect(() => {
    if (!talk) return;
    const keep = () => void postJson("/api/smartchat/try/start", {}).catch(() => undefined);
    keep();
    const timer = window.setInterval(keep, 20_000);
    return () => {
      window.clearInterval(timer);
      void postJson("/api/smartchat/try/stop", {}).catch(() => undefined);
    };
  }, [talk]);
  const [typed, setTyped] = useState("");
  const to = here?.e.who ?? (chan.startsWith("#") ? shown?.id : chan);
  const say = () =>
    run(`career:say:${c.id}`, async () => {
      const text = typed.trim();
      if (!text || !to) return;
      const history = lines.slice(-6).map((m) => `<${nickOf(c, m.who)}> ${tr(`career:${m.key}`, m.args as Record<string, string>)}`);
      const memories = (c.players.find((p) => p.id === to)?.memories ?? []).slice(-4).map(memoryText);
      const labels = here ? Array.from({ length: CHOICES[here.e.id] ?? 0 }, (_, k) => t(gk(`events.${here.e.id}.choices.${k}.label`, here.e.args.g), here.e.args as Record<string, string>)) : [];
      const r = await postJson<(View & { counted?: number | null }) | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/say`, { chan, to, text, event: here ? here.i : null, labels, history, memories }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setTyped("");
      setView(r);
      if (here && typeof r.counted === "number") toast(t("talk.counted", { choice: labels[r.counted] ?? "" }));
    }, t("locker.sending"));
  const log = useRef<HTMLDivElement>(null);
  useEffect(() => {
    log.current?.scrollTo({ top: log.current.scrollHeight });
  }, [chan, lines.length]);
  return (
    <div className="career-irc">
      <nav className="career-irc-chans" aria-label={t("locker.network")}>
        <div className="career-irc-net">{t("locker.network")}</div>
        {chans.map((ch, i) => (
          <div key={ch}>
            {i === 2 && <div className="career-irc-head">{t("locker.messages")}</div>}
            <button type="button" className="career-irc-chan" aria-current={chan === ch ? "true" : undefined} onClick={() => { setChan(ch); setWho(null); }}>
              {label(ch)}
              {(pending.some(({ e }) => e.chan === ch) || unread.includes(ch)) && <span className="career-irc-bang" aria-hidden="true">!</span>}
            </button>
          </div>
        ))}
      </nav>
      <div className="career-irc-main">
        <div className="career-irc-topic">{label(chan)}</div>
        <div className="career-irc-log" ref={log} role="log" aria-label={label(chan)}>
          {lines.length === 0 && <p className="muted">{t("locker.empty")}</p>}
          {lines.map((m) => <LogLine key={m.n} m={m} c={c} chan={label(chan)} pick={setWho} />)}
          {away && away.chan === chan && <p className="career-irc-line system">* {t("talk.away", { name: nickOf(c, away.who) })}</p>}
        </div>
        {here && (
          <div className="career-irc-answer" aria-busy={sending || undefined}>
            <p>{t("locker.waiting", { name: c.players.find((p) => p.id === here.e.who)?.name ?? here.e.who })}</p>
            {Array.from({ length: CHOICES[here.e.id] ?? 0 }, (_, k) => (
              <button key={k} type="button" className="career-irc-choice" disabled={sending} onClick={() => answer(here.i, k)}>
                <span className="career-irc-n" aria-hidden="true">{sending ? <span className="spinner" /> : k + 1}</span>
                {sending ? t("locker.sending") : t(gk(`events.${here.e.id}.choices.${k}.label`, here.e.args.g), here.e.args as Record<string, string>)}
              </button>
            ))}
          </div>
        )}
        {talk && to && (
          <form className="career-irc-type" onSubmit={(e) => { e.preventDefault(); say(); }}>
            <input value={typed} maxLength={200} disabled={sending} onChange={(e) => setTyped(e.target.value)} placeholder={here ? t("talk.orType") : t("talk.sayTo", { name: nickOf(c, to) })} aria-label={here ? t("talk.orType") : t("talk.sayTo", { name: nickOf(c, to) })} />
            <BusyButton type="submit" className="btn" busy={busy(`career:say:${c.id}`)} label={t("talk.send")} busyLabel={t("locker.sending")} disabled={!typed.trim()} />
          </form>
        )}
      </div>
      <aside className="career-irc-side">
        <div className="career-irc-nicks">
          {people.map((p) => (
            <button key={p.id} type="button" className="career-irc-nick" aria-pressed={shown?.id === p.id} onClick={() => setWho(p.id)}>{p.name}</button>
          ))}
          {former.map((p) => (
            <button key={p.id} type="button" className="career-irc-nick former" aria-pressed={shown?.id === p.id} title={p.grudge ? t("kick.nowIn", { clan: c.others.find((o) => o.id === p.clan)?.name ?? p.clan }) : t("kick.left")} onClick={() => setWho(p.id)}>{p.name}</button>
          ))}
        </div>
        {shown ? <Person p={shown} c={c} setView={setView} /> : <p className="muted">{t("locker.pick")}</p>}
      </aside>
    </div>
  );
}

function nickOf(c: CareerData, who: string) {
  if (who === "you") return tr("career:locker.you");
  return c.players.find((p) => p.id === who)?.name ?? who;
}

function LogLine({ m, c, chan, pick }: { m: Message; c: CareerData; chan: string; pick: (id: string) => void }) {
  const { t } = useT("career");
  const text = t(gk(m.key, m.args?.g), { ...(m.args as Record<string, string>), chan: chan.replace(/^#/, "") });
  if (m.who === "*") {
    return (
      <p className="career-irc-line system">
        <span className="career-irc-time">[{clockOf(m.n)}]</span> * {text}
      </p>
    );
  }
  const known = c.players.some((p) => p.id === m.who);
  return (
    <p className={`career-irc-line${m.who === "you" ? " you" : ""}`}>
      <span className="career-irc-time">[{clockOf(m.n)}]</span>{" "}
      {known ? (
        <button type="button" className="career-irc-who" onClick={() => pick(m.who)}>&lt;{nickOf(c, m.who)}&gt;</button>
      ) : (
        <span className="career-irc-who">&lt;{nickOf(c, m.who)}&gt;</span>
      )}{" "}
      {text}
    </p>
  );
}

function memoryText(m: { key: string; args: Record<string, unknown>; count: number }) {
  const text = tr(`career:${m.key}`, m.args as Record<string, string>);
  return m.count > 1 ? tr("career:locker.times", { text, count: m.count }) : text;
}

function Person({ p, c, setView }: { p: Player; c: CareerData; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [kicking, setKicking] = useState(false);
  const memories = [...p.memories].reverse();
  const ours = p.clan === c.clan.id;
  const key = `career:kick:${c.id}`;
  const kick = (told: boolean) =>
    run(key, async () => {
      const v = await postJson<(View & { kicked?: { fate: string } }) | Fail>(`/api/career/${encodeURIComponent(c.id)}/kick`, { player: p.id, told }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setKicking(false);
      setView(v);
      toast(t(v.kicked?.fate === "revenge" ? "kick.wentRevenge" : "kick.wentGone", { name: p.name }));
    }, t("kick.kicking"));
  return (
    <div className="career-person">
      <h3>{p.name}</h3>
      {!ours && (p.left || p.grudge?.clan === c.clan.id) && <p className="muted">{p.grudge ? t("kick.nowIn", { clan: c.others.find((o) => o.id === p.clan)?.name ?? p.clan }) : t("kick.left")}</p>}
      <p className="career-pos">{t(`lineup.pos.${p.pos}`)}</p>
      {hasText(`bios.${p.id}`, "career") && <p className="muted">{t(`bios.${p.id}`)}</p>}
      <p className="career-player-feel"><span>{t("lineup.feel")}</span> <Mood feel={p.feel} /></p>
      <p className="career-player-feel"><span>{t("lineup.morale")}</span> <Mood feel={p.morale} /></p>
      <h4>{t("locker.remembers", { name: p.name })}</h4>
      {memories.length ? (
        <ol className="career-memories">
          {memories.map((m, i) => (
            <li key={i} className={m.weight > 0 ? "good" : m.weight < 0 ? "bad" : ""}>
              <span className="muted">{t("locker.week", { week: m.week })}</span>
              {memoryText(m)}
            </li>
          ))}
        </ol>
      ) : (
        <p className="muted">{t("locker.noMemories")}</p>
      )}
      {ours && !kicking && (
        <button type="button" className="link inline danger" onClick={() => setKicking(true)}>{t("kick.open", { name: p.name })}</button>
      )}
      {ours && kicking && (
        <div className="career-kick" role="group" aria-label={t("kick.open", { name: p.name })}>
          <p>{t("kick.how", { name: p.name })}</p>
          <div className="row">
            <BusyButton className="btn danger" busy={busy(key)} label={t(gk("kick.tell", p.g))} busyLabel={t("kick.kicking")} onClick={() => kick(true)} />
            <button type="button" className="btn danger" disabled={busy(key)} onClick={() => kick(false)}>{t("kick.topic")}</button>
            <button type="button" className="btn" disabled={busy(key)} onClick={() => setKicking(false)}>{t("first.cancel")}</button>
          </div>
          <p className="muted">{t(gk("kick.note", p.g))}</p>
        </div>
      )}
    </div>
  );
}

// ---- Result -----------------------------------------------------------------------------

function Result({ c, fate, setView, openTab }: { c: CareerData; fate?: Fate; setView: (v: View) => void; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const done = c.nights.filter((n) => n.state === "done" && n.result);
  const [pick, setPick] = useState<string | null>(null);
  const n = done.find((d) => d.id === pick) ?? done[done.length - 1];
  if (!n || !n.result) return <p className="panel muted">{t("result.none")}</p>;
  const r = n.result;
  const vs = c.others.find((o) => o.id === n.vs);
  const [us, them] = r.score;
  const how = us > them ? "victory" : us < them ? "defeat" : "draw";
  const all = [...r.teams[0], ...r.teams[1]];
  const potm = [...all].sort((a, b) => rating(b) - rating(a))[0];
  const nameOf = (l: Line) => (l.id === "you" ? t("lineup.you") : l.name);
  const played = r.log.length > 0 || all.length > 0;
  // your caller's record tonight: sent somewhere and went, suggestions, overrules (role.rs)
  const judged = r.log.filter((x) => x.you && x.you[0] >= 0);
  const went = judged.filter((x) => x.you![0] === 1).length;
  const [sug, taken, over] = r.calls ?? [0, 0, 0];
  const callsLine = judged.length || sug || over ? [judged.length ? t("role.went", { went, judged: judged.length }) : "", sug ? t("role.suggested", { count: sug, taken }) : "", over ? t(gk("role.overruledLine", c.players.find((p) => p.id === c.role?.caller)?.g), { count: over }) : ""].filter(Boolean).join(" ") : "";
  const changed = c.players.flatMap((p) => p.memories.filter((m) => m.night === n.id).map((m) => ({ p, m })));
  // who played in your place on a skipped or watched night: your clan's player who's on the bench
  const standIn = c.players.find((p) => p.clan === c.clan.id && p.bench && r.teams[0].some((l) => l.id === p.id || l.name === p.name));
  return (
    <div className="stack career-result">
      {done.length > 1 && (
        <div className="chips" role="group">
          {done.map((d) => (
            <button key={d.id} type="button" className="chip" aria-pressed={d.id === n.id} onClick={() => setPick(d.id)}>
              {t(`night.${d.kind}`)}: {t("night.vs", { clan: c.others.find((o) => o.id === d.vs)?.name ?? d.vs })}
            </button>
          ))}
        </div>
      )}
      <section className={`panel career-hero ${how}`}>
        <div>
          <h1>{t(`result.${how}`)}</h1>
          <p className="career-hero-score">{us} : {them}</p>
          <p>{played ? t("result.line", { kind: t(`night.${n.kind}`), clan: vs?.name ?? n.vs, map: r.map, rounds: r.rounds }) : t("result.lineUnplayed", { kind: t(`night.${n.kind}`), clan: vs?.name ?? n.vs, map: r.map })}</p>
          {(r.how === "skip" || r.how === "watch" || r.how === "quick") && (
            <p className="career-standin">
              {t(`result.how.${r.how}`)}{" "}
              {standIn ? t("result.standIn", { name: standIn.name }) : t("result.noStandIn")}
            </p>
          )}
          {r.how === "forfeit" && <p className="career-standin">{t("fate.forfeited")}</p>}
          {r.how === "noshow" && <p className="career-standin">{t("result.how.noshow")}</p>}
          {callsLine && <p className="career-standin">{callsLine}</p>}
          <div className="row">
            <button className="btn primary" onClick={() => openTab("locker")}>{t("result.toLocker")}</button>
            <button className="btn" onClick={() => openTab("week")}>{t("result.back")}</button>
            {fate?.replay === n.id && (
              <BusyButton
                className="btn"
                busy={busy(`career:replay:${c.id}`)}
                label={t("fate.replay")}
                busyLabel={t("night.saving")}
                onClick={async () => {
                  if (!(await ask(t("fate.replayAsk"), { ok: t("fate.replay") }))) return;
                  await run(`career:replay:${c.id}`, async () => {
                    const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/replay`, { night: n.id }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
                    if (failed(v)) return toast(v.error, true);
                    toast(t("fate.replayed"));
                    setView(v);
                    openTab("week");
                  }, t("night.saving"));
                }}
              />
            )}
          </div>
        </div>
        {potm && (
          <div className="career-potm">
            <span>{t("result.potm")}</span>
            <b>{nameOf(potm)}</b>
            <span>
              {t("result.potmLine", { k: potm.k, d: potm.d })}
              {potm.clutch > 0 && <>, {t("result.potmClutch", { count: potm.clutch })}</>}
            </span>
          </div>
        )}
      </section>
      {played && <PlanRecord r={r} />}
      {/* (a no-show has no rounds: nothing to coach, count or score) */}
      {played && (
        <>
          <Coach notes={r.coach ?? []} recording={r.recording ?? null} />
          <Rounds r={r} half={n.maxrounds / 2} us={c.clan.name} them={vs?.name ?? n.vs} who={(id) => c.players.find((p) => p.id === id)?.name ?? id} />
          <WhyRound c={c} n={n} r={r} />
          <section>
            <SectionHead title={t("result.board")} />
            <div className="career-boards">
              <Board title={c.clan.name} lines={r.teams[0]} nameOf={nameOf} />
              <Board title={vs?.name ?? n.vs} lines={r.teams[1]} nameOf={nameOf} />
            </div>
          </section>
        </>
      )}
      <section>
        <SectionHead title={t("result.changed")} />
        {changed.length ? (
          <ul className="panel career-changed">
            {changed.map(({ p, m }, i) => (
              <li key={i} className={m.weight > 0 ? "good" : m.weight < 0 ? "bad" : ""}>{t("result.remembersLine", { name: p.name, text: memoryText(m) })}</li>
            ))}
          </ul>
        ) : (
          <p className="panel muted">{t("result.nothingChanged")}</p>
        )}
      </section>
    </div>
  );
}

/** The coach's three notes (career/coach.rs), each with its rounds, and the moment in Replay
 *  when the night was recorded */
function Coach({ notes, recording }: { notes: Note[]; recording: string | null }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const go = useNav((s) => s.go);
  const watch = (n: Note, i: number) =>
    run(`career:replay:${i}`, async () => {
      const r = await getJson<{ recordings?: { id: string; file: string }[] }>("/api/tools/recordings").catch(() => null);
      const rid = r?.recordings?.find((x) => x.file === n.replay![0] || x.file.endsWith(`/${n.replay![0]}`) || x.file.endsWith(`\\${n.replay![0]}`))?.id;
      if (!rid) return toast(t("result.noRecordingNow"), true);
      go("tools", `replay:${rid}@${n.replay![1].toFixed(1)}`);
    }, t("result.opening"));
  return (
    <section>
      <SectionHead title={t("result.coach")} />
      {notes.length ? (
        <ol className="career-coach">
          {notes.map((n, i) => (
            <li key={i} className={`panel career-note ${n.kind}`}>
              <span className="career-note-kind">{t(`result.coachKind.${n.kind}`)}</span>
              <p>{t(n.key, n.args as Record<string, string>)}</p>
              {n.rounds.length > 0 && <p className="muted">{t("result.coachRounds", { rounds: n.rounds.join(", ") })}</p>}
              {n.replay && ON_THIS_COMPUTER && <BusyButton className="btn small" busy={busy(`career:replay:${i}`)} label={t("result.watchReplay")} busyLabel={t("result.opening")} onClick={() => watch(n, i)} />}
            </li>
          ))}
        </ol>
      ) : (
        <p className="panel muted">{t("result.coachNone")}</p>
      )}
      {!recording && <p className="muted career-coach-note">{t("result.notRecorded")}</p>}
    </section>
  );
}

function Rounds({ r, half, us, them, who: whoName }: { r: Outcome; half: number; us: string; them: string; who?: (id: string) => string }) {
  const { t } = useT("career");
  return (
    <section>
      <SectionHead title={t("result.rounds")} />
      <ol className="career-rounds">
        {r.log.map((x, i) => {
          const who = x.w === 0 ? us : x.w === 1 ? them : "-";
          // the round's story: who won it and how, who opened, the clutch, the money
          const first = (r.kills ?? []).filter((k) => k.round === i).sort((a, b) => a.t - b.t)[0];
          const name = (id: string) => (id === "you" ? t("lineup.you") : whoName ? whoName(id) : id);
          const parts = [t("result.roundTitle", { n: i + 1, who, side: x.side || "-", why: t(`result.why.${x.why}`) })];
          if (first) parts.push(t("result.roundOpened", { by: name(first.by), of: name(first.of), t: Math.round(first.t) }));
          if (x.clutch) parts.push(t("result.roundClutch", { name: x.clutch, vs: x.vs }));
          if (x.buy) parts.push(t("result.roundBuys", { t: t(`result.buy.${x.buy[0]}`), ct: t(`result.buy.${x.buy[1]}`) }));
          const title = parts.join(". ");
          return (
            <li key={i} className={`career-round ${x.w === 0 ? "us" : x.w === 1 ? "them" : "draw"}${x.clutch ? " clutch" : ""}${i === half ? " second-half" : ""}`} title={title} aria-label={title}>
              <span aria-hidden="true">{x.why === "bomb" ? "B" : x.why === "defuse" ? "D" : x.why === "time" ? "T" : ""}</span>
            </li>
          );
        })}
      </ol>
      <ul className="career-round-legend" aria-label={t("result.legend.title")}>
        <li><span className="career-round us" aria-hidden="true" /> {t("result.legend.won")}</li>
        <li><span className="career-round them" aria-hidden="true" /> {t("result.legend.lost")}</li>
        <li><b>B</b> {t("result.legend.bomb")}</li>
        <li><b>D</b> {t("result.legend.defuse")}</li>
        <li><b>T</b> {t("result.legend.time")}</li>
        <li><span className="career-round us clutch" aria-hidden="true" /> {t("result.legend.clutch")}</li>
        <li className="muted">{t("result.legend.hover")}</li>
      </ul>
    </section>
  );
}

function Board({ title, lines, nameOf }: { title: string; lines: Line[]; nameOf: (l: Line) => string }) {
  const { t } = useT("career");
  const pct = (a: number, b: number) => (b ? Math.round((100 * a) / b) : 0);
  return (
    <table className="panel career-board">
      <caption>{title}</caption>
      <thead>
        <tr>
          <th scope="col">{t("result.cols.name")}</th>
          <th scope="col">{t("result.cols.k")}</th>
          <th scope="col">{t("result.cols.d")}</th>
          <th scope="col">{t("result.cols.hs")}<Info text={t("result.colInfo.hs")} /></th>
          <th scope="col">{t("result.cols.adr")}<Info text={t("result.colInfo.adr")} /></th>
          <th scope="col">{t("result.cols.open")}<Info text={t("result.colInfo.open")} /></th>
          <th scope="col">{t("result.cols.clutch")}</th>
          <th scope="col">{t("result.cols.multi")}<Info text={t("result.colInfo.multi")} /></th>
        </tr>
      </thead>
      <tbody>
        {lines.map((l) => (
          <tr key={l.name} className={l.id === "you" ? "you" : undefined}>
            <th scope="row">{nameOf(l)}</th>
            <td>{l.k}</td>
            <td>{l.d}</td>
            <td>{pct(l.hs, l.k)}%</td>
            <td>{l.rounds ? Math.round(l.dmg / l.rounds) : 0}</td>
            <td>{l.ok}-{l.od}</td>
            <td>{l.clutch}</td>
            <td>{l.k3 + l.k4 + l.k5}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}


// ---- League ------------------------------------------------------------------------------

/** The league: the table (the top four go to the playoffs), this week's and last week's
 *  matches and how each was played, the Match simulation level, the playoffs and the news */
function League({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const s = c.league;
  if (!s) return <p className="panel muted">{t("league.none")}</p>;
  const name = (id: string) => (id === c.clan.id ? c.clan.name : c.others.find((o) => o.id === id)?.name ?? id);
  const tag = (id: string) => (id === c.clan.id ? c.clan.tag : c.others.find((o) => o.id === id)?.tag ?? "");
  const table = view.table ?? [];
  const weeks = [...new Set(s.fixtures.map((f) => `${f.stage}:${f.week}`))];
  // the week being played (the first with something unplayed), and the one before it
  const open = weeks.find((w) => s.fixtures.some((f) => `${f.stage}:${f.week}` === w && !f.score)) ?? weeks[weeks.length - 1];
  // the week of your next night, the first one still being played and the one before it: the
  // newest first
  const mine = s.fixtures.find((f) => (f.a === c.clan.id || f.b === c.clan.id) && !f.score);
  const upTo = Math.max(weeks.indexOf(open), mine ? weeks.indexOf(`${mine.stage}:${mine.week}`) : -1);
  const shown = weeks.slice(Math.max(0, weeks.indexOf(open) - 1), upTo + 1).reverse();
  const setLevel = (level: string) =>
    run(`career:level:${c.id}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/level`, { level }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("league.levelSaved", { level: t(`league.levels.${level}.name`) }));
    }, t("league.saving"));
  const latest = Math.max(0, ...s.news.map((n) => n.week));
  const nextSeason = () =>
    run(`career:next:${c.id}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/next-season`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("ladder.started"));
    }, t("ladder.starting"));
  return (
    <div className="stack career-league">
      {view.era?.finale && <Finale view={view} setView={setView} />}
      {view.era?.legacy && <Legacy l={view.era.legacy} />}
      {view.takeover?.goal && (
        <section className="panel career-expect">
          <p><b>{t("takeover.expects")}</b> {t(`takeover.goals.${view.takeover.goal}.label`)} {t(`takeover.goals.${view.takeover.goal}.text`)}</p>
          {(view.takeover.judged ?? []).map((j) => (
            <p key={j.season} className="muted">{t(j.met ? "takeover.judgedMet" : "takeover.judgedMissed", { season: t(`seasons.${j.season.split("-")[0]}`), year: j.season.split("-")[1], goal: t(`takeover.goals.${j.goal}.label`) })}</p>
          ))}
        </section>
      )}
      {s.ended && (
        <section className={`panel career-ended ${s.ended}`}>
          <p>{t(`league.ended.${s.ended}`, { league: s.name })}</p>
          {view.ladder?.next && !view.era?.finale && !view.worlds?.qualified && !(view.worlds?.lan && !view.worlds.lan.w.ended && !view.worlds.lan.w.stayed) && (
            <>
              <p className="career-next-div">{t(`ladder.next.${nextWay(s.division || "open", view.ladder.next)}`, { division: t(`ladder.divisions.${view.ladder.next}`) })}</p>
              <BusyButton className="btn primary career-big" busy={busy(`career:next:${c.id}`)} label={t("ladder.start")} busyLabel={t("ladder.starting")} onClick={nextSeason} />
            </>
          )}
        </section>
      )}
      {view.worlds && (view.worlds.qualified || (view.worlds.lan && !view.worlds.lan.w.stayed)) && <WorldFinals view={view} setView={setView} name={name} tag={tag} />}
      <section>
        <SectionHead title={t("make.rivalTitle")} note={t("make.rivalNote")} />
        <FilePick label={t("make.importRival")} accept=".lsroster,.json" disabled={busy(`career:rival:${c.id}`)} onText={(text) => run(`career:rival:${c.id}`, async () => {
          const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/import`, { as: "rival", text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
          if (failed(r)) return toast(r.error, true);
          setView(r);
          toast(t("make.rivalAdded"));
        }, t("night.saving"))} />
      </section>
      {(view.ladder?.history ?? []).length > 0 && (
        <section>
          <SectionHead title={t("ladder.history")} />
          <ul className="panel career-history">
            {view.ladder!.history.map((h, i) => (
              <li key={i}>{t("ladder.line", { season: t(`seasons.${h.season}`), year: h.year, league: h.league, place: h.place, won: h.won, lost: h.lost, ended: t(`ladder.ended.${h.ended || "missed"}`) })}</li>
            ))}
          </ul>
        </section>
      )}
      <section>
        <SectionHead title={s.name} note={t("league.note")} />
        <table className="panel career-table">
          <thead>
            <tr>
              <th scope="col">#</th>
              <th scope="col">{t("league.cols.clan")}</th>
              <th scope="col">{t("league.cols.played")}</th>
              <th scope="col">{t("league.cols.won")}</th>
              <th scope="col">{t("league.cols.lost")}</th>
              <th scope="col">{t("league.cols.rounds")}<Info text={t("league.cols.roundsInfo")} /></th>
            </tr>
          </thead>
          <tbody>
            {table.map((r, i) => (
              <tr key={r.clan} className={`${r.clan === c.clan.id ? "you" : ""}${i === 3 ? " cut" : ""}`}>
                <td>{i + 1}</td>
                <th scope="row">
                  <span className="career-tag">{tag(r.clan)}</span> {name(r.clan)}
                  {(r.clan === s.rival || (s.rivals ?? []).includes(r.clan)) && <span className="career-rival">{t("league.rival")}</span>}
                </th>
                <td>{r.played}</td>
                <td>{r.won}</td>
                <td>{r.lost}</td>
                <td>{r.rounds_for - r.rounds_against > 0 ? "+" : ""}{r.rounds_for - r.rounds_against}</td>
              </tr>
            ))}
          </tbody>
        </table>
        <p className="muted career-cut-note">{t("league.cutNote")}</p>
      </section>
      {shown.map((w) => {
        const [stage, week] = w.split(":");
        const fx = s.fixtures.map((f, i) => ({ f, i })).filter(({ f }) => f.stage === stage && String(f.week) === week);
        return (
          <section key={w}>
            <SectionHead title={stage === "league" ? t("league.week", { week }) : t(`league.stage.${stage}`)} />
            <ul className="career-fixtures">
              {fx.map(({ f, i }) => (
                <FixtureRow key={i} f={f} i={i} s={s} you={c.clan.id} name={name} tag={tag} sim={s.running && s.running[0] === i ? view.league_sim ?? null : null} />
              ))}
            </ul>
          </section>
        );
      })}
      <section>
        <SectionHead title={t("league.levelTitle")} note={t("league.levelNote")} />
        <div className="career-levels" role="radiogroup" aria-label={t("league.levelTitle")}>
          {(view.levels ?? ["quick", "light", "balanced", "full"]).map((l) => (
            <button key={l} type="button" role="radio" aria-checked={s.level === l} className="panel career-level" disabled={busy(`career:level:${c.id}`)} onClick={() => s.level !== l && setLevel(l)}>
              <b>{t(`league.levels.${l}.name`)}</b>
              <span>{t(`league.levels.${l}.text`)}</span>
            </button>
          ))}
        </div>
        {busy(`career:level:${c.id}`) && (
          <p className="muted" role="status">
            <span className="spinner" aria-hidden="true" /> {t("league.saving")}
          </p>
        )}
        <p className="muted">{t("league.levelAlways")}</p>
        <SectionHead title={t("rivals.title")} note={t("rivals.later")} />
        <RivalPick
          value={view.rivals ?? "normal"}
          disabled={busy(`career:rivals:${c.id}`)}
          set={(r) => run(`career:rivals:${c.id}`, async () => {
            const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/league`, { rivals: r }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
            if (failed(v)) return toast(v.error, true);
            setView(v);
            toast(t("rivals.changed", { name: t(`rivals.${r}.name`) }));
          }, t("league.saving"))}
        />
        {busy(`career:rivals:${c.id}`) && <p className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("league.saving")}</p>}
        {s.level !== "quick" && (
          <div className="row career-league-pause">
            <BusyButton
              className="btn"
              busy={busy(`career:league:${c.id}`)}
              label={s.paused ? t("league.resume") : t("league.pause")}
              busyLabel={t("league.saving")}
              onClick={() => run(`career:league:${c.id}`, async () => {
                const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/league`, { paused: !s.paused }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
                if (failed(v)) return toast(v.error, true);
                setView(v);
                toast(s.paused ? t("league.resumed") : t("league.paused"));
              }, t("league.saving"))}
            />
            <span className="muted">{s.paused ? t("league.pausedNote") : t("league.pauseNote")}</span>
          </div>
        )}
      </section>
      <section>
        <SectionHead title={t("league.news")} />
        {s.news.length ? (
          <ul className="panel career-news">
            {[...s.news].filter((n) => n.week === latest && n.key !== "news.week").map((n, i) => (
              <li key={i}>
                {t(n.key, n.args as Record<string, string>)}
                {n.args.quick === true && <span className="muted"> {t("league.fromReport")}</span>}
              </li>
            ))}
          </ul>
        ) : (
          <p className="panel muted">{t("league.noNews")}</p>
        )}
      </section>
    </div>
  );
}

function FixtureRow({ f, i, s, you, name, tag, sim }: { f: Fixture; i: number; s: NonNullable<CareerData["league"]>; you: string; name: (id: string) => string; tag: (id: string) => string; sim: Sim | null }) {
  const { t } = useT("career");
  const mine = f.a === you || f.b === you;
  const how = f.score
    ? t(`league.how.${f.how || "quick"}`)
    : sim
      ? sim.run.detail || t("league.playingNow")
      : s.queue.includes(i)
        ? f.so_far && f.so_far.length > 0
          ? t("league.goesOn", { round: f.so_far.length })
          : s.paused
            ? t("league.pausedQueued")
            : t("league.queued")
        : f.note
          ? t("league.waiting")
          : mine
            ? t("league.yours")
            : t("league.toPlay");
  return (
    <li className={`panel career-fixture${mine ? " mine" : ""}${f.score ? "" : " open"}`}>
      <span className="career-fx-team a"><span className="career-tag">{tag(f.a)}</span> {name(f.a)}</span>
      <b className="career-fx-score">{f.score ? `${f.score[0]} : ${f.score[1]}` : t("league.vs")}</b>
      <span className="career-fx-team b">{name(f.b)} <span className="career-tag">{tag(f.b)}</span></span>
      <span className="career-fx-how" data-how={f.score ? f.how || "quick" : "open"}>{how}</span>
      {f.note && !f.score && <span className="career-warn career-fx-note">{t("league.admins", { why: f.note })}</span>}
      <span className="muted career-fx-map">{f.map}</span>
    </li>
  );
}

// ---- Tryouts -----------------------------------------------------------------------------

/** Your own clan's tryouts: who you've signed, and the candidates from #findclan with what you
 *  know of them (ranges, a report, or their real numbers after a tryout night) */
function Tryouts({ view, setView, openTab }: { view: View; setView: (v: View) => void; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const info = view.tryouts!;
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
      <section>
        <SectionHead title={t("tryouts.title")} note={t("tryouts.note", { tag: info.tag })} />
        <p className={`panel ${info.ready ? "" : "career-warn"}`}>
          {info.ready ? t("tryouts.ready", { count: info.signed, max: info.max }) : t("tryouts.needMore", { count: info.signed, need: info.need })}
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
                    STATS.map((s) => <Bar key={s} label={t(`lineup.${s}`)} value={p.stats[s]} />)
                  ) : (
                    STATS.map((s) => {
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
function RangeBar({ label, lo, hi }: { label: string; lo: number; hi: number }) {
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

// ---- Scouting ----------------------------------------------------------------------------

/** What the next opponent ran before (their plans by side, from your nights and their league
 *  matches), and the coach's read of it */
function ScoutReport({ c, s }: { c: CareerData; s: Scout }) {
  const { t } = useT("career");
  const name = c.others.find((o) => o.id === s.clan)?.name ?? s.clan;
  const side = (picks: Scout["t"], rounds: number, label: string) =>
    rounds > 0 && (
      <div className="panel career-scout-side">
        <h4>{label}</h4>
        <ul>
          {picks.slice(0, 3).map((p) => (
            <li key={p.plan}>
              <b>{p.plan}</b> <span className="muted">{t("scout.runs", { runs: p.runs, of: rounds, won: p.won })}</span>
            </li>
          ))}
        </ul>
      </div>
    );
  return (
    <section className="career-scout">
      <SectionHead title={t("scout.title", { clan: name })} note={t("scout.note", { nights: s.nights, matches: s.matches })} />
      <div className="career-scout-sides">
        {side(s.t, s.t_rounds, t("scout.onT"))}
        {side(s.ct, s.ct_rounds, t("scout.onCT"))}
      </div>
      {s.t_site && <p className="career-note-line">{t("scout.read", { site: s.t_site, clan: name })}</p>}
    </section>
  );
}

/** Up, down or the same, between two divisions */
function nextWay(from: string, to: string) {
  const order = ["open", "main", "premier", "invite"];
  const d = order.indexOf(to) - order.indexOf(from);
  return d > 0 ? "up" : d < 0 ? "down" : "same";
}

// ---- The clan fund -----------------------------------------------------------------------

/** What the fund pays for each match week (the server, Vent), what comes in, and last week */
function Fund({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const m = view.money!;
  const last = m.ledger[m.ledger.length - 1];
  const set = (what: "server" | "vent", on: boolean) =>
    run(`career:money:${c.id}:${what}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/money`, { what, on }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t(`money.${on ? "kept" : "dropped"}.${what}`));
    }, t("night.saving"));
  return (
    <section className="career-fund-panel">
      <SectionHead title={t("money.title")} note={t("money.note", { chip: m.costs.chipIn })} />
      <div className="career-fund-items">
        {(["server", "vent"] as const).map((what) => (
          <div key={what} className="panel career-fund-item">
            <label className="career-check">
              <input type="checkbox" checked={m.keep[what]} disabled={busy(`career:money:${c.id}:${what}`)} onChange={(e) => set(what, e.target.checked)} />
              <b>{t(`money.items.${what}.name`, { cost: m.costs[what] })}</b>
            </label>
            <span className="muted">{t(`money.items.${what}.text`)}</span>
            {busy(`career:money:${c.id}:${what}`) && (
              <span className="muted" role="status">
                <span className="spinner" aria-hidden="true" /> {t("night.saving")}
              </span>
            )}
          </div>
        ))}
        {m.sponsor && (
          <div className="panel career-fund-item">
            <b>{t(`money.sponsors.${m.sponsor.who}`)}</b>
            <span className="muted">{t("money.sponsorText", { pays: m.sponsor.pays })}</span>
          </div>
        )}
      </div>
      {last && (
        <ul className="panel career-ledger" aria-label={t("money.lastWeek")}>
          {last.lines.map((l, i) => (
            <li key={i} className={l.amount < 0 ? "out" : l.amount > 0 ? "in" : "none"}>
              <span>{t(l.key, { count: l.count ?? 0, who: l.who ? t(`money.sponsors.${l.who}`) : "" })}{l.broke ? ` ${t("money.broke")}` : ""}</span>
              <b>{l.amount > 0 ? `+$${l.amount}` : l.amount < 0 ? `-$${-l.amount}` : ""}</b>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

// ---- The World Finals --------------------------------------------------------------------

/** The LAN: going (or not), the two groups, the semifinals and final with your map veto */
function WorldFinals({ view, setView, name, tag }: { view: View; setView: (v: View) => void; name: (id: string) => string; tag: (id: string) => string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const wf = view.worlds!;
  const post = (what: string, map = "") =>
    run(`career:worlds:${c.id}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/worlds`, { what, map }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t(`worlds.done.${what}`, { map }));
    }, t("night.saving"));
  const working = busy(`career:worlds:${c.id}`);
  if (wf.qualified) {
    return (
      <section className="panel career-worlds-go">
        <h2>{t(view.career.year >= (view.era?.lastYear ?? 2007) && view.career.year === (view.era?.lastYear ?? 2007) ? "worlds.titleLast" : "worlds.title")}</h2>
        <p>{t("worlds.invited", { cost: wf.cost })}</p>
        <div className="row">
          <BusyButton className="btn primary career-big" busy={working} label={t("worlds.go", { cost: wf.cost })} busyLabel={t("night.saving")} disabled={c.fund < wf.cost} onClick={() => post("go")} />
          <button className="btn" disabled={working} onClick={() => post("stay")}>{t("worlds.stay")}</button>
        </div>
        {c.fund < wf.cost && <p className="career-warn">{t("worlds.short", { fund: c.fund, cost: wf.cost })}</p>}
      </section>
    );
  }
  const lan = wf.lan!;
  const me = c.clan.id;
  return (
    <section className="career-worlds">
      <SectionHead title={t(view.career.year === (view.era?.lastYear ?? 2007) ? "worlds.titleLast" : "worlds.title")} note={t("worlds.note")} />
      {lan.w.ended && <p className={`panel career-ended ${lan.w.ended}`}>{t(`worlds.ended.${lan.w.ended}`, { champion: lan.w.champion ?? "", prize: lan.w.paid ?? 0 })}</p>}
      {lan.veto && (
        <div className="panel career-veto">
          <h3>{t("worlds.vetoTitle", { clan: name(lan.veto.a === me ? lan.veto.b : lan.veto.a) })}</h3>
          <p className="muted">{t("worlds.vetoNote")}</p>
          {lan.veto.bans.length > 0 && (
            <ul className="career-bans">
              {lan.veto.bans.map(([who, m]) => <li key={m}>{t("worlds.struck", { clan: name(who), map: m })}</li>)}
            </ul>
          )}
          <div className="row" role="group" aria-label={t("worlds.vetoTitle", { clan: "" })}>
            {wf.pool.filter((m) => !lan.veto!.bans.some(([, b]) => b === m)).map((m) => (
              <button key={m} className="btn" disabled={working} onClick={() => post("strike", m)}>{t("worlds.strike", { map: m })}</button>
            ))}
          </div>
          {working && <p className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("night.saving")}</p>}
        </div>
      )}
      <div className="career-worlds-groups">
        {lan.tables.map((rows, g) => (
          <table key={g} className="panel career-table">
            <caption>{t("worlds.group", { g: g === 0 ? "A" : "B" })}</caption>
            <thead>
              <tr><th scope="col">#</th><th scope="col">{t("league.cols.clan")}</th><th scope="col">{t("league.cols.won")}</th><th scope="col">{t("league.cols.lost")}</th><th scope="col">{t("league.cols.rounds")}</th></tr>
            </thead>
            <tbody>
              {rows.map((r, i) => (
                <tr key={r.clan} className={`${r.clan === me ? "you" : ""}${i === 1 ? " cut" : ""}`}>
                  <td>{i + 1}</td>
                  <th scope="row"><span className="career-tag">{tag(r.clan)}</span> {name(r.clan)}</th>
                  <td>{r.won}</td><td>{r.lost}</td><td>{r.rounds_for - r.rounds_against}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ))}
      </div>
      {lan.w.series.length > 0 && (
        <ul className="career-fixtures">
          {lan.w.series.map((s) => (
            <li key={s.id} className={`panel career-fixture${s.a === me || s.b === me ? " mine" : ""}`}>
              <span className="career-fx-team a"><span className="career-tag">{tag(s.a)}</span> {name(s.a)}</span>
              <b className="career-fx-score">{s.wins[0]} : {s.wins[1]}</b>
              <span className="career-fx-team b">{name(s.b)} <span className="career-tag">{tag(s.b)}</span></span>
              <span className="career-fx-how">{t(`worlds.stage.${s.id.startsWith("sf") ? "semi" : "final"}`)}{s.maps.length ? `: ${s.maps.map((m, i) => (s.games[i] ? `${m} ${s.games[i][0]}-${s.games[i][1]}` : m)).join(", ")}` : ""}</span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

// ---- Players and rosters as files ----------------------------------------------------------

/** Picks a file and hands over its text */
/** Calls during your night, from the phone or the overlay (role.rs): a suggestion to your caller,
 *  or a call (an overrule when a bot calls) */
function CallBox({ c, plans, caller }: { c: CareerData; plans: string[]; caller: string }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [plan, setPlan] = useState(plans[0] ?? "");
  const botCalls = caller !== "you";
  const name = c.players.find((p) => p.id === caller)?.name ?? "";
  const key = `career:call:${c.id}`;
  const send = (how: "suggest" | "call") =>
    run(key, async () => {
      const r = await postJson<{ ok: boolean } | Fail>(`/api/career/${encodeURIComponent(c.id)}/call`, { how, plan }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(how === "suggest" ? t("calls.suggested", { name, plan }) : t("calls.called", { plan }));
    }, t("calls.sending"));
  return (
    <form className="career-calls" onSubmit={(e) => { e.preventDefault(); if (plan.trim()) send(botCalls ? "suggest" : "call"); }}>
      <label>
        <span>{t("calls.label")}</span>
        <input list="career-plan-names" value={plan} maxLength={40} onChange={(e) => setPlan(e.target.value)} aria-label={t("calls.label")} />
        <datalist id="career-plan-names">{plans.map((p) => <option key={p} value={p} />)}</datalist>
      </label>
      <div className="row">
        {botCalls && <BusyButton type="submit" className="btn" busy={busy(key)} label={t("calls.suggest", { name })} busyLabel={t("calls.sending")} disabled={!plan.trim()} />}
        <button type="button" className={botCalls ? "btn danger" : "btn primary"} disabled={busy(key) || !plan.trim()} onClick={() => send("call")}>{botCalls ? t("calls.overrule") : t("calls.call")}</button>
      </div>
    </form>
  );
}

/** Practice (knows.rs): a dry run or a practice match against a style, and what each of yours knows */
function Practice({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const k = view.knows!;
  const [style, setStyle] = useState("rival");
  const on = c.nights.some((n) => n.practice && n.state !== "done");
  const key = `career:practice:${c.id}`;
  const add = (what: string) =>
    run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/practice`, { what, style: what === "spar" ? style : "" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("practice.added"));
    }, t("night.saving"));
  return (
    <section>
      <SectionHead title={t("practice.title")} note={t("practice.note")} />
      <div className="career-practice">
        <div className="panel">
          <h4>{t("practice.dryRun")}</h4>
          <p className="muted">{t("practice.dryRunText")}</p>
          <BusyButton className="btn" busy={busy(key)} label={t("practice.addDryRun")} busyLabel={t("night.saving")} disabled={on} onClick={() => add("dryrun")} />
        </div>
        <div className="panel">
          <h4>{t("practice.spar")}</h4>
          <p className="muted">{t("practice.sparText")}</p>
          <div className="row">
            <select value={style} aria-label={t("practice.styleLabel")} onChange={(e) => setStyle(e.target.value)}>
              {(view.styles ?? []).map((s) => <option key={s} value={s}>{t(`practice.styles.${s}`)}</option>)}
            </select>
            <BusyButton className="btn" busy={busy(key)} label={t("practice.addSpar")} busyLabel={t("night.saving")} disabled={on} onClick={() => add("spar")} />
          </div>
        </div>
      </div>
      {on && <p className="muted">{t("practice.onNow")}</p>}
      {k.plans.length > 0 ? (
        <div className="career-knows-wrap">
          <table className="career-knows">
            <caption>{t("practice.knowsTitle")}</caption>
            <thead>
              <tr><th scope="col">{t("result.cols.name")}</th>{k.plans.map((p) => <th key={p} scope="col">{p}</th>)}</tr>
            </thead>
            <tbody>
              {k.rows.map((r) => (
                <tr key={r.id}>
                  <th scope="row">{r.name}</th>
                  {r.levels.map((l, i) => <td key={i} className={l >= 70 ? "good" : l < 40 ? "bad" : ""}>{l}</td>)}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      ) : (
        <p className="muted">{t("practice.knowsNone", { start: k.start })}</p>
      )}
    </section>
  );
}

/** Your role (role.rs): Player-captain or Manager-coach, your starting position, who calls */
function RolePanel({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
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
  return (
    <section>
      <SectionHead title={t("role.title")} note={t("role.note")} />
      <div className="career-role">
        <div className="career-levels" role="radiogroup" aria-label={t("role.kindLabel")}>
          {r.kinds.map((k) => (
            <button key={k} type="button" role="radio" aria-checked={r.kind === k} className="panel career-level" disabled={busy(key)} onClick={() => r.kind !== k && set({ kind: k })}>
              <b>{t(`role.kinds.${k}.name`)}</b>
              <span>{t(`role.kinds.${k}.text`)}</span>
            </button>
          ))}
        </div>
        <div className="row career-role-picks">
          {r.kind !== "coach" && (
            <label>
              <span>{t("role.pos")}<Info text={t("role.posInfo")} /></span>
              <select value={r.pos} aria-label={t("role.pos")} disabled={busy(key)} onChange={(e) => set({ pos: e.target.value })}>
                {r.positions.map((p) => <option key={p} value={p}>{t(`lineup.pos.${p}`)}</option>)}
              </select>
            </label>
          )}
          <label>
            <span>{t("role.caller")}<Info text={t("role.callerInfo")} /></span>
            <select value={r.caller} aria-label={t("role.caller")} disabled={busy(key)} onChange={(e) => set({ caller: e.target.value })}>
              <option value="you">{t("role.youCall")}</option>
              {mine.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}
            </select>
          </label>
          {busy(key) && <span className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("night.saving")}</span>}
        </div>
        {r.caller !== "you" && <p className="muted">{t(gk("role.howToCall", mine.find((p) => p.id === r.caller)?.g), { name: mine.find((p) => p.id === r.caller)?.name ?? "" })}</p>}
      </div>
    </section>
  );
}

/** Real time, one night: the bots play it at the time, or ask the other clan to move it */
function ClockControls({ c, n, clock, setView }: { c: CareerData; n: Night; clock: Clock; setView: (v: View) => void }) {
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
      {!moving ? (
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
function local(at: number) {
  const d = new Date(at * 1000);
  const p = (x: number) => String(x).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`;
}

/** Real time for the career: your nights, a vacation, reminders on Discord */
function RealTime({ c, clock, setView }: { c: CareerData; clock: Clock; setView: (v: View) => void }) {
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

/** The era's finale (era.rs): 2007's last season is over; the legacy, then on or a new career */
function Finale({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const key = `career:finale:${c.id}`;
  const go = async (what: "continue" | "new") => {
    if (!(await ask(t(what === "continue" ? "era.continueAsk" : "era.newAsk"), { ok: t(what === "continue" ? "era.continue" : "era.new") }))) return;
    await run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/finale`, { what }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      toast(t(what === "continue" ? "era.continued" : "era.newStarted"));
      setView(v);
      if (what === "new") window.dispatchEvent(new CustomEvent("career-open", { detail: v.career.id }));
    }, t("night.saving"));
  };
  return (
    <section className="panel career-finale">
      <p className="career-sub">{t("era.finaleKicker", { year: view.era?.lastYear ?? 2007 })}</p>
      <h2>{t("era.finaleTitle")}</h2>
      <p>{t("era.finaleText", { clan: c.clan.name })}</p>
      <div className="row">
        <BusyButton className="btn primary" busy={busy(key)} label={t("era.continue")} busyLabel={t("night.saving")} onClick={() => go("continue")} />
        <button type="button" className="btn" disabled={busy(key)} onClick={() => go("new")}>{t("era.new")}</button>
      </div>
      <p className="muted">{t("era.newNote")}</p>
    </section>
  );
}

/** The career's legacy, once the era's over */
function Legacy({ l }: { l: Memorial & { clan?: string } }) {
  const { t } = useT("career");
  return (
    <section className="panel career-legacy">
      <h3>{t("era.legacy")}</h3>
      <p>{t("era.legacyLine", { seasons: l.seasons, won: l.won, lost: l.lost, titles: l.titles, best: l.best ? t("fate.bestLine", { division: t(`ladder.divisions.${l.best.division}`), place: l.best.place }) : "-" })}</p>
    </section>
  );
}

/** Ask the coach about a round (coach.rs why): what happened in it, in order of weight, and with AI
 *  Conversation on, the coach saying it his way */
function WhyRound({ c, n, r }: { c: CareerData; n: Night; r: Outcome }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  // (the last round lost, to start with)
  const lastLost = r.log.map((x, i) => (x.w === 1 ? i : -1)).filter((i) => i >= 0).pop() ?? 0;
  const [round, setRound] = useState(lastLost);
  const [ans, setAns] = useState<{ round: number; won: boolean; reasons: { key: string; args: Record<string, unknown> }[]; said: string | null } | null>(null);
  useEffect(() => setAns(null), [n.id]);
  const key = `career:why:${c.id}`;
  const ask = () =>
    run(key, async () => {
      const v = await postJson<{ ok: true; round: number; won: boolean; reasons: { key: string; args: Record<string, unknown> }[]; said: string | null } | Fail>(`/api/career/${encodeURIComponent(c.id)}/why`, { night: n.id, round }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setAns(v);
    }, t("why.asking"));
  const words = (x: { key: string; args: Record<string, unknown> }) => {
    const a = { ...x.args } as Record<string, string | number | boolean>;
    if (x.key === "why.ended") a.why = t(`result.why.${String(x.args.why ?? "")}`);
    if (typeof a.by === "string" && a.by === "you") a.by = t("lineup.you");
    if (typeof a.of === "string" && a.of === "you") a.of = t("lineup.you");
    return t(x.key, a as Record<string, string | number>);
  };
  return (
    <section className="career-why">
      <form className="row" onSubmit={(e) => { e.preventDefault(); ask(); }}>
        <label>
          <span>{t("why.label")}</span>
          <select value={round} onChange={(e) => setRound(Number(e.target.value))} aria-label={t("why.label")}>
            {r.log.map((x, i) => <option key={i} value={i}>{t(x.w === 0 ? "why.roundWon" : "why.roundLost", { n: i + 1 })}</option>)}
          </select>
        </label>
        <BusyButton type="submit" className="btn" busy={busy(key)} label={t("why.ask")} busyLabel={t("why.asking")} />
      </form>
      {ans && (
        <div className="panel career-why-answer" aria-live="polite">
          <h4>{t(ans.won ? "why.titleWon" : "why.titleLost", { n: ans.round + 1 })}</h4>
          {ans.said && <p className="career-why-said">&ldquo;{ans.said}&rdquo;</p>}
          <ul>{ans.reasons.map((x, i) => <li key={i}>{words(x)}</li>)}</ul>
        </div>
      )}
    </section>
  );
}

/** Tonight per plan of yours: rounds, won, meetings made of all, throws that landed (knows.rs record) */
function PlanRecord({ r }: { r: Outcome }) {
  const { t } = useT("career");
  const by = new Map<string, number[]>();
  for (const x of r.log) {
    const yoursT = (x.w === 0 && x.side === "T") || (x.w === 1 && x.side === "CT");
    const yoursCT = (x.w === 0 && x.side === "CT") || (x.w === 1 && x.side === "T");
    const plan = (yoursT ? x.plans?.[0] : yoursCT ? x.plans?.[1] : "") || "";
    if (!plan) continue;
    const e = by.get(plan) ?? [0, 0, 0, 0, 0, 0];
    e[0]++;
    e[1] += x.w === 0 ? 1 : 0;
    (x.rec ?? []).forEach((v, i) => (e[2 + i] += v));
    by.set(plan, e);
  }
  if (!by.size) return null;
  return (
    <section>
      <SectionHead title={t("practice.recordTitle")} note={t("practice.recordNote")} />
      <ul className="career-plan-record">
        {[...by.entries()].map(([plan, e]) => (
          <li key={plan} className="panel">
            <b>{plan}</b>
            <span>{t("practice.recordRounds", { rounds: e[0], won: e[1] })}</span>
            {e[2] + e[3] > 0 && <span className={e[3] > e[2] ? "career-warn" : ""}>{t("practice.recordMeets", { met: e[2], meets: e[2] + e[3] })}</span>}
            {e[4] > 0 && <span>{t("practice.recordThrows", { good: e[4] - e[5], thrown: e[4] })}</span>}
          </li>
        ))}
      </ul>
    </section>
  );
}

/** The Hall of Fame: every career's legacy and fallen Hardcore clan on this computer (era.rs) */
function HallOfFame() {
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

/** A dead Hardcore clan's memorial: how it ended, the record, the players, the moments; then the
 *  end, or going on as Standard */
function MemorialPage({ c, m, setView }: { c: CareerData; m: NonNullable<Fate["dead"]>; setView: (v: View) => void }) {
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
        <p className="career-sub">{t("fate.memorial")}</p>
        <h1>{c.clan.name}</h1>
        <p className="career-memorial-years">{t("fate.ended", { season: t(`seasons.${m.season || "spring"}`), year: m.year })}</p>
        <p>{t(`fate.how.${m.how}.text`, { clan: c.clan.name, place: m.place, clans: m.clans })}</p>
      </section>
      <section className="career-memorial-record">
        <div className="panel"><span>{t("fate.seasons")}</span><b>{m.seasons}</b></div>
        <div className="panel"><span>{t("fate.record")}</span><b>{m.won} - {m.lost}</b></div>
        <div className="panel"><span>{t("fate.titles")}</span><b>{m.titles}</b></div>
        <div className="panel"><span>{t("fate.best")}</span><b>{m.best ? t("fate.bestLine", { division: t(`ladder.divisions.${m.best.division}`), place: m.best.place }) : "-"}</b></div>
      </section>
      <section>
        <SectionHead title={t("fate.players")} />
        <ul className="career-memorial-players">
          <li><b>{t("lineup.you")}</b></li>
          {m.players.map((p) => <li key={p.id}><b>{p.name}</b> <span className="muted">{t(`lineup.pos.${p.pos}`)}, {p.age}</span></li>)}
        </ul>
      </section>
      <section>
        <SectionHead title={t("fate.moments.title")} />
        {m.moments.length ? <ul className="career-memorial-moments">{m.moments.map((x, i) => <li key={i}>{moment(x)}</li>)}</ul> : <p className="muted">{t("fate.moments.none")}</p>}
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

function FilePick({ label, accept, disabled, onText }: { label: string; accept: string; disabled?: boolean; onText: (text: string) => void }) {
  const input = useRef<HTMLInputElement>(null);
  return (
    <>
      <button type="button" className="btn" disabled={disabled} onClick={() => input.current?.click()}>{label}</button>
      <input
        ref={input}
        type="file"
        accept={accept}
        hidden
        onChange={async (e) => {
          const f = e.target.files?.[0];
          e.target.value = "";
          if (f) onText(await f.text());
        }}
      />
    </>
  );
}

/** Saves text as a file the person keeps */
function saveFile(name: string, data: unknown) {
  const blob = new Blob([JSON.stringify(data, null, 1)], { type: "application/json" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = name;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

const BUDGET = 340;
const SKILLS = ["aim", "reflexes", "nerve", "teamwork", "utility"] as const;

/** Make a player from a point budget and save it as a .lsplayer file to share, or bring him into
 *  your tryouts */
function MakePlayer({ onAdd, busy }: { onAdd?: (text: string) => void; busy?: boolean }) {
  const { t } = useT("career");
  const [p, setP] = useState({ name: "", country: "us", age: 20, pos: "entry", gun: "ak47", gender: "", bio: "", stats: { aim: 68, reflexes: 68, nerve: 68, teamwork: 68, utility: 68, aggression: 50 } });
  const used = SKILLS.reduce((n, k) => n + p.stats[k], 0);
  const left = BUDGET - used;
  const setStat = (k: keyof typeof p.stats, v: number) => setP((x) => ({ ...x, stats: { ...x.stats, [k]: v } }));
  const file = () => ({ format: "lsplayer", version: 1, name: p.name.trim(), country: p.country, age: p.age, pos: p.pos, gun: p.gun, traits: "", bio: p.bio, pitch: 100, stats: p.stats, gender: p.gender });
  const ok = p.name.trim().length >= 2 && left >= 0;
  return (
    <section className="panel career-make">
      <h3>{t("make.title")}</h3>
      <p className="muted">{t("make.note", { budget: BUDGET })}</p>
      <div className="career-own">
        <label><span>{t("make.name")}</span><input value={p.name} maxLength={24} onChange={(e) => setP({ ...p, name: e.target.value })} /></label>
        <label><span>{t("first.region")}</span><select value={p.country} onChange={(e) => setP({ ...p, country: e.target.value })}>{REGIONS.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}</select></label>
        <label><span>{t("make.age")}</span><input type="number" min={13} max={60} value={p.age} onChange={(e) => setP({ ...p, age: Number(e.target.value) || 20 })} /></label>
        <label><span>{t("make.pos")}</span><select value={p.pos} onChange={(e) => setP({ ...p, pos: e.target.value, gun: e.target.value === "awp" ? "awp" : p.gun === "awp" ? "ak47" : p.gun })}>{["entry", "awp", "support", "lurk", "anchor"].map((x) => <option key={x} value={x}>{t(`lineup.pos.${x}`)}</option>)}</select></label>
        <label><span>{t("make.gender")}</span><select value={p.gender} onChange={(e) => setP({ ...p, gender: e.target.value })}>{["", "m", "f"].map((g) => <option key={g} value={g}>{t(`make.genders.${g || "any"}`)}</option>)}</select></label>
        <label><span>{t("make.gun")}</span><select value={p.gun} onChange={(e) => setP({ ...p, gun: e.target.value })}>{["ak47", "m4a1", "awp", "mp5", "galil", "famas", "deagle"].map((g) => <option key={g} value={g}>{g}</option>)}</select></label>
        <label className="career-make-bio"><span>{t("make.bio")}</span><input value={p.bio} maxLength={240} onChange={(e) => setP({ ...p, bio: e.target.value })} placeholder={t("make.bioPlaceholder")} /></label>
      </div>
      <div className="career-make-stats">
        {[...SKILLS, "aggression" as const].map((k) => (
          <label key={k} className="career-make-stat">
            <span>{t(`lineup.${k}`)}</span>
            <input type="range" min={k === "aggression" ? 0 : 20} max={k === "aggression" ? 100 : 95} value={p.stats[k]} onChange={(e) => setStat(k, Number(e.target.value))} />
            <b>{p.stats[k]}</b>
          </label>
        ))}
      </div>
      <p className={left < 0 ? "career-warn" : "muted"}>{left < 0 ? t("make.over", { count: -left }) : t("make.left", { count: left })}</p>
      <div className="row">
        <button className="btn" disabled={!ok} onClick={() => saveFile(`${p.name.trim().replace(/[^A-Za-z0-9_-]/g, "") || "player"}.lsplayer`, file())}>{t("make.save")}</button>
        {onAdd && <BusyButton className="btn primary" busy={!!busy} label={t(gk("make.add", p.gender))} busyLabel={t("night.saving")} disabled={!ok} onClick={() => onAdd(JSON.stringify(file()))} />}
      </div>
    </section>
  );
}

// ---- Recordings --------------------------------------------------------------------------

/** How much of this career's recordings are kept: the last N nights (finals and big nights always),
 *  and a size cap */
function RecordingsPanel({ view, setView }: { view: View; setView: (v: View) => void }) {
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
        <label><span>{t("recordings.keep")}</span><input type="number" min={1} max={200} value={keep} onChange={(e) => setKeep(Math.max(1, Number(e.target.value) || 1))} /></label>
        <label><span>{t("recordings.cap")}</span><input type="number" min={50} max={20000} step={50} value={cap} onChange={(e) => setCap(Math.max(50, Number(e.target.value) || 50))} /></label>
      </div>
      <p className="muted">{t("recordings.note")}</p>
      <div className="row">
        <BusyButton className="btn" busy={busy(key)} label={t("recordings.save")} busyLabel={t("night.saving")} disabled={keep === r.keep && cap === r.cap_mb} onClick={save} />
      </div>
    </section>
  );
}
