// "What bots remember" (2.0, BEYOND-CAREER.md section 2, step A2): per bot, what it remembers about
// you in plain words (grouped by kind), the nickname it gave you and how it feels about you; forget
// one memory, "forget me" for one bot, clear all; memory on or off for your game and for each of
// your hosted servers (whose bots remember their players by Steam ID: a server's own clear).
// Everything here stays on this computer.
import { useMemo, useState } from "react";
import { useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { useNav } from "../../store";
import { BusyButton, LoadError, SectionHead, Switch, useConfirm, useToast } from "../../ui";
import { GROUPS, shortMap, useBotMemory, useMemoryPost, type BotMemory as Bot, type Moment, type Numbers, type ServerMemory } from "./api";
import "./botmemory.css";
import { MemorySwitch } from "./MemorySwitch";

const DAY = 86400;
const now = () => Math.floor(Date.now() / 1000);

function feelingWord(f: number): string {
  return f >= 30 ? "loves" : f >= 10 ? "likes" : f > -10 ? "neutral" : f > -30 ? "dislikes" : "hates";
}

function NumbersLine({ bot, n }: { bot: string; n: Numbers }) {
  const { t } = useT("botmemory");
  const bits = [
    t(`feeling.${feelingWord(n.feeling)}`, { bot }),
    n.days ? t("numbers.days", { count: n.days }) : t("numbers.noDays"),
    // (no "killed you 0 times")
    ...(n.killed_you ? [t("numbers.killedYou", { count: n.killed_you })] : []),
    ...(n.you_killed ? [t("numbers.youKilled", { count: n.you_killed })] : []),
  ];
  return (
    <p className="bm-numbers">
      {bits.join(" · ")}
      {n.last_seen > 0 && <span className="muted"> · {t("numbers.lastSeen", { date: fmtDate(n.last_seen * 1000, { month: "short", day: "numeric" }) })}</span>}
    </p>
  );
}

function when(first: number): string {
  return fmtDate(first * 1000, { month: "short", day: "numeric" });
}

function MomentRow({ bot, m }: { bot: string; m: Moment }) {
  const { t } = useT("botmemory");
  const ask = useConfirm();
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const key = `botmemory:forget:${bot}:${m.kind}:${m.first}`;
  const text = t(`moment.${m.kind}`, { bot, map: shortMap(m.map), n: Math.max(m.detail, 2) });
  const fades = Math.max(1, Math.ceil((m.until - now()) / DAY));
  const forget = async () => {
    if (!(await ask(t("forget.ask", { bot, what: text }), { ok: t("forget.ok"), danger: true }))) return;
    await run(key, async () => {
      const r = await post("forget", { bot, kind: m.kind, first: m.first });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t("forget.done", { bot }));
    }, t("forget.busy"));
  };
  return (
    <li className={`bm-moment ${m.good ? "good" : "bad"}`}>
      <span className="bm-dot" aria-hidden="true" />
      <div className="bm-moment-text">
        <span>{text}</span>
        <span className="muted bm-small">
          {t("moment.when", { date: when(m.first) })}
          {m.last > m.first + 60 && ` · ${t("moment.again")}`}
          {" · "}
          {t(m.good ? "moment.fadesGood" : "moment.fadesBad", { count: fades })}
        </span>
      </div>
      <BusyButton className="btn small" busy={busy(key)} label={t("forget.button")} busyLabel={t("forget.busy")} onClick={forget} title={t("forget.title")} />
    </li>
  );
}

function BotCard({ b }: { b: Bot }) {
  const { t } = useT("botmemory");
  const ask = useConfirm();
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const key = `botmemory:clear:${b.bot}`;
  const forgetMe = async () => {
    if (!(await ask(t("forgetMe.ask", { bot: b.bot }), { ok: t("forgetMe.ok"), danger: true }))) return;
    await run(key, async () => {
      const r = await post("clear", { bot: b.bot });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t("forgetMe.done", { bot: b.bot }));
    }, t("forgetMe.busy"));
  };
  const groups = GROUPS.map((g) => ({ ...g, list: b.moments.filter((m) => g.kinds.includes(m.kind)).sort((x, y) => y.last - x.last) })).filter((g) => g.list.length);
  return (
    <li className="panel bm-card" aria-label={b.bot}>
      <div className="bm-card-top">
        <h3>{b.bot}</h3>
        {b.nickname && <span className="bm-nick" title={t("nickInfo")}>{t("nick", { nick: b.nickname })}</span>}
      </div>
      {b.numbers && <NumbersLine bot={b.bot} n={b.numbers} />}
      {groups.length ? (
        groups.map((g) => (
          <div key={g.id} className="bm-group">
            <h4>{t(`group.${g.id}`)}</h4>
            <ul className="bm-moments">{g.list.map((m) => <MomentRow key={`${m.kind}:${m.first}`} bot={b.bot} m={m} />)}</ul>
          </div>
        ))
      ) : (
        <p className="muted bm-small bm-none">{t("noMoments")}</p>
      )}
      <div className="bm-card-foot">
        <BusyButton className="btn danger small" busy={busy(key)} label={t("forgetMe.button")} busyLabel={t("forgetMe.busy")} onClick={forgetMe} />
        <span className="muted bm-small">{t("forgetMe.note", { bot: b.bot })}</span>
      </div>
    </li>
  );
}

/** One hosted server: its own switch, and its own clear (every player's memories there) */
function ServerRow({ s }: { s: ServerMemory }) {
  const { t } = useT("botmemory");
  const ask = useConfirm();
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const sk = `botmemory:switch:${s.id}`;
  const ck = `botmemory:clear-server:${s.id}`;
  const flip = (v: boolean) =>
    run(sk, async () => {
      const r = await post("switch", { on: v, server: s.id });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t(r.how === "live" ? "servers.changedLive" : "servers.changedNext", { name: s.name }));
    }, t("saving"));
  const clear = async () => {
    if (!(await ask(t("servers.clearAsk", { name: s.name }), { ok: t("servers.clearOk"), danger: true }))) return;
    await run(ck, async () => {
      const r = await post("clear", { server: s.id });
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t("servers.cleared", { name: s.name }));
    }, t("clearing"));
  };
  return (
    <li className="bm-server">
      <div className="bm-server-name">
        <b>{s.name}</b>
        <span className="muted bm-small">
          {s.on === false ? t("servers.off") : t("servers.on")}
          {busy(sk) && (
            <>
              {" · "}
              <span className="spinner" aria-hidden="true" />
              {t("saving")}
            </>
          )}
        </span>
      </div>
      <Switch on={s.on !== false} label={t("servers.switchLabel", { name: s.name })} disabled={busy(sk)} onChange={flip} />
      <BusyButton className="btn small" busy={busy(ck)} label={t("servers.clear")} busyLabel={t("clearing")} onClick={clear} title={t("servers.clearTitle")} />
    </li>
  );
}

export default function BotMemoryPage() {
  const { t } = useT("botmemory");
  const q = useBotMemory();
  const ask = useConfirm();
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const [find, setFind] = useState("");
  const v = q.data;
  const bots = useMemo(() => {
    const list = [...(v?.bots ?? [])];
    // the ones with the most to say first, then by name
    list.sort((a, b) => b.moments.length - a.moments.length || (b.numbers?.days ?? 0) - (a.numbers?.days ?? 0) || a.bot.localeCompare(b.bot));
    const w = find.trim().toLowerCase();
    return w ? list.filter((b) => b.bot.toLowerCase().includes(w) || b.nickname.toLowerCase().includes(w)) : list;
  }, [v, find]);
  const clearAll = async () => {
    if (!(await ask(t("clearAll.ask"), { ok: t("clearAll.ok"), danger: true }))) return;
    await run("botmemory:clear:all", async () => {
      const r = await post("clear", {});
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t("clearAll.done"));
    }, t("clearing"));
  };
  if (q.isError) return <LoadError title={t("title")} text={t("unreachable")} onRetry={() => q.refetch()} />;
  if (!v) {
    return (
      <div className="stack bm-page">
        <SectionHead title={t("title")} note={t("note")} />
        <p className="muted"><span className="spinner" aria-hidden="true" />{t("loading")}</p>
      </div>
    );
  }
  const total = v.bots.length;
  return (
    <div className="stack bm-page">
      <SectionHead title={t("title")} note={t("note")} />
      <section className="panel settings-list bm-settings" aria-label={t("switch.title")}>
        <MemorySwitch on={v.on} game={v.game} />
        {!v.game && <p className="muted bm-nogame">{t("noGame")}</p>}
      </section>

      <section className="bm-bots" aria-label={t("botsTitle")}>
        <div className="bm-bots-head">
          <div>
            <h2>{t("botsTitle")}</h2>
            <p className="muted bm-small">{total ? t("botsNote", { count: total }) : ""}</p>
          </div>
          {total > 6 && <input type="search" className="search bm-find" placeholder={t("find")} aria-label={t("find")} value={find} onChange={(e) => setFind(e.target.value)} />}
        </div>
        {total === 0 ? (
          <div className="panel bm-empty">
            <p>{t("empty")}</p>
            <p className="muted bm-small">{t("emptyHow")}</p>
          </div>
        ) : bots.length === 0 ? (
          <p className="muted">{t("noMatch", { q: find.trim() })}</p>
        ) : (
          <ul className="bm-cards">{bots.map((b) => <BotCard key={b.bot} b={b} />)}</ul>
        )}
      </section>

      {v.servers.length > 0 && (
        <section className="panel bm-servers-box" aria-label={t("servers.title")}>
          <h2>{t("servers.title")}</h2>
          <p className="muted bm-small">{t("servers.note")}</p>
          <ul className="bm-servers">{v.servers.map((s) => <ServerRow key={s.id} s={s} />)}</ul>
        </section>
      )}

      <section className="panel bm-danger">
        <div>
          <b>{t("clearAll.title")}</b>
          <p className="muted bm-small">{t("clearAll.note")}</p>
        </div>
        <BusyButton className="btn danger" busy={busy("botmemory:clear:all")} disabled={!v.game || total === 0} label={t("clearAll.button")} busyLabel={t("clearing")} onClick={clearAll} />
      </section>
      <p className="muted bm-small bm-foot">
        {t("careerNote")}{" "}
        <button type="button" className="link" onClick={() => useNav.getState().go("career")}>{t("careerLink")}</button>
      </p>
    </div>
  );
}
