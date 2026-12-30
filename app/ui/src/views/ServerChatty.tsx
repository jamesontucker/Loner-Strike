// AI Conversation on one server (its Bots tab): the same block as your own game's, set up here.
// A server on this computer shares this computer's model (one download, smartchat/mod.rs): it
// can be downloaded, removed and tried right here. A Linux server gets its own copy, downloaded
// onto its machine when it's turned on (smartchat/linux.rs), with that setup's progress here.

import { useEffect, useRef, useState } from "react";
import { getJson, postJson, useActions } from "../api";
import type { ServerInfo } from "../types";
import { Info, LoadError, SectionHead, Skeleton, useToast } from "../ui";
import { serverText, tr } from "../i18n";
import { AiConvPanel, LocalModel, ModelChoice, ModelLine, Progress, TryIt, modelInUse, failReason, size, useDownloadDone, useDownloadThenOn, useSmartChat, waitsForDownload, type Choice, type Line, type Older, type ScInfo } from "./SmarterChat";

type LocalState = { state: "off" | "waiting" | "starting" | "ready" | "failed"; reason: string | null; model_name?: string; why?: string; retry?: { text: string | null } };
/** A Linux server's setup while it runs: the script's step and the model download's percent. */
type Setup = { on: boolean; step: string; percent: number | null };
type Status = {
  enabled: boolean;
  /** on a Linux machine (the model runs there) or on this computer (the app runs it) */
  linux: boolean;
  /** Linux: its service is running. This computer: the server is running. */
  running: boolean;
  model: string | null;
  model_size?: number | null;
  /** this computer: the model this server picked (downloaded or not) */
  model_id?: string;
  /** this computer: the tier's older model it runs until `model_id` is downloaded */
  older?: Older;
  /** Light or Full for this server (only both once both are offered) */
  choice?: Choice;
  credit?: string;
  page?: string;
  /** Linux: one slot per bot */
  slots?: number;
  /** Linux: being set up (or taken off) right now */
  setup?: Setup | null;
  /** Linux: why the last setup failed ({error}, with its translation key) */
  setup_failed?: { error: string } | null;
  /** this computer: whether the model runs here at all, and the app's model's state */
  supported?: boolean;
  status?: LocalState;
};
type Reply = Partial<Status> & { error?: string };

/** A Linux server's status: off, being set up, running or waiting for its server, or failed. */
function linuxLine(st: Status, saving: boolean): Line {
  if (saving || st.setup) return { text: (st.setup?.on ?? !st.enabled) ? tr("bots:serverChat.settingUp") : tr("bots:smartChat.turningOff"), tone: "", spin: true };
  if (st.setup_failed) return { text: serverText(st.setup_failed), tone: "err" };
  if (!st.enabled) return { text: tr("bots:serverChat.off"), tone: "" };
  return st.running ? { text: tr("bots:serverChat.linuxRunning", { count: st.slots ?? 0 }), tone: "ok" } : { text: tr("bots:serverChat.linuxStopped"), tone: "" };
}

/** A server on this computer: off, waiting for the download, no model, or the shared model's state. */
function localLine(st: Status, d: ScInfo, pending: boolean): Line {
  if (pending) return { text: tr("bots:smartChat.turnsOnAfter"), tone: "", spin: true };
  if (!st.enabled) return { text: tr("bots:serverChat.off"), tone: "" };
  if (!modelInUse(d, st.model_id).downloaded && !st.older) return { text: tr("bots:serverChat.onNoModel"), tone: "err" };
  const s = st.status;
  if (s?.state === "failed") return { text: tr("bots:smartChat.notWorking", { reason: failReason(s) }), tone: "err" };
  if (!st.running) return { text: tr("bots:serverChat.localStopped"), tone: "" };
  if (s?.state === "ready") return { text: tr("bots:smartChat.ready"), tone: "ok" };
  if (s?.state === "starting") return { text: tr("bots:smartChat.starting"), tone: "", spin: true };
  return { text: tr("bots:serverChat.localWaiting"), tone: "" };
}

/** What the Linux setup is doing, for under the model. */
function stepText(s: Setup, bytes: number): string {
  switch (s.step) {
    case "llama":
      return tr("bots:serverChat.step.llama");
    case "libs":
      return tr("bots:serverChat.step.libs");
    case "model":
      return tr("bots:serverChat.step.model", { pct: s.percent ?? 0, size: size(bytes) });
    case "start":
    case "ready":
    // (the order model, which comes with it: smartchat/linux.rs apply)
    case "orders":
      return tr("bots:serverChat.step.start");
    case "off":
      return tr("bots:serverChat.step.off");
    default:
      return s.on ? tr("bots:serverChat.step.connect") : tr("bots:serverChat.step.off");
  }
}

export function ServerChatty({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const { run, busy } = useActions();
  const [st, setSt] = useState<Status | null>(null);
  const [failed, setFailed] = useState("");
  const [trying, setTrying] = useState(false);
  const key = `chatty:${server.id}`;
  const saving = busy(key);
  // (a server on this computer: the model and its download are this computer's)
  const local = !server.host;
  const sc = useSmartChat(trying, local);
  const d = local ? sc.data : undefined;
  useDownloadDone(d);
  const downloadThenOn = useDownloadThenOn();

  // polled faster while a Linux setup runs, so its progress moves
  const fast = useRef(false);
  fast.current = saving || !!st?.setup;
  const load = async () => {
    const r = await getJson<Reply>(`/api/servers/${server.id}/chatty`).catch((): Reply => ({ error: tr("bots:smartChat.unreachable") }));
    if (r.enabled === undefined) return setFailed(r.error ? serverText(r) : tr("bots:smartChat.unreachable"));
    setFailed("");
    setSt(r as Status);
  };
  useEffect(() => {
    setSt(null);
    let t = 0;
    let live = true;
    const tick = async () => {
      if (!document.hidden) await load();
      // (a Linux server's state comes over SSH: less often, unless it's being set up)
      if (live) t = window.setTimeout(tick, fast.current ? 1000 : server.host ? 15000 : 3000);
    };
    tick();
    return () => {
      live = false;
      window.clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);
  // a Linux setup started: check its progress now, not at the next 15 s tick
  useEffect(() => {
    if (saving && !local) {
      const t = window.setTimeout(load, 800);
      return () => window.clearTimeout(t);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [saving]);

  const head = (
    <SectionHead
      docs="ai-conversation"
      title={tr("bots:smartChat.title")}
      note={tr("bots:serverChat.note")}
    />
  );
  if (failed && !st) return <section>{head}<LoadError text={failed} onRetry={load} /></section>;
  if (!st || (local && !d)) return <section>{head}<Skeleton rows={2} /></section>;
  if (!st.linux && st.supported === false) return <section>{head}<p className="muted">{tr("bots:smartChat.unsupported")}</p></section>;

  const save = (on: boolean) =>
    run(key, async () => {
      const r = await postJson<Reply>(`/api/servers/${server.id}/chatty`, { enabled: on }).catch((): Reply => ({ error: tr("bots:smartChat.unreachable") }));
      if (r.error) toast(serverText(r), true);
      else if (r.enabled !== undefined) {
        setSt(r as Status);
        toast(on ? tr("bots:serverChat.turnedOn") : tr("bots:serverChat.turnedOff"));
      }
      await load();
    }, on ? (st.linux ? tr("bots:serverChat.settingUp") : tr("bots:smartChat.turningOn")) : tr("bots:smartChat.turningOff"));
  // Light or Full for this server (a Linux server with it on is set up again with the new one)
  const pickKey = `chatty-pick:${server.id}`;
  const pick = (tier: string) =>
    run(pickKey, async () => {
      const r = await postJson<Reply>(`/api/servers/${server.id}/chatty`, { enabled: st.enabled, model: tier }).catch((): Reply => ({ error: tr("bots:smartChat.unreachable") }));
      if (r.error) toast(serverText(r), true);
      else if (r.enabled !== undefined) setSt(r as Status);
      await load();
      await sc.refetch();
    }, tr("bots:smartChat.switching"));
  const checkFailed = failed && <p className="muted small-note">{tr("bots:serverChat.checkFailed")}</p>;

  if (st.linux) {
    const bytes = st.model_size ?? 0;
    const setup = st.setup ?? (saving ? { on: !st.enabled, step: "connect", percent: null } : null);
    const here = st.enabled && !setup;
    return (
      <section>
        {head}
        <AiConvPanel
          label={tr("bots:serverChat.use")}
          on={setup ? setup.on : st.enabled}
          switchDisabled={!!setup}
          onSwitch={save}
          status={linuxLine(st, saving)}
          model={
            <>
            <ModelChoice choice={st.choice} target={server.id} machine busy={busy(pickKey)} disabled={!!setup} onPick={pick} />
            <ModelLine name={st.model ?? ""} bytes={bytes} credit={st.credit} page={st.page} side={here ? <span className="tag ok">{tr("bots:serverChat.onServer")}</span> : null}>
              {setup && <Progress percent={setup.step === "model" ? setup.percent ?? 0 : null} text={stepText(setup, bytes)} />}
              <p className="muted small-note">
                {tr("bots:serverChat.linuxWhere")} <Info text={tr("bots:serverChat.linuxInfo")} />
              </p>
            </ModelLine>
            </>
          }
          footer={checkFailed}
        />
      </section>
    );
  }

  const info = d!;
  const m = modelInUse(info, st.model_id);
  const pending = waitsForDownload(info, server.id);
  const runs = m.downloaded || !!st.older;
  const toggle = (on: boolean) => (on && !runs ? downloadThenOn(info, server.id, st.model_id) : save(on));
  return (
    <section>
      {head}
      <AiConvPanel
        label={tr("bots:serverChat.use")}
        on={st.enabled || pending}
        switchDisabled={pending || saving || busy(`smartchat:dl:${server.id}`)}
        onSwitch={toggle}
        status={localLine(st, info, pending)}
        model={<LocalModel d={info} id={st.model_id} older={st.older} choice={<ModelChoice choice={st.choice} target={server.id} download={info.download} busy={busy(pickKey)} onPick={pick} />} />}
        footer={
          <>
            <div className="row between setting-line">
              <p className="muted small-note">{tr("bots:serverChat.localNote")}</p>
              <button className="btn" disabled={!runs} onClick={() => setTrying(true)}>
                {tr("bots:smartChat.tryIt")}
              </button>
            </div>
            {checkFailed}
          </>
        }
      />
      {trying && <TryIt info={info} onClose={() => setTrying(false)} />}
    </section>
  );
}
