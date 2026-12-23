// The Locker room tab (mockup v5 16-locker-room): the clan's IRC (channels, private messages,
// the waiting answers), who's in the channel with their IRC modes, and the person you pick: their
// picture, mood, away message and what they remember.
import { Fragment, useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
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

/** the IRC commands the app answers (irc.rs command); /help and /whois are the page's own */
const SERVER_CMDS = ["me", "action", "describe", "msg", "m", "privmsg", "query", "q", "close", "part", "leave", "wc"];
const QUERY_CMDS = ["msg", "m", "privmsg", "query", "q", "describe"];
const CLOSE_CMDS = ["close", "part", "leave", "wc"];

/** a private message window (a query): its channel is the person's id, not a "#channel" */
const isQuery = (ch: string) => !ch.startsWith("#");

/** the query windows open now, as irc.rs queries lists them: opened ones, and anyone with lines in
 *  theirs, but not one closed since its last line */
export function queriesOf(c: CareerData, seen: Message[]) {
  const q = c.queries ?? {};
  const closed = q.closed ?? {};
  const out: string[] = [...(q.open ?? [])];
  for (const m of seen) {
    if (!isQuery(m.chan) || out.includes(m.chan)) continue;
    const at = closed[m.chan];
    if (at === undefined || m.n > at) out.push(m.chan);
  }
  return out.filter((id) => c.players.some((p) => p.id === id));
}

/** who's in a channel (irc.rs members): your clan in #clan; in another channel your clan and anyone
 *  who has spoken there; in a query, that person */
function membersOf(c: CareerData, chan: string, seen: Message[]) {
  if (isQuery(chan)) return c.players.filter((p) => p.id === chan);
  const ours = c.players.filter((p) => p.clan === c.clan.id);
  if (chan === "#clan") return ours;
  const spoke = new Set(seen.filter((m) => m.chan === chan).map((m) => m.who));
  return [...ours, ...c.players.filter((p) => p.clan !== c.clan.id && spoke.has(p.id))];
}

/** a co-op friend's player (they answer for themselves) */
const human = (p: Player) => !!(p as { coop?: string }).coop;

/** a name as nick completion and /msg read it: lowercase, without its tag, letters and digits */
const bare = (s: string) => s.toLowerCase().replace(/[[({<][^\])}>]*[\])}>]/g, "");
const plainNick = (s: string) => bare(s).replace(/[^\p{L}\p{N}]/gu, "");
const LEET: Record<string, string> = { "0": "o", "1": "i", "3": "e", "4": "a", "5": "s", "7": "t", "8": "b", $: "s" };
const unleet = (s: string) => s.toLowerCase().replace(/[0134578$]/g, (d) => LEET[d] ?? d);

/** the person a typed nick is (/msg, /query, /whois): by name, without the tag, leetspeak, or the
 *  first word of it (irc.rs nick_of, which the app checks again) */
function nickNamed(players: Player[], nick: string) {
  const n = plainNick(nick.replace(/^@/, ""));
  if (!n) return undefined;
  return (
    players.find((p) => plainNick(p.name) === n || plainNick(unleet(p.name)) === plainNick(unleet(nick))) ??
    players.find((p) => {
      const first = bare(p.name).split(/[^\p{L}]+/u).find((w) => w.length >= 3);
      return first === n;
    })
  );
}

/** a line as the prompt's history has it: "<Vex> gg", "* Vex waves" */
function lineOf(c: CareerData, m: Message) {
  const text = tr(careerKey(m.key), m.args as Record<string, string>);
  return m.key === "talk.me" ? `* ${nickOf(c, m.who)} ${text}` : `<${nickOf(c, m.who)}> ${text}`;
}

/** the last message number in a channel */
const lastIn = (msgs: Message[], ch: string) => Math.max(0, ...msgs.filter((m) => m.chan === ch).map((m) => m.n));

/** how far each query window was read (this computer only): a line in one since shows its "!" */
const readKey = (id: string) => `ls.career.irc.read.${id}`;
function readMarks(id: string): Record<string, number> {
  try {
    const v = JSON.parse(localStorage.getItem(readKey(id)) ?? "{}");
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
}

type SaidView = View & { counted?: number | null; reply?: boolean; replies?: string[]; chan?: string; unknown?: string[]; absent?: string[]; remembered?: number; rememberedBy?: string[] };
/** a line only this window shows (the client's own: away, no such nick, /help...), after message n */
type Note = { chan: string; after: number; text: string; id: number };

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
  // any other the clan is in (#findclan, the league's), then the query windows (private messages)
  const dms = queriesOf(c, seen);
  const fixed = pickup ? ["#clan", "#find-a-scrim", "#pickup"] : ["#clan", "#find-a-scrim"];
  const rooms = [...new Set(seen.map((m) => m.chan).filter((ch) => ch.startsWith("#") && !fixed.includes(ch)))];
  const chans = [...fixed, ...rooms, ...dms];
  const firstDm = fixed.length + rooms.length;
  // (a notification opens the channel it was about: Career.tsx's pick)
  const [chan, setChan] = useState(() => picked("locker") ?? pending[0]?.e.chan ?? "#clan");
  // the nick picked in the list: only who they are, on the right. Never who a line goes to: that's
  // in the line itself (@nick, nick:) or the query window you're in
  const [who, setWho] = useState<string | null>(null);
  useEffect(() => {
    if (!chans.includes(chan)) setChan("#clan");
  }, [chans.join(",")]);
  const label = (ch: string) => (ch === "#clan" ? clanChan : ch.startsWith("#") ? ch : c.players.find((p) => p.id === ch)?.name ?? ch);
  // Real IRC, not instant: lines that were here when the Locker room opened show at once; new ones
  // (replies to what you said) arrive one by one after a small human delay (about 1-2 s, a bit
  // more for a long line; someone away or sulking takes longer). Your own lines show at once.
  // Nothing waits on them: you can switch conversations, and a line landing elsewhere gets its "!".
  const [shownUpTo, setShownUpTo] = useState(() => Math.max(0, ...c.messages.map((m) => m.n)));
  const [unread, setUnread] = useState<string[]>([]);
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
        const p = c.players.find((x) => x.id === m.who);
        const jitter = ((m.n * 2654435761) >>> 0) % 600;
        let typing = Math.min(2600, 900 + text.length * 15) + jitter;
        // (away: back to the keyboard first; a sulk takes longest)
        if (awayOf(p, t) && at === 0) typing += (p?.morale ?? 0) <= -2 ? 3000 : 2000;
        at += typing;
      }
      const when = at;
      timers.current.push(
        window.setTimeout(() => {
          setShownUpTo((x) => Math.max(x, m.n));
          if (m.chan !== chanRef.current) setUnread((u) => (u.includes(m.chan) ? u : [...u, m.chan]));
        }, when),
      );
    }
  }, [c.messages.length]);
  useEffect(() => setUnread((u) => u.filter((x) => x !== chan)), [chan]);
  const lines = c.messages.filter((m) => m.chan === chan && (m.n <= shownUpTo || m.who === "you")).map(named);
  const shownLines = withEarlier(earlier.older.map(named), chan, lines, seasonName(t, { season: c.season, year: c.year }));
  // a query read on this computer up to its last line: one from them since shows its "!", after a restart too
  const [marks, setMarks] = useState(() => readMarks(c.id));
  const lastHere = Math.max(0, ...lines.map((m) => m.n));
  useEffect(() => {
    if (!isQuery(chan) || (marks[chan] ?? 0) >= lastHere) return;
    const next = { ...marks, [chan]: lastHere };
    setMarks(next);
    try {
      localStorage.setItem(readKey(c.id), JSON.stringify(next));
    } catch {
      /* private window */
    }
  }, [chan, lastHere]); // eslint-disable-line react-hooks/exhaustive-deps
  const unreadQuery = (ch: string) => isQuery(ch) && ch !== chan && c.messages.some((m) => m.chan === ch && m.who !== "you" && m.n <= shownUpTo && m.n > (marks[ch] ?? 0));
  // the channel's topic: the last one set in it (a private message: their away message)
  const topic = chan.startsWith("#") ? topicOf(lines, label(chan)) : awayOf(c.players.find((p) => p.id === chan), t);
  const here = pending.find(({ e }) => e.chan === chan);
  // (where its words are, how many answers, and what each does: deck.rs view)
  const info = here ? locker?.pending.find((p) => p.i === here.i && p.id === here.e.id) : undefined;
  const textKey = here?.e.textKey ?? info?.key ?? (here ? eventKey(here.e.id) : "");
  const count = info?.choices ?? (here ? CHOICES[here.e.id] ?? 0 : 0);
  const people = c.players.filter((p) => p.clan === c.clan.id);
  const members = membersOf(c, chan, seen);
  // IRC modes: @ for the one who calls (the captain's voice in the channel), + for the bench
  const caller = c.role?.caller && c.role.caller !== "you" ? c.role.caller : "";
  // (those who left or were kicked: greyed out at the bottom of #clan's list)
  const former = chan === "#clan" ? c.players.filter((p) => p.clan !== c.clan.id && (p.left || (p.grudge && p.grudge.clan === c.clan.id))) : [];
  const listed = chan === "#clan" ? people : members;
  const shown = c.players.find((p) => p.id === (who ?? here?.e.who ?? (isQuery(chan) ? chan : undefined)));
  // the client's own lines (away, no such nick, /help...): this window only, not kept
  const [notes, setNotes] = useState<Note[]>([]);
  const noteId = useRef(0);
  const note = (ch: string, text: string, after: number) => setNotes((x) => [...x, { chan: ch, after, text, id: ++noteId.current }]);
  const awayNoted = useRef(new Set<string>());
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
  // their reply after yours (/reply): "<name> is typing…" until it shows; the model may first need
  // a few seconds to start, and without it (or when it can't answer) they answer in a written line
  const [replying, setReplying] = useState<{ chan: string; who: string; until?: number }[]>([]);
  const askReply = async (body: { chan: string; to: string; text: string; event: number | null; history: string[]; memories: string[] }): Promise<View | undefined> => {
    const mine = { chan: body.chan, who: body.to };
    setReplying((x) => [...x, mine]);
    const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/reply`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
    if (failed(r)) {
      setReplying((x) => x.filter((y) => y !== mine));
      toast(r.error, true);
      return undefined;
    }
    const until = Math.max(0, ...r.career.messages.map((m) => m.n));
    setReplying((x) => x.map((y) => (y === mine ? { ...y, until } : y)));
    setView(r);
    return r;
  };
  useEffect(() => setReplying((x) => x.filter((y) => y.until === undefined || y.until > shownUpTo)), [shownUpTo]);
  const typingHere = replying.find((y) => y.chan === chan && (y.until === undefined || y.until > shownUpTo));
  // each one who answers, in turn (the ones the line names, else whoever fits it: irc.rs repliers);
  // someone away says so first, the IRC way, and answers when back
  const replyAll = async (start: View, ids: string[], ch: string, text: string, event: number | null) => {
    let v = start;
    for (const id of ids) {
      const p = v.career.players.find((x) => x.id === id);
      const away = awayOf(p, t);
      if (away && !awayNoted.current.has(`${ch}|${id}`)) {
        awayNoted.current.add(`${ch}|${id}`);
        note(ch, t("irc.away", { name: nickOf(v.career, id), msg: away }), lastIn(v.career.messages, ch));
      }
      const history = v.career.messages.filter((m) => m.chan === ch).slice(-6).map((m) => lineOf(v.career, m));
      const memories = (p?.memories ?? []).slice(-4).map(memoryText);
      const next = await askReply({ chan: ch, to: id, text, event, history, memories });
      if (!next) return;
      v = next;
    }
  };
  const query = (what: "open" | "close", id: string) =>
    run(`career:query:${c.id}`, async () => {
      const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/query`, { do: what, who: id }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      if (what === "open") {
        setChan(id);
        setWho(id);
      } else if (chan === id) setChan("#clan");
    }, t("locker.sending"));
  const say = () =>
    run(`career:say:${c.id}`, async () => {
      const text = draft.trim();
      if (!text) return;
      const here0 = lastIn(c.messages, chan);
      // the page's own commands, and the ones nothing answers: said here, the IRC way
      const cmd = text.startsWith("//") ? null : /^\/(\S+)\s*(.*)$/.exec(text);
      const done = (line: string) => {
        setDraft("");
        setComp(null);
        note(chan, line, here0);
      };
      if (cmd) {
        const name = cmd[1].toLowerCase();
        const arg = cmd[2].trim();
        const nick = arg.split(/\s+/)[0] ?? "";
        if (name === "help") return done(t("irc.help"));
        if (name === "whois") {
          const p = nickNamed(c.players, nick);
          if (!p) return done(t("irc.noSuchNick", { nick: nick || "?" }));
          setWho(p.id);
          const clan = p.clan === c.clan.id ? c.clan.name : c.others.find((o) => o.id === p.clan)?.name ?? "";
          return done(t("irc.whois", { nick: p.name, clan: clan || "-", pos: t(`lineup.pos.${p.pos}`) }));
        }
        if (!SERVER_CMDS.includes(name)) return done(t("irc.unknownCommand", { cmd: name.toUpperCase() }));
        if (CLOSE_CMDS.includes(name) && !isQuery(chan)) return done(t("irc.cantClose", { chan: label(chan) }));
        if (QUERY_CMDS.includes(name) && !nick) return done(t("irc.params", { cmd: `/${name}` }));
        if (QUERY_CMDS.includes(name) && !nickNamed(c.players.filter((p) => !human(p)), nick)) return done(t("irc.noSuchNick", { nick }));
        if ((name === "me" || name === "action") && !arg) return done(t("irc.params", { cmd: `/${name}` }));
      }
      const labels = here ? choiceLabels(t, here.e, textKey, count) : [];
      // (in a channel the line says who it's to; a query is its person's; an event's answer is the event's person's)
      const r = await postJson<SaidView | Fail>(`/api/career/${encodeURIComponent(c.id)}/say`, { chan, to: here ? here.e.who : isQuery(chan) ? chan : "", text, event: here ? here.i : null, labels, history: [], memories: [] }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return cmd ? done(r.error) : toast(r.error, true);
      setDraft("");
      setComp(null);
      setView(r);
      const where = r.chan ?? chan;
      if (where !== chan) {
        setChan(where);
        setWho(null);
      }
      const mineLine = [...r.career.messages].reverse().find((m) => m.chan === where && m.who === "you");
      const mine = mineLine?.n ?? lastIn(r.career.messages, where);
      for (const nick of r.unknown ?? []) note(where, t("irc.noSuchNick", { nick }), mine);
      for (const id of r.absent ?? []) note(where, t("irc.notOn", { nick: nickOf(r.career, id), chan: label(where) }), mine);
      if (here && typeof r.counted === "number") toast(t("talk.counted", { choice: labels[r.counted] ?? "" }));
      else if (r.remembered && r.rememberedBy?.length) toast(t("lockermem.remembered", { name: r.rememberedBy.map((id) => nickOf(r.career, id)).join(", ") }));
      // (/query nick with nothing to say: the window opens, nobody answers)
      if (!mineLine || !(r.replies ?? []).length || mineLine.n <= here0) return;
      const said = String(mineLine.args.text ?? "");
      void replyAll(r, r.replies ?? [], where, mineLine.key === "talk.me" ? `/me ${said}` : said, where === chan && here ? here.i : null);
    }, t("locker.sending"));
  // nick completion, the IRC way: "@" lists who's here as you type; Tab completes the nick you
  // started (again for the next one), with ": " at the start of the line
  const inputRef = useRef<HTMLInputElement>(null);
  const [comp, setComp] = useState<{ from: number; to: number; items: Player[]; i: number } | null>(null);
  const cycle = useRef<{ from: number; len: number; k: number; items: string[] } | null>(null);
  const nickable = members;
  const matching = (prefix: string) => {
    const p = prefix.toLowerCase();
    return nickable.filter((m) => m.name.toLowerCase().startsWith(p) || bare(m.name).startsWith(p) || plainNick(m.name).startsWith(plainNick(p)));
  };
  const onDraft = (value: string, caret: number) => {
    setDraft(value);
    cycle.current = null;
    const before = value.slice(0, caret);
    const m = /(?:^|\s)@([^\s@]*)$/.exec(before);
    if (!m) return setComp(null);
    const items = matching(m[1]);
    setComp(items.length ? { from: caret - m[1].length - 1, to: caret, items, i: 0 } : null);
  };
  const putCaret = (at: number) =>
    requestAnimationFrame(() => {
      const el = inputRef.current;
      if (!el) return;
      el.focus();
      el.setSelectionRange(at, at);
    });
  const pick = (p: Player) => {
    if (!comp) return;
    const text = `@${p.name} `;
    setDraft(draft.slice(0, comp.from) + text + draft.slice(comp.to));
    setComp(null);
    putCaret(comp.from + text.length);
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (comp) {
      if (e.key === "ArrowDown" || e.key === "ArrowUp") {
        e.preventDefault();
        const d = e.key === "ArrowDown" ? 1 : -1;
        setComp({ ...comp, i: (comp.i + d + comp.items.length) % comp.items.length });
        return;
      }
      if (e.key === "Enter" || e.key === "Tab") {
        e.preventDefault();
        pick(comp.items[comp.i]);
        return;
      }
      if (e.key === "Escape") {
        e.preventDefault();
        setComp(null);
        return;
      }
    }
    if (e.key !== "Tab" || e.shiftKey || e.altKey || e.ctrlKey || e.metaKey) return;
    const caret = e.currentTarget.selectionStart ?? draft.length;
    let cy = cycle.current;
    if (!cy || cy.from + cy.len !== caret) {
      const w = /([^\s@:,]+)$/.exec(draft.slice(0, caret));
      if (!w) return;
      const items = matching(w[1]).map((p) => p.name);
      if (!items.length) return;
      cy = { from: caret - w[1].length, len: w[1].length, k: -1, items };
    }
    e.preventDefault();
    const k = (cy.k + 1) % cy.items.length;
    const text = cy.items[k] + (cy.from === 0 ? ": " : " ");
    setDraft(draft.slice(0, cy.from) + text + draft.slice(cy.from + cy.len));
    cycle.current = { ...cy, k, len: text.length };
    putCaret(cy.from + text.length);
  };
  const log = useRef<HTMLDivElement>(null);
  const notesHere = notes.filter((n) => n.chan === chan);
  useEffect(() => {
    log.current?.scrollTo({ top: log.current.scrollHeight });
  }, [chan, lines.length, notesHere.length]);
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
  const shownNs = new Set(lines.map((m) => m.n));
  const notesAfter = (n: number) => notesHere.filter((x) => x.after === n);
  const placeholder = here ? t("talk.orType") : isQuery(chan) ? t("talk.sayTo", { name: label(chan) }) : t("irc.sayIn", { chan: label(chan) });
  const compId = `career-irc-comp-${slug(chan) || "q"}`;
  const nickButton = (p: Player, cls: string, title?: string, mode = "") => (
    <button key={p.id} type="button" className={cls} aria-pressed={shown?.id === p.id} title={title} onClick={() => setWho(p.id)} onDoubleClick={() => !human(p) && query("open", p.id)}>{mode}{p.name}</button>
  );
  return (
    <div className="career-irc">
      <nav className="career-irc-chans" aria-label={t("locker.network")}>
        <div className="career-irc-net">{t("locker.network")}</div>
        {chans.map((ch, i) => (
          <Fragment key={ch}>
          {i === firstDm && <div className="career-irc-head">{t("locker.messages")}</div>}
          <div className={i >= firstDm ? "career-irc-win" : undefined}>
            <button type="button" className={`career-irc-chan${pending.some(({ e }) => e.chan === ch) || unreadQuery(ch) ? " un" : ""}`} aria-current={chan === ch ? "true" : undefined} onClick={() => { setChan(ch); setWho(null); }}>
              {label(ch)}
              {pending.some(({ e }) => e.chan === ch) ? (
                <span className="career-irc-bang" title={t("rooms.locker.waitingTip")} aria-label={t("rooms.locker.waitingTip")}>!</span>
              ) : (
                (unread.includes(ch) || unreadQuery(ch)) && <span className="career-irc-bang" aria-hidden="true">!</span>
              )}
            </button>
            {i >= firstDm && (
              <button type="button" className="career-irc-x" aria-label={t("irc.close", { name: label(ch) })} title={t("irc.close", { name: label(ch) })} disabled={busy(`career:query:${c.id}`)} onClick={() => query("close", ch)}>×</button>
            )}
          </div>
          </Fragment>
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
          {shownLines.length === 0 && notesHere.length === 0 && <p className="muted">{t("locker.empty")}</p>}
          {shownLines.map((x, i) =>
            x.kind === "season" ? (
              <p key={`s${i}`} className="career-irc-line system career-irc-season" data-season={x.name}>— {x.name} —</p>
            ) : (
              <Fragment key={x.m.n}>
                <LogLine m={x.m} c={c} chan={label(chan)} pick={setWho} open={(id) => query("open", id)} />
                {notesAfter(x.m.n).map((n) => <p key={`n${n.id}`} className="career-irc-line system career-irc-note">* {n.text}</p>)}
              </Fragment>
            ),
          )}
          {notesHere.filter((n) => !shownNs.has(n.after)).map((n) => <p key={`n${n.id}`} className="career-irc-line system career-irc-note">* {n.text}</p>)}
          {typingHere && (
            <p className="career-irc-line system career-irc-typing" aria-live="polite"><span className="spinner" aria-hidden="true" /> {t("talk.typing", { name: nickOf(c, typingHere.who) })}</p>
          )}
        </div>
        {here && (
          <LockerAnswer c={c} e={{ ...here.e, i: here.i }} info={info} count={count} textKey={textKey} sending={sending} busyLabel={t("locker.sending")} onPick={(k) => answer(here.i, k)} />
        )}
        <form className="career-irc-type" onSubmit={(e) => { e.preventDefault(); say(); }}>
          {comp && (
            <ul className="career-irc-comp" role="listbox" id={compId} aria-label={t("irc.nicks")}>
              {comp.items.map((p, k) => (
                <li key={p.id} id={`${compId}-${k}`} role="option" aria-selected={k === comp.i} style={{ color: nickColor(p.id) }} onMouseDown={(e) => { e.preventDefault(); pick(p); }}>{p.name}</li>
              ))}
            </ul>
          )}
          <input ref={inputRef} value={draft} maxLength={200} disabled={sending} autoComplete="off" spellCheck={false} aria-autocomplete="list" aria-controls={comp ? compId : undefined} aria-activedescendant={comp ? `${compId}-${comp.i}` : undefined} onChange={(e) => onDraft(e.target.value, e.target.selectionStart ?? e.target.value.length)} onKeyDown={onKey} onBlur={() => setComp(null)} placeholder={placeholder} aria-label={placeholder} />
          <BusyButton type="submit" className="btn" busy={busy(`career:say:${c.id}`)} label={t("talk.send")} busyLabel={t("locker.sending")} disabled={!draft.trim()} />
        </form>
        {!talk && (
          <p className="muted career-irc-hint">
            {t("talk.aiHint")}{" "}
            <button type="button" className="link inline" onClick={() => void crossGo("bots", ask, { key: "career", label: tr("nav:section.career") })}>{t("talk.aiHintLink")}</button>
          </p>
        )}
      </div>
      <aside className="career-irc-side">
        <div className="career-irc-nicks" title={t("irc.nickTip")}>
          {listed.map((p) =>
            chan === "#clan"
              ? nickButton(p, `career-irc-nick${awayOf(p, t) ? " aw" : ""}`, p.id === caller ? t("rooms.locker.op") : p.bench ? t("rooms.locker.voice") : undefined, p.id === caller ? "@" : p.bench ? "+" : "")
              : nickButton(p, `career-irc-nick${awayOf(p, t) ? " aw" : ""}`),
          )}
          {former.map((p) => nickButton(p, "career-irc-nick former", p.grudge ? t("kick.nowIn", { clan: c.others.find((o) => o.id === p.clan)?.name ?? p.clan }) : t("kick.left")))}
        </div>
        {shown ? <Person p={shown} c={c} setView={setView} onQuery={human(shown) || chan === shown.id ? undefined : () => query("open", shown.id)} /> : <p className="muted">{t("locker.pick")}</p>}
      </aside>
    </div>
  );
}

/** A line's text with the names it mentions marked (args "at": [first char, chars, id], irc.rs) */
function withMentions(text: string, m: Message) {
  const at = Array.isArray(m.args?.at) ? (m.args.at as [number, number, string][]) : [];
  const raw = typeof m.args?.text === "string" ? m.args.text : null;
  if (!at.length || raw === null || raw !== text) return text;
  const chars = Array.from(text);
  const out: ReactNode[] = [];
  let from = 0;
  for (const [a, n, id] of [...at].sort((x, y) => x[0] - y[0])) {
    if (a < from || a + n > chars.length) continue;
    if (a > from) out.push(chars.slice(from, a).join(""));
    out.push(<b key={a} className="career-irc-mention" style={{ color: nickColor(id) }}>{chars.slice(a, a + n).join("")}</b>);
    from = a + n;
  }
  if (from < chars.length) out.push(chars.slice(from).join(""));
  return out;
}


function LogLine({ m, c, chan, pick, open }: { m: Message; c: CareerData; chan: string; pick: (id: string) => void; open?: (id: string) => void }) {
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
  // the nick highlight: a line to you (their reply to a line that named them, irc.rs)
  const hl = Array.isArray(m.args?.to) && (m.args.to as unknown[]).includes("you") && m.who !== "you";
  const nick = known ? (
    <button type="button" className="career-irc-who" style={{ color: nickColor(m.who) }} onClick={() => pick(m.who)} onDoubleClick={open ? () => open(m.who) : undefined}>{m.key === "talk.me" ? nickOf(c, m.who) : <>&lt;{nickOf(c, m.who)}&gt;</>}</button>
  ) : (
    <span className="career-irc-who" style={m.who === "you" ? { color: nickColor(m.who) } : undefined}>{m.key === "talk.me" ? nickOf(c, m.who) : <>&lt;{nickOf(c, m.who)}&gt;</>}</span>
  );
  // (/me: "* Vex waves", the action color)
  if (m.key === "talk.me") {
    return (
      <p className={`career-irc-line career-irc-me${hl ? " hl" : ""}`}>
        <span className="career-irc-time">[{clockOf(m.n)}]</span> * {nick} {withMentions(text, m)}
      </p>
    );
  }
  return (
    <p className={`career-irc-line${m.who === "you" ? " you" : ""}${hl ? " hl" : ""}`}>
      <span className="career-irc-time">[{clockOf(m.n)}]</span>{" "}
      {nick}{" "}
      {withMentions(text, m)}
    </p>
  );
}

function Person({ p, c, setView, onQuery }: { p: Player; c: CareerData; setView: (v: View) => void; onQuery?: () => void }) {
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
          {onQuery && <button type="button" className="link inline career-irc-query" onClick={onQuery}>{t("irc.query")}</button>}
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
