// Career (2.0.0): run a CS clan; its nights are real matches you play in the game
// (app/src-tauri/src/career). Three views: This week (the nights and tonight's five), the
// Locker room (the clan's IRC, events you answer, what people remember) and the last result.
import { useCallback, useEffect, useRef, useState } from "react";
import { getJson, isAbort, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { gameLanguage, tr, useT } from "../../i18n";
import { Menu } from "../../menu";
import { useGameState } from "../../queries";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, useConfirm, useToast } from "../../ui";
import { CHOICES, failed, rating, STATS, type Career as CareerData, type Fail, type Line, type Live, type Message, type Night, type Outcome, type Player, type Summary, type View } from "./types";
import "./career.css";

type Tab = "week" | "locker" | "result";
const TABS: Tab[] = ["week", "locker", "result"];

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
  useEffect(() => {
    if (!id) return;
    keep("ls.career", id);
    setView(null);
    void loadOne();
  }, [id, loadOne]);
  // a night being played: its score and its result come in by themselves
  const playing = !!view?.career.nights.some((n) => n.state === "playing");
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

  const start = () =>
    run("career:new", async () => {
      const r = await postJson<View | { ok: false; error: string }>("/api/career/new").catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      toast(t("first.started"));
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
  if (!list.length) return <FirstTime start={start} busy={busy("career:new")} />;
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
  return (
    <div className="career">
      <Header c={c} list={list} pick={setId} start={start} onDeleted={() => { setView(null); setId(""); void loadList(); }} />
      <div className="chips career-tabs" role="tablist" aria-label={t("tabs.label")}>
        {TABS.map((id) => (
          <button key={id} type="button" role="tab" className="chip" aria-selected={tab === id} onClick={() => setTab(id)}>
            {t(`tabs.${id}`)}
            {id === "locker" && waiting > 0 && <span className="count" aria-label={t("night.waitingAnswers", { count: waiting })}>{waiting}</span>}
          </button>
        ))}
      </div>
      {tab === "week" && <Week view={view} setView={setView} openTab={setTab} />}
      {tab === "locker" && <Locker c={c} setView={setView} />}
      {tab === "result" && <Result c={c} openTab={setTab} />}
    </div>
  );
}

function FirstTime({ start, busy }: { start: () => void; busy: boolean }) {
  const { t } = useT("career");
  return (
    <div className="career career-first">
      <div className="career-first-hero">
        <h1>{t("first.title")}</h1>
        <p className="career-sub">{t("subtitle")}</p>
        <p>{t("first.text")}</p>
        <p>{t("first.clan")}</p>
        <p>{t("first.nights")}</p>
        <BusyButton className="btn primary career-big" busy={busy} label={t("first.start")} busyLabel={t("first.starting")} onClick={start} />
      </div>
    </div>
  );
}

function Crest({ tag }: { tag: string }) {
  return <span className="career-crest" aria-hidden="true">{tag}</span>;
}

function Header({ c, list, pick, start, onDeleted }: { c: CareerData; list: Summary[]; pick: (id: string) => void; start: () => void; onDeleted: () => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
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
      <Crest tag={c.clan.tag} />
      <div className="career-head-name">
        <h1>{c.clan.name}</h1>
        <p className="career-sub">{t("header.when", { year: c.year, week: c.week })}</p>
      </div>
      <div className="career-fund">
        <span>{t("header.fund")}<Info text={t("header.fundInfo")} /></span>
        <b>${c.fund}</b>
      </div>
      <Menu
        label={t("header.switch")}
        ariaLabel={t("header.switch")}
        className="btn"
        groups={[
          { items: list.map((s) => ({ label: `${s.clan}: ${t("header.when", { year: s.year, week: s.week })}`, pressed: s.id === c.id, on: () => pick(s.id) })) },
          { items: [
            { label: t("header.newCareer"), on: start, busy: busy("career:new"), busyLabel: t("first.starting") },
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
  return (
    <div className="stack">
      <section>
        <SectionHead title={t("tabs.week")} />
        <div className="career-nights">
          {c.nights.map((n) => (
            <NightCard key={n.id} c={c} n={n} isNext={n === next} live={n.state === "playing" ? view.live : null} waiting={view.waiting} setView={setView} openTab={openTab} />
          ))}
        </div>
        {!next && <p className="muted career-done">{t("night.allDone")}</p>}
      </section>
      {view.next && next && <Lineup c={c} home={view.next.home} away={view.next.away} vs={next.vs} youPos={view.you_pos} />}
    </div>
  );
}

function rulesLine(n: Night) {
  return n.playall ? tr("career:night.rulesScrim", { rounds: n.maxrounds }) : tr("career:night.rulesMatch", { rounds: n.maxrounds, win: n.maxrounds / 2 + 1 });
}

function NightCard({ c, n, isNext, live, waiting, setView, openTab }: { c: CareerData; n: Night; isNext: boolean; live: Live | null; waiting: number; setView: (v: View) => void; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const { state } = useGameState();
  const gameOpen = !!state && (state.online || !!state.game_open);
  const vs = c.others.find((o) => o.id === n.vs);
  const key = `career:play:${c.id}`;
  const play = () =>
    run(key, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/play`, { night: n.id, lang: gameLanguage() }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("night.started"));
    }, t("night.starting"));
  const r = n.result;
  const score = r ? { us: r.score[0], them: r.score[1] } : null;
  const outcome = score ? (score.us > score.them ? "won" : score.us < score.them ? "lost" : "tied") : null;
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
      {n.state === "done" && score && outcome && (
        <>
          <p className={`career-score ${outcome}`}>{t(`night.${outcome}`, score)}</p>
          <button className="btn" onClick={() => openTab("result")}>{t("night.seeResult")}</button>
        </>
      )}
      {n.state === "playing" && (
        <div className="career-playing" aria-live="polite">
          <p className="career-live-tag">{t("night.playing")}</p>
          {live && live.phase === "live" ? <p className="career-live-score">{t("night.liveScore", { round: live.round + 1, max: live.maxrounds, us: live.score[0], them: live.score[1] })}</p> : live ? <p>{t("night.liveWarmup")}</p> : null}
          {gameOpen ? (
            <p className="muted">{t("night.playInGame")}</p>
          ) : (
            <>
              <p className="career-warn">{t("night.noResult")}</p>
              <BusyButton className="btn primary" busy={busy(key)} label={t("night.playAgain")} busyLabel={t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={play} />
            </>
          )}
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
              <p className="muted">{t("night.playNote")}</p>
              <BusyButton className="btn primary career-big" busy={busy(key)} label={t("night.playIt")} busyLabel={t("night.starting")} disabled={!ON_THIS_COMPUTER} onClick={play} />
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

/** A player and their numbers; `infos`: what each number does (on the first card of a row only) */
function PlayerCard({ p, you, pos = "anchor", infos }: { p?: Player; you?: boolean; pos?: string; infos?: boolean }) {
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
        <h4>{p.name}</h4>
        <span className="career-pos">{t(`lineup.pos.${p.pos}`)}<Info text={t(`lineup.posInfo.${p.pos}`)} /></span>
      </div>
      <p className="muted career-player-who">{t("lineup.age", { age: p.age, region: t(`regions.${p.region}`) })}</p>
      {STATS.map((s) => <Bar key={s} label={t(`lineup.${s}`)} value={p.stats[s]} info={infos ? t(`lineup.statInfo.${s}`) : undefined} />)}
      {p.clan !== "ns" && p.clan !== "sr" && (
        <p className="career-player-feel">
          <span>{t("lineup.feel")}</span> <Mood feel={p.feel} />
        </p>
      )}
    </div>
  );
}

function Lineup({ c, home, away, vs, youPos }: { c: CareerData; home: string[]; away: string[]; vs: string; youPos: string }) {
  const { t } = useT("career");
  const by = (id: string) => c.players.find((p) => p.id === id);
  const bench = c.players.filter((p) => p.clan === c.clan.id && p.bench);
  const theirs = c.others.find((o) => o.id === vs);
  return (
    <>
      <section>
        <SectionHead title={t("lineup.title")} />
        <div className="career-players">
          <PlayerCard you pos={youPos} />
          {home.map((id, i) => <PlayerCard key={id} p={by(id)} infos={i === 0} />)}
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

function Locker({ c, setView }: { c: CareerData; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const clanChan = `#${slug(c.clan.name)}`;
  const pending = c.events.map((e, i) => ({ e, i })).filter(({ e }) => e.answer === null);
  // channels: the clan's, the scrim finder, then private messages
  const dms = [...new Set(c.messages.map((m) => m.chan).filter((ch) => !ch.startsWith("#")))];
  const chans = ["#clan", "#find-a-scrim", ...dms];
  const [chan, setChan] = useState(() => pending[0]?.e.chan ?? "#clan");
  const [who, setWho] = useState<string | null>(null);
  useEffect(() => {
    if (!chans.includes(chan)) setChan("#clan");
  }, [chans.join(",")]);
  const label = (ch: string) => (ch === "#clan" ? clanChan : ch.startsWith("#") ? ch : c.players.find((p) => p.id === ch)?.name ?? ch);
  const lines = c.messages.filter((m) => m.chan === chan);
  const here = pending.find(({ e }) => e.chan === chan);
  const people = c.players.filter((p) => p.clan === c.clan.id);
  const shown = c.players.find((p) => p.id === (who ?? here?.e.who ?? (chan.startsWith("#") ? people[0]?.id : chan)));
  const answer = (index: number, choice: number) =>
    run(`career:answer:${c.id}`, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/answer`, { event: index, choice }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      // on to the next one waiting, if this channel has none left
      const left = r.career.events.map((e, i) => ({ e, i })).filter(({ e }) => e.answer === null);
      if (!left.some(({ e }) => e.chan === chan) && left[0]) setChan(left[0].e.chan);
    }, t("locker.sending"));
  const sending = busy(`career:answer:${c.id}`);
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
              {pending.some(({ e }) => e.chan === ch) && <span className="career-irc-bang" aria-hidden="true">!</span>}
            </button>
          </div>
        ))}
      </nav>
      <div className="career-irc-main">
        <div className="career-irc-topic">{label(chan)}</div>
        <div className="career-irc-log" ref={log} role="log" aria-label={label(chan)}>
          {lines.length === 0 && <p className="muted">{t("locker.empty")}</p>}
          {lines.map((m) => <LogLine key={m.n} m={m} c={c} chan={label(chan)} pick={setWho} />)}
        </div>
        {here && (
          <div className="career-irc-answer" aria-busy={sending || undefined}>
            <p>{t("locker.waiting", { name: c.players.find((p) => p.id === here.e.who)?.name ?? here.e.who })}</p>
            {Array.from({ length: CHOICES[here.e.id] ?? 0 }, (_, k) => (
              <button key={k} type="button" className="career-irc-choice" disabled={sending} onClick={() => answer(here.i, k)}>
                <span className="career-irc-n" aria-hidden="true">{sending ? <span className="spinner" /> : k + 1}</span>
                {sending ? t("locker.sending") : t(`events.${here.e.id}.choices.${k}.label`, here.e.args as Record<string, string>)}
              </button>
            ))}
          </div>
        )}
      </div>
      <aside className="career-irc-side">
        <div className="career-irc-nicks">
          {people.map((p) => (
            <button key={p.id} type="button" className="career-irc-nick" aria-pressed={shown?.id === p.id} onClick={() => setWho(p.id)}>{p.name}</button>
          ))}
        </div>
        {shown ? <Person p={shown} /> : <p className="muted">{t("locker.pick")}</p>}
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
  const text = t(m.key, { ...(m.args as Record<string, string>), chan: chan.replace(/^#/, "") });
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

function Person({ p }: { p: Player }) {
  const { t } = useT("career");
  const memories = [...p.memories].reverse();
  return (
    <div className="career-person">
      <h3>{p.name}</h3>
      <p className="career-pos">{t(`lineup.pos.${p.pos}`)}</p>
      <p className="muted">{t(`bios.${p.id}`)}</p>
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
    </div>
  );
}

// ---- Result -----------------------------------------------------------------------------

function Result({ c, openTab }: { c: CareerData; openTab: (t: Tab) => void }) {
  const { t } = useT("career");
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
  const changed = c.players.flatMap((p) => p.memories.filter((m) => m.night === n.id).map((m) => ({ p, m })));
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
          <p>{t("result.line", { kind: t(`night.${n.kind}`), clan: vs?.name ?? n.vs, map: r.map, rounds: r.rounds })}</p>
          <div className="row">
            <button className="btn primary" onClick={() => openTab("locker")}>{t("result.toLocker")}</button>
            <button className="btn" onClick={() => openTab("week")}>{t("result.back")}</button>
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
      <Rounds r={r} half={n.maxrounds / 2} us={c.clan.name} them={vs?.name ?? n.vs} />
      <section>
        <SectionHead title={t("result.board")} />
        <div className="career-boards">
          <Board title={c.clan.name} lines={r.teams[0]} nameOf={nameOf} />
          <Board title={vs?.name ?? n.vs} lines={r.teams[1]} nameOf={nameOf} />
        </div>
      </section>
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

function Rounds({ r, half, us, them }: { r: Outcome; half: number; us: string; them: string }) {
  const { t } = useT("career");
  return (
    <section>
      <SectionHead title={t("result.rounds")} />
      <ol className="career-rounds">
        {r.log.map((x, i) => {
          const who = x.w === 0 ? us : x.w === 1 ? them : "-";
          const title = t("result.roundTitle", { n: i + 1, who, side: x.side || "-", why: t(`result.why.${x.why}`) }) + (x.clutch ? `. ${t("result.roundClutch", { name: x.clutch, vs: x.vs })}` : "");
          return (
            <li key={i} className={`career-round ${x.w === 0 ? "us" : x.w === 1 ? "them" : "draw"}${x.clutch ? " clutch" : ""}${i === half ? " second-half" : ""}`} title={title} aria-label={title}>
              <span aria-hidden="true">{x.why === "bomb" ? "B" : x.why === "defuse" ? "D" : x.why === "time" ? "T" : ""}</span>
            </li>
          );
        })}
      </ol>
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

