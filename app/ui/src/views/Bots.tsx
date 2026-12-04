import { tr } from "../i18n";
import { useEffect, useRef, useState, type ReactNode } from "react";
import { targetKey, useActions } from "../api";
import { botsNote, botTarget, type Online, type Setting } from "../types";

/** Keys that move a range input: only these send the new bot count. */
const SLIDER_KEYS = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End", "PageUp", "PageDown"];
import { Banner, BusyButton, Info, useCommand, useConfirm } from "../ui";
import { BotCommands } from "./BotCommands";
import { SettingsPage, usePending, WithSaved, type Saved, type SettingsGroup } from "./Settings";
import { SmarterChat } from "./SmarterChat";

/** Everything about how bots talk, together under Talking near the top of the bot settings (the
 *  game's SETTINGS table lists them in this order too, after the core ones, for F3): spoken
 *  voice and radio callouts, then typed chat. AI Conversation (your own game) goes under them. */
export const TALK_CVARS = ["bot_chatter", "gm_hb_radio", "gm_botchat", "gm_botchat_humans", "gm_botchat_obey", "gm_botchat_deadchat", "gm_botchat_stop"];

/** The Bots page: the game's bots live, or with no game the next game's bot settings.
 *  `talkExtra`: what goes under Talking (a server's pointer to its AI & voice tab). */
export function Bots({ data, refresh, talkExtra }: { data: Online | null; refresh: () => void; talkExtra?: ReactNode }) {
  if (data) return <BotsPage data={data} refresh={refresh} talkExtra={talkExtra} />;
  return <WithSaved title={tr("bots:title")}>{(d, saved) => <BotsPage data={d} refresh={refresh} saved={saved} talkExtra={talkExtra} />}</WithSaved>;
}

function BotsPage({ data, refresh, saved, talkExtra }: { data: Online; refresh: () => void; saved?: Saved; talkExtra?: ReactNode }) {
  const ask = useConfirm();
  const run = useCommand(refresh);
  const { run: act, busy } = useActions();
  const key = (what: string) => `bots:${targetKey()}:${what}`;
  const bots = (what: string, label: string) => act(key(what), () => run("gm_bots", [what]), label);
  const st = data.state;
  const personality = data.settings.find((s) => s.cvar === "gm_personality");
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

  const talk: SettingsGroup = {
    cvars: TALK_CVARS,
    title: tr("bots:talking.title"),
    note: tr("bots:talking.note"),
    // your own game's AI Conversation (a server's is on its AI & voice tab)
    extra: targetKey() === "local" ? <SmarterChat embedded /> : talkExtra,
  };

  return (
    <div className="stack">
    <SettingsPage docs="bot-settings" title={tr("bots:title")} note={saved ? "" : tr("bots:note")} data={data} cat={1} refresh={refresh} pickMode saved={saved} group={talk}>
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
        <output htmlFor="botCount">{count}</output>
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
    </SettingsPage>
    <BotCommands />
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
          onChange={(e) => {
            const n = +e.target.value;
            setDraft(n);
            // screen readers and switch controls change it without pointer or key events
            clearTimeout(settle.current);
            settle.current = window.setTimeout(() => save(n), 700);
          }}
          onPointerUp={() => save(value)}
          onKeyUp={(e) => SLIDER_KEYS.includes(e.key) && save(value)}
        />
      </div>
      <output htmlFor="botPersonality">{value}%</output>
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
