// Bot voice commands in your own game (playvoice.rs): the app hears the host's microphone while
// the game hosts a map from Play (the game's own server has no voice feed). Under AI Conversation
// on the Bots page, and on its own before a game runs. Off, Always on or Push to talk; the key for
// push to talk (the game's own voice key unless another is picked); the microphone with its level;
// what it heard. The computer only: the microphone is this computer's.

import { useCallback, useEffect, useRef, useState } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { Info, Segmented, useConfirm, useToast } from "../ui";
import { serverText, tr, type Vars } from "../i18n";
import { ModelLine, Progress, size, type Line } from "./SmarterChat";
import { DocsLink } from "./DocsLink";
import { VoiceChoice, type VoiceChoiceInfo } from "./VoiceChoice";
import { keyFromCode, keyLabel, MOUSE } from "./tools/playercfg/catalog";
import "./PlayVoice.css";

type Mode = "off" | "always" | "ptt";
type Status = {
  mode: Mode;
  /** the push-to-talk key in use, the one picked ("" for the voice key), and the game's voice key */
  key: string;
  picked_key: string;
  voice_key: string;
  mic: string;
  asked: boolean;
  supported: boolean;
  program: boolean;
  mac: boolean;
  installed: boolean;
  installing: boolean;
  progress: number;
  install_error: string | null;
  model_bytes: number;
  game: boolean;
  hosting: boolean;
  running: boolean;
  ready: boolean;
  talking: boolean;
  ptt: boolean;
  level: number;
  metering: boolean;
  mic_name: string;
  heard: string[];
  log: string[];
  silent: boolean;
  error: { error: string } | null;
  /** the language and speech model (voice.rs), shared with servers' voice */
  choice?: VoiceChoiceInfo;
};
type Mic = { name: string; default: boolean };
type Reply = Omit<Partial<Status>, "error"> & { error?: string | { error: string } | null };

const tx = (k: string, v?: Vars) => tr(`misc:playVoice.${k}`, v);
const post = (path: string, body: unknown) => postJson<Reply>(path, body).catch((): Reply => ({ error: tr("misc:voice.unreachable") }));
/** A reply's own error (not voice's status error, which is an object). */
const replyError = (r: Reply) => (typeof r.error === "string" ? r.error : "");

function statusLine(st: Status, saving: boolean): Line {
  if (saving) return { text: tr("misc:voice.saving"), tone: "", spin: true };
  if (st.mode === "off") return { text: tr("misc:voice.off"), tone: "" };
  if (st.installing) return { text: tr("misc:voice.turnsOnAfter"), tone: "", spin: true };
  if (!st.installed) return { text: st.install_error ? serverText({ error: st.install_error }) : tx("needsModels"), tone: "err" };
  if (st.silent) return { text: st.mac ? tx("silentMac") : tx("silentWindows"), tone: "err" };
  if (st.error) return { text: tx("notWorking", { reason: serverText(st.error) }), tone: "err" };
  if (!st.running) return { text: st.hosting ? tx("starting") : tx("waiting"), tone: "", spin: st.hosting };
  if (!st.ready) return { text: tx("starting"), tone: "", spin: true };
  if (st.talking) return { text: tx("hearing"), tone: "ok" };
  return st.mode === "ptt" ? { text: tx("pttReady", { key: keyLabel(st.key) }), tone: "ok" } : { text: tx("listening"), tone: "ok" };
}

/** The push-to-talk key: shows it, or waits for one (keyboard or mouse button). */
function KeyPick({ value, onPick }: { value: string; onPick: (k: string) => void }) {
  const [waiting, setWaiting] = useState(false);
  const btn = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!waiting) return;
    const done = (k: string | null) => {
      setWaiting(false);
      if (k) onPick(k);
    };
    const key = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      done(e.code === "Escape" ? null : keyFromCode(e.code));
    };
    const mouse = (e: MouseEvent) => {
      // (the click that started waiting isn't a pick, and the left button shoots)
      if (e.button === 0) return;
      e.preventDefault();
      done(MOUSE[e.button] ?? null);
    };
    const menu = (e: MouseEvent) => e.preventDefault();
    window.addEventListener("keydown", key, true);
    window.addEventListener("mousedown", mouse, true);
    window.addEventListener("contextmenu", menu, true);
    return () => {
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("mousedown", mouse, true);
      window.removeEventListener("contextmenu", menu, true);
    };
  }, [waiting, onPick]);
  return (
    <button ref={btn} type="button" className={`btn small pv-key${waiting ? " waiting" : ""}`} aria-label={tx("keyButton", { key: keyLabel(value) })} onClick={() => setWaiting((w) => !w)} onBlur={() => setWaiting(false)}>
      {waiting ? tx("pressKey") : keyLabel(value)}
    </button>
  );
}

function PlayVoiceBlock() {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [st, setSt] = useState<Status | null>(null);
  const [mics, setMics] = useState<Mic[]>([]);
  const [testing, setTesting] = useState(false);
  const saving = busy("playvoice:save");

  const load = useCallback(async () => {
    const r = await getJsonAt<Status>("/api/playvoice", null).catch(() => null);
    if (r && r.mode) setSt(r);
  }, []);
  // faster while there's a level to show
  const fast = useRef(false);
  fast.current = !!st && (st.running || st.metering || testing || st.installing);
  useEffect(() => {
    let t = 0;
    let live = true;
    const tick = async () => {
      if (!document.hidden) await load();
      if (live) t = window.setTimeout(tick, fast.current ? 250 : 2000);
    };
    tick();
    return () => {
      live = false;
      window.clearTimeout(t);
    };
  }, [load]);
  const loadMics = useCallback(() => {
    getJsonAt<{ mics: Mic[] }>("/api/playvoice/mics", null)
      .then((r) => setMics(r.mics ?? []))
      .catch(() => null);
  }, []);
  useEffect(loadMics, [loadMics]);
  // the meter alone, while testing (kept going every 2 s; it stops by itself when the page goes)
  useEffect(() => {
    if (!testing) return;
    const keep = () => post("/api/playvoice/meter", {});
    keep();
    const t = window.setInterval(keep, 2000);
    return () => {
      clearInterval(t);
      post("/api/playvoice/meter", { stop: true });
    };
  }, [testing, st?.mic]);
  // (voice starting takes the microphone over from the test)
  useEffect(() => {
    if (st?.running) setTesting(false);
  }, [st?.running]);

  const save = (body: Partial<Pick<Status, "mode" | "mic" | "asked">> & { key?: string }) =>
    run("playvoice:save", async () => {
      const r = await post("/api/playvoice", body);
      if (replyError(r)) toast(serverText(r), true);
      else if (r.mode) setSt(r as Status);
    }, tr("misc:voice.saving"));

  if (!st) return null;

  const head = (
    <div className="sc-sub-head">
      <h4>
        {tr("misc:voice.title")} <DocsLink to="voice-play" what={tr("misc:voice.title")} />
      </h4>
      <p className="muted small-note">
        {tx("note")} <Info text={tx("privacy")} />
      </p>
    </div>
  );
  if (!st.supported || !st.program) {
    return (
      <section className="sc-embedded play-voice">
        {head}
        <p className="muted">{st.supported ? tx("noProgram") : tx("unsupported")}</p>
      </section>
    );
  }

  const pickMode = async (m: string) => {
    const mode = m as Mode;
    if (mode === st.mode) return;
    // the first time it's turned on (or the models aren't here yet): what it does, once
    if (mode !== "off" && (!st.asked || !st.installed)) {
      const text = [tx("askFirst"), mode === "ptt" ? tx("askFirstPtt") : "", !st.installed && !st.installing ? tx("askInstall", { size: size(st.model_bytes) }) : ""].filter(Boolean).join(" ");
      if (!(await ask(text, { ok: st.installed || st.installing ? tx("turnOn") : tr("misc:voice.installAndTurnOn") }))) return;
      if (!st.installed && !st.installing) {
        const r = await post("/api/voice/install", {});
        if (replyError(r)) return toast(serverText(r), true);
      }
    }
    save({ mode, asked: true });
  };

  const on = st.mode !== "off";
  const listening = st.running && st.ready;
  const status = statusLine(st, saving);
  const level = Math.round(Math.max(0, Math.min(1, st.level)) * 100);
  const showLevel = st.running || testing;
  const defaultMic = mics.find((m) => m.default)?.name;

  return (
    <section className="sc-embedded play-voice">
      {head}
      <div className="panel stack-tight ai-conv">
        <div className="row between setting-line pv-row pv-head">
          <div>
            <b>{tx("use")}</b>
            <p className={`sc-status ${status.tone}`} aria-live="polite">
              {status.spin && <span className="spinner" aria-hidden="true" />}
              {listening && status.tone !== "err" && <span className={`pv-light${st.talking ? " talk" : ""}`} aria-hidden="true" />}
              {status.text}
            </p>
          </div>
          <Segmented
            label={tx("use")}
            current={st.mode}
            disabled={saving}
            onPick={pickMode}
            options={[
              ["off", tx("off")],
              ["always", tx("always")],
              ["ptt", tx("ptt")],
            ] as const}
          />
        </div>

        {(!st.installed || st.installing) && (
          <ModelLine name={tr("misc:voice.models")} bytes={st.model_bytes}>
            {st.installing && <Progress percent={Math.round(st.progress * 100)} text={tr("misc:voice.installingPct", { pct: Math.round(st.progress * 100), size: size(st.model_bytes) })} />}
            <p className="muted small-note">{tr("misc:voice.sharedNote")}</p>
          </ModelLine>
        )}

        <VoiceChoice choice={st.choice} onChange={load} disabled={saving} />

        {st.mode === "ptt" && (
          <div className="row between setting-line pv-row">
            <div>
              <b>{tx("key")}</b>
              <p className="muted small-note">
                {st.key === st.voice_key ? tx("keyIsVoice") : tx("keyOther", { key: keyLabel(st.voice_key) })} {tx("keyWhere")}
              </p>
            </div>
            <div className="row">
              <KeyPick value={st.key} onPick={(k) => save({ key: k })} />
              {st.picked_key && st.picked_key !== st.voice_key && (
                <button type="button" className="btn small ghost" onClick={() => save({ key: "" })}>
                  {tx("useVoiceKey", { key: keyLabel(st.voice_key) })}
                </button>
              )}
            </div>
          </div>
        )}

        <div className="row between setting-line pv-row">
          <label className="pv-mic">
            <b>{tx("mic")}</b>
            <select value={st.mic} disabled={saving} onFocus={loadMics} onChange={(e) => save({ mic: e.target.value })}>
              <option value="">{defaultMic ? tx("micDefaultNamed", { name: defaultMic }) : tx("micDefault")}</option>
              {mics.map((m) => (
                <option key={m.name} value={m.name}>
                  {m.name}
                </option>
              ))}
              {st.mic && !mics.some((m) => m.name === st.mic) && <option value={st.mic}>{tx("micGone", { name: st.mic })}</option>}
            </select>
          </label>
          <div className="row pv-level-box">
            <div className={`pv-meter${showLevel ? "" : " idle"}`} role="meter" aria-label={tx("level")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={showLevel ? level : 0}>
              <span style={{ width: `${showLevel ? level : 0}%` }} />
            </div>
            {!st.running && (
              <button type="button" className="btn small" aria-pressed={testing} onClick={() => setTesting((t) => !t)}>
                {testing ? tx("stopTest") : tx("test")}
              </button>
            )}
          </div>
        </div>
        {testing && !st.running && <p className="muted small-note">{st.silent ? (st.mac ? tx("silentMac") : tx("silentWindows")) : tx("testNote")}</p>}

        {on && st.heard.length > 0 && (
          <div className="pv-heard" aria-live="polite">
            <span className="muted">{tx("heard")}</span>
            <ul>
              {[...st.heard].reverse().map((h, i) => (
                <li key={`${i}-${h}`}>“{h}”</li>
              ))}
            </ul>
          </div>
        )}
        {on && st.log.length > 0 && (
          <details className="advanced">
            <summary>{tr("misc:voice.heard")}</summary>
            <pre className="console small">{st.log.join("\n")}</pre>
          </details>
        )}
        <p className="muted small-note">
          {tx("hostOnly")} {tx("stays")}
        </p>
      </div>
    </section>
  );
}

/** Bot voice commands for your own game: on the computer only (the microphone is its). */
export function PlayVoice() {
  return ON_THIS_COMPUTER ? <PlayVoiceBlock /> : null;
}
