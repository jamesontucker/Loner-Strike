// The Locker room tab (mockup v5 16-locker-room): the clan's IRC (channels, private messages,
// the waiting answers), who's in the channel with their IRC modes, and the person you pick: their
// picture, mood, away message and what they remember.
import { useEffect, useRef, useState } from "react";
import { postJson, useActions } from "../../api";
import { useAiKeepAlive } from "../../aiKeepAlive";
import { hasText, tr, useT } from "../../i18n";
import { crossGo } from "../../hubs";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { hash } from "./art";
import { Portrait } from "./models";
import { clockOf, formWord, gk, memoryText, Mood, nickOf, slug, talkedState, talkedText } from "./parts";
import { CHOICES, eventKey, failed, type Career as CareerData, type Fail, type Message, type Player, type View } from "./types";
import { careerKey, choiceLabels, LockerAnswer, lockerOf, type LockerView } from "./lockerKit";
import type { TabProps } from "./tabProps";
import "./rooms.css";
import { morePagesFor } from "./more/Links";
import { openMore } from "./more/pages";
import { picked } from "./weekKit";
import { divName } from "./league/names";
import { LooksButton } from "./looksKit";
import { EarlierButton, seasonName, useEarlier, withEarlier } from "./earlier";
import { LOCKER_SEASON } from "./PastSeasons";

export default function LockerTab({ view, setView, openTab }: TabProps) {
  // (the Career additions' way in here is a channel: #pickup opens its page, when PUGs are on)
  const pickup = morePagesFor(view, "locker").includes("m-pickup") ? () => openMore(openTab as never, "m-pickup") : undefined;
  return <Locker view={view} c={view.career} setView={setView} talk={!!view.talk} pickup={pickup} locker={lockerOf(view)} />;
}

/** the mockup's nick colors: one per person, from their id */
const NICK_COLORS = ["#e9c98e", "#a9cbe8", "#c3d49b", "#f2b09a", "#d3b8e0", "#9bd4c0", "#e6dda3"];
export const nickColor = (who: string) => (who === "you" ? "#fff" : NICK_COLORS[hash(who) % NICK_COLORS.length]);

/** A written reply (talk.w.*, when AI Conversation isn't answering) typed the way this person types:
 *  some capitalize, some end with a period or trail off, some laugh at the end. Fixed per person
 *  (from their id), so each one sounds like themselves. */
export function typed(text: string, who: string) {
  const h = hash(who);
  let s = text;
  if (/^[a-z]/.test(s) && h % 3 === 0) s = s[0].toUpperCase() + s.slice(1);
  const end = /[a-z0-9]$/i.test(s);
  if (end && (h >> 2) % 4 === 1) s += ".";
  else if (end && (h >> 2) % 4 === 2) s += "...";
  if (end && (h >> 4) % 5 === 0 && s.length < 16 && !/lol|haha/i.test(s)) s += " lol";
  return s;
}

/** the channel's topic: the last "Topic is ..." or "topic changed: ..." line in it */
function topicOf(lines: Message[], chan: string) {
  for (const m of [...lines].reverse()) {
    if (m.who !== "*" && !/topic/i.test(m.key)) continue;
    const text = tr(careerKey(m.key), { ...(m.args as Record<string, string>), chan: chan.replace(/^#/, "") });
    const hit = /^topic(?: is| changed)?:?\s*["'“]?(.+?)["'”]?$/i.exec(text.trim());
    if (hit) return hit[1];
  }
  return "";
}

/** someone's away message: the regulars' own, or a sulk */
function awayOf(p: Player | undefined, t: (k: string) => string) {
  if (!p) return "";
  if (p.morale <= -2) return t("rooms.locker.away.sulk");
  return hasText(`rooms.locker.away.${p.id}`, "career") ? t(`rooms.locker.away.${p.id}`) : "";
}

function Locker({ view, c, setView, talk, pickup, locker }: { view: View; c: CareerData; setView: (v: View) => void; talk?: boolean; pickup?: () => void; locker?: LockerView }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const ask = useConfirm();
  const clanChan = `#${slug(c.clan.name)}`;
  // (a division in the words by its name, a league of your own's tier names too: never "main")
  const named = <X extends { args: Record<string, unknown> }>(x: X): X => (typeof x.args?.division === "string" ? { ...x, args: { ...x.args, division: divName(t, c, String(x.args.division)) } } : x);
  const pending = c.events.map((e, i) => ({ e: named(e), i })).filter(({ e }) => e.answer === null);
  // (the seasons before this one, read when asked: earlier.tsx)
  const earlier = useEarlier(view);
  const seen = [...earlier.older, ...c.messages];
  // channels: the clan's, the scrim finder, #pickup when PUGs are on (its page a link in its topic),
  // any other the clan is in (#findclan, the league's), then private messages
  const dms = [...new Set(seen.map((m) => m.chan).filter((ch) => !ch.startsWith("#")))];
  const fixed = pickup ? ["#clan", "#find-a-scrim", "#pickup"] : ["#clan", "#find-a-scrim"];
  const rooms = [...new Set(seen.map((m) => m.chan).filter((ch) => ch.startsWith("#") && !fixed.includes(ch)))];
  const chans = [...fixed, ...rooms, ...dms];
  const firstDm = fixed.length + rooms.length;
  // (a notification opens the channel it was about: Career.tsx's pick)
  const [chan, setChan] = useState(() => picked("locker") ?? pending[0]?.e.chan ?? "#clan");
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
        const text = tr(careerKey(m.key), m.args as Record<string, string>);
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
  const lines = c.messages.filter((m) => m.chan === chan && (m.n <= shownUpTo || m.who === "you")).map(named);
  const shownLines = withEarlier(earlier.older.map(named), chan, lines, seasonName(t, { season: c.season, year: c.year }));
  // the channel's topic: the last one set in it (a private message: their away message)
  const topic = chan.startsWith("#") ? topicOf(lines, label(chan)) : awayOf(c.players.find((p) => p.id === chan), t);
  const here = pending.find(({ e }) => e.chan === chan);
  // (where its words are, how many answers, and what each does: deck.rs view)
  const info = here ? locker?.pending.find((p) => p.i === here.i && p.id === here.e.id) : undefined;
  const textKey = here?.e.textKey ?? info?.key ?? (here ? eventKey(here.e.id) : "");
  const count = info?.choices ?? (here ? CHOICES[here.e.id] ?? 0 : 0);
  const people = c.players.filter((p) => p.clan === c.clan.id);
  // IRC modes: @ for the one who calls (the captain's voice in the channel), + for the bench
  const caller = c.role?.caller && c.role.caller !== "you" ? c.role.caller : "";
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
  // AI Conversation: keep the model up while the Locker room is open (not for long in a minimized or
  // hidden window: aiKeepAlive.ts)
  useAiKeepAlive(!!talk);
  const [draft, setDraft] = useState("");
  const to = here?.e.who ?? (chan.startsWith("#") ? shown?.id : chan);
  // their reply after yours (/reply): "<name> is typing…" until it shows; the model may first need
  // a few seconds to start, and without it (or when it can't answer) they answer in a written line
  const [replying, setReplying] = useState<{ chan: string; who: string; until?: number }[]>([]);
  const askReply = async (body: { chan: string; to: string; text: string; event: number | null; history: string[]; memories: string[] }) => {
    const mine = { chan: body.chan, who: body.to };
    setReplying((x) => [...x, mine]);
    const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/reply`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
    if (failed(r)) {
      setReplying((x) => x.filter((y) => y !== mine));
      return toast(r.error, true);
    }
    const until = Math.max(0, ...r.career.messages.map((m) => m.n));
    setReplying((x) => x.map((y) => (y === mine ? { ...y, until } : y)));
    setView(r);
  };
  useEffect(() => setReplying((x) => x.filter((y) => y.until === undefined || y.until > shownUpTo)), [shownUpTo]);
  const typingHere = replying.find((y) => y.chan === chan && (y.until === undefined || y.until > shownUpTo));
  const say = () =>
    run(`career:say:${c.id}`, async () => {
      const text = draft.trim();
      if (!text || !to) return;
      const history = lines.slice(-6).map((m) => `<${nickOf(c, m.who)}> ${tr(careerKey(m.key), m.args as Record<string, string>)}`);
      const memories = (c.players.find((p) => p.id === to)?.memories ?? []).slice(-4).map(memoryText);
      const labels = here ? choiceLabels(t, here.e, textKey, count) : [];
      const r = await postJson<(View & { counted?: number | null; reply?: boolean; remembered?: number }) | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/say`, { chan, to, text, event: here ? here.i : null, labels, history, memories }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setDraft("");
      setView(r);
      if (here && typeof r.counted === "number") toast(t("talk.counted", { choice: labels[r.counted] ?? "" }));
      else if (r.remembered) toast(t("lockermem.remembered", { name: nickOf(c, to) }));
      if (r.reply) void askReply({ chan, to, text, event: here ? here.i : null, history, memories });
    }, t("locker.sending"));
  const log = useRef<HTMLDivElement>(null);
  useEffect(() => {
    log.current?.scrollTo({ top: log.current.scrollHeight });
  }, [chan, lines.length]);
  // (a season read in: the log stays where it was, the older lines above)
  const above = useRef(0);
  useEffect(() => {
    const el = log.current;
    if (el && above.current) el.scrollTop = el.scrollHeight - above.current;
    above.current = 0;
  }, [earlier.older.length]);
  const readEarlier = { ...earlier, load: async () => {
    above.current = log.current ? log.current.scrollHeight - log.current.scrollTop : 0;
    await earlier.load();
  } };
  // (League › Past seasons' "Its Locker room": read back to that season, a season at a time as the
  // button does, then show where it starts; UX-d P6)
  const [goSeason, setGoSeason] = useState(() => {
    try {
      return sessionStorage.getItem(LOCKER_SEASON) ?? "";
    } catch {
      return "";
    }
  });
  const goLoading = useRef(false);
  useEffect(() => {
    if (!goSeason || earlier.busy || goLoading.current) return;
    if (!earlier.has(goSeason) && earlier.next) {
      goLoading.current = true;
      void earlier.load().finally(() => (goLoading.current = false));
      return;
    }
    try {
      sessionStorage.removeItem(LOCKER_SEASON);
    } catch {
      /* private window */
    }
    const entry = (view.archive ?? []).find((a) => a.key === goSeason);
    setGoSeason("");
    if (!entry) return;
    // (the clan's channel: where a season's lines are)
    setChan("#clan");
    const name = seasonName(t, entry);
    requestAnimationFrame(() => requestAnimationFrame(() => [...document.querySelectorAll(".career-irc-season")].find((e) => e.textContent?.includes(name))?.scrollIntoView({ block: "start" })));
  }, [goSeason, earlier.busy, earlier.older.length]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div className="career-irc">
      <nav className="career-irc-chans" aria-label={t("locker.network")}>
        <div className="career-irc-net">{t("locker.network")}</div>
        {chans.map((ch, i) => (
          <div key={ch}>
            {i === firstDm && <div className="career-irc-head">{t("locker.messages")}</div>}
            <button type="button" className={`career-irc-chan${pending.some(({ e }) => e.chan === ch) ? " un" : ""}`} aria-current={chan === ch ? "true" : undefined} onClick={() => { setChan(ch); setWho(null); }}>
              {label(ch)}
              {pending.some(({ e }) => e.chan === ch) ? (
                <span className="career-irc-bang" title={t("rooms.locker.waitingTip")} aria-label={t("rooms.locker.waitingTip")}>!</span>
              ) : (
                unread.includes(ch) && <span className="career-irc-bang" aria-hidden="true">!</span>
              )}
            </button>
          </div>
        ))}
      </nav>
      <div className="career-irc-main">
        <div className="career-irc-topic">
          <b>{label(chan)}</b>
          {topic && <span>{topic}</span>}
          {chan === "#pickup" && pickup && (
            <button type="button" className="link inline career-irc-topic-go" data-more-link="m-pickup" onClick={pickup}>{t("rooms.locker.pickupGo")}</button>
          )}
        </div>
        <div className="career-irc-log" ref={log} role="log" aria-label={label(chan)}>
          <EarlierButton e={readEarlier} />
          {shownLines.length === 0 && <p className="muted">{t("locker.empty")}</p>}
          {shownLines.map((x, i) => (x.kind === "season" ? <p key={`s${i}`} className="career-irc-line system career-irc-season" data-season={x.name}>— {x.name} —</p> : <LogLine key={x.m.n} m={x.m} c={c} chan={label(chan)} pick={setWho} />))}
          {away && away.chan === chan && <p className="career-irc-line system">* {t("talk.away", { name: nickOf(c, away.who) })}</p>}
          {typingHere && !(away && away.chan === chan) && (
            <p className="career-irc-line system career-irc-typing" aria-live="polite"><span className="spinner" aria-hidden="true" /> {t("talk.typing", { name: nickOf(c, typingHere.who) })}</p>
          )}
        </div>
        {here && (
          <LockerAnswer c={c} e={{ ...here.e, i: here.i }} info={info} count={count} textKey={textKey} sending={sending} busyLabel={t("locker.sending")} onPick={(k) => answer(here.i, k)} />
        )}
        {to && (
          <form className="career-irc-type" onSubmit={(e) => { e.preventDefault(); say(); }}>
            <input value={draft} maxLength={200} disabled={sending} onChange={(e) => setDraft(e.target.value)} placeholder={here ? t("talk.orType") : t("talk.sayTo", { name: nickOf(c, to) })} aria-label={here ? t("talk.orType") : t("talk.sayTo", { name: nickOf(c, to) })} />
            <BusyButton type="submit" className="btn" busy={busy(`career:say:${c.id}`)} label={t("talk.send")} busyLabel={t("locker.sending")} disabled={!draft.trim()} />
          </form>
        )}
        {to && !talk && (
          <p className="muted career-irc-hint">
            {t("talk.aiHint")}{" "}
            <button type="button" className="link inline" onClick={() => void crossGo("bots", ask, { key: "career", label: tr("nav:section.career") })}>{t("talk.aiHintLink")}</button>
          </p>
        )}
      </div>
      <aside className="career-irc-side">
        <div className="career-irc-nicks">
          {people.map((p) => (
            <button key={p.id} type="button" className={`career-irc-nick${awayOf(p, t) ? " aw" : ""}`} aria-pressed={shown?.id === p.id} title={p.id === caller ? t("rooms.locker.op") : p.bench ? t("rooms.locker.voice") : undefined} onClick={() => setWho(p.id)}>{p.id === caller ? "@" : p.bench ? "+" : ""}{p.name}</button>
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


function LogLine({ m, c, chan, pick }: { m: Message; c: CareerData; chan: string; pick: (id: string) => void }) {
  const { t } = useT("career");
  const said = t(gk(m.key, m.args?.g, m.args?.off), { ...(m.args as Record<string, string>), chan: chan.replace(/^#/, "") });
  const text = m.key.startsWith("talk.w.") ? typed(said, m.who) : said;
  if (m.who === "*") {
    // (a server line that already reads as one: "* netsplit...")
    const plain = text.replace(/^\*\s+/, "");
    return (
      <p className="career-irc-line system">
        <span className="career-irc-time">[{clockOf(m.n)}]</span> * {plain}
      </p>
    );
  }
  const known = c.players.some((p) => p.id === m.who);
  return (
    <p className={`career-irc-line${m.who === "you" ? " you" : ""}`}>
      <span className="career-irc-time">[{clockOf(m.n)}]</span>{" "}
      {known ? (
        <button type="button" className="career-irc-who" style={{ color: nickColor(m.who) }} onClick={() => pick(m.who)}>&lt;{nickOf(c, m.who)}&gt;</button>
      ) : (
        <span className="career-irc-who" style={m.who === "you" ? { color: nickColor(m.who) } : undefined}>&lt;{nickOf(c, m.who)}&gt;</span>
      )}{" "}
      {text}
    </p>
  );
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
  const away = awayOf(p, t);
  const mood = Math.max(-5, Math.min(5, p.morale));
  return (
    <div className="career-person">
      <div className="rooms-whois-hd">
        <Portrait id={p.id} name={p.name} game={c.game} size={108} />
        <div>
          <h3>{p.name}</h3>
          <LooksButton c={c} setView={setView} who={p.id} />
          <p className="career-pos">{t(`lineup.pos.${p.pos}`)}, {t(`rooms.locker.forms.${formWord(p)}`)}</p>
          <p className="rooms-mood" title={t("lineup.morale")}>
            <i aria-hidden="true">{[0, 1, 2, 3, 4].map((k) => <u key={k} className={k < Math.round((mood + 5) / 2) ? "on" : ""} />)}</i>
            <span className={mood > 0 ? "rooms-ok" : mood < 0 ? "rooms-bad" : ""}>{t(`lineup.moods.${mood}`)}</span>
          </p>
        </div>
      </div>
      {!ours && (p.left || p.grudge?.clan === c.clan.id) && <p className="muted">{p.grudge ? t("kick.nowIn", { clan: c.others.find((o) => o.id === p.clan)?.name ?? p.clan }) : t("kick.left")}</p>}
      {hasText(`bios.${p.id}`, "career") && <p className="rooms-bio">{t(`bios.${p.id}`)}</p>}
      <p className="career-player-feel"><span>{t("lineup.feel")}</span> <Mood feel={p.feel} /></p>
      {away && (
        <div className="rooms-awy">
          <small>{t("rooms.locker.awayLabel")}</small>
          {away}
        </div>
      )}
      <h4>{t("locker.remembers", { name: p.name })}</h4>
      {memories.length ? (
        <ol className="career-memories rooms-tl">
          {memories.map((m, i) => (
            <li key={i} className={m.weight > 0 ? "good" : m.weight < 0 ? "bad" : ""}>
              <small>{t("locker.week", { week: m.week })}</small>
              {memoryText(m)}
            </li>
          ))}
        </ol>
      ) : (
        <p className="muted">{t("locker.noMemories")}</p>
      )}
      <Talked p={p} c={c} setView={setView} />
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



/** What he remembers from the Locker room (lockermem.rs): promises, plans, asks, arguments...,
 *  how the game judged them, and the controls to forget one or all of it (nothing leaves the computer) */
function Talked({ p, c, setView }: { p: Player; c: CareerData; setView: (v: View) => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const list = (c.talked ?? []).filter((m) => m.who === p.id && m.until >= c.week).sort((a, b) => b.id - a.id);
  if (!list.length) return null;
  const key = `career:talked:${c.id}:${p.id}`;
  const forget = (body: { id?: number; who?: string }, what: string) =>
    run(`${key}:${what}`, async () => {
      const v = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/talked/forget`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      toast(t("lockermem.forgot"));
    }, t("lockermem.forgetting"));
  const who = (m: { person: string }) => (m.person === "you" ? "" : c.players.find((x) => x.id === m.person)?.name ?? "");
  return (
    <div className="career-talked">
      <h4>{t("lockermem.title")}</h4>
      <ol className="career-memories rooms-tl">
        {list.map((m) => {
          const state = talkedState(m);
          const bad = m.weight < 0 || m.kind === "argument" || ["broken", "ignored", "refused", "flopped"].includes(m.state);
          return (
            <li key={m.id} className={bad ? "bad" : m.weight > 0 || ["kept", "worked", "listened"].includes(m.state) ? "good" : ""}>
              <small>{t("locker.week", { week: m.week })} · {t(`lockermem.kind.${m.kind}`)}{who(m) ? ` · ${who(m)}` : ""}</small>
              {talkedText(m)}
              {state && <span className="career-talked-state"> ({state})</span>}
              <button type="button" className="link inline career-talked-x" disabled={busy(`${key}:${m.id}`)} aria-label={t("lockermem.forgetOne")} title={t("lockermem.forgetOne")} onClick={() => forget({ id: m.id }, String(m.id))}>
                {busy(`${key}:${m.id}`) ? <span className="spinner" /> : "×"}
              </button>
            </li>
          );
        })}
      </ol>
      <BusyButton className="link inline" busy={busy(`${key}:all`)} label={t("lockermem.forgetBot", { name: p.name })} busyLabel={t("lockermem.forgetting")} onClick={() => forget({ who: p.id }, "all")} />
    </div>
  );
}
