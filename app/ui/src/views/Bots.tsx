import { tr } from "../i18n";
import { lazy, Suspense, useEffect, useRef, useState, type ReactNode } from "react";
import { ON_THIS_COMPUTER, targetKey, useActions } from "../api";
import { botsNote, botTarget, type Online, type Setting } from "../types";

/** Keys that move a range input: only these send the new bot count. */
const SLIDER_KEYS = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"];
import { Banner, BusyButton, Info, SectionHead, useCommand, useConfirm } from "../ui";
import { NumBox } from "../numberSlider";
import { SeeAlso } from "../crossLinks";
import { BotCommands } from "./BotCommands";
import { BotSprays } from "./BotSprays";
import { BotTalkStatus, setBotsTab, takeBotsAsk, useBotsAsk, useBotsTab, usePlayVoice, type BotsTab } from "./BotTalk";
import { BotVoices } from "./BotVoices";
import { MICSPAM, MicSpamPage } from "./MicSpam";
import { OrderAsk } from "./OrderFiles";
import { PlayVoice } from "./PlayVoice";
import { openDownloadsPage } from "./Downloads";
import { savedNoteNow, SettingsList, SettingsPage, usePending, WithSaved, type Saved, type SettingsGroup } from "./Settings";
import { SmarterChat } from "./SmarterChat";
import { MemoryLink } from "./botmemory/MemoryLink";
import { useNav } from "../store";
import { scrollToPart, SideNav } from "../SideNav";
import { openPage } from "../hubs";
// Bots › Memory (what bots remember about you): its own chunk, loaded when the tab opens
const MemoryTab = lazy(() => import("./botmemory/BotMemory"));

/** The bot settings' sections, in this order, each setting in the order listed. Talking (how
 *  bots talk: spoken voice and radio callouts, then typed chat)
 *  stays near the top. A setting no section names goes to the mode's own section when it's saved
 *  per mode (Jailbreak's guards, War3's items...), else to Advanced. */
const BOT_SECTIONS: { id: string; cvars: string[]; rest?: "mode" | "other" }[] = [
  { id: "style", cvars: ["bot_difficulty", "gm_autodiff", "gm_botstyle", "gm_mood"] },
  { id: "talking", cvars: ["bot_chatter", "gm_hb_radio", "gm_botchat", "gm_botchat_humans", "gm_botlang", "gm_botlang_mix", "gm_botlang_other", "gm_botchat_deadchat", "gm_botchat_stop", "gm_voice_heard", "gm_memory"] },
  { id: "orders", cvars: ["gm_botchat_obey", "bot_ls_plans", "gm_trail", "bot_defer_to_human", "gm_clans", "bot_allow_rogues"] },
  { id: "skill", cvars: ["gm_hb_reaction", "gm_hb_aim", "gm_hb_mistakes", "gm_hb_hold", "gm_hb_bhop"] },
  {
    id: "hacks",
    cvars: ["gm_hack_occasional", "gm_hack_level", "gm_hack_wall", "gm_hack_aim", "gm_hack_trigger", "gm_hack_spin", "gm_hack_recoil", "gm_hack_spread", "gm_hack_noflash", "gm_hack_wallbang", "gm_hack_bhop", "gm_hack_backtrack"],
  },
  { id: "weapons", cvars: ["gm_bot_weapons", "bot_allow_pistols", "bot_allow_shotguns", "bot_allow_sub_machine_guns", "bot_allow_rifles", "bot_allow_machine_guns", "bot_allow_snipers", "bot_allow_grenades"] },
  { id: "mode", cvars: [], rest: "mode" },
  {
    id: "habits",
    cvars: ["gm_hb_habits", "gm_hb_tilt", "gm_hb_showoff", "gm_hb_disrespect", "gm_hb_sprays", "gm_hb_afk", "gm_bf_bad", "gm_bf_cheeky", "gm_bf_weapons", "gm_bf_spawn", "gm_bf_flashlight", "gm_bf_salute", "gm_bf_look", "gm_bf_celebrate", "gm_bf_breakables", "gm_bf_drop"],
  },
  { id: "team", cvars: ["bot_join_team", "bot_quota_mode", "gm_botjoin", "gm_churn", "gm_atmo_spec", "gm_botping", "gm_regulars", "bot_profile_db"] },
  { id: "voting", cvars: ["gm_botvotes"] },
  { id: "advanced", cvars: ["bot_walk", "bot_stop", "bot_zombie"], rest: "other" },
];

/** Where a bot setting is on your own game's Bots page: its side list item (Jump to's settings) */
export function botPartOf(cvar: string): string {
  if (RESPOND.includes(cvar)) return "ai:respond";
  if (MICSPAM.includes(cvar)) return "micspam";
  const g = BOT_SECTIONS.find((x) => x.cvars.includes(cvar));
  return `bots:${g?.id ?? "advanced"}`;
}

/** Your own game's settings for how bots respond, on its AI & voice tab (a server has them in the
 *  sections above, with the rest). */
const RESPOND = ["gm_botchat_obey", "gm_botchat", "gm_botchat_humans", "gm_voice_heard", "gm_memory"];

/** The Bots page: the game's bots live, or with no game the next game's bot settings. Your own
 *  game's has an AI & voice tab beside them (a server's page has its own).
 *  `talkExtra`: what goes under Talking (a server's pointer to its AI & voice tab).
 *  `waiting`: no game and none set up yet, what to show instead of the settings. */
export function Bots({ data, refresh, talkExtra, waiting }: { data: Online | null; refresh: () => void; talkExtra?: ReactNode; waiting?: ReactNode }) {
  if (targetKey() === "local") return <OwnBots data={data} refresh={refresh} waiting={waiting} />;
  if (data) return <BotsPage data={data} refresh={refresh} talkExtra={talkExtra} />;
  return <WithSaved title={tr("bots:title")}>{(d, saved) => <BotsPage data={d} refresh={refresh} saved={saved} talkExtra={talkExtra} />}</WithSaved>;
}

/** The Bots tab's groups in the list before the page has shown them (its own order) */
const BOT_NAV = ["style", "talking", "orders", "skill", "hacks", "weapons", "habits"];

function OwnBots({ data, refresh, waiting }: { data: Online | null; refresh: () => void; waiting?: ReactNode }) {
  const tab = useBotsTab();
  const tabs: [BotsTab, string][] = [["bots", tr("servers:tabs.bots")], ["ai", tr("servers:tabs.aiVoice")], ["memory", tr("botmemory:tab")], ["micspam", tr("bots:micspam.title")]];
  // (opened on its Memory tab: links, Jump to, the Go menu)
  const focus = useNav((s) => s.focus);
  useEffect(() => {
    if (focus !== "memory" && focus !== "micspam") return;
    useNav.getState().clearFocus();
    setBotsTab(focus as BotsTab, "local");
  }, [focus]);
  // The list down the left: the Bots tab's setting groups (the ones it shows: a mode's own group is
  // headed by the mode's name), the AI & voice blocks, Memory. A group or block opens its tab and
  // scrolls to it.
  const view = useRef<HTMLDivElement>(null);
  const [shown, setShown] = useState<[string, string][] | null>(null);
  useEffect(() => {
    const el = view.current;
    if (!el || tab !== "bots") return;
    const read = () => {
      const found = [...el.querySelectorAll<HTMLElement>("section[data-group]")]
        .filter((g) => BOT_NAV.includes(g.dataset.group!) || g.dataset.group === "mode")
        .map((g) => [g.dataset.group!, g.querySelector("h3")?.textContent?.trim() ?? ""] as [string, string]);
      if (found.length) setShown((was) => (JSON.stringify(was) === JSON.stringify(found) ? was : found));
    };
    read();
    const watch = new MutationObserver(read);
    watch.observe(el, { childList: true, subtree: true });
    return () => watch.disconnect();
  }, [tab]);
  const botGroups: [string, string][] = shown ?? BOT_NAV.map((id) => [id, id === "talking" ? tr("bots:talking.title") : tr(`bots:sections.${id}`)]);
  const aiParts: [string, string][] = [["chat", tr("bots:smartChat.title")], ["voices", tr("bots:botVoices.title")], ["voice", tr("misc:playVoice.use")], ["commands", tr("misc:botCommands.title")], ["respond", tr("bots:respond.title")]];
  const aiLabel = (id: string) => aiParts.find(([x]) => x === id)![1];
  const [part, setPart] = useState("");
  const first = tab === "bots" ? botGroups[0]?.[0] ?? "" : tab === "ai" ? aiParts[0][0] : "";
  const at = part && (tab === "bots" ? botGroups.some(([id]) => id === part) : tab === "ai" ? aiParts.some(([id]) => id === part) : false) ? part : first;
  const ask = useConfirm();
  const pick = (id: string) => {
    // (Who they are: Bot people and Bot chat are pages of their own)
    if (id.startsWith("go:")) return void openPage(id.slice(3), ask);
    const [t, p = ""] = id.split(":") as [BotsTab, string?];
    // (another tab's first part: that tab opens at its top, the list where it was)
    const opensTop = t !== tab && (t === "micspam" || p === (t === "bots" ? botGroups[0]?.[0] : aiParts[0][0]));
    setBotsTab(t);
    setPart(p);
    if (p && !opensTop) scrollToPart(t === "bots" ? `.bots-view section[data-group="${p}"]` : `.bots-view [data-ai="${p}"]`);
  };
  const asked = useBotsAsk();
  // (the keeping-it-there timer lives past the ask being taken, until the page closes)
  const keeping = useRef<() => void>(() => undefined);
  useEffect(() => () => keeping.current(), []);
  useEffect(() => {
    if (!asked) return;
    takeBotsAsk();
    pick(asked);
    // kept there for a moment: the blocks above it load and grow, and the page may be put back at
    // its top as it opens; it stops as soon as you scroll or click yourself
    const [t, p] = asked.split(":");
    if (!p) return;
    keeping.current();
    const sel = t === "bots" ? `.bots-view section[data-group="${p}"]` : `.bots-view [data-ai="${p}"]`;
    const box = document.querySelector(".content");
    let yours = false;
    const mine = () => void (yours = true);
    const events = ["wheel", "keydown", "pointerdown", "touchstart"] as const;
    events.forEach((e) => box?.addEventListener(e, mine, { passive: true }));
    const started = Date.now();
    const stop = () => {
      clearInterval(keep);
      events.forEach((e) => box?.removeEventListener(e, mine));
    };
    const keep = setInterval(() => {
      const el = document.querySelector(sel);
      if (yours || !el || !box || Date.now() - started > 3000) return stop();
      const off = el.getBoundingClientRect().top - box.getBoundingClientRect().top;
      // (the page itself, not the window around it)
      if (Math.abs(off) > 60 && box.scrollHeight - box.clientHeight > box.scrollTop + 5) box.scrollTo({ top: box.scrollTop + off - 12 });
    }, 250);
    keeping.current = stop;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [asked]);
  return (
    <div>
      <SectionHead docs={tab === "bots" ? "bot-settings" : tab === "micspam" ? "mic-spammers" : tab === "memory" ? "bot-memory" : "talking-to-bots"} title={tr("bots:title")} see={<SeeAlso from="bots" />} />
      <SideNav
        className="bots-nav"
        viewClassName="bots-view"
        viewRef={view}
        label={tr("bots:title")}
        current={tab === "memory" || tab === "micspam" ? tab : `${tab}:${at}`}
        onPick={pick}
        // (grouped by who's talking, the UX audit's P4: what bots say, what you say to them; the
        // ids are the tabs' and parts' as before, so links, Jump to and the index still find them)
        groups={[
          { id: "bots", label: tr("bots:nav.howTheyPlay"), items: botGroups.filter(([id]) => id !== "talking").map(([id, label]) => ({ id: `bots:${id}`, label })) },
          { id: "say", label: tr("bots:nav.whatBotsSay"), items: [
            ...botGroups.filter(([id]) => id === "talking").map(([id, label]) => ({ id: `bots:${id}`, label })),
            { id: "ai:chat", label: aiLabel("chat") },
            { id: "ai:voices", label: aiLabel("voices") },
            { id: "micspam", label: tabs[3][1] },
          ] },
          { id: "you", label: tr("bots:nav.whatYouSay"), items: [
            { id: "ai:voice", label: aiLabel("voice") },
            { id: "ai:commands", label: aiLabel("commands") },
            { id: "ai:respond", label: aiLabel("respond") },
          ] },
          { id: "who", label: tr("bots:nav.whoTheyAre"), items: [
            ...(ON_THIS_COMPUTER ? [{ id: "go:tools:people", label: tr("bots:nav.botPeople") }, { id: "go:tools:botchat", label: tr("bots:nav.botChat") }] : []),
            { id: "memory", label: tabs[2][1] },
          ] },
        ]}
      >
      <div data-bots-tab={tab}>
      {tab === "micspam" ? (
        data ? <MicSpamPage data={data} refresh={refresh} /> : (waiting ?? <WithSaved>{(d, saved) => <MicSpamPage data={d} refresh={refresh} saved={saved} />}</WithSaved>)
      ) : tab === "memory" ? (
        <Suspense fallback={<p className="muted" aria-live="polite"><span className="spinner" aria-hidden="true" />{tr("bots:openingMemory")}</p>}>
          <MemoryTab />
        </Suspense>
      ) : tab === "ai" ? (
        <div>
          {ON_THIS_COMPUTER && (
            <p className="muted small dl-link">
              <button type="button" className="link" onClick={openDownloadsPage}>{tr("downloads:linkBots")}</button>
            </p>
          )}
          {/* (in the list's order: what bots say, then what you say to them) */}
          <div data-ai="chat"><SmarterChat /></div>
          <div data-ai="voices"><BotVoices talk={data ? <Talk data={data} refresh={refresh} /> : !waiting && <WithSaved>{(d, saved) => <Talk data={d} refresh={refresh} saved={saved} />}</WithSaved>} /></div>
          <div data-ai="voice"><PlayVoice /></div>
          <OrderAsk />
          <div data-ai="commands"><BotCommands folded /></div>
          <div data-ai="respond">{data ? <Respond data={data} refresh={refresh} /> : !waiting && <WithSaved>{(d, saved) => <Respond data={d} refresh={refresh} saved={saved} />}</WithSaved>}</div>
        </div>
      ) : data ? (
        <BotsPage data={data} refresh={refresh} own />
      ) : (
        waiting ?? <WithSaved>{(d, saved) => <BotsPage data={d} refresh={refresh} saved={saved} own />}</WithSaved>
      )}
      </div>
      </SideNav>
    </div>
  );
}

/** Your own game's respond settings: without "Show what voice heard" where this computer has no
 *  voice commands (playvoice.rs supported: every app now; the speech page's own check adds AVX2) */
function useRespond(): string[] {
  const voice = usePlayVoice(60_000);
  return voice.data?.supported === false ? RESPOND.filter((c) => c !== "gm_voice_heard") : RESPOND;
}

/** How bots respond to what you say, spoken or typed. */
function Respond({ data, refresh, saved }: { data: Online; refresh: () => void; saved?: Saved }) {
  const respond = useRespond();
  const only = { ...data, settings: data.settings.filter((s) => respond.includes(s.cvar)) };
  return <SettingsList data={only} cat={1} refresh={refresh} saved={saved} groups={[{ id: "respond", title: tr("bots:respond.title"), note: saved ? savedNoteNow() : undefined, cvars: respond, extra: <MemoryLink /> }]} />;
}

/** Talk vs type for your own game (or its next game), in the Bot voices block */
function Talk({ data, refresh, saved }: { data: Online; refresh: () => void; saved?: Saved }) {
  const s = data.settings.find((x) => x.cvar === "gm_botvoice_talk");
  return s?.visible ? <TalkSlider setting={s} refresh={refresh} nextGame={saved} /> : null;
}

/** `own`: your own game's, under its tabs. */
function BotsPage({ data, refresh, saved, talkExtra, own = false }: { data: Online; refresh: () => void; saved?: Saved; talkExtra?: ReactNode; own?: boolean }) {
  const respond = useRespond();
  const ask = useConfirm();
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const key = (what: string) => `bots:${targetKey()}:${what}`;
  const bots = (what: string, label: string) => act(key(what), () => run("gm_bots", [what]), label);
  const st = data.state;
  const personality = data.settings.find((s) => s.cvar === "gm_personality");
  const women = data.settings.find((s) => s.cvar === "gm_women");
  const talk = data.settings.find((s) => s.cvar === "gm_botvoice_talk");
  // the bot count asked for (not the bots playing, which can lag behind or wait for people)
  const target = botTarget(st);
  const note = botsNote(st);
  // where the slider is while it's being moved, before anything is sent
  const [draft, setDraft] = useState<number | null>(null);
  // the count just sent, shown until the game reports it (or a few seconds pass)
  const [want, setWant] = useState<{ n: number; at: number } | null>(null);
  // the newest count to send, for the send that's going (it sends again if this changed)
  const wantN = useRef<number | null>(null);
  useEffect(() => {
    if (!want) return;
    if (want.n === target) return setWant(null);
    const t = setTimeout(() => setWant(null), Math.max(0, 4000 - (Date.now() - want.at)));
    return () => clearTimeout(t);
  }, [want, target]);
  const count = draft ?? want?.n ?? target;
  const settle = useRef(0);
  useEffect(() => () => clearTimeout(settle.current), []);
  const countBusy = busy(key("count"));
  /** Sends a new count, unless it's what's already asked for. A count picked while one is
   *  on its way goes right after it, so the last one picked is the one that sticks. */
  const sendCount = (n: number) => {
    clearTimeout(settle.current);
    setDraft(null);
    if (n === (wantN.current ?? want?.n ?? target)) return;
    wantN.current = n;
    setWant({ n, at: Date.now() });
    act(key("count"), async () => {
      let sent: number | null = null;
      try {
        while (wantN.current !== null && wantN.current !== sent) {
          sent = wantN.current;
          if (!(await (saved ? saved.setBots(sent) : run("gm_bots", ["count", String(sent)], true)))) {
            setWant(null);
            return;
          }
        }
      } finally {
        wantN.current = null;
      }
    }, tr("bots:countSaving"));
  };
  const learning = st.navleft > 0;
  // learning one map doesn't show in navleft: remember it was started until the map has its nav
  const [learnStarted, setLearnStarted] = useState<Record<string, boolean>>({});
  const learnSent = !!learnStarted[st.map] && !st.nav && !learning;
  const learn = () => act(key("learn"), async () => {
    if (await run("gm_nav", ["learn"])) setLearnStarted((l) => ({ ...l, [st.map]: true }));
  }, tr("bots:learning", { map: st.map }));
  const most = Math.max(1, st.maxplayers - 1);
  /** One more or one fewer, for the buttons beside the slider (easier than dragging on a phone). */
  const step = (d: number) => {
    const n = Math.min(most, Math.max(0, count + d));
    if (n === count) return;
    clearTimeout(settle.current);
    setDraft(n);
    settle.current = window.setTimeout(() => sendCount(n), 500);
  };

  const resetShared = async () => {
    if (!(await ask(tr("bots:resetAsk"), { ok: tr("bots:reset"), danger: true }))) return;
    act(key("resetshared"), () => (saved ? saved.reset("shared") : run("gm_match", ["resetshared"])), tr("bots:resettingShared"));
  };

  const sections: SettingsGroup[] = BOT_SECTIONS.map((g) => ({
    ...g,
    cvars: own ? g.cvars.filter((c) => !RESPOND.includes(c)) : g.cvars,
    // (the mode's own section is headed by the mode's name)
    title: g.id === "mode" ? undefined : g.id === "talking" ? tr("bots:talking.title") : tr(`bots:sections.${g.id}`),
    // (in a game, difficulty's note sits with it, not at the top of the page)
    note: g.id === "talking" ? tr("bots:talking.note") : g.id === "style" && !saved ? tr("bots:note") : undefined,
    // where AI Conversation and voice are, and how they're set
    // (a server's Talk vs type is here; your own game's is with Bot voices on the AI & voice tab)
    extra: g.id === "talking" ? (own ? <BotTalkStatus lead /> : <>{talk?.visible && <TalkSlider setting={talk} refresh={refresh} nextGame={saved} />}{talkExtra}</>) : g.id === "habits" ? <BotSprays /> : undefined,
    words: own && g.id === "talking" ? [tr("servers:tabs.aiVoice"), tr("bots:smartChat.title"), tr("misc:voice.title"), tr("misc:playVoice.use"), tr("misc:playVoice.ptt"), tr("misc:playVoice.mic"), tr("misc:voiceChoice.model")].join(" ") : undefined,
  }));
  // (on the AI & voice tab; the filter here still finds them)
  if (own) sections.push({ id: "respond", title: tr("servers:tabs.aiVoice"), cvars: [...respond, "gm_botvoice_talk"], searchOnly: true });
  // (their own page, Bots › Mic spammers; the filter here still finds them)
  sections.push({ id: "micspam", title: tr("bots:micspam.title"), cvars: MICSPAM, searchOnly: true });

  return (
    <div className="stack">
    <SettingsPage docs="bot-settings" title={tr("bots:title")} note="" data={data} cat={1} refresh={refresh} pickMode saved={saved} groups={sections} headed={own}>
      {!saved && !st.nav && !learning && !learnSent && (
        <Banner action={<BusyButton className="btn primary" busy={busy(key("learn"))} label={tr("bots:learn")} busyLabel={tr("bots:starting")} onClick={learn} />}>
          {tr("bots:unknownMap", { map: st.map })}
        </Banner>
      )}
      {!saved && (st.learn ?? -1) >= 0 && <Banner><span className="spinner" aria-hidden="true" />{tr("bots:learningStep", { map: st.map, step: st.learnstep || tr("bots:working"), pct: st.learn })}</Banner>}
      {!saved && learnSent && (st.learn ?? -1) < 0 && <Banner><span className="spinner" aria-hidden="true" />{tr("bots:learningSent", { map: st.map })}</Banner>}
      {!saved && learning && <Banner><span className="spinner" aria-hidden="true" />{tr("bots:learningBatch", { map: st.map, count: st.navleft })}</Banner>}
      <div className="slider-row">
        <label htmlFor="botCount">{tr("bots:count")}<Info text={tr("bots:countInfo")} /></label>
        <div className="slider-step">
        <button type="button" className="btn step" aria-label={tr("bots:fewer")} disabled={countBusy || count <= 0} aria-busy={countBusy || undefined} onClick={() => step(-1)}>−</button>
        <input
          id="botCount"
          type="range"
          min={0}
          max={most}
          value={count}
          aria-describedby={note ? "botCountNote" : undefined}
          onChange={(e) => {
            const n = +e.target.value;
            setDraft(n);
            // screen readers and switch controls change it without pointer or key events:
            // a quiet moment sends it too
            clearTimeout(settle.current);
            settle.current = window.setTimeout(() => sendCount(n), 700);
          }}
          // (a tap without moving sends nothing: it's the same count)
          onPointerUp={() => sendCount(count)}
          onPointerCancel={() => {
            clearTimeout(settle.current);
            setDraft(null);
          }}
          onKeyUp={(e) => SLIDER_KEYS.includes(e.key) && sendCount(count)}
        />
        <button type="button" className="btn step" aria-label={tr("bots:more")} disabled={countBusy || count >= most} aria-busy={countBusy || undefined} onClick={() => step(1)}>+</button>
        </div>
        <span className="slider-out">
          <NumBox
            value={count}
            min={0}
            max={most}
            label={tr("bots:count")}
            busy={countBusy}
            describedBy={note ? "botCountNote" : undefined}
            onChange={sendCount}
            // (arrows: as the + and - buttons, sent after a short quiet moment)
            onStep={(n) => step(n - count)}
          />
        </span>
        <span className="muted" aria-live="polite" id="botCountNote">
          {countBusy ? (
            <>
              <span className="spinner" aria-hidden="true" />
              {tr("bots:saving")}
            </>
          ) : (
            note
          )}
        </span>
        {saved ? (
          <p className="muted small-note">{tr("bots:liveOnly")}</p>
        ) : (
        <div className="row">
          <BusyButton busy={busy(key("addt"))} label={tr("bots:addT")} busyLabel={tr("bots:adding")} onClick={() => bots("addt", tr("bots:addingT"))} />
          <BusyButton busy={busy(key("addct"))} label={tr("bots:addCT")} busyLabel={tr("bots:adding")} onClick={() => bots("addct", tr("bots:addingCT"))} />
          <BusyButton busy={busy(key("kill"))} label={tr("bots:killAll")} busyLabel={tr("bots:killing")} onClick={() => bots("kill", tr("bots:killingAll"))} />
          <BusyButton className="btn danger" busy={busy(key("kick"))} label={tr("bots:kickAll")} busyLabel={tr("bots:kicking")} onClick={async () => (await ask(tr("bots:kickAsk"), { ok: tr("bots:kickAll"), danger: true })) && bots("kick", tr("bots:kickingAll"))} />
          <Info text={tr("bots:killInfo")} />
        </div>
        )}
      </div>
      {personality?.visible ? <PersonalitySlider setting={personality} refresh={refresh} nextGame={saved} /> : null}
      {women?.visible ? <WomenSlider setting={women} refresh={refresh} nextGame={saved} /> : null}
    </SettingsPage>
    {!own && <BotCommands />}
    {/* resetting goes last, as on Rules and Mods */}
    <div className="panel row between">
      <div>
        <b>{tr("bots:resetTitle")}</b>
        <p className="muted">{tr("bots:resetNote")}</p>
      </div>
      <BusyButton className="btn danger" busy={busy(key("resetshared"))} label={tr("bots:reset")} busyLabel={tr("bots:resetting")} onClick={resetShared} />
    </div>
    </div>
  );
}

/** A few words for a personality strength (gm_personality, percent). */
function strengthId(v: number) {
  return v <= 0 ? "plain" : v < 100 ? "mild" : v === 100 ? "normal" : v < 200 ? "strong" : "exaggerated";
}
function strength(v: number) {
  return tr(`bots:personality.${strengthId(v)}`);
}

/** How strongly the bots' personalities show (gm_personality, 0 to 200 percent). */
function PersonalitySlider({ setting, refresh, nextGame }: { setting: Setting; refresh: () => void; nextGame?: Saved }) {
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const pending = usePending();
  const key = `settings:${targetKey()}:${nextGame ? "saved:" : ""}gm_personality`;
  const saved = Math.min(200, Math.max(0, Math.round(Number(pending.value(setting.cvar, setting.value)) || 0)));
  const [draft, setDraft] = useState<number | null>(null);
  const value = draft ?? saved;
  const settle = useRef(0);
  // the newest value to send, for the save that's going (it sends again if this changed)
  const next = useRef<number | null>(null);
  const save = (n: number) => {
    clearTimeout(settle.current);
    setDraft(null);
    if (n === (next.current ?? saved)) return;
    next.current = n;
    pending.set(setting.cvar, String(n));
    act(key, async () => {
      let sent: number | null = null;
      try {
        while (next.current !== null && next.current !== sent) {
          sent = next.current;
          if (!(await (nextGame ? nextGame.save(setting.cvar, String(sent)) : run("gm_set", [setting.cvar, String(sent)], true)))) {
            pending.clear(setting.cvar);
            return;
          }
        }
      } finally {
        next.current = null;
      }
    }, tr("bots:personality.saving"));
  };
  const saving = busy(key);
  /** the slider moved (or an arrow in the box): sent after a quiet moment, or when it's let go */
  const slide = (n: number) => {
    setDraft(n);
    // screen readers and switch controls change it without pointer or key events
    clearTimeout(settle.current);
    settle.current = window.setTimeout(() => save(n), 700);
  };
  return (
    <div className="slider-row wide-out">
      <label htmlFor="botPersonality">
        {tr("bots:personality.label")}
        <Info text={tr("bots:personality.info")} />
      </label>
      <div className="slider-step">
        <input
          id="botPersonality"
          type="range"
          min={0}
          max={200}
          step={10}
          value={value}
          // stays usable while saving, so it keeps focus: a newer value goes after the save
          aria-busy={saving || undefined}
          aria-valuetext={tr(`bots:personality.valueText.${strengthId(value)}`, { value })}
          onChange={(e) => slide(+e.target.value)}
          onPointerUp={() => save(value)}
          onKeyUp={(e) => SLIDER_KEYS.includes(e.key) && save(value)}
        />
      </div>
      <span className="slider-out">
        <NumBox
          value={value}
          min={0}
          max={200}
          step={10}
          suffix="%"
          label={tr("bots:personality.label")}
          valueText={tr(`bots:personality.valueText.${strengthId(value)}`, { value })}
          busy={saving}
          onChange={save}
          onStep={slide}
        />
      </span>
      <span className="muted" aria-live="polite">
        {saving ? (
          <>
            <span className="spinner" aria-hidden="true" />
            {tr("bots:saving")}
          </>
        ) : (
          strength(value)
        )}
      </span>
    </div>
  );
}

/** Talk vs type (gm_botvoice_talk): the percent of the bots' chat lines said on the voice chat instead
 *  of typed. Each bot's mic habit moves around it (gm_botvoice). Saved like Men and women. */
export function TalkSlider({ setting, refresh, nextGame }: { setting: Setting; refresh: () => void; nextGame?: Saved }) {
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const pending = usePending();
  const key = `settings:${targetKey()}:${nextGame ? "saved:" : ""}gm_botvoice_talk`;
  const saved = Math.min(100, Math.max(0, Math.round(Number(pending.value(setting.cvar, setting.value)) || 0)));
  const [draft, setDraft] = useState<number | null>(null);
  const value = draft ?? saved;
  const settle = useRef(0);
  useEffect(() => () => clearTimeout(settle.current), []);
  const next = useRef<number | null>(null);
  const save = (n: number) => {
    clearTimeout(settle.current);
    setDraft(null);
    if (n === (next.current ?? saved)) return;
    next.current = n;
    pending.set(setting.cvar, String(n));
    act(key, async () => {
      let sent: number | null = null;
      try {
        while (next.current !== null && next.current !== sent) {
          sent = next.current;
          if (!(await (nextGame ? nextGame.save(setting.cvar, String(sent)) : run("gm_set", [setting.cvar, String(sent)], true)))) {
            pending.clear(setting.cvar);
            return;
          }
        }
      } finally {
        next.current = null;
      }
    }, tr("bots:talk.saving"));
  };
  const saving = busy(key);
  const slide = (n: number) => {
    setDraft(n);
    clearTimeout(settle.current);
    settle.current = window.setTimeout(() => save(n), 700);
  };
  const mix = value <= 0 ? tr("bots:talk.never") : value >= 100 ? tr("bots:talk.always") : tr("bots:talk.mix", { talk: value, type: 100 - value });
  return (
    <div className="slider-row wide-out" data-talk>
      <label htmlFor="botTalk">
        {tr("bots:talk.label")}
        <Info text={tr("bots:talk.info")} />
      </label>
      <div className="slider-step">
        <span className="muted" aria-hidden="true">{tr("bots:talk.type")}</span>
        <input
          id="botTalk"
          type="range"
          min={0}
          max={100}
          step={5}
          value={value}
          aria-busy={saving || undefined}
          aria-valuetext={mix}
          onChange={(e) => slide(+e.target.value)}
          onPointerUp={() => save(value)}
          onKeyUp={(e) => SLIDER_KEYS.includes(e.key) && save(value)}
        />
        <span className="muted" aria-hidden="true">{tr("bots:talk.talk")}</span>
      </div>
      {/* (the box is the share that's talked: the words beside it say both) */}
      <span className="slider-out">
        <NumBox value={value} min={0} max={100} step={5} suffix="%" label={tr("bots:talk.label")} valueText={mix} busy={saving} onChange={save} onStep={slide} />
      </span>
      <span className="muted" aria-live="polite">
        {saving ? (
          <>
            <span className="spinner" aria-hidden="true" />
            {tr("bots:saving")}
          </>
        ) : (
          mix
        )}
      </span>
    </div>
  );
}

/** Men and women among the bots (gm_women, the percent who are women; gm_people). Each bot is
 *  one or the other by its name, the same every game: moving it toward Women only makes more of
 *  them women, it never swaps who is who. Its voice and how it talks follow. */
function WomenSlider({ setting, refresh, nextGame }: { setting: Setting; refresh: () => void; nextGame?: Saved }) {
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const pending = usePending();
  const key = `settings:${targetKey()}:${nextGame ? "saved:" : ""}gm_women`;
  const saved = Math.min(100, Math.max(0, Math.round(Number(pending.value(setting.cvar, setting.value)) || 0)));
  const [draft, setDraft] = useState<number | null>(null);
  const value = draft ?? saved;
  const settle = useRef(0);
  useEffect(() => () => clearTimeout(settle.current), []);
  // the newest value to send, for the save that's going (it sends again if this changed)
  const next = useRef<number | null>(null);
  const save = (n: number) => {
    clearTimeout(settle.current);
    setDraft(null);
    if (n === (next.current ?? saved)) return;
    next.current = n;
    pending.set(setting.cvar, String(n));
    act(key, async () => {
      let sent: number | null = null;
      try {
        while (next.current !== null && next.current !== sent) {
          sent = next.current;
          if (!(await (nextGame ? nextGame.save(setting.cvar, String(sent)) : run("gm_set", [setting.cvar, String(sent)], true)))) {
            pending.clear(setting.cvar);
            return;
          }
        }
      } finally {
        next.current = null;
      }
    }, tr("bots:women.saving"));
  };
  const saving = busy(key);
  const slide = (n: number) => {
    setDraft(n);
    clearTimeout(settle.current);
    settle.current = window.setTimeout(() => save(n), 700);
  };
  const mix = tr("bots:women.mix", { men: 100 - value, women: value });
  return (
    <div className="slider-row wide-out">
      <label htmlFor="botWomen">
        {tr("bots:women.label")}
        <Info text={tr("bots:women.info")} />
      </label>
      <div className="slider-step">
        <span className="muted" aria-hidden="true">{tr("bots:women.men")}</span>
        <input
          id="botWomen"
          type="range"
          min={0}
          max={100}
          step={5}
          value={value}
          aria-busy={saving || undefined}
          aria-valuetext={mix}
          onChange={(e) => slide(+e.target.value)}
          onPointerUp={() => save(value)}
          onKeyUp={(e) => SLIDER_KEYS.includes(e.key) && save(value)}
        />
        <span className="muted" aria-hidden="true">{tr("bots:women.women")}</span>
      </div>
      {/* (the box is the share of women: the words beside it say both) */}
      <span className="slider-out">
        <NumBox value={value} min={0} max={100} step={5} suffix="%" label={tr("bots:women.label")} valueText={mix} busy={saving} onChange={save} onStep={slide} />
      </span>
      <span className="muted" aria-live="polite">
        {saving ? (
          <>
            <span className="spinner" aria-hidden="true" />
            {tr("bots:saving")}
          </>
        ) : (
          mix
        )}
      </span>
    </div>
  );
}
