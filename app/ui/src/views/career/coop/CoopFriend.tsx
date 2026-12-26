// Co-op Career, the friend's side (v8 mockups 2, 3, 5, 8): the clans you play in, joining one with
// an invite, and a clan's limited view through the host's app (Team, League, Locker room, My player,
// the ready check, tonight's join). With the host's app closed: "host offline", the next night's
// time and your own card as of the last visit. Everything goes to /api/coop/joined* (coop/friend.rs).
import { careerKey } from "../parts";
import { Fragment, useCallback, useEffect, useState } from "react";
import { getJson, postJson, useActions, ON_THIS_COMPUTER } from "../../../api";
import { fmtDate, tr, useT } from "../../../i18n";
import { BusyButton, SexPick, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { useNav } from "../../../store";
import { Portrait } from "../models";
import type { Card, FriendView, Joined, JoinedView } from "./types";
import "./coop.css";
import { NumInput } from "../../../numInput";

type Res = { ok?: boolean; error?: string; [k: string]: unknown };
type HallCoop = { career: string; clan: string; people?: { name: string }[]; settings?: { people: number }; wins?: number; losses?: number; played_in?: boolean; host_name?: string };
const enc = encodeURIComponent;

/** The Careers page's section: clans you play in, Join a friend's clan, the co-op Hall of Fame copies */
export function CoopJoined({ openClan }: { openClan: (id: string) => void }) {
  // (careerux: a link until you want it, unless you already play in a friend's clan)
  const [want, setWant] = useState(false);
  const { t } = useT("coop");
  const [list, setList] = useState<Joined[] | null>(null);
  const [paste, setPaste] = useState("");
  const [peek, setPeek] = useState<{ clan: string; host: string; game: string } | null>(null);
  const [name, setName] = useState("");
  // (careerux: your name in their clan comes from Steam (or the name set in your game) when there is one)
  useEffect(() => {
    if (!ON_THIS_COMPUTER) return;
    getJson<{ name?: string | null }>("/api/control/whoami").then((r) => r?.name && setName((n) => n || String(r.name))).catch(() => undefined);
  }, []);
  const { run, busy } = useActions();
  const toast = useToast();
  const load = useCallback(() => getJson<{ joined: Joined[] }>("/api/coop/joined").then((r) => setList(r?.joined ?? [])).catch(() => setList([])), []);
  useEffect(() => void load(), [load]);
  // a notification's click ("coop:<joined id>", go("career", ...)) opens that clan
  const focus = useNav((st) => st.focus);
  useEffect(() => {
    if (!focus?.startsWith("coop:")) return;
    useNav.getState().clearFocus();
    openClan(focus.slice(5));
  }, [focus, openClan]);
  // the Hall of Fame's Co-op clans tab: this computer's co-op careers and the clans played in as a friend
  const [hall, setHall] = useState<HallCoop[]>([]);
  useEffect(() => void getJson<{ coop?: HallCoop[] }>("/api/career/hall").then((r) => setHall(Array.isArray(r?.coop) ? r.coop : [])).catch(() => {}), []);
  const check = (text: string) => {
    setPaste(text);
    setPeek(null);
    if (!text.trim().startsWith("LSC1.")) return;
    postJson<Res & { clan?: string; host?: string; game?: string }>("/api/coop/joined/accept", { invite: text.trim(), peek: true }).then((r) => !r.error && r.clan && setPeek({ clan: String(r.clan), host: String(r.host ?? ""), game: String(r.game ?? "cstrike") })).catch(() => {});
  };
  const join = () =>
    run("coop:join", async () => {
      const r: Res & { joined?: Joined } = await postJson<Res & { joined?: Joined }>("/api/coop/joined/accept", { invite: paste.trim(), name }).catch(() => ({ ok: false, error: t("unreachable") }));
      if (r.error) return toast(String(r.error), true);
      setPaste("");
      setPeek(null);
      toast(t("join.done", { clan: r.joined?.clan ?? "" }));
      await load();
      if (r.joined) openClan(r.joined.id);
    }, t("join.joining"));
  if (!want && list !== null && list.length === 0) {
    return (
      <p className="coop-join-link">
        <button type="button" className="link" onClick={() => setWant(true)} data-coop-joined>{t("joinLink")}</button>
      </p>
    );
  }
  return (
    <section className="rooms-box coop-box" data-coop-joined>
      <span className="rooms-kicker">{t("joined.kicker")}</span>
      <h3>{t("joined.title")}</h3>
      {list === null ? <p className="rooms-dim"><span className="spinner" aria-hidden="true" /> {t("loading")}</p> : list.length === 0 ? <p className="rooms-dim rooms-small">{t("joined.none")}</p> : (
        <ul className="coop-list">
          {list.map((j) => (
            <li key={j.id}>
              <b>{j.clan}</b> <span className="rooms-dim">{t("joined.hosted", { host: j.host })}{j.cache.next ? ` · ${t("joined.next", { vs: j.cache.next.vs })}` : ""}</span>
              <button type="button" className="btn" onClick={() => openClan(j.id)}>{t("joined.open")}</button>
            </li>
          ))}
        </ul>
      )}
      <div className="coop-join">
        <label className="coop-field">{t("join.paste")}<textarea rows={2} value={paste} placeholder="LSC1.…" onChange={(e) => check(e.target.value)} disabled={!ON_THIS_COMPUTER} /></label>
        {peek && <p className="rooms-small" data-coop-peek>{t("join.peek", { clan: peek.clan, host: peek.host, game: t(`games.${peek.game}`) })}</p>}
        <div className="rooms-row coop-joinrow">
          <label className="coop-field small">{t("join.name")}<input value={name} maxLength={24} placeholder={t("join.nameHint")} onChange={(e) => setName(e.target.value)} /></label>
          <BusyButton className="btn primary" busy={busy("coop:join")} label={t("join.btn")} busyLabel={t("join.joining")} disabled={!peek || !ON_THIS_COMPUTER} onClick={join} />
        </div>
        <p className="rooms-small rooms-dim">{t("join.note")}</p>
      </div>
      {hall.length > 0 && (
        <div className="coop-hall" data-coop-hall>
          <h4>{t("hall.title")}</h4>
          {hall.map((h, i) => (
            <p key={`${h.career}-${i}`} className="rooms-small">
              <b>{h.clan}</b> · {t("hall.people", { count: h.settings?.people ?? h.people?.length ?? 1 })} · {h.people?.map((p) => p.name).join(", ")} · {t("hall.record", { w: h.wins ?? 0, l: h.losses ?? 0 })}{h.played_in ? ` · ${t("hall.playedIn", { host: h.host_name ?? "" })}` : ""}
            </p>
          ))}
        </div>
      )}
    </section>
  );
}

const TABS = ["team", "league", "locker", "scrapbook", "me"] as const;
type FTab = (typeof TABS)[number];

/** One clan you play in, through the host's app */
export function CoopClan({ id, back }: { id: string; back: () => void }) {
  const { t } = useT("coop");
  const [jv, setJv] = useState<JoinedView | null>(null);
  const [tab, setTab] = useState<FTab>("team");
  const { run, busy } = useActions();
  const toast = useToast();
  const ask = useConfirm();
  const load = useCallback(() => getJson<JoinedView>(`/api/coop/joined/${enc(id)}`).then((r) => r && "joined" in r && setJv(r)).catch(() => {}), [id]);
  useEffect(() => {
    load();
    const h = window.setInterval(load, 8000);
    return () => window.clearInterval(h);
  }, [load]);
  const act = (key: string, body: Record<string, unknown>, label: string, done?: (r: Res) => void) =>
    run(`coopf:${id}:${key}`, async () => {
      const r = await postJson<Res>(`/api/coop/joined/${enc(id)}/act`, body).catch(() => ({ ok: false, error: t("unreachable") }));
      if (r.error) return toast(String(r.error), true);
      done?.(r);
      await load();
    }, label);
  const b = (key: string) => busy(`coopf:${id}:${key}`);
  const play = (): Promise<void> =>
    run(`coopf:${id}:play`, async () => {
      const go = (restart: boolean) => postJson<Res & { need_restart_game?: boolean }>(`/api/coop/joined/${enc(id)}/play`, { restart }).catch((): Res & { need_restart_game?: boolean } => ({ ok: false, error: t("unreachable") }));
      let r = await go(false);
      if (r.error) return toast(String(r.error), true);
      // (the game open outside Steam: closed and started again once the person says so, in this
      // same action; a second press would be dropped while this one is still busy)
      if (r.need_restart_game) {
        if (!(await ask(t("play.restartAsk"), { ok: t("play.restart") }))) return;
        r = await go(true);
        if (r.error) return toast(String(r.error), true);
      }
      toast(t("play.joining"));
    }, t("play.joining"));
  const leave = () =>
    run(`coopf:${id}:leave`, async () => {
      if (!(await ask(t("leave.ask", { clan: jv?.joined.clan ?? "" }), { ok: t("leave.btn"), danger: true }))) return;
      const r = await postJson<Res>(`/api/coop/joined/${enc(id)}/leave`, {}).catch(() => ({ ok: false, error: t("unreachable") }));
      if (r.error) return toast(String(r.error), true);
      toast(t("leave.done"));
      back();
    }, t("saving"));

  if (!jv) return <div className="career coop-friend"><p className="rooms-dim"><span className="spinner" aria-hidden="true" /> {t("loading")}</p></div>;
  const j = jv.joined;
  const v = jv.view;
  const header = (
    <header className="coop-fhead">
      <button type="button" className="link back" onClick={back}>{t("back")}</button>
      <div>
        <h1>{j.clan}</h1>
        <p className="rooms-dim">{v ? t("head.when", { host: j.host, season: tr(`career:seasons.${v.career.season || "spring"}`), year: v.career.year, week: v.career.week }) : t("head.hosted", { host: j.host })}</p>
      </div>
      <span className={jv.online && !jv.error ? "coop-pill on" : "coop-pill off"} data-coop-status>{jv.online && !jv.error ? t("head.connected", { host: j.host }) : t("head.offline")}</span>
    </header>
  );
  if (!jv.online || jv.error || !v) {
    const c = jv.cache ?? j.cache;
    return (
      <div className="career coop-friend" data-coop-offline>
        {header}
        <section className="rooms-box coop-box">
          <h3>{jv.error ? t("offline.refused") : t("offline.title", { host: j.host })}</h3>
          {jv.error ? <p>{jv.error}</p> : jv.why && !jv.offline ? <p>{jv.why}</p> : null}
          <p className="rooms-dim rooms-small">{t("offline.asOf", { when: c.as_of ? fmtDate(new Date(c.as_of * 1000), { weekday: "long", hour: "numeric", minute: "2-digit" }) : t("never") })}</p>
          {c.next && <p>{t("offline.next", { vs: c.next.vs, map: c.next.map })}{c.next.at ? ` · ${fmtDate(new Date(c.next.at * 1000), { weekday: "long", hour: "numeric", minute: "2-digit" })}` : ""}</p>}
          {c.card && <PlayerCard p={c.card} />}
          <div className="rooms-row"><BusyButton busy={b("leave")} label={t("leave.btn")} busyLabel={t("saving")} onClick={leave} /></div>
        </section>
      </div>
    );
  }
  return (
    <div className="career coop-friend" data-coop-friend>
      {header}
      {!v.me.made && <MakePlayer v={v} act={act} busy={b} />}
      <ReadyBanner v={v} act={act} busy={b} play={() => play()} playing={b("play")} />
      {v.me.made && v.me.steam === false && (
        <section className="coop-ready-banner" data-coop-nosteam>
          <span>{t("steam.note")}</span>
          <BusyButton className="btn" busy={b("steam")} label={t("steam.send")} busyLabel={t("saving")} disabled={!ON_THIS_COMPUTER} onClick={() => act("steam", { do: "steam" }, t("saving"), () => toast(t("steam.sent")))} />
        </section>
      )}
      <nav className="coop-tabs">
        {TABS.map((x) => <button key={x} type="button" className={tab === x ? "on" : ""} onClick={() => setTab(x)}>{t(`tabs.${x}`)}</button>)}
      </nav>
      {tab === "team" && <TeamView v={v} />}
      {tab === "league" && <LeagueView v={v} />}
      {tab === "locker" && <LockerView v={v} act={act} busy={b} />}
      {tab === "scrapbook" && <Scrapbook id={id} v={v} />}
      {tab === "me" && (
        <>
          {v.me.player && <PlayerCard p={v.me.player} results={v.results} />}
          {v.me.made && <MakePlayer v={v} act={act} busy={b} edit />}
          {v.me.officer && <Officer v={v} act={act} busy={b} />}
          <Stage2Friend v={v} act={act} busy={b} />
          <FriendTalked v={v} act={act} busy={b} />
          <div className="rooms-row"><BusyButton busy={b("leave")} label={t("leave.btn")} busyLabel={t("saving")} onClick={leave} /></div>
        </>
      )}
    </div>
  );
}

type Act = (key: string, body: Record<string, unknown>, label: string, done?: (r: Res) => void) => void;

function ReadyBanner({ v, act, busy, play, playing }: { v: FriendView; act: Act; busy: (k: string) => boolean; play: () => void; playing: boolean }) {
  const { t } = useT("coop");
  const n = v.next;
  if (v.server?.up && v.server.in) {
    return (
      <section className="coop-ready-banner on" data-coop-join>
        <b>{t("ready.serverUp", { vs: n?.vs ?? "" })}{v.server.live ? ` ${t("ov.score", { round: v.server.live.round + 1, max: v.server.live.maxrounds, us: v.server.live.score[0], them: v.server.live.score[1] })}` : ""}</b>
        <BusyButton className="btn primary" busy={playing} label={t("ready.join")} busyLabel={t("play.joining")} disabled={!ON_THIS_COMPUTER} onClick={play} />
      </section>
    );
  }
  if (!v.ready || !n || v.ready.night !== n.id) {
    if (n && v.career.pace === "realtime" && n.at) {
      const mine = v.avail?.[n.id] ?? "";
      return (
        <section className="coop-ready-banner" data-coop-avail>
          <span>{t("avail.ask", { vs: n.vs, when: fmtDate(new Date(n.at * 1000), { weekday: "long", hour: "numeric", minute: "2-digit" }) })}</span>
          <span className="rooms-row">{["yes", "maybe", "no"].map((a) => <BusyButton key={a} className={mine === a ? "btn primary" : "btn"} busy={busy(`avail:${a}`)} label={t(`avail.${a}`)} busyLabel={t("saving")} onClick={() => act(`avail:${a}`, { do: "available", night: n.id, answer: a }, t("saving"))} />)}</span>
        </section>
      );
    }
    return null;
  }
  const ready = v.ready.answers.filter((a) => a.answer === "ready").length;
  return (
    <section className="coop-ready-banner on" data-coop-readycheck>
      <div>
        <b>{t("ready.title", { vs: n.vs, map: n.map })}</b>
        <p className="rooms-small">{n.in_five ? t("ready.inFive", { pos: tr(`coop:pos.${v.me.player?.pos ?? "support"}`) }) : t("ready.bench")} · {t("ready.count", { ready, count: v.ready.answers.length })}</p>
      </div>
      {n.in_five && (
        <span className="rooms-row">
          <BusyButton className={v.ready.mine === "ready" ? "btn primary" : "btn"} busy={busy("ready")} label={t("ready.ready")} busyLabel={t("saving")} onClick={() => act("ready", { do: "ready", night: n.id, answer: "ready" }, t("saving"))} />
          <BusyButton className={v.ready.mine === "cant" ? "btn primary" : "btn"} busy={busy("cant")} label={t("ready.cant")} busyLabel={t("saving")} onClick={() => act("cant", { do: "ready", night: n.id, answer: "cant" }, t("saving"))} />
        </span>
      )}
    </section>
  );
}

function TeamView({ v }: { v: FriendView }) {
  const { t } = useT("coop");
  // (a Coach host watches: the first on the bench plays in the five, as night.rs lineup has it; K-39)
  const coach = v.career.role === "coach";
  const starters = v.roster.filter((p) => !p.bench);
  const onBench = v.roster.filter((p) => p.bench);
  const five = coach ? [...starters, ...onBench.slice(0, 1)] : starters;
  const bench = coach ? onBench.slice(1) : onBench;
  const plate = (p: Card) => (
    <div key={p.id} className={`coop-plate${p.id === v.me.player?.id ? " me" : ""}`} data-plate={p.id}>
      <Portrait id={p.id} name={p.name} game={v.career.game} size={96} />
      <b>{p.name}</b>
      <small>{t(`pos.${p.pos}`)}</small>
      <span className={p.human ? "coop-tag person" : "coop-tag bot"}>{p.human ? t("person") : t("bot")}</span>
      {p.id === v.me.player?.id && <small>{t("thatsYou")}</small>}
    </div>
  );
  return (
    <section className="rooms-box coop-box">
      {coach ? (
        <>
          <div className="coop-plates">{five.map(plate)}</div>
          <div className="coop-plates"><div className="coop-plate host" data-coach-host><Portrait id="you" name={v.host} game={v.career.game} size={96} /><b>{v.host}</b><small>{t("coachHost")}</small><span className="coop-tag person">{t("person")}</span></div></div>
        </>
      ) : (
        <div className="coop-plates"><div className="coop-plate host"><Portrait id="you" name={v.host} game={v.career.game} size={96} /><b>{v.host}</b><small>{t("captain")}</small><span className="coop-tag person">{t("person")}</span></div>{five.map(plate)}</div>
      )}
      {bench.length > 0 && <><h4>{t("benchTitle")}</h4><div className="coop-plates">{bench.map(plate)}</div></>}
      <p className="rooms-small rooms-dim">{t("teamNote", { host: v.host })}</p>
    </section>
  );
}

function LeagueView({ v }: { v: FriendView }) {
  const { t } = useT("coop");
  return (
    <section className="rooms-box coop-box">
      {v.table ? (
        <>
          <h3>{v.table.name}</h3>
          <table className="coop-table">
            <thead><tr><th>#</th><th>{t("league.clan")}</th><th>{t("league.played")}</th><th>{t("league.won")}</th><th>{t("league.lost")}</th><th>{t("league.diff")}</th></tr></thead>
            <tbody>{v.table.rows.map((r, i) => <tr key={r.clan} className={r.ours ? "coop-ours" : ""}><td>{i + 1}</td><td>{r.clan}</td><td>{r.played}</td><td>{r.won}</td><td>{r.lost}</td><td>{r.diff > 0 ? `+${r.diff}` : r.diff}</td></tr>)}</tbody>
          </table>
        </>
      ) : <p className="rooms-dim">{t("league.none")}</p>}
      {v.next && <p>{t("league.next", { vs: v.next.vs, map: v.next.map })}</p>}
      {v.results.length > 0 && <h4>{t("league.results")}</h4>}
      {v.results.map((r) => <p key={r.night} className="rooms-small">{t("league.result", { vs: r.vs, map: r.map, us: r.score[0], them: r.score[1] })}{r.mine ? ` · ${t("league.mine", { k: r.mine.k, d: r.mine.d })}${r.mine.mvp ? ` · ${t("mvp")}` : ""}` : ""}</p>)}
    </section>
  );
}

function LockerView({ v, act, busy }: { v: FriendView; act: Act; busy: (k: string) => boolean }) {
  const { t } = useT("coop");
  const [text, setText] = useState("");
  const nick = (who: string, name: string) => (who === "you" ? `@${v.host}` : v.roster.find((p) => p.id === who)?.human ? `+${name}` : name);
  return (
    <section className="coop-irc" data-coop-locker>
      <div className="coop-irc-lines">
        {v.clan.map((m, i) => {
          // (a person's line is text, never a page: React escapes it)
          const line = tr(careerKey(m.key), m.args as Record<string, string>);
          // (a new season: the lines before it under their season's name, then this season's)
          const from = (x?: { season?: string; year?: number }) => (x?.season ? `${tr(`career:seasons.${x.season}`)} ${x.year}` : `${tr(`career:seasons.${v.career.season.toLowerCase()}`)} ${v.career.year}`);
          const prev = i > 0 ? v.clan[i - 1] : undefined;
          const head = (m.season || prev?.season) && (i === 0 || from(m) !== from(prev)) ? <p className="coop-irc-season" data-season><i>— {from(m)} —</i></p> : null;
          return (
            <Fragment key={m.n}>
              {head}
              <p>{line.startsWith("*") ? <i>{line}</i> : <>&lt;<b>{nick(m.who, m.name)}</b>&gt; {line}</>}</p>
            </Fragment>
          );
        })}
      </div>
      <form className="rooms-row" onSubmit={(e) => (e.preventDefault(), text.trim() && act("say", { do: "say", text }, t("saving"), () => setText("")))}>
        <input className="coop-say" value={text} maxLength={200} placeholder={t("locker.say", { chan: `#${v.career.clan.toLowerCase().replace(/\s+/g, "-")}` })} onChange={(e) => setText(e.target.value)} disabled={!v.me.made} />
        <BusyButton type="submit" busy={busy("say")} label={t("locker.send")} busyLabel={t("saving")} disabled={!text.trim() || !v.me.made} />
      </form>
      {!v.me.made && <p className="rooms-small rooms-dim">{t("locker.makeFirst")}</p>}
      <p className="rooms-small rooms-dim">{t("locker.note", { host: v.host })}</p>
    </section>
  );
}

export function PlayerCard({ p, results }: { p: Card; results?: FriendView["results"] }) {
  const { t } = useT("coop");
  const played = (results ?? []).filter((r) => r.mine);
  const kd = played.reduce((s, r) => [s[0] + (r.mine?.k ?? 0), s[1] + (r.mine?.d ?? 0)], [0, 0]);
  const stats: [string, number, number | undefined][] = p.stats ? [["aim", p.stats.aim, p.drift?.aim], ["reflexes", p.stats.reflexes, undefined], ["nerve", p.stats.nerve, p.drift?.nerve], ["teamwork", p.stats.teamwork, undefined], ["utility", p.stats.utility, undefined], ["aggression", p.stats.aggression, p.drift?.aggression]] : [];
  return (
    <section className="rooms-box coop-box coop-card-me" data-coop-card>
      <span className="rooms-kicker">{t("me.kicker")}</span>
      <h3>{p.name} <span className="coop-tag person">{t("person")}</span></h3>
      <p className="rooms-dim">{t(`pos.${p.pos}`)} · {p.age} · {p.region.toUpperCase()}{p.bio ? ` · ${p.bio}` : ""}</p>
      {played.length > 0 && <p>{t("me.nights", { count: played.length, k: kd[0], d: kd[1] })}</p>}
      {stats.length > 0 && (
        <>
          <div className="k">{t("me.whenBots")}</div>
          {stats.map(([k, val, d]) => (
            <div key={k} className="coop-bar"><span>{tr(`career:lineup.${k}`)}</span><i style={{ width: `${val}%` }} className={d && d > 0 ? "up" : ""} /><b>{val}{d && d > 0 ? " ▲" : d && d < 0 ? " ▼" : ""}</b></div>
          ))}
          <p className="rooms-small rooms-dim">{t("me.drift")}</p>
        </>
      )}
    </section>
  );
}

/** What the bots remember from what you said in #clan (lockermem.rs): yours alone, on the host's
 *  computer; forget one or all of it */
function FriendTalked({ v, act, busy }: { v: FriendView; act: Act; busy: (k: string) => boolean }) {
  const { t } = useT("coop");
  const list = v.me.talked ?? [];
  if (!list.length) return null;
  return (
    <section className="rooms-box coop-box" data-coop-talked>
      <span className="rooms-kicker">{t("talked.kicker")}</span>
      <p className="rooms-small rooms-dim">{t("talked.text")}</p>
      {list.map((m) => (
        <p key={m.id} className="rooms-small coop-talked">
          <b>{m.who}</b>: {m.text}{" "}
          <BusyButton className="link inline" busy={busy(`forget:${m.id}`)} label={t("talked.forgetOne")} busyLabel={t("talked.forgetting")} onClick={() => act(`forget:${m.id}`, { do: "forget", id: m.id }, t("talked.forgetting"))} />
        </p>
      ))}
      <BusyButton busy={busy("forget:all")} label={t("talked.forgetAll")} busyLabel={t("talked.forgetting")} onClick={() => act("forget:all", { do: "forget" }, t("talked.forgetting"))} />
    </section>
  );
}

/** Make a player (once), or change the look and position afterwards */
function MakePlayer({ v, act, busy, edit }: { v: FriendView; act: Act; busy: (k: string) => boolean; edit?: boolean }) {
  const { t } = useT("coop");
  const p = v.me.player;
  const [f, setF] = useState({ name: p?.name ?? v.me.name, country: p?.region ?? "us", age: p?.age ?? 20, pos: p?.pos ?? "entry", gun: p?.gun ?? "ak47", bio: p?.bio ?? "", gender: p?.gender ?? "" });
  const [s, setS] = useState({ aim: 55, reflexes: 52, nerve: 50, teamwork: 52, utility: 51, aggression: 50 });
  const total = s.aim + s.reflexes + s.nerve + s.teamwork + s.utility;
  const left = v.budget.cap - total;
  const set = (k: keyof typeof s, val: number) => setS({ ...s, [k]: Math.max(v.budget.min, Math.min(v.budget.max, val)) });
  if (!edit && v.budget.full) return <section className="rooms-box coop-box"><p>{t("make.full")}</p></section>;
  return (
    <section className="rooms-box coop-box" data-coop-make>
      <span className="rooms-kicker">{edit ? t("make.editKicker") : t("make.kicker")}</span>
      <h3>{edit ? t("make.editTitle") : t("make.title")}</h3>
      <div className="rooms-row coop-wrap">
        <label className="coop-field">{t("make.name")}<input value={f.name} maxLength={24} onChange={(e) => setF({ ...f, name: e.target.value })} /></label>
        <label className="coop-field small">{t("make.country")}<input value={f.country} maxLength={4} onChange={(e) => setF({ ...f, country: e.target.value })} /></label>
        <label className="coop-field small">{t("make.age")}<NumInput min={13} max={60} whole value={f.age} onChange={(age) => setF({ ...f, age })} /></label>
        <label className="coop-field small">{t("make.pos")}<select value={f.pos} onChange={(e) => setF({ ...f, pos: e.target.value })}>{v.budget.positions.map((x) => <option key={x} value={x}>{t(`pos.${x}`)}</option>)}</select></label>
        <label className="coop-field small" data-make="sex">{tr("common:sexPick.label")}<SexPick value={f.gender} onChange={(gender) => setF({ ...f, gender })} /></label>
        <label className="coop-field small">{t("make.gun")}<select value={f.gun} onChange={(e) => setF({ ...f, gun: e.target.value })}>{v.budget.guns.map((x) => <option key={x} value={x}>{x.toUpperCase()}</option>)}</select></label>
      </div>
      <p className="rooms-small rooms-dim coop-sex-help"><b>{tr("common:sexPick.label")}:</b> {tr("common:sexPick.helpCareer")}</p>
      <label className="coop-field">{t("make.bio")}<input value={f.bio} maxLength={240} onChange={(e) => setF({ ...f, bio: e.target.value })} /></label>
      {!edit && (
        <>
          <div className="k">{t("make.points", { left, cap: v.budget.cap })}</div>
          {(["aim", "reflexes", "nerve", "teamwork", "utility"] as const).map((k) => (
            <label key={k} className="coop-slider">{tr(`career:lineup.${k}`)}<input type="range" min={v.budget.min} max={v.budget.max} value={s[k]} aria-label={tr(`career:lineup.${k}`)} onChange={(e) => set(k, Number(e.target.value))} /><b><NumBox value={s[k]} min={v.budget.min} max={v.budget.max} label={tr(`career:lineup.${k}`)} onChange={(n) => set(k, n)} /></b></label>
          ))}
          <label className="coop-slider">{tr("career:lineup.aggression")}<input type="range" min={0} max={100} value={s.aggression} aria-label={tr("career:lineup.aggression")} onChange={(e) => setS({ ...s, aggression: Number(e.target.value) })} /><b><NumBox value={s.aggression} min={0} max={100} label={tr("career:lineup.aggression")} onChange={(n) => setS({ ...s, aggression: n })} /></b></label>
          <p className="rooms-small rooms-dim">{t("make.note")}</p>
        </>
      )}
      <BusyButton className="btn primary" busy={busy("player")} label={edit ? t("make.save") : t("make.btn")} busyLabel={t("saving")} disabled={(!edit && left < 0) || f.name.trim().length < 2} onClick={() => act("player", { do: "player", ...f, stats: s }, t("saving"))} />
    </section>
  );
}

function Stage2Friend({ v, act, busy }: { v: FriendView; act: Act; busy: (k: string) => boolean }) {
  const { t } = useT("coop");
  const [kind, setKind] = useState("other");
  const [text, setText] = useState("");
  const [off, setOff] = useState({ kind: "aim", minutes: 30, a: 0, b: 0 });
  return (
    <section className="rooms-box coop-box" data-coop-stage2f>
      <span className="rooms-kicker">{t("s2f.kicker")}</span>
      {v.votes.map((x) => (
        <div key={x.id} className="coop-vote" data-vote={x.id}>
          <b>{x.about}</b> {x.binding && x.kind === "plan" && <span className="coop-tag">{t("s2f.binding")}</span>}
          {x.picked == null ? (
            <span className="rooms-row">{x.options.map((o, i) => <BusyButton key={o} className={x.mine === i ? "btn primary" : "btn"} busy={busy(`vote:${x.id}:${i}`)} label={`${o} (${x.count[i] ?? 0})`} busyLabel={t("saving")} onClick={() => act(`vote:${x.id}:${i}`, { do: "vote", vote: x.id, pick: i }, t("saving"))} />)}</span>
          ) : <span className="rooms-dim"> {t("s2.picked", { option: x.options[x.picked] })}</span>}
          {x.bots.length > 0 && <p className="rooms-small rooms-dim">{x.bots.map((bt) => `${bt.name}: ${x.options[bt.pick]}`).join(" · ")}</p>}
        </div>
      ))}
      <h4>{t("s2f.suggest")}</h4>
      <div className="rooms-row">
        <select value={kind} onChange={(e) => setKind(e.target.value)}>{["sign", "rest", "scrim", "other"].map((k) => <option key={k} value={k}>{t(`s2.kind.${k}`)}</option>)}</select>
        <input className="coop-say" value={text} maxLength={160} placeholder={t("s2f.suggestHint")} onChange={(e) => setText(e.target.value)} />
        <BusyButton busy={busy("suggest")} label={t("s2f.send")} busyLabel={t("saving")} disabled={!text.trim()} onClick={() => act("suggest", { do: "suggest", kind, text }, t("saving"), () => setText(""))} />
      </div>
      {v.suggestions.map((x) => <p key={x.id} className="rooms-small">{x.text} · {x.taken == null ? t("s2f.waiting") : x.taken ? t("s2.taken") : t("s2.notTaken")}{x.why ? `: ${x.why}` : ""}</p>)}
      <h4>{t("s2f.offnight", { left: v.offnights.left })}</h4>
      <div className="rooms-row coop-wrap">
        <select value={off.kind} onChange={(e) => setOff({ ...off, kind: e.target.value })}><option value="aim">{t("s2f.aim")}</option><option value="pickup">{t("s2f.pickup")}</option></select>
        <label className="coop-field small">{t("s2f.minutes")}<NumInput min={10} max={600} whole value={off.minutes} onChange={(minutes) => setOff({ ...off, minutes })} /></label>
        <label className="coop-field small">{off.kind === "aim" ? t("s2f.hits") : t("s2f.kills")}<NumInput min={0} whole value={off.a} onChange={(a) => setOff({ ...off, a })} /></label>
        {off.kind === "pickup" && <label className="coop-field small">{t("s2f.deaths")}<NumInput min={0} whole value={off.b} onChange={(b) => setOff({ ...off, b })} /></label>}
        <BusyButton busy={busy("off")} label={t("s2f.sendOff")} busyLabel={t("saving")} disabled={v.offnights.left <= 0 || off.minutes < 10} onClick={() => act("off", { do: "offnight", kind: off.kind, minutes: off.minutes, numbers: off.kind === "aim" ? [off.a] : [off.a, off.b] }, t("saving"))} />
      </div>
    </section>
  );
}

/** Stage 2: an officer may start the ready check and swap two of the clan while the captain is away */
function Officer({ v, act, busy }: { v: FriendView; act: Act; busy: (k: string) => boolean }) {
  const { t } = useT("coop");
  const [a, setA] = useState("");
  const [b, setB] = useState("");
  const five = v.roster.filter((p) => !p.bench);
  const bench = v.roster.filter((p) => p.bench);
  return (
    <section className="rooms-box coop-box" data-coop-officer>
      <span className="rooms-kicker">{t("officer.kicker")}</span>
      <p className="rooms-small rooms-dim">{t("officer.sub", { host: v.host })}</p>
      {v.next && !v.ready && <BusyButton className="btn" busy={busy("oready")} label={t("tonight.startReady")} busyLabel={t("saving")} onClick={() => act("oready", { do: "officer", "do2": "ready-start", night: v.next!.id }, t("saving"))} />}
      <div className="rooms-row coop-wrap">
        <select value={a} onChange={(e) => setA(e.target.value)} aria-label={t("officer.in5")}><option value="">{t("officer.in5")}</option>{five.map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}</select>
        <select value={b} onChange={(e) => setB(e.target.value)} aria-label={t("officer.other")}><option value="">{t("officer.other")}</option>{[...five, ...bench].filter((p) => p.id !== a).map((p) => <option key={p.id} value={p.id}>{p.name}</option>)}</select>
        <BusyButton busy={busy("oswap")} label={t("officer.swap")} busyLabel={t("saving")} disabled={!a || !b} onClick={() => act("oswap", { do: "officer", "do2": "lineup", a, b }, t("saving"))} />
      </div>
    </section>
  );
}

/** The co-op nights' scrapbook: the card the host's app drew from the final scoreboard, kept here once
 *  fetched, and this friend's own numbers from that night */
function Scrapbook({ id, v }: { id: string; v: FriendView }) {
  const { t } = useT("coop");
  const items = v.scrapbook ?? [];
  if (!items.length) return <section className="rooms-box coop-box" data-coop-scrapbook><p className="rooms-dim">{t("scrap.none")}</p></section>;
  return (
    <section className="rooms-box coop-box" data-coop-scrapbook>
      <div className="coop-scraps">
        {items.map((s) => (
          <figure key={s.night} className="coop-scrap" data-scrap={s.night}>
            <img src={`/api/coop/joined/${enc(id)}/card/${enc(s.night)}`} alt={t("scrap.alt", { vs: s.vs, map: s.map })} loading="lazy" />
            <figcaption>
              <b>{t("league.result", { vs: s.vs, map: s.map, us: s.score[0], them: s.score[1] })}</b>
              {s.mine && <span>{t("scrap.mine", { k: s.mine.k, d: s.mine.d, adr: s.mine.adr, rating: s.mine.rating.toFixed(2) })}{s.mine.mvp ? ` · ${t("mvp")}` : ""}</span>}
            </figcaption>
          </figure>
        ))}
      </div>
    </section>
  );
}
