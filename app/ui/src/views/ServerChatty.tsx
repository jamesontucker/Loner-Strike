// AI Conversation on one server (its Bots tab): its own switch and status.
// A Linux server runs Loner-Strike's conversation model on its own machine (smartchat/linux.rs,
// set up as a service when it's turned on). A server on this computer shares the app's model,
// the one chosen on your game's Bots page (smartchat/mod.rs).

import { useEffect, useState } from "react";
import { getJson, postJson, useActions } from "../api";
import { useNav } from "../store";
import type { ServerInfo } from "../types";
import { Info, LoadError, SectionHead, Skeleton, Switch, useToast } from "../ui";
import { fmtFixed, serverText, tr } from "../i18n";

type LocalState = { state: "off" | "waiting" | "starting" | "ready" | "failed"; reason: string | null };
type Status = {
  enabled: boolean;
  /** on a Linux machine (the model runs there) or on this computer (the app runs it) */
  linux: boolean;
  /** Linux: its service is running. This computer: the server is running. */
  running: boolean;
  model: string | null;
  model_size?: number | null;
  /** Linux: one slot per bot */
  slots?: number;
  /** this computer: whether the model runs here at all, and the app's model's state */
  supported?: boolean;
  status?: LocalState;
};
type Reply = Partial<Status> & { error?: string };

const size = (b: number) => (b >= 1e9 ? tr("common:units.gb", { n: fmtFixed(b / 1e9, 1) }) : tr("common:units.mb", { n: Math.round(b / 1e6) }));

/** What the switch's note says right now, and its tone. */
function statusLine(st: Status): { text: string; tone: "" | "ok" | "err"; spin?: boolean } {
  if (!st.enabled) return { text: tr("bots:serverChat.off"), tone: "" };
  if (st.linux) return st.running ? { text: tr("bots:serverChat.linuxRunning", { count: st.slots ?? 0 }), tone: "ok" } : { text: tr("bots:serverChat.linuxStopped"), tone: "" };
  if (!st.model) return { text: tr("bots:serverChat.noModel"), tone: "err" };
  const s = st.status;
  if (s?.state === "failed") return { text: tr("bots:smartChat.notWorking", { reason: s.reason ?? "" }), tone: "err" };
  if (!st.running) return { text: tr("bots:serverChat.localStopped"), tone: "" };
  if (s?.state === "ready") return { text: tr("bots:smartChat.ready"), tone: "ok" };
  if (s?.state === "starting") return { text: tr("bots:smartChat.starting"), tone: "", spin: true };
  return { text: tr("bots:serverChat.localWaiting"), tone: "" };
}

export function ServerChatty({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const go = useNav((n) => n.go);
  const { run, busy } = useActions();
  const [st, setSt] = useState<Status | null>(null);
  const [failed, setFailed] = useState("");
  const key = `chatty:${server.id}`;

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
      // (a Linux server's state comes over SSH: less often)
      if (live) t = window.setTimeout(tick, server.host ? 15000 : 3000);
    };
    tick();
    return () => {
      live = false;
      window.clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);

  const head = (
    <SectionHead
      docs="ai-conversation"
      title={tr("bots:smartChat.title")}
      note={
        <>
          <span className="tag">{tr("bots:smartChat.experimental")}</span> {tr("bots:serverChat.note")}
        </>
      }
    />
  );
  if (failed && !st) return <section>{head}<LoadError text={failed} onRetry={load} /></section>;
  if (!st) return <section>{head}<Skeleton rows={2} /></section>;
  if (!st.linux && st.supported === false) return <section>{head}<p className="muted">{tr("bots:smartChat.unsupported")}</p></section>;

  const saving = busy(key);
  const toggle = (on: boolean) =>
    run(key, async () => {
      const r = await postJson<Reply>(`/api/servers/${server.id}/chatty`, { enabled: on }).catch((): Reply => ({ error: tr("bots:smartChat.unreachable") }));
      if (r.error) toast(serverText(r), true);
      else if (r.enabled !== undefined) {
        setSt(r as Status);
        toast(on ? tr("bots:serverChat.turnedOn") : tr("bots:serverChat.turnedOff"));
      }
      await load();
    }, on ? (st.linux ? tr("bots:serverChat.settingUp") : tr("bots:smartChat.turningOn")) : tr("bots:smartChat.turningOff"));
  const line = statusLine(st);
  const mb = st.model_size ? size(st.model_size) : "";

  return (
    <section>
      {head}
      <div className="panel stack-tight">
        <p className="muted">{st.linux ? tr("bots:serverChat.linuxHelp", { size: mb }) : tr("bots:serverChat.localHelp")}</p>
        <div className="row between setting-line toggle">
          <div>
            <b>{tr("bots:serverChat.use")}</b>
            <p className={`sc-status ${saving ? "" : line.tone}`} aria-live="polite">
              {saving ? (
                <>
                  <span className="spinner" aria-hidden="true" /> {st.linux ? tr("bots:serverChat.settingUpLong") : tr("bots:serverChat.saving")}
                </>
              ) : (
                <>
                  {line.spin && <span className="spinner" aria-hidden="true" />}
                  {line.text}
                </>
              )}
            </p>
          </div>
          <Switch on={st.enabled} label={tr("bots:serverChat.use")} disabled={saving} onChange={toggle} />
        </div>
        {st.linux ? (
          <p className="muted small-note">
            {tr("bots:serverChat.linuxModel", { name: st.model ?? "", size: mb })} <Info text={tr("bots:serverChat.linuxInfo")} />
          </p>
        ) : (
          <div className="row between setting-line">
            <p className="muted small-note">{st.model ? tr("bots:serverChat.localModel", { name: st.model }) : tr("bots:serverChat.localNoModel")}</p>
            <button className="btn small" onClick={() => go("bots", "aiConversation")}>
              {st.model ? tr("bots:serverChat.changeModel") : tr("bots:serverChat.getModel")}
            </button>
          </div>
        )}
        {failed && <p className="muted small-note">{tr("bots:serverChat.checkFailed")}</p>}
      </div>
    </section>
  );
}
