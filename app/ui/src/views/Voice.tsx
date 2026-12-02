import { useEffect, useState } from "react";
import { getJson, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import type { ServerInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { tr, Trans } from "../i18n";

/** Advanced Bot Interaction (voice.rs): the bots hear what people say on voice. */
type Status = {
  installed: boolean;
  installing: boolean;
  progress: number;
  model_bytes: number;
  /** a server on a Linux machine: the model goes there when voice is turned on */
  remote: boolean;
  enabled: boolean;
  supported: boolean;
  running: boolean;
  error: string | null;
  /** what it heard and gave the bots, newest last */
  log: string[];
};
type Reply = Partial<Status> & { ok?: boolean; error?: string };

const post = (path: string, body: unknown = {}) => postJson<Reply>(path, body).catch((): Reply => ({ error: tr("misc:voice.unreachable") }));
const mb = (b: number) => `${Math.round(b / 1024 / 1024)} MB`;

export function Voice({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [st, setSt] = useState<Status | null>(null);
  const [failed, setFailed] = useState("");
  const key = (what: string) => `voice:${server.id}:${what}`;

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
      // (a Linux server's state comes over SSH: less often)
      if (live) t = window.setTimeout(tick, server.host ? 10000 : 3000);
    };
    tick();
    return () => {
      live = false;
      window.clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);

  if (failed && !st) return <LoadError text={failed} onRetry={load} />;
  if (!st) return <Skeleton rows={3} />;

  // the download runs in the app: this follows it until it's in or stopped (the page may
  // close meanwhile, or a phone's screen lock; the download carries on)
  const install = () =>
    run(key("install"), async () => {
      const r = await post("/api/voice/install");
      if (r.error) return toast(r.error, true);
      let misses = 0;
      for (;;) {
        await new Promise((res) => setTimeout(res, 1500));
        const now = await getJson<Status & { error?: string }>(`/api/servers/${server.id}/voice`).catch(() => null);
        if (!now || now.installed === undefined) {
          if (++misses >= 20) return toast(tr("misc:voice.lost"), true);
          continue;
        }
        misses = 0;
        setSt(now);
        if (now.installing) continue;
        if (now.installed) toast(tr("misc:voice.installed"));
        else toast(now.error || tr("misc:voice.stopped"), true);
        return;
      }
    }, tr("misc:voice.downloadingModels"));

  const uninstall = async () => {
    if (!(await ask(tr("misc:voice.removeAsk"), { ok: tr("misc:voice.remove"), danger: true }))) return;
    run(key("uninstall"), async () => {
      const r = await post("/api/voice/uninstall");
      if (r.error) toast(r.error, true);
      else toast(tr("misc:voice.removed"));
      await load();
    }, tr("misc:voice.removing"));
  };

  const toggle = (on: boolean) =>
    run(key("save"), async () => {
      const r = await post(`/api/servers/${server.id}/voice`, { enabled: on });
      if (r.error) toast(r.error, true);
      await load();
    }, on ? (st?.remote ? tr("misc:voice.settingUp") : tr("misc:voice.turningOn")) : tr("misc:voice.turningOff"));

  return (
    <div className="voice-addon">
      <SectionHead
        docs="voice"
        title={tr("misc:voice.title")}
        note={tr("misc:voice.note")}
      />
      <p className="muted small-note">
        <Trans t={tr} k="misc:voice.docs" components={{ how: <a href="https://lonerstrike.com/docs#voice" target="_blank" rel="noreferrer" />, check: <a href="https://lonerstrike.com/docs#voice-not-working" target="_blank" rel="noreferrer" /> }} />
      </p>
      <div className="panel">
        <p className="muted">
          {tr(st.remote ? "misc:voice.privacyRemote" : "misc:voice.privacy")}
        </p>
        {!st.installed ? (
          <div className="row between">
            <div>
              <b>Install</b>
              <p className="muted">Downloads the speech and understanding models ({mb(st.model_bytes)}) once, for every server on this computer.</p>
            </div>
            <BusyButton
              className="btn primary"
              busy={busy(key("install")) || st.installing}
              label={tr("misc:voice.install")}
              busyLabel={st.progress > 0 ? tr("misc:voice.downloadingPct", { pct: Math.round(st.progress * 100) }) : tr("misc:voice.downloading")}
              onClick={install}
            />
          </div>
        ) : null}
        {!st.installed && st.error ? <p className="err-text">{st.error}</p> : null}
        {st.installed && (
          <>
            {st.remote && !st.enabled && (
              <p className="muted">Turning it on puts the voice programs on the server and downloads the models there ({mb(st.model_bytes)}). It runs with the server and can only talk to the server itself.</p>
            )}
            {(
              <div className="setting">
                <div className="name">
                  {tr("misc:voice.understand")}
                  <span className="note">
                    {busy(key("save")) ? (
                      <>
                        <span className="spinner" aria-hidden="true" /> {st.remote ? tr("misc:voice.settingUpLong") : tr("misc:voice.saving")}
                      </>
                    ) : st.enabled
                      ? st.running
                        ? tr("misc:voice.listening")
                        : st.remote ? tr("misc:voice.onRemote") : tr("misc:voice.onLocal")
                      : tr("misc:voice.off")}
                  </span>
                </div>
                <Switch on={st.enabled} label={tr("misc:voice.understand")} disabled={busy(key("save"))} onChange={toggle} />
              </div>
            )}
            {st.error && <p className="err-text">{st.error}</p>}
            {failed && <p className="muted">{tr("misc:voice.checkFailed")}</p>}
            {(st.enabled || st.error) && st.log.length > 0 && (
              <details className="advanced">
                <summary>{tr("misc:voice.heard")}</summary>
                <pre className="console small">{st.log.join("\n")}</pre>
              </details>
            )}
            {ON_THIS_COMPUTER && !st.remote && (
              <div className="row">
                <BusyButton className="btn danger" busy={busy(key("uninstall"))} label={tr("misc:voice.remove")} busyLabel={tr("misc:voice.removing")} onClick={uninstall} />
                <Info text={tr("misc:voice.removeInfo", { size: mb(st.model_bytes) })} />
              </div>
            )}
            {!ON_THIS_COMPUTER && !st.remote && <p className="muted small-note">{tr("misc:voice.removeOnComputer")}</p>}
          </>
        )}
      </div>
    </div>
  );
}
