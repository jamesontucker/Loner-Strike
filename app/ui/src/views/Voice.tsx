// Bot voice commands on one server (voice.rs): the bots hear what people say on voice chat.
// The second block on a server's AI & voice tab, in the same style as AI Conversation's: the
// switch with its status, the models (installed once for this computer, with the progress
// right there; a Linux server downloads its own copy when it's turned on), and what it heard.

import { useEffect, useRef, useState } from "react";
import { getJson, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import type { ServerInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, useConfirm, useToast } from "../ui";
import { tr, serverText } from "../i18n";
import { AiConvPanel, ModelLine, Progress, size, type Line } from "./SmarterChat";
import { VoiceChoice, type VoiceChoiceInfo } from "./VoiceChoice";

/** A Linux server's voice setup while it runs: its step and how far the downloads are. */
type Setup = { on: boolean; step: string; percent: number | null };
type Status = {
  installed: boolean;
  installing: boolean;
  progress: number;
  model_bytes: number;
  /** a server on a Linux machine: the models go there when voice is turned on */
  remote: boolean;
  enabled: boolean;
  supported: boolean;
  running: boolean;
  error: string | null;
  /** what it heard and gave the bots, newest last */
  log: string[];
  /** Linux: being set up (or taken off) right now, and why the last setup failed */
  setup?: Setup | null;
  setup_failed?: { error: string } | null;
  /** this computer: servers that turn on when the install is done */
  turn_on?: string[];
  /** a Linux server set up with another language or speech model than the one picked now */
  outdated?: boolean;
  /** the language and speech model (voice.rs), one choice for this computer */
  choice?: VoiceChoiceInfo;
};
type Reply = Partial<Status> & { ok?: boolean; error?: string };

const post = (path: string, body: unknown = {}) => postJson<Reply>(path, body).catch((): Reply => ({ error: tr("misc:voice.unreachable") }));

function statusLine(st: Status, id: string, saving: boolean, setup: Setup | null): Line {
  if (setup) return { text: setup.on ? tr("misc:voice.settingUp") : tr("misc:voice.turningOff"), tone: "", spin: true };
  if (saving) return { text: tr("misc:voice.saving"), tone: "", spin: true };
  if (st.setup_failed) return { text: serverText(st.setup_failed), tone: "err" };
  if (st.installing && st.turn_on?.includes(id)) return { text: tr("misc:voice.turnsOnAfter"), tone: "", spin: true };
  if (st.error) return { text: serverText(st), tone: "err" };
  if (!st.enabled) return { text: tr("misc:voice.off"), tone: "" };
  if (st.running) return { text: tr("misc:voice.listening"), tone: "ok" };
  return { text: st.remote ? tr("misc:voice.onRemote") : tr("misc:voice.onLocal"), tone: "" };
}

function stepText(s: Setup, bytes: number): string {
  switch (s.step) {
    case "program":
      return tr("misc:voice.step.program");
    case "model":
    case "intent":
      return tr("misc:voice.step.models", { pct: s.percent ?? 0, size: size(bytes) });
    case "ready":
      return tr("misc:voice.step.start");
    case "off":
      return tr("misc:voice.step.off");
    default:
      return s.on ? tr("bots:serverChat.step.connect") : tr("misc:voice.step.off");
  }
}

export function Voice({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [st, setSt] = useState<Status | null>(null);
  const [failed, setFailed] = useState("");
  const key = (what: string) => `voice:${server.id}:${what}`;
  const saving = busy(key("save"));

  // polled faster while something moves: an install here, or a Linux setup
  const fast = useRef(false);
  fast.current = saving || !!st?.setup || !!st?.installing;
  const load = async () => {
    const r = await getJson<Status & { error?: string }>(`/api/servers/${server.id}/voice`).catch(() => null);
    if (!r || r.installed === undefined) return setFailed(r?.error || tr("misc:voice.unreachable"));
    setFailed("");
    setSt(r);
  };
  useEffect(() => {
    setSt(null);
    let t = 0;
    let live = true;
    const tick = async () => {
      if (!document.hidden) await load();
      // (a Linux server's state comes over SSH: less often, unless it's being set up)
      if (live) t = window.setTimeout(tick, fast.current ? 1000 : server.host ? 10000 : 3000);
    };
    tick();
    return () => {
      live = false;
      window.clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);
  // the install ending (watched here): said once
  const was = useRef(false);
  const installing = !!st?.installing;
  useEffect(() => {
    if (was.current && !installing && st) {
      if (st.installed) toast(tr("misc:voice.installedShort"));
      else toast(serverText(st) || tr("misc:voice.stopped"), true);
    }
    was.current = installing;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [installing]);
  // a Linux setup started: check its progress now, not at the next 10 s tick
  useEffect(() => {
    if (saving && server.host) {
      const t = window.setTimeout(load, 800);
      return () => window.clearTimeout(t);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [saving]);

  const head = <SectionHead docs="voice" title={tr("misc:voice.title")} note={tr("misc:voice.note")} />;
  if (failed && !st) return <section>{head}<LoadError text={failed} onRetry={load} /></section>;
  if (!st) return <section>{head}<Skeleton rows={3} /></section>;

  const install = (turnOn?: string) =>
    run(key(turnOn ? "installOn" : "install"), async () => {
      const r = await post("/api/voice/install", turnOn ? { turn_on: turnOn } : {});
      if (r.error) toast(serverText(r), true);
      await load();
    }, tr("misc:voice.downloadingModels"));

  const uninstall = async () => {
    if (!(await ask(tr("misc:voice.removeAsk"), { ok: tr("misc:voice.remove"), danger: true }))) return;
    run(key("uninstall"), async () => {
      const r = await post("/api/voice/uninstall");
      if (r.error) toast(serverText(r), true);
      else toast(tr("misc:voice.removed"));
      await load();
    }, tr("misc:voice.removing"));
  };

  const save = (on: boolean) =>
    run(key("save"), async () => {
      const r = await post(`/api/servers/${server.id}/voice`, { enabled: on });
      if (r.error) toast(serverText(r), true);
      await load();
    }, on ? (st.remote ? tr("misc:voice.settingUp") : tr("misc:voice.turningOn")) : tr("misc:voice.turningOff"));

  const bytes = st.model_bytes;
  const pending = st.installing && !!st.turn_on?.includes(server.id);
  const toggle = async (on: boolean) => {
    if (on && !st.remote && !st.installed) {
      // (already installing: it only adds this server to what turns on after)
      if (!st.installing && !(await ask(tr("misc:voice.askInstall", { size: size(bytes) }), { ok: tr("misc:voice.installAndTurnOn") }))) return;
      return install(server.id);
    }
    save(on);
  };

  const setup = st.setup ?? (saving && st.remote ? { on: !st.enabled, step: "connect", percent: null } : null);
  let side = null;
  if (st.remote) side = st.enabled && !setup ? <span className="tag ok">{tr("bots:serverChat.onServer")}</span> : null;
  else if (st.installed) side = ON_THIS_COMPUTER ? <BusyButton className="btn danger small" busy={busy(key("uninstall"))} label={tr("misc:voice.remove")} busyLabel={tr("misc:voice.removing")} onClick={uninstall} /> : <span className="tag ok">{tr("misc:voice.installedTag")}</span>;
  else if (!st.installing) side = <BusyButton className="btn primary small" busy={busy(key("install"))} label={tr("misc:voice.installSize", { size: size(bytes) })} busyLabel={tr("misc:voice.downloading")} onClick={() => install()} />;

  return (
    <section className="voice-addon">
      {head}
      <AiConvPanel
        label={tr("misc:voice.understand")}
        on={setup ? setup.on : st.enabled || pending}
        switchDisabled={!!setup || saving || pending || busy(key("installOn"))}
        onSwitch={toggle}
        status={statusLine(st, server.id, saving && !st.remote, setup)}
        model={
          <ModelLine name={tr("misc:voice.models")} bytes={bytes} needs={tr("misc:voice.limits")} side={side}>
            {!st.remote && st.installing && <Progress percent={Math.round(st.progress * 100)} text={tr("misc:voice.installingPct", { pct: Math.round(st.progress * 100), size: size(bytes) })} />}
            {setup && <Progress percent={setup.step === "model" || setup.step === "intent" ? setup.percent ?? 0 : null} text={stepText(setup, bytes)} />}
            <p className="muted small-note">
              {st.remote ? tr("bots:serverChat.linuxWhere") : tr("misc:voice.sharedNote")}
              {!st.remote && st.installed && !ON_THIS_COMPUTER && <> {tr("misc:voice.removeOnComputer")}</>} <Info text={tr(st.remote ? "misc:voice.privacyRemote" : "misc:voice.privacy")} />
            </p>
          </ModelLine>
        }
        footer={
          <>
            <VoiceChoice choice={st.choice} onChange={load} disabled={!!setup || saving} />
            {st.outdated && !setup && (
              <div className="row between setting-line">
                <p className="sc-status warn">{tr("misc:voice.outdated")}</p>
                <button type="button" className="btn small" disabled={saving} onClick={() => save(true)}>
                  {tr("misc:voice.update")}
                </button>
              </div>
            )}
            {(st.enabled || st.error) && st.log.length > 0 && (
              <details className="advanced">
                <summary>{tr("misc:voice.heard")}</summary>
                <pre className="console small">{st.log.join("\n")}</pre>
              </details>
            )}
            {failed && <p className="muted small-note">{tr("misc:voice.checkFailed")}</p>}
          </>
        }
      />
    </section>
  );
}
