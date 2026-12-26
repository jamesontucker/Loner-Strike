// Career settings (mockup v5 22-settings): this career's recordings (how many full recordings
// are kept and the size cap), the size of every career on disk, and this career's own settings
// (Consequences, Pace, Rival skill, the world code). The overlay's settings are app-wide: a link.
import { useEffect, useRef, useState } from "react";
import { MemoryLink } from "../botmemory/MemoryLink";
import { getJson, postJson, useActions } from "../../api";
import { Trans, useT } from "../../i18n";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { NumBox, NumberSlider } from "../../numberSlider";
import { diskSize } from "./Careers";
import { FilePick, RealTime } from "./parts";
import { CareerNotifyLine } from "../notify/NotifySettings";
import { failed, type Fail, type Summary, type View } from "./types";
import type { TabProps } from "./tabProps";
import "./rooms.css";
import MoreLinks from "./more/Links";

const ALL_KEEP = 200;
const ALL_CAP = 20000;
const COLORS = ["var(--signal)", "#f2b09a", "var(--ok)", "var(--ct)", "#8e9682", "#d3b8e0", "#9bd4c0"];

export default function SettingsTab({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  return (
    <div className="rooms-settings">
      <MoreLinks view={view} openTab={openTab} tab="settings" />
      <header className="rooms-hdr">
        <div>
          <h1>{t("rooms.settings.title")}</h1>
          <p className="rooms-dim">{t("rooms.settings.subUx")}</p>
        </div>
      </header>
      <div className="rooms-setg">
        <div className="rooms-setl">
          <ThisCareer view={view} setView={setView} />
          {/* (Real time's pace, vacation and reminders: here, not at the foot of Home; F-11) */}
          {view.clock?.pace === "realtime" && <div id="cs-realtime"><RealTime c={view.career} clock={view.clock} setView={setView} /></div>}
          <LockerMemory view={view} setView={setView} />
          {view.career.league && <LeagueSettings view={view} setView={setView} />}
          {view.recordings && <Storage view={view} setView={setView} />}
          {/* (co-op's friends and invites: Team › Friends; its night rules are there too) */}
        </div>
        <Sizes view={view} />
      </div>
    </div>
  );
}

/** How much of this career's recordings are kept: the last N matches (finals and big nights
 *  always), or everything, and a size cap */
function Storage({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const c = view.career;
  const r = view.recordings!;
  const [keep, setKeep] = useState(r.keep);
  const [cap, setCap] = useState(r.cap_mb);
  useEffect(() => {
    setKeep(r.keep);
    setCap(r.cap_mb);
  }, [r.keep, r.cap_mb]);
  const all = keep >= ALL_KEEP && cap >= ALL_CAP;
  const key = `career:recordings:${c.id}`;
  const save = () =>
    run(key, async () => {
      const url = `/api/career/${encodeURIComponent(c.id)}/recordings`;
      // (lower settings delete recordings at once: asked first, with how many; K-17)
      if (keep < r.keep || cap < r.cap_mb) {
        const d = await postJson<{ ok: true; mine: number; league: number } | Fail>(url, { keep, cap_mb: cap, dry: true }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
        if (failed(d)) return toast(d.error, true);
        const n = d.mine + d.league;
        if (n > 0 && !(await ask(t("rooms.settings.trimAsk", { count: n }), { ok: t("rooms.settings.trimOk", { count: n }), danger: true }))) return;
      }
      const v = await postJson<View | Fail>(url, { keep, cap_mb: cap }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("rooms.settings.saved"));
    }, t("night.saving"));
  const lastN = all ? 10 : keep;
  return (
    <section className="rooms-box rooms-storage career-recordings" id="cs-storage">
      <h2>{t("rooms.settings.storage")}</h2>
      <p className="rooms-small rooms-dim rooms-storage-text">{t("rooms.settings.storageText")}</p>
      <div className="rooms-rl">
        <span className="rooms-dim rooms-small">{t("rooms.settings.keepFor")}</span>
        <div className="rooms-opts two rooms-k3" role="radiogroup" aria-label={t("rooms.settings.keepFor")}>
          <button type="button" role="radio" aria-checked={!all} className="rooms-opt" onClick={() => (all ? (setKeep(r.keep >= ALL_KEEP ? 10 : r.keep), setCap(r.cap_mb >= ALL_CAP ? 500 : r.cap_mb)) : undefined)}>
            <b>{t("rooms.settings.lastN", { n: lastN })} <Rec /></b>
            <span>{t("rooms.settings.lastNSub")}</span>
            <Chip text={t("choose.keepLastTime", { size: diskSize(all ? 500 : cap) })} />
          </button>
          <button type="button" role="radio" aria-checked={all} className="rooms-opt" onClick={() => (setKeep(ALL_KEEP), setCap(ALL_CAP))}>
            <b>{t("rooms.settings.all")}</b>
            <span>{t("rooms.settings.allSub")}</span>
            <Chip text={t("choose.keepAllTime")} />
          </button>
        </div>
        {!all && (
          <div className="rooms-stp">
            <span className="rooms-dim rooms-small">{t("rooms.settings.howMany")}</span>
            <button type="button" aria-label={t("rooms.settings.fewer")} disabled={keep <= 1} onClick={() => setKeep((k) => Math.max(1, k - (k > 5 ? 5 : 1)))}>−</button>
            <b><NumBox value={keep} min={1} max={ALL_KEEP - 1} label={t("rooms.settings.howMany")} onChange={setKeep} /></b>
            <button type="button" aria-label={t("rooms.settings.more")} disabled={keep >= ALL_KEEP - 1} onClick={() => setKeep((k) => Math.min(ALL_KEEP - 1, k < 5 ? k + 1 : k + 5))}>+</button>
          </div>
        )}
      </div>
      <label className="rooms-ck">
        <input type="checkbox" checked disabled />
        <span>{t("rooms.settings.finals")}<small>{t("rooms.settings.finalsSub")}</small></span>
      </label>
      <div className="rooms-rl">
        <span className="rooms-small rooms-dim"><Trans t={t} k="rooms.settings.cap" vars={{ size: diskSize(cap) }} components={{ 0: <b className="rooms-sig" /> }} /></span>
        {/* (the box in MB, as the setting is kept; the line above says it in GB too) */}
        <NumberSlider wrap="rooms-rl-pair" sliderClassName="rooms-range" value={cap} min={50} max={ALL_CAP} step={50} bigStep={500} suffix="MB" label={t("rooms.settings.capLabel")} valueText={diskSize(cap)} onChange={setCap} />
      </div>
      <p className="rooms-small rooms-dim">{t("rooms.settings.now", { count: r.count, size: diskSize(r.mb) })}</p>
      {r.others && r.others.count > 0 && <p className="rooms-small rooms-dim" data-league-recordings>{t("rooms.settings.nowLeague", { count: r.others.count, size: diskSize(r.others.mb), total: diskSize(r.mb + r.others.mb) })}</p>}
      {(keep !== r.keep || cap !== r.cap_mb) && (
        <div className="rooms-row rooms-save">
          <BusyButton className="btn primary" busy={busy(key)} label={t("rooms.settings.save")} busyLabel={t("night.saving")} onClick={save} />
        </div>
      )}
    </section>
  );
}

/** What the bots remember from the Locker room (lockermem.rs): how much, and clearing it all (each
 *  bot's list, with a forget per moment, is in the Locker room) */
function LockerMemory({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const c = view.career;
  const count = (c.talked ?? []).filter((m) => m.until >= c.week).length;
  const key = `career:talked:${c.id}:clear`;
  const clear = () =>
    run(key, async () => {
      if (!(await ask(t("lockermem.clearAsk"), { ok: t("lockermem.clearOk"), danger: true }))) return;
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/talked/forget`, {}).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("lockermem.forgot"));
    }, t("lockermem.forgetting"));
  return (
    <section className="rooms-box career-lockermem" id="cs-memory">
      <h2>{t("lockermem.settingsTitle")}</h2>
      <p className="rooms-small rooms-dim">{t("lockermem.settingsText")}</p>
      <div className="rooms-row">
        <span className="rooms-small">{count ? t("lockermem.count", { count }) : t("lockermem.none")}</span>
        {count > 0 && <BusyButton className="btn danger" busy={busy(key)} label={t("lockermem.clearAll")} busyLabel={t("lockermem.forgetting")} onClick={clear} />}
      </div>
      {/* (Play's bots keep their own memories of you, apart from Career's) */}
      <MemoryLink />
    </section>
  );
}

/** Every career's size on disk and what it keeps */
function Sizes({ view }: { view: View }) {
  const { t } = useT("career");
  const [list, setList] = useState<Summary[] | null>(null);
  useEffect(() => {
    getJson<{ careers: Summary[] }>("/api/career").then((r) => setList(Array.isArray(r?.careers) ? r.careers : [])).catch(() => setList([]));
  }, [view.recordings?.mb, view.recordings?.keep, view.recordings?.cap_mb]);
  const rows = (list ?? []).map((s) => (s.id === view.career.id && view.recordings ? { ...s, card: { ...(s.card ?? ({} as NonNullable<Summary["card"]>)), mb: view.recordings.mb, keep: view.recordings.keep, cap_mb: view.recordings.cap_mb } } : s));
  const used = rows.reduce((n, s) => n + (s.card?.mb ?? 0), 0);
  // (careers with the same clan name, e.g. two Quick starts: told apart by where they are)
  const twice = new Set(rows.map((s) => s.clan).filter((n, i, all) => all.indexOf(n) !== i));
  return (
    <section className="rooms-box rooms-sizes">
      <h2>{t("rooms.settings.perCareer")}</h2>
      <div className="rooms-dbar" role="img" aria-label={t("rooms.settings.used", { used: diskSize(used) })}>
        {rows.map((s, i) => <i key={s.id} style={{ width: `${used > 0 ? ((s.card?.mb ?? 0) / used) * 100 : 0}%`, background: COLORS[i % COLORS.length] }} />)}
      </div>
      <p className="rooms-small rooms-dim rooms-used">{t("rooms.settings.used", { used: diskSize(used) })}</p>
      <table className="rooms-small rooms-sizes-table">
        <thead>
          <tr><th>{t("rooms.settings.career")}</th><th className="n">{t("rooms.settings.onDisk")}</th><th>{t("rooms.settings.keeps")}</th></tr>
        </thead>
        <tbody>
          {rows.map((s, i) => (
            <tr key={s.id} className={s.id === view.career.id ? "us" : ""}>
              <td><i className="rooms-sq" style={{ background: COLORS[i % COLORS.length] }} />{s.clan}{twice.has(s.clan) && <span className="rooms-dim"> · {t("header.when", { season: t(`seasons.${s.season || "spring"}`), year: s.year, week: s.week })}{s.dead ? ` · ${t("rooms.settings.ended")}` : ""}</span>}{s.id === view.career.id && <span className="rooms-dim"> · {t("rooms.settings.thisCareer")}</span>}</td>
              <td className="n">{diskSize(s.card?.mb ?? 0)}</td>
              <td>{s.card ? (s.card.keep >= ALL_KEEP && s.card.cap_mb >= ALL_CAP ? t("rooms.settings.all") : t("rooms.settings.keepsLine", { n: s.card.keep, size: diskSize(s.card.cap_mb) })) : ""}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}

/** This career's own settings: easier Consequences, Real time to your own pace, Rival skill, the
 *  world code */
function ThisCareer({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const id = encodeURIComponent(c.id);
  const level = view.consequences?.level ?? "standard";
  const live = !view.consequences?.dead && !view.consequences?.moved;
  const realtime = view.clock?.pace === "realtime";
  const easier = live ? (level === "hardcore" ? ["standard", "relaxed"] : level === "standard" ? ["relaxed"] : []) : [];
  const ease = async (to: string) => {
    if (!(await ask(t(level === "hardcore" ? "fate.easeHardcoreAsk" : "fate.easeAsk", { level: t(`fate.levels.${to}.name`) }), { ok: t("fate.easeOk", { level: t(`fate.levels.${to}.name`) }), danger: level === "hardcore" }))) return;
    await run(`career:fate:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${id}/consequences`, { level: to }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("fate.eased", { level: t(`fate.levels.${to}.name`) }));
      setView(r);
    }, t("night.saving"));
  };
  const toOwn = async () => {
    if (!(await ask(t("clock.toOwnAsk"), { ok: t("clock.toOwn"), danger: true }))) return;
    await run(`career:pace:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${id}/pace`, { what: "own" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("clock.toOwnDone"));
      setView(r);
    }, t("night.saving"));
  };
  const len = view.length;
  const toNormal = async () => {
    if (!(await ask(t("rooms.settings.toNormalAsk"), { ok: t("rooms.settings.toNormal") }))) return;
    await run(`career:length:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${id}/length`, { length: "normal" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("rooms.settings.toNormalDone"));
      setView(r);
    }, t("night.saving"));
  };
  const rivals = (r: string) =>
    run(`career:rivals:${c.id}`, async () => {
      const v = await postJson<View | Fail>(`/api/career/${id}/league`, { rivals: r }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("rivals.changed", { name: t(`rivals.${r}.name`) }));
    }, t("league.saving"));
  return (
    <section className="rooms-box rooms-this">
      <h2>{t("rooms.settings.thisCareer")}</h2>
      <div className="rooms-this-row">
        <span className="rooms-lab">{t("rooms.settings.levelTitle")}</span>
        <div className="rooms-row">
          <span className={`rooms-bdg ${level}`}>{t(`fate.levels.${level}.name`)}</span>
          {view.consequences?.badgeLost && <span className="rooms-bdg gone">{t("rooms.careers.badges.wasHardcore")}</span>}
          {easier.map((l) => <BusyButton key={l} className="btn" busy={busy(`career:fate:${c.id}`)} label={t("rooms.settings.easeTo", { level: t(`fate.levels.${l}.name`) })} busyLabel={t("night.saving")} onClick={() => void ease(l)} />)}
        </div>
        <p className="rooms-small rooms-dim">{t(`fate.levels.${level}.text`)} {t("rooms.settings.levelNote")}</p>
      </div>
      <div className="rooms-this-row">
        <span className="rooms-lab">{t("rooms.settings.paceTitle")}</span>
        <div className="rooms-row">
          <span className={`rooms-bdg ${realtime ? "realtime" : "own"}`}>{t(`clock.paces.${realtime ? "realtime" : "own"}.name`)}</span>
          {view.clock?.lost && <span className="rooms-bdg gone">{t("rooms.careers.badges.wasRealtime")}</span>}
          {realtime && live && <BusyButton className="btn" busy={busy(`career:pace:${c.id}`)} label={t("rooms.settings.toOwn")} busyLabel={t("night.saving")} onClick={() => void toOwn()} />}
        </div>
        <p className="rooms-small rooms-dim">{realtime ? t("rooms.settings.toOwnNote") : t("rooms.settings.ownNote")} {t(realtime ? "choose.paceRealtime" : "choose.paceOwn")}</p>
      </div>
      {len && (
        <div className="rooms-this-row rooms-length-row">
          <span className="rooms-lab">{t("rooms.settings.lengthTitle")}</span>
          <div className="rooms-row">
            <span className="rooms-bdg own">{t("rooms.settings.startedIn", { year: len.startYear })}</span>
            <span className="rooms-bdg own">{t(`rooms.newc.lengths.${len.length}.season`)}</span>
            {len.wasShort && <span className="rooms-bdg gone">{t("rooms.settings.wasShort", { season: t(`seasons.${len.wasShort.season}`), year: len.wasShort.year })}</span>}
            {len.length === "short" && live && len.toNormal && <BusyButton className="btn" busy={busy(`career:length:${c.id}`)} label={t("rooms.settings.toNormal")} busyLabel={t("night.saving")} onClick={() => void toNormal()} />}
          </div>
          <p className="rooms-small rooms-dim">{len.length === "short" ? t(len.toNormal ? "rooms.settings.lengthNoteShort" : "rooms.settings.lengthNoteWait") : t("rooms.settings.lengthNote")}</p>
        </div>
      )}
      {/* the whole app's notification settings live in Settings › Notifications: a line and a link
          here, and the tray switch on Real time (the same setting) */}
      <div className="rooms-this-row" id="cs-notify">
        <span className="rooms-lab">{t("rooms.settings.notifyTitle")}</span>
        <CareerNotifyLine realtime={realtime && live} />
      </div>
      {c.league && (
        <div className="rooms-this-row">
          <span className="rooms-lab">{t("rooms.settings.rivalsTitle")}</span>
          <div className="rooms-seg" role="radiogroup" aria-label={t("rivals.title")}>
            {["gentle", "normal", "steep"].map((r) => (
              <button key={r} type="button" role="radio" aria-checked={(view.rivals ?? "normal") === r} disabled={busy(`career:rivals:${c.id}`)} onClick={() => (view.rivals ?? "normal") !== r && rivals(r)}>
                {t(`rivals.${r}.name`)}{r === "normal" && <Rec />}
                <small>{t(`choose.rivals.${r}`)}</small>
              </button>
            ))}
          </div>
          <p className="rooms-small rooms-dim">{busy(`career:rivals:${c.id}`) ? <span role="status"><span className="spinner" aria-hidden="true" /> {t("league.saving")}</span> : `${rivalRange(view) ? t("choose.rivalsNow", { league: c.league.name, lo: rivalRange(view)![0], hi: rivalRange(view)![1] }) + " " : ""}${t("choose.rivalsScale")} ${t("rivals.later")}`}</p>
        </div>
      )}
      {live && <MenToWomen view={view} setView={setView} />}
      {view.seed && (
        <div className="rooms-this-row">
          <span className="rooms-lab">{t("rooms.settings.worldCode")}</span>
          <div className="rooms-row">
            <code className="rooms-code">{view.seed}</code>
            <button type="button" className="btn" onClick={() => void navigator.clipboard?.writeText(view.seed!).then(() => toast(t("era.copied")), () => toast(view.seed!))}>{t("rooms.settings.copy")}</button>
          </div>
        </div>
      )}
    </section>
  );
}

/** Men to women from now on (people.rs): only the players made after this follow it (candidates, other
 *  clans, anyone new); your teammates and everyone you've met keep who they are. Saved when the slider is
 *  let go (or 0.7 s after it stops), like the Bots page's */
function MenToWomen({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const key = `career:women:${c.id}`;
  const saved = Math.min(100, Math.max(0, Math.round(c.women ?? 10)));
  const [draft, setDraft] = useState<number | null>(null);
  const value = draft ?? saved;
  const settle = useRef(0);
  useEffect(() => () => clearTimeout(settle.current), []);
  const save = (n: number) => {
    clearTimeout(settle.current);
    if (n === saved) return setDraft(null);
    void run(key, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/league`, { women: n }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      setDraft(null);
      if (failed(r)) return toast(r.error, true);
      setView(r);
    }, t("people.saving"));
  };
  const saving = busy(key);
  /** the slider moved (or an arrow in the box): saved after a quiet moment, or when it's let go */
  const slide = (n: number) => {
    setDraft(n);
    clearTimeout(settle.current);
    settle.current = window.setTimeout(() => save(n), 700);
  };
  return (
    <div className="rooms-this-row">
      <span className="rooms-lab">{t("people.slider")}</span>
      <div className="career-slider rooms-people">
        <span aria-hidden="true">{t("people.men")}</span>
        <input type="range" min={0} max={100} step={5} value={value} aria-label={t("people.slider")} aria-valuetext={t("people.value", { women: value, men: 100 - value })} aria-busy={saving || undefined}
          onChange={(e) => slide(Number(e.target.value))}
          onPointerUp={() => save(value)}
          onKeyUp={(e) => ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"].includes(e.key) && save(value)} />
        <span aria-hidden="true">{t("people.women")}</span>
        {/* (the share of women, as the slider; the line under it says both) */}
        <NumBox value={value} min={0} max={100} step={5} suffix="%" label={t("people.slider")} valueText={t("people.value", { women: value, men: 100 - value })} busy={saving} onChange={(n) => (setDraft(n), save(n))} onStep={slide} />
        <output className="rooms-dim" aria-live="polite">{saving ? <><span className="spinner" aria-hidden="true" /> {t("people.saving")}</> : t("people.value", { women: value, men: 100 - value })}</output>
      </div>
      <p className="rooms-small rooms-dim">{t("people.fromNow")}</p>
    </div>
  );
}

/** The league's own settings (moved here from the League tab): how the other matches are
 *  played, pausing them, and a rival clan from a roster file. Rival skill is in This career. */
function LeagueSettings({ view, setView }: { view: View; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const s = c.league!;
  const id = encodeURIComponent(c.id);
  const setLevel = (level: string) =>
    run(`career:level:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${id}/level`, { level }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("league.levelSaved", { level: t(`league.levels.${level}.name`) }));
    }, t("league.saving"));
  return (
    <section className="rooms-box rooms-league" id="cs-advanced">
      <h2>{t("rooms.settings.leagueTitle")}</h2>
      <div className="rooms-this-row">
        <span className="rooms-lab">{t("league.levelTitle")}</span>
        <p className="rooms-small rooms-dim">{t("league.levelNote")}</p>
        <div className="career-levels rooms-levels" role="radiogroup" aria-label={t("league.levelTitle")}>
          {(view.levels ?? ["quick", "light", "balanced", "full"]).map((l) => (
            <button key={l} type="button" role="radio" aria-checked={s.level === l} className="panel career-level" disabled={busy(`career:level:${c.id}`)} onClick={() => s.level !== l && setLevel(l)}>
              <b>{t(`league.levels.${l}.name`)}{l === "balanced" && <Rec />}</b>
              <span>{t(`league.levels.${l}.text`)}</span>
              <Chip text={t(`choose.sim.${l}`)} />
            </button>
          ))}
        </div>
        <p className="rooms-small rooms-dim">
          {busy(`career:level:${c.id}`) ? <span role="status"><span className="spinner" aria-hidden="true" /> {t("league.saving")}</span> : t("league.levelAlways")}
        </p>
      </div>
      {s.level !== "quick" && (
        <div className="rooms-this-row career-league-pause">
          <span className="rooms-lab">{t("rooms.settings.pauseTitle")}</span>
          <div className="rooms-row">
            <BusyButton
              className="btn"
              busy={busy(`career:league:${c.id}`)}
              label={s.paused ? t("league.resume") : t("league.pause")}
              busyLabel={t("league.saving")}
              onClick={() => run(`career:league:${c.id}`, async () => {
                const v = await postJson<View | Fail>(`/api/career/${id}/league`, { paused: !s.paused }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
                if (failed(v)) return toast(v.error, true);
                setView(v);
                toast(s.paused ? t("league.resumed") : t("league.paused"));
              }, t("league.saving"))}
            />
          </div>
          <p className="rooms-small rooms-dim">{s.paused ? t("league.pausedNote") : t("league.pauseNote")}</p>
        </div>
      )}
      <div className="rooms-this-row">
        <span className="rooms-lab">{t("make.rivalTitle")}</span>
        <p className="rooms-small rooms-dim">{t("make.rivalNote")}</p>
        <div className="rooms-row">
          <FilePick label={t("make.importRival")} accept=".lsroster,.json" disabled={busy(`career:rival:${c.id}`)} onText={(text) => run(`career:rival:${c.id}`, async () => {
            const r = await postJson<View | Fail>(`/api/career/${id}/import`, { as: "rival", text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
            if (failed(r)) return toast(r.error, true);
            setView(r);
            toast(t("make.rivalAdded"));
          }, t("night.saving"))} />
          {busy(`career:rival:${c.id}`) && <span className="rooms-small" role="status"><span className="spinner" aria-hidden="true" /> {t("night.saving")}</span>}
        </div>
      </div>
    </section>
  );
}

/** "Recommended", on the option most people should pick (careerux) */
function Rec() {
  const { t } = useT("career");
  return <em className="rooms-rec-tag">{t("rooms.newc.recommended")}</em>;
}
/** what an option costs in time or computer (careerux) */
function Chip({ text }: { text: string }) {
  return <small className="rooms-time-chip">{text}</small>;
}

/** Your league's other clans, weakest and strongest, in the strength the takeover list shows
 *  (regions.rs clan_card: quick::strength of their five), so Rival skill's numbers match it (C-021) */
function rivalRange(view: View): [number, number] | null {
  const mine = view.world?.regions.find((r) => r.home)?.clans.filter((x) => x.id !== view.career.clan.id && x.strength > 0) ?? [];
  if (!mine.length) return null;
  const s = mine.map((x) => Math.round(x.strength));
  return [Math.min(...s), Math.max(...s)];
}
