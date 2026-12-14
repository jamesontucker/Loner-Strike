// One bot's memories of you (botmemory.rs): its moments in plain words, grouped by kind, each with
// Forget, its numbers, and "Forget me" for that bot. Used by Bots › Memory (a row opened) and by Bot
// people (a bot friend, a regular's name), so a bot's memories read the same everywhere.
import { useState } from "react";
import { useActions } from "../../api";
import { fmtDate, useT } from "../../i18n";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { GROUPS, shortMap, useBotMemory, useMemoryPost, type BotMemory as Bot, type Moment, type Numbers } from "./api";
import "./botmemory.css";

const DAY = 86400;
const now = () => Math.floor(Date.now() / 1000);

export function feelingWord(f: number): string {
  return f >= 30 ? "loves" : f >= 10 ? "likes" : f > -10 ? "neutral" : f > -30 ? "dislikes" : "hates";
}

/** When it last played with you (the newest of its last day together and its newest moment), unix s */
export const lastPlayed = (b: Bot) => Math.max(b.numbers?.last_seen ?? 0, ...b.moments.map((m) => m.last));

export const shortDate = (at: number) => (at ? fmtDate(at * 1000, { month: "short", day: "numeric" }) : "");

function NumbersLine({ bot, n }: { bot: string; n: Numbers }) {
  const { t } = useT("botmemory");
  const bits = [
    t(`feeling.${feelingWord(n.feeling)}`, { bot }),
    n.days ? t("numbers.days", { count: n.days }) : t("numbers.noDays"),
    // (no "killed you 0 times")
    ...(n.killed_you ? [t("numbers.killedYou", { count: n.killed_you })] : []),
    ...(n.you_killed ? [t("numbers.youKilled", { count: n.you_killed })] : []),
  ];
  return <p className="bm-numbers">{bits.join(" · ")}</p>;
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
          {t("moment.when", { date: shortDate(m.first) })}
          {m.last > m.first + 60 && ` · ${t("moment.again")}`}
          {" · "}
          {t(m.good ? "moment.fadesGood" : "moment.fadesBad", { count: fades })}
        </span>
      </div>
      <BusyButton className="btn small" busy={busy(key)} label={t("forget.button")} busyLabel={t("forget.busy")} onClick={forget} title={t("forget.title")} />
    </li>
  );
}

/** The bot's memories, numbers and Forget me (`b`: as GET /api/botmemory lists it) */
export function BotMemoryDetail({ b }: { b: Bot }) {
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
    <div className="bm-detail">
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
    </div>
  );
}

/** What this bot remembers about you, by name (any case), if anything */
export function useRemembers(name: string): Bot | undefined {
  const q = useBotMemory();
  const n = name.trim().toLowerCase();
  return q.data?.bots?.find((b) => b.bot.toLowerCase() === n);
}

/** On Bot people (a friend's card, a regular's name): when that bot remembers you, a button that
 *  opens its memories right there (nothing when it doesn't) */
export function RemembersYou({ name }: { name: string }) {
  const { t } = useT("botmemory");
  const b = useRemembers(name);
  const [open, setOpen] = useState(false);
  if (!b) return null;
  return (
    <div className="bm-inline">
      <button type="button" className="link bm-inline-toggle" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? t("remembersHide", { bot: b.bot }) : b.moments.length ? t("remembersYou", { count: b.moments.length }) : t("remembersYouNone")}
      </button>
      {open && <BotMemoryDetail b={b} />}
    </div>
  );
}
