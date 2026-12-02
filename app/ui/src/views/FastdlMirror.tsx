// Fast downloads from Loner-Strike's own mirror (dl.lonerstrike.com/fastdl/<server id>): only for
// the mirror's owner (the app shows it when their upload keys file is on this computer). The app
// prepares the server's custom files; scripts/r2-fastdl.sh uploads them; Check compares the mirror
// with the server, the way the game downloads (fastdl.rs).

import { useEffect, useState } from "react";
import { copyText, getJsonAt, postJsonAt, useActions } from "../api";
import { BusyButton, useToast } from "../ui";
import { tr, serverText } from "../i18n";

type Info = { can_upload?: boolean; url?: string; prepared?: { files: number; made: number } | null; error?: string };
type Prepared = { ok?: boolean; files?: number; copied?: number; removed?: number; mb?: number; dir?: string; command?: string; needs_czero?: string[]; error?: string };
type Problem = { path: string; why: string };
type Checked = { ok?: boolean; url?: string; files?: number; checked?: number; extra?: number; uploaded?: boolean; problems?: Problem[]; cloudflare?: Record<string, number>; error?: string };

export function FastdlMirror({ id, current, save }: { id: string; current: string; save: (url: string, done: string) => Promise<boolean> }) {
  const toast = useToast();
  const { run, busy } = useActions();
  const [info, setInfo] = useState<Info | null>(null);
  const [prep, setPrep] = useState<Prepared | null>(null);
  const [check, setCheck] = useState<Checked | null>(null);
  useEffect(() => {
    let live = true;
    getJsonAt<Info>(`/api/fastdl/${encodeURIComponent(id)}`, null)
      .then((r) => live && setInfo(r))
      .catch(() => live && setInfo(null));
    return () => {
      live = false;
    };
  }, [id]);
  if (!info?.can_upload || !info.url) return null;
  const url = info.url;
  const on = current.replace(/\/+$/, "") === url;
  const k = (s: string) => `fastdl-mirror-${s}`;
  const toggle = () => run(k("use"), async () => {
    await save(on ? "" : url, on ? tr("servers:fastdlMirror.fastDownloadsAreOff") : tr("servers:fastdlMirror.savedPlayersDownloadFromThe"));
  }, on ? tr("servers:fastdlMirror.turningTheMirrorOff") : tr("servers:fastdlMirror.pointingTheServerAtThe"));
  const prepare = () => run(k("prep"), async () => {
    const r = await postJsonAt<Prepared>(`/api/fastdl/${encodeURIComponent(id)}/prepare`, {}, null).catch((): Prepared => ({ error: tr("servers:fastdlMirror.couldntReachTheApp") }));
    if (r.error) return toast(serverText({ ...r }), true);
    setPrep(r);
  }, tr("servers:fastdlMirror.collectingTheServersCustomFiles"));
  const runCheck = () => run(k("check"), async () => {
    const r = await postJsonAt<Checked>(`/api/fastdl/${encodeURIComponent(id)}/check`, {}, null).catch((): Checked => ({ error: tr("servers:fastdlMirror.couldntReachTheApp") }));
    if (r.error) return toast(serverText({ ...r }), true);
    setCheck(r);
  }, tr("servers:fastdlMirror.checkingTheMirrorAgainstThe"));
  const copy = async (text: string) => {
    if (await copyText(text)) toast(tr("servers:fastdlMirror.copied"));
    else toast(tr("servers:fastdlMirror.couldntCopySelectTheText"), true);
  };
  return (
    <div className="panel stack-tight">
      <h3>{tr("servers:fastdlMirror.lonerStrikesMirror")}</h3>
      <p className="measure muted small-note">
        {tr("servers:fastdlMirror.forLonerStrikesOwnServers")} <code>{url}</code>{tr("servers:fastdlMirror.onCloudflarePrepareTheFiles")}
      </p>
      <div className="row">
        <BusyButton className={on ? "btn" : "btn primary"} busy={busy(k("use"))} label={on ? tr("servers:fastdlMirror.stopUsingTheMirror") : tr("servers:fastdlMirror.useTheMirror")} busyLabel={tr("servers:fastdlMirror.saving")} onClick={toggle} />
        <BusyButton busy={busy(k("prep"))} label={tr("servers:fastdlMirror.prepareFiles")} busyLabel={tr("servers:fastdlMirror.collecting")} onClick={prepare} />
        <BusyButton busy={busy(k("check"))} label={tr("servers:fastdlMirror.checkFastDownloads")} busyLabel={tr("servers:fastdlMirror.checking")} onClick={runCheck} />
      </div>
      {prep?.ok && (
        <div className="stack-tight">
          <p className="small-note">
            {prep.files ? (prep.removed ? tr("servers:fastdlMirror.readyRemoved", { files: prep.files, mb: prep.mb, copied: prep.copied, removed: prep.removed }) : tr("servers:fastdlMirror.ready", { files: prep.files, mb: prep.mb, copied: prep.copied })) : tr("servers:fastdlMirror.theresNoCustomContentEverything")}{tr("servers:fastdlMirror.uploadThemInTerminalFrom")}
          </p>
          {!!prep.needs_czero?.length && (
            <p className="small-note">
              {tr("servers:fastdlMirror.needsConditionZeroFiles", { count: prep.needs_czero.length })} {prep.needs_czero.length === 1 ? "map" : "maps"} ({prep.needs_czero.slice(0, 8).join(", ")}
              {prep.needs_czero.length > 8 ? ", …" : ""}{tr("servers:fastdlMirror.theMirrorNeverHasValves")}
            </p>
          )}
          {prep.command && (
            <div className="copy-row">
              <div>
                <code className="hltv-cmd">{prep.command}</code>
                <button className="btn small" onClick={() => copy(prep.command!)}>{tr("servers:fastdlMirror.copy")}</button>
              </div>
            </div>
          )}
        </div>
      )}
      {check && (
        <div className="stack-tight">
          {check.ok ? (
            <p className="small-note">{tr("servers:fastdlMirror.allFilesMatchTheServer", { files: check.files, checked: check.checked })}{check.extra ? tr("servers:fastdlMirror.extraOnTheMirror", { extra: check.extra }) : ""}).</p>
          ) : (
            <>
              <p className="small-note err-text">{tr("servers:fastdlMirror.toFix", { count: (check.problems ?? []).length })}</p>
              <ul className="small-note">
                {(check.problems ?? []).slice(0, 20).map((p, i) => (
                  <li key={i}>{p.path ? <><code>{p.path}</code> {p.why}</> : p.why}</li>
                ))}
                {(check.problems ?? []).length > 20 && <li>{tr("servers:fastdlMirror.and")} {(check.problems ?? []).length - 20} {tr("servers:fastdlMirror.more")}</li>}
              </ul>
            </>
          )}
          {check.cloudflare && Object.keys(check.cloudflare).length > 0 && (
            <p className="muted small-note">{tr("servers:fastdlMirror.cloudflareCache", { join: Object.entries(check.cloudflare).map(([s, n]) => `${s.toLowerCase()} ${n}`).join(", ") })}</p>
          )}
        </div>
      )}
    </div>
  );
}
