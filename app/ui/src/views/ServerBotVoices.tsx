// Bot voices on a Linux server (its AI & voice tab): the voice pack on the server, and live lines made
// there (botvoice/linux.rs). Live lines are tested before they turn on: "Testing this server…", then on,
// or off with the measured reason and Test again. Once on they never turn off by themselves: a busy
// server pauses them ("Paused: server busy"), and an app update's re-test that comes out differently is
// said here. A server on this computer uses the Bots page's bot voices.

import { useEffect, useRef, useState } from "react";
import { getJson, postJson, useActions } from "../api";
import type { ServerInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { fmtFixed, serverText, tr } from "../i18n";
import { AiConvPanel, ModelLine, Progress, size, type Line } from "./SmarterChat";
import { needSecs, secs, type LiveLine } from "./BotVoices";

export type LiveTest = { verdict: "ok" | "slow" | "frames" | "failed"; ms: number; linesOk: number; place: string; framesAlone: number; framesWhile: number; at: number; afterUpdate: boolean; before: LiveTest | null };
type LiveState = "off" | "testing" | "ready" | "stopped" | "paused" | "paused-update" | "slow" | "frames" | "failed";
type Setup = { pack: boolean | null; live: boolean | null; step: string; percent: number | null; update: boolean };
export type SbvStatus = {
  linux: boolean;
  pack?: { on: boolean; voices: number; bytes: number };
  live?: { on: boolean; state: LiveState; bytes: number; device: "auto" | "cpu"; usableMs: number; pausedMs: number | null; test: LiveTest | null; page: string };
  setup?: Setup | null;
  setup_failed?: { error: string } | null;
  error?: string;
};

/** "NVIDIA GeForce RTX 2080 Ti" from "gpu: NVIDIA GeForce RTX 2080 Ti, 9000 MB free"; null on the processor */
const card = (place?: string) => (place?.startsWith("gpu: ") ? place.slice(5).split(",")[0] : null);

/** Why a test kept live lines off (or paused them after an update) */
export function testReason(t: LiveTest, need: number): string {
  switch (t.verdict) {
    case "frames":
      return tr("bots:serverVoices.reasonFrames", { alone: fmtFixed(t.framesAlone, 1), during: fmtFixed(t.framesWhile, 1) });
    case "failed":
      return tr("bots:serverVoices.reasonFailed");
    default:
      return tr("bots:serverVoices.reasonSlow", { secs: secs(t.ms), need: needSecs(need) });
  }
}

/** What a setup is doing, under the switch */
function stepText(s: Setup, bytes: { pack: number; model: number }): string {
  switch (s.step) {
    case "program":
      return tr("bots:serverVoices.step.program");
    case "pack":
      return tr("bots:serverVoices.step.pack", { pct: s.percent ?? 0, size: size(bytes.pack) });
    case "install":
      return tr("bots:serverVoices.step.install");
    case "model":
      return tr("bots:serverVoices.step.model", { pct: s.percent ?? 0, size: size(bytes.model) });
    case "start":
      return tr("bots:serverVoices.step.start");
    case "test":
      return tr("bots:serverVoices.step.test");
    case "ready":
      return tr("bots:serverVoices.step.ready");
    default:
      return tr("bots:serverVoices.step.connect");
  }
}

export function liveLine(st: SbvStatus): LiveLine {
  const l = st.live!;
  const t = l.test;
  const where = card(t?.place);
  switch (l.state) {
    case "testing":
      return { text: tr("bots:serverVoices.testing"), tone: "", spin: true };
    case "ready":
      return { text: where ? tr("bots:serverVoices.readyCard", { card: where, secs: secs(t?.ms ?? 0) }) : tr("bots:serverVoices.readyCpu", { secs: secs(t?.ms ?? 0) }), tone: "ok" };
    case "stopped":
      return { text: tr("bots:serverVoices.stopped", { secs: secs(t?.ms ?? 0) }), tone: "" };
    case "paused":
      return { text: tr("bots:serverVoices.paused", { ms: fmtFixed(l.pausedMs ?? 0, 1) }), tone: "warn" };
    case "paused-update":
      return { text: tr("bots:serverVoices.pausedUpdate", { reason: t ? testReason(t, l.usableMs) : "" }), tone: "warn" };
    case "slow":
    case "frames":
    case "failed":
      return { text: t ? testReason(t, l.usableMs) : tr("bots:serverVoices.off", { size: size(l.bytes) }), tone: "warn" };
    default:
      return { text: tr("bots:serverVoices.off", { size: size(l.bytes) }), tone: "" };
  }
}

/** An update's re-test that came out differently and still lets live lines run: said once, under the line */
function changedNote(t: LiveTest | null): string | null {
  if (!t?.afterUpdate || !t.before || t.verdict !== "ok") return null;
  return tr("bots:serverVoices.retestedOk", { secs: secs(t.ms), before: secs(t.before.ms) });
}

export function ServerBotVoices({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [st, setSt] = useState<SbvStatus | null>(null);
  const [failed, setFailed] = useState("");
  // (the owner asked for a test: shown as testing until the server's answer)
  const [asked, setAsked] = useState(false);
  const key = `botvoice:${server.id}`;
  const saving = busy(key);

  const fast = useRef(false);
  fast.current = saving || !!st?.setup;
  const load = async () => {
    const r = await getJson<SbvStatus>(`/api/servers/${server.id}/botvoice`).catch((): SbvStatus => ({ linux: false, error: tr("bots:smartChat.unreachable") }));
    if (r.error && r.linux === undefined) return setFailed(serverText(r));
    if (r.error && !st) return setFailed(serverText(r));
    setFailed("");
    setSt(r);
  };
  useEffect(() => {
    setSt(null);
    let t = 0;
    let live = true;
    const tick = async () => {
      if (!document.hidden) await load();
      // (over SSH: less often, unless it's being set up)
      if (live) t = window.setTimeout(tick, fast.current ? 1000 : 15000);
    };
    tick();
    return () => {
      live = false;
      window.clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);
  useEffect(() => {
    if (saving) {
      const t = window.setTimeout(load, 800);
      return () => window.clearTimeout(t);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [saving]);

  const head = <SectionHead docs="bot-voices" title={tr("bots:botVoices.title")} note={tr("bots:serverVoices.note")} />;
  if (failed && !st) return <section aria-label={tr("bots:botVoices.title")}>{head}<LoadError text={failed} onRetry={load} /></section>;
  if (!st) return <section aria-label={tr("bots:botVoices.title")}>{head}<Skeleton rows={2} /></section>;
  if (!st.linux || !st.pack || !st.live)
    return (
      <section aria-label={tr("bots:botVoices.title")}>
        {head}
        <p className="muted">{tr("bots:serverVoices.local")}</p>
      </section>
    );

  const pack = st.pack;
  const l = st.live;
  const save = (body: Record<string, unknown>, label: string, done?: (r: SbvStatus) => void) =>
    run(key, async () => {
      const r = await postJson<SbvStatus>(`/api/servers/${server.id}/botvoice`, body).catch((): SbvStatus => ({ linux: true, error: tr("bots:smartChat.unreachable") }));
      if (r.error) toast(serverText(r), true);
      else if (r.live) {
        setSt(r);
        done?.(r);
      }
      await load();
    }, label);
  const turnPack = (on: boolean) => save({ pack: on }, on ? tr("bots:serverVoices.settingUp") : tr("bots:botVoices.turningOff"), () => toast(on ? tr("bots:serverVoices.packOn") : tr("bots:serverVoices.packOff")));
  const test = async () => {
    if (!(await ask(tr("bots:serverVoices.askTest", { size: size(l.bytes), need: needSecs(l.usableMs) }), { ok: tr("bots:serverVoices.downloadAndTest") }))) return;
    setAsked(true);
    await save({ live: true }, tr("bots:serverVoices.testing"), (r) => toast(r.live?.on ? tr("bots:serverVoices.liveOn") : tr("bots:serverVoices.liveStaysOff"), !r.live?.on));
    setAsked(false);
  };
  const turnLive = (on: boolean) => (on ? test() : save({ live: false }, tr("bots:botVoices.turningOff"), () => toast(tr("bots:serverVoices.liveOff"))));

  const setup = st.setup ?? (saving ? { pack: null, live: null, step: "connect", percent: null, update: false } : null);
  const testing = l.state === "testing" || (asked && saving);
  const packLine: Line = setup && !testing
    ? { text: stepText(setup, { pack: pack.bytes, model: l.bytes }), tone: "", spin: true }
    : st.setup_failed && !setup
      ? { text: serverText(st.setup_failed), tone: "err" }
      : pack.on
        ? { text: tr("bots:serverVoices.packReady", { count: pack.voices }), tone: "ok" }
        : { text: tr("bots:serverVoices.packOffLine"), tone: "" };
  const ll = testing ? { text: tr("bots:serverVoices.testing"), tone: "" as const, spin: true } : liveLine(st);
  const retry = ["slow", "frames", "failed", "paused-update"].includes(l.state) && !setup;
  const changed = changedNote(l.test);

  const liveBlock = (pack.on || testing) && (
    <div className="panel stack-tight bv-live">
      <div className="row between setting-line toggle talk-head">
        <div>
          <b>{tr("bots:botVoices.live")}</b>
          <p className={`sc-status ${ll.tone}`} aria-live="polite">
            {ll.spin && <span className="spinner" aria-hidden="true" />}
            {ll.text}
            {l.state === "paused" && <> <Info text={tr("bots:serverVoices.pausedWhy")} /></>}
          </p>
          {testing && setup && <Progress percent={setup.step === "model" ? setup.percent ?? 0 : null} text={stepText(setup, { pack: pack.bytes, model: l.bytes })} />}
          {changed && <p className="muted small-note bv-changed">{changed}</p>}
          {retry && (
            <BusyButton className="btn small" busy={saving} label={tr("bots:botVoices.testAgain")} busyLabel={tr("bots:botVoices.testing")} onClick={test} />
          )}
        </div>
        <Switch on={l.on || testing} label={tr("bots:botVoices.live")} disabled={!!setup || saving} onChange={turnLive} />
      </div>
      <p className="muted small-note">
        {tr("bots:serverVoices.liveNote", { need: needSecs(l.usableMs) })} <Info text={tr("bots:serverVoices.liveInfo")} />
      </p>
      <ModelLine name={tr("bots:botVoices.modelName")} bytes={l.bytes} needs={tr("bots:serverVoices.needs")} credit={tr("bots:botVoices.credit")} page={l.page} side={l.on && !setup ? <span className="tag ok">{tr("bots:serverChat.onServer")}</span> : null} />
      <div className="sc-choice">
        <div className="sc-choice-head">
          <b id={`sbv-device-${server.id}`}>{tr("bots:botVoices.runOn")}</b>
        </div>
        <div className="sc-choice-list" role="radiogroup" aria-labelledby={`sbv-device-${server.id}`}>
          {(["auto", "cpu"] as const).map((v) => (
            <label key={v} className={`sc-choice-opt${l.device === v ? " on" : ""}`}>
              <input type="radio" name={`sbv-device-${server.id}`} value={v} checked={l.device === v} disabled={!!setup || saving} onChange={() => save(l.on ? { device: v, live: true } : { device: v }, tr("bots:botVoices.switching"))} />
              <span className="sc-choice-body">
                <span className="sc-choice-title">
                  <b>{v === "auto" ? tr("bots:botVoices.deviceAuto") : tr("bots:botVoices.deviceCpu")}</b>
                </span>
                <small className="muted">{v === "auto" ? tr("bots:serverVoices.deviceAutoNote") : tr("bots:serverVoices.deviceCpuNote")}</small>
              </span>
            </label>
          ))}
        </div>
      </div>
    </div>
  );

  return (
    <section aria-label={tr("bots:botVoices.title")}>
      {head}
      <AiConvPanel
        label={tr("bots:botVoices.use")}
        on={setup && setup.pack != null && !testing ? setup.pack : pack.on || testing}
        switchDisabled={!!setup || saving}
        onSwitch={turnPack}
        status={packLine}
        percent={setup?.step === "pack" ? setup.percent ?? 0 : undefined}
        model={<p className="muted small-note">{tr("bots:serverVoices.packNote", { size: size(pack.bytes) })}</p>}
        footer={liveBlock || null}
      />
    </section>
  );
}

/** The server page's chip while live lines are paused (the server is busy), with why */
export function PausedChip({ ms }: { ms: number }) {
  return (
    <span className="tag warn bv-paused-chip">
      {tr("bots:serverVoices.chip")} <Info text={tr("bots:serverVoices.chipWhy", { ms: fmtFixed(ms, 1) })} />
    </span>
  );
}
