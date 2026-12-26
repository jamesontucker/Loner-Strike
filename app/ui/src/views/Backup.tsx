import { useEffect, useMemo, useState } from "react";
import { getJsonAt, ON_COMPUTER_ONLY, postJsonAt, useActions } from "../api";
import { queryClient } from "../queries";
import type { ServerInfo } from "../types";
import { BusyButton, Info, Sheet, useConfirm, useToast } from "../ui";
import { JobProgress } from "./JobProgress";
import type { Job, ToBuild } from "./Setup";
import { useNav } from "../store";
import { capName, NameLeft } from "../serverName";
import { serverList, serverText, tr, Trans, fmtDate, fmtFixed } from "../i18n";

/** Backing up servers and this computer's own game to a .lsbackup file, and restoring
 *  one: onto a new server here or on a Linux machine, over a server, or onto the game. */

type Part = { id: string; name: string };
type Source = { id: string; name: string; game: "cstrike" | "czero"; kind: "game" | "server"; host?: string | null };
type Machine = { id: string; host: string; user: string };
type Choices = { sources?: Source[]; machines?: Machine[]; parts?: Part[]; kept_dir?: string; app_version?: string; error?: string };
/** "servers": opened from the Servers page, so only servers (Settings has the whole app). */
export type Scope = "servers" | "all";
type Reply = { ok?: boolean; error?: string; cancelled?: boolean; job?: string; id?: string | null; need_password?: boolean; wrong_password?: boolean };

const GAME = { cstrike: "CS 1.6", czero: "Condition Zero" } as const;
/** A backup source's name: this computer's game ("Your game (CS 1.6)") in the current language */
const srcName = (s: { name: string; game?: "cstrike" | "czero"; kind?: string; source?: string }) =>
  (s.kind ?? s.source) === "game" && s.game ? serverText({ m: s.name, m_key: "backup.yourGame", m_args: { game: GAME[s.game] } }, "m") : s.name;
/** A part's name (Settings, Map rotation...) in the current language */
const partName = (p: Part) => serverText({ m: p.name, m_key: `backup.partName.${p.id}`, m_args: {} }, "m");
const prefsNote = () => tr("backup:prefsNote");
const passwordsNote = () => tr("backup:passwordsNote");
/** The player's own compiled plugins: code, so only restored when they say so. */
const pluginCodeNote = () => tr("backup:pluginCodeNote");
/** [...s].length: characters, as the app counts them (not UTF-16 units) */
const chars = (s: string) => [...s].length;

/** "184 MB", "1.2 GB", "640 KB" */
export function bytes(n: number) {
  if (n >= 1e9) return tr("common:units.gb", { n: fmtFixed(n / 1e9, 1) });
  if (n >= 1e7) return tr("common:units.mb", { n: Math.round(n / 1e6) });
  if (n >= 1e6) return tr("common:units.mb", { n: fmtFixed(n / 1e6, 1) });
  return tr("common:units.kb", { n: Math.max(1, Math.round(n / 1e3)) });
}

const post = (path: string, body: unknown = {}) =>
  // these name their servers themselves: never the one that's open (no X-Target)
  postJsonAt<Reply & Record<string, unknown>>(path, body, null)
    .then((r) => (r.error === "forbidden" ? { ...r, error: ON_COMPUTER_ONLY } : r))
    .catch(() => ({ error: tr("backup:unreachable") }) as Reply & Record<string, unknown>);

function useBackupInfo() {
  const [info, setInfo] = useState<Choices | null>(null);
  useEffect(() => {
    let on = true;
    getJsonAt<Choices>("/api/backup/info", null).then((i) => on && setInfo(i)).catch(() => on && setInfo({ error: tr("backup:unreachable") }));
    return () => { on = false; };
  }, []);
  return info;
}

/** Ticks for the parts of a backup (all on to start with). */
function PartChecks({ parts, chosen, onChange, disabled }: { parts: Part[]; chosen: Set<string>; onChange: (s: Set<string>) => void; disabled?: boolean }) {
  const tick = (id: string, on: boolean) => {
    const n = new Set(chosen);
    if (on) n.add(id);
    else n.delete(id);
    onChange(n);
  };
  return (
    <div className="pick-list" role="group" aria-label={tr("backup:included")}>
      {parts.map((p) => (
        <label key={p.id} className="pick-row">
          <input type="checkbox" checked={chosen.has(p.id)} disabled={disabled} onChange={(e) => tick(p.id, e.target.checked)} />
          <span className="grow">{partName(p)}<br /><span className="muted small-note">{tr(`backup:part.${p.id}`)}</span></span>
        </label>
      ))}
    </div>
  );
}

// ---- backing up -------------------------------------------------------------------------

type Saved = { bytes: number; path: string; skipped?: string[]; app_prefs?: boolean; sources: { name: string; source?: string; game?: "cstrike" | "czero"; files: number; maps: number; components: number; secrets: boolean; odd_names: number; passwords_left_out?: number }[] };

/** The Back up window. `only`: just these (a server's page, Settings); otherwise every
 *  server and this computer's game, all ticked (Back up everything in Settings; servers only from the Servers page). */
export function BackupSheet({ only, scope = "all", onClose }: { only?: string[]; scope?: Scope; onClose: () => void }) {
  const toast = useToast();
  const info = useBackupInfo();
  const sources = useMemo(() => (info?.sources ?? []).filter((s) => (!only || only.includes(s.id)) && (scope === "all" || s.kind === "server")), [info, only, scope]);
  const [picked, setPicked] = useState<Set<string> | null>(null);
  const chosen = useMemo(() => picked ?? new Set(sources.map((s) => s.id)), [picked, sources]);
  const [full, setFull] = useState(false);
  const [parts, setParts] = useState<Set<string> | null>(null);
  const partSet = useMemo(() => parts ?? new Set((info?.parts ?? []).map((p) => p.id)), [parts, info]);
  const [lock, setLock] = useState(false);
  const [pw, setPw] = useState("");
  const [pw2, setPw2] = useState("");
  const [size, setSize] = useState<number | null>(null);
  const [sizeError, setSizeError] = useState("");
  const [saved, setSaved] = useState<Saved | null>(null);
  // Export all (not one server or the game): the app's own preferences can go in too
  const [prefs, setPrefs] = useState(true);
  const showPrefs = !only && scope === "all";
  const withPrefs = showPrefs && prefs;
  const { run, busy } = useActions();
  const saving = busy("backup:save");

  // the size, worked out again when what's in it changes
  const ids = [...chosen].sort().join(",");
  const partIds = [...partSet].sort().join(",");
  useEffect(() => {
    setSizeError("");
    if (!ids || !partIds) return setSize(null);
    let on = true;
    setSize(null);
    const t = setTimeout(() => {
      // `on`: an answer for what was picked before is ignored
      post("/api/backup/estimate", { sources: ids.split(","), content: full ? "full" : "light", parts: partIds.split(",") }).then((r) => {
        if (!on) return;
        if (r.error) setSizeError(serverText(r));
        else setSize(Number(r.bytes) || 0);
      });
    }, 300);
    return () => { on = false; clearTimeout(t); };
  }, [ids, partIds, full]);

  const tick = (id: string, on: boolean) => {
    const n = new Set(chosen);
    if (on) n.add(id);
    else n.delete(id);
    setPicked(n);
  };
  const why = !chosen.size ? tr("backup:whyPick") : !partSet.size ? tr("backup:whyPart") : lock && chars(pw) < 6 ? tr("backup:whyPw") : lock && pw !== pw2 ? tr("backup:whyPw2") : "";
  const save = () => run("backup:save", async () => {
    const r = await post("/api/backup/export", { sources: [...chosen], content: full ? "full" : "light", parts: [...partSet], password: lock ? pw : "", app_prefs: withPrefs });
    if (r.error) return toast(serverText(r), true);
    if (r.cancelled) return;
    setSaved(r as unknown as Saved);
    toast(tr("backup:saved"));
  }, tr("backup:saving"));

  const title = only?.length === 1 ? tr("backup:titleOne", { name: sources[0]?.name ?? "" }) : scope === "servers" ? tr("backup:titleServers") : tr("backup:titleAll");
  return (
    <Sheet label={title} onClose={saving ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{title}</h2>
        {!info ? (
          <p className="muted"><span className="spinner" aria-hidden="true" />{tr("backup:looking")}</p>
        ) : info.error ? (
          <p className="err-text">{serverText(info)}</p>
        ) : only && !sources.length ? (
          <>
            <p className="muted measure">{only.some((id) => id.startsWith("local:")) ? tr("backup:gameNotSetUp") : tr("backup:serverNotSetUp")}</p>
            <div className="row"><button className="btn" onClick={onClose}>{tr("backup:close")}</button></div>
          </>
        ) : saved ? (
          <>
            <p><Trans t={tr} k="backup:savedTo" vars={{ size: bytes(saved.bytes), path: saved.path }} components={{ path: <span className="mono small" /> }} /></p>
            <ul className="plain-list">
              {saved.sources.map((s) => (
                <li key={s.name}>
                  <b>{srcName(s)}</b>:{" "}
                  {[
                    [
                      tr("backup:files", { count: s.files }),
                      s.components ? tr("backup:mods", { count: s.components }) : "",
                      s.maps ? tr("backup:downloads", { count: s.maps }) : "",
                      s.secrets ? tr("backup:secretsIn") : "",
                    ].filter(Boolean).join(tr("common:listSep")),
                    s.passwords_left_out ? tr("backup:pwLeftOut", { count: s.passwords_left_out }) : "",
                    s.odd_names ? tr("backup:oddNames", { count: s.odd_names }) : "",
                  ].filter(Boolean).join(tr("common:sentenceSep"))}
                </li>
              ))}
            </ul>
            {saved.app_prefs && <p className="muted small-note">{tr("backup:prefsIncluded")}</p>}
            {saved.skipped?.length ? <ul className="plain-list err-text">{serverList(saved, "skipped").map((n) => <li key={n}>{n}</li>)}</ul> : null}
            <p className="muted measure">{tr("backup:keepSafe")}</p>
            <div className="row"><button className="btn primary" onClick={onClose}>{tr("backup:done")}</button></div>
          </>
        ) : (
          <>
            {!only || only.length > 1 ? (
              <div className="pick-list" role="group" aria-label={tr("backup:whatToBackUp")}>
                {sources.map((s) => (
                  <label key={s.id} className="pick-row">
                    <input type="checkbox" checked={chosen.has(s.id)} disabled={saving} onChange={(e) => tick(s.id, e.target.checked)} />
                    <span className="grow">{srcName(s)}</span>
                    <span className="muted small-note">{s.kind === "game" ? tr("backup:thisGame") : s.host ? tr("backup:gameOn", { game: GAME[s.game], host: s.host }) : GAME[s.game]}</span>
                  </label>
                ))}
                {!sources.length && <p className="muted">{tr("backup:nothingYet")}</p>}
              </div>
            ) : null}
            <div className="field">
              <span>{tr("backup:holds")}</span>
              <div className="methods" role="radiogroup" aria-label={tr("backup:holds")}>
                <button type="button" className="method" role="radio" aria-checked={!full} onClick={() => setFull(false)}>
                  <span className="method-name">{tr("backup:light")}</span>
                  <span className="method-blurb">{tr("backup:lightBlurb")}</span>
                </button>
                <button type="button" className="method" role="radio" aria-checked={full} onClick={() => setFull(true)}>
                  <span className="method-name">{tr("backup:full")}</span>
                  <span className="method-blurb">{tr("backup:fullBlurb")}</span>
                </button>
              </div>
              <small>{sizeError ? tr("backup:sizeFailed", { error: sizeError }) : size === null ? tr("backup:sizeWorking") : tr("backup:sizeAbout", { size: bytes(size) })} {tr("backup:noValve")}</small>
            </div>
            <div className="field">
              <span>{tr("backup:included")}</span>
              <PartChecks parts={info.parts ?? []} chosen={partSet} onChange={setParts} disabled={saving} />
            </div>
            {showPrefs && (
              <label className="check-row">
                <input type="checkbox" checked={prefs} disabled={saving} onChange={(e) => setPrefs(e.target.checked)} />
                <span>{tr("backup:includePrefs")}<Info text={prefsNote()} /></span>
              </label>
            )}
            <label className="check-row">
              <input type="checkbox" checked={lock} disabled={saving} onChange={(e) => setLock(e.target.checked)} />
              <span>{tr("backup:includePw")}<Info text={passwordsNote()} /></span>
            </label>
            {lock ? (
              <div className="row">
                <label className="field">
                  <span>{tr("backup:pwFor")}</span>
                  <input className="search" type="password" autoComplete="new-password" value={pw} onChange={(e) => setPw(e.target.value)} />
                </label>
                <label className="field">
                  <span>{tr("backup:pwAgain")}</span>
                  <input className="search" type="password" autoComplete="new-password" value={pw2} onChange={(e) => setPw2(e.target.value)} aria-invalid={!!pw2 && pw !== pw2} />
                </label>
              </div>
            ) : (
              <p className="muted small-note">{tr("backup:noPwNote")}</p>
            )}
            {lock && <p className="muted small-note">{tr("backup:pwKeep")}</p>}
            <div className="row">
              <BusyButton className="btn primary" busy={saving} disabled={!!why} label={tr("backup:save")} busyLabel={tr("backup:savingShort")} onClick={save} />
              <button className="btn" disabled={saving} onClick={onClose}>{tr("backup:cancel")}</button>
              {why && <span className="muted small-note">{why}</span>}
            </div>
          </>
        )}
      </div>
    </Sheet>
  );
}

// ---- restoring ---------------------------------------------------------------------------

/** After a restore: the Game Mode Studio modes that have to be built again. "Build" is the Studio's
 *  own (into this computer's game); one that does more than a click should allow is opened there. */
export function ModesToBuild({ modes, onLeave }: { modes: ToBuild[]; onLeave: () => void }) {
  const toast = useToast();
  const go = useNav((s) => s.go);
  const [built, setBuilt] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState<string | null>(null);
  const build = async (m: ToBuild) => {
    setBusy(m.id);
    try {
      const g = await getJsonAt<{ graph?: unknown; error?: string }>(`/api/tools/studio/graph/${encodeURIComponent(m.id)}`, null).catch(() => ({ error: tr("backup:unreachable") }) as { graph?: unknown; error?: string });
      const r = g.error ? g : await post("/api/tools/studio/compile", { graph: g.graph });
      if (r.error) return toast(serverText(r as Record<string, unknown>), true);
      if (!(r as { ok?: boolean }).ok) return toast(tr("backup:toBuild.failed", { name: m.name }), true);
      setBuilt((s) => new Set(s).add(m.id));
      toast(tr("backup:toBuild.built", { name: m.name }));
    } finally {
      setBusy(null);
    }
  };
  const open = (m: ToBuild) => {
    onLeave();
    go("tools", m.how === "community" ? "community" : `studio:${m.id}`);
  };
  return (
    <div className="field">
      <span>{tr("backup:toBuild.title")}</span>
      <div className="pick-list" role="list" aria-label={tr("backup:toBuild.title")}>
        {modes.map((m) => (
          <div key={m.id} className="pick-row" role="listitem">
            <span className="grow">{m.name}</span>
            {built.has(m.id) ? (
              <span className="muted small-note">{tr("backup:toBuild.done")}</span>
            ) : m.how === "build" ? (
              <BusyButton className="btn small" busy={busy === m.id} disabled={busy !== null} label={tr("backup:toBuild.build")} busyLabel={tr("backup:toBuild.building")} onClick={() => void build(m)} />
            ) : (
              <button type="button" className="btn small" disabled={busy !== null} onClick={() => open(m)}>
                {tr(m.how === "community" ? "backup:toBuild.community" : "backup:toBuild.studio")}
              </button>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}

type InFile = { index: number; source: "game" | "server"; name: string; game: "cstrike" | "czero"; content: "light" | "full"; secrets: boolean; secrets_kept?: boolean; bytes: number; app_version: string; created: string; parts: string[]; components: number; maps: number; files: number; plugin_code?: number };
type AppPrefs = { manual_updates: boolean; keep_servers: boolean; mute_joins: boolean; mute_helpers?: boolean; smart_chat: boolean };
type Opened = { file: string; name?: string; sources: InFile[]; machines: Machine[]; app_prefs?: AppPrefs | null };
/** Where a restore goes: a new server here, a new server on a machine, over a server, or the game. */
type Where = "new-local" | "new-remote" | "server" | "game";
/** Preset by where the window was opened from. */
export type RestoreTo = { where: "server"; id: string } | { where: "game"; game: string };

/** The app preferences in an Export all file: shown, and put back on their own (they
 *  aren't part of any one server or game). */
function PrefsBack({ file, prefs }: { file: string; prefs: AppPrefs }) {
  const toast = useToast();
  const [done, setDone] = useState<string[] | null>(null);
  const { run, busy } = useActions();
  const working = busy("restore:prefs");
  const onOff = (on: boolean) => (on ? tr("backup:on") : tr("backup:off"));
  const put = () => run("restore:prefs", async () => {
    const r = await post("/api/backup/app-prefs", { file });
    if (r.error) return toast(serverText(r), true);
    setDone(serverList(r));
    toast(tr("backup:prefsBack"));
  }, tr("backup:prefsPutting"));
  return (
    <div className="prefs-box">
      <div className="row between">
        <b>{tr("backup:prefs")}</b>
        {done ? <span className="muted small-note">{tr("backup:putBack")}</span> : <BusyButton className="btn small" busy={working} label={tr("backup:putThemBack")} busyLabel={tr("backup:puttingBack")} onClick={put} />}
      </div>
      <p className="muted small-note">
        {tr("backup:prefsList", { updates: onOff(!prefs.manual_updates), keep: onOff(prefs.keep_servers), joins: onOff(!prefs.mute_joins), helpers: prefs.mute_helpers == null ? tr("backup:unchanged") : onOff(!prefs.mute_helpers) })}
      </p>
      {done?.map((n) => <p key={n} className="small-note">{n}</p>)}
    </div>
  );
}

/** "20260107-142233" -> "7 Jan 2026" */
function made(stamp: string) {
  const m = /^(\d{4})(\d{2})(\d{2})/.exec(stamp);
  if (!m) return "";
  return fmtDate(Date.UTC(+m[1], +m[2] - 1, +m[3]), { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
}

/** The Restore window: pick a backup, what's restored from it and where. */
export function RestoreSheet({ to, scope = "all", servers, onClose, onChanged }: { to?: RestoreTo; scope?: Scope; servers: ServerInfo[]; onClose: () => void; onChanged: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const info = useBackupInfo();
  const [opened, setOpened] = useState<Opened | null>(null);
  const [index, setIndex] = useState(0);
  const [where, setWhere] = useState<Where>(to?.where ?? "new-local");
  const [machine, setMachine] = useState("");
  const [server, setServer] = useState(to?.where === "server" ? to.id : "");
  const [name, setName] = useState("");
  const [parts, setParts] = useState<Set<string> | null>(null);
  const [pw, setPw] = useState("");
  const [skipSecrets, setSkipSecrets] = useState(false);
  const [pluginCode, setPluginCode] = useState(false);
  const [updateMods, setUpdateMods] = useState(true);
  const [problem, setProblem] = useState("");
  const [running, setRunning] = useState(false);
  const [ended, setEnded] = useState<{ ok: boolean; notes: string[]; toBuild: ToBuild[]; error?: string; error_key?: string; error_args?: unknown } | null>(null);
  const { run, busy } = useActions();
  const opening = busy("restore:open");
  const starting = busy("restore:start");

  const src = opened?.sources[index];
  const partList = (info?.parts ?? []).filter((p) => src?.parts.includes(p.id));
  const partSet = parts ?? new Set(partList.map((p) => p.id));
  const games = (info?.sources ?? []).filter((s) => s.kind === "game").map((s) => s.game);
  const over = servers.filter((s) => s.ready && !s.shared && s.game === src?.game);
  const machines = opened?.machines ?? [];

  const open = () => run("restore:open", async () => {
    const r = await post("/api/backup/open");
    if (r.error) return toast(serverText(r), true);
    if (r.cancelled) return;
    const o = r as unknown as Opened;
    setOpened(o);
    setIndex(0);
    setParts(null);
    setPluginCode(false);
    setPw("");
    setProblem("");
    setEnded(null);
    const first = o.sources[0];
    setName(first?.source === "server" ? first.name : "");
    setMachine(o.machines[0]?.id ?? "");
    fitWhere(first);
  }, tr("backup:opening"));
  const pickSource = (i: number) => {
    setIndex(i);
    setParts(null);
    setPluginCode(false);
    setPw("");
    setProblem("");
    setEnded(null);
    const s = opened?.sources[i];
    setName(s?.source === "server" ? s.name : "");
    fitWhere(s);
  };
  // opened without a preset target (Settings, the Servers page): a game's backup goes back
  // into the game when it's here, a server's becomes a new server
  const fitWhere = (s?: InFile) => {
    if (to || !s) return;
    setWhere(s.source === "game" && scope === "all" && games.includes(s.game) ? "game" : "new-local");
  };

  const targetName = where === "server" ? servers.find((s) => s.id === server)?.name : where === "game" ? tr("backup:yourGame", { game: src ? GAME[src.game] : "" }) : null;
  const why = !src
    ? tr("backup:whyOpen")
    : !partSet.size
      ? tr("backup:whyPart")
      : where === "new-remote" && !machine
        ? tr("backup:whyMachine")
        : where === "server" && !over.some((s) => s.id === server)
          ? tr("backup:whyServer")
          : where === "server" && over.find((s) => s.id === server)?.state === "running"
            ? tr("backup:whyStop")
            : where === "game" && !games.includes(src.game)
              ? tr("backup:whyNotInstalled", { game: GAME[src.game] })
              : src.secrets && !src.secrets_kept && !skipSecrets && !pw
                ? tr("backup:whyRestorePw")
                : "";
  const restore = async () => {
    if (!src) return;
    if ((where === "server" || where === "game") && !(await ask(tr(partSet.has("mods") ? "backup:overAskMods" : "backup:overAsk", { name: targetName }), { ok: tr("backup:overOk"), danger: true }))) return;
    await run("restore:start", async () => {
      setProblem("");
      const r = await post("/api/backup/restore", { file: opened!.file, index, target: where, machine, server, name, parts: [...partSet], password: pw, skip_secrets: skipSecrets, plugin_code: pluginCode && partSet.has("plugins"), update_mods: updateMods });
      if (r.wrong_password || r.need_password) return setProblem(serverText(r));
      if (r.error) return setProblem(serverText(r));
      setRunning(true);
      onChanged();
    }, tr("backup:starting"));
  };
  const finished = (ok: boolean) => {
    const job = queryClient.getQueryData<Job>(["setupJob"]);
    setRunning(false);
    // notes and the error in the current language (each with its key from the app)
    const j = job as (Job & { error_key?: string; error_args?: unknown }) | undefined;
    setEnded({ ok, notes: serverList(job), toBuild: job?.to_build ?? [], error: ok ? undefined : (j?.error ?? undefined), error_key: ok ? undefined : j?.error_key, error_args: ok ? undefined : j?.error_args });
    toast(ok ? tr("backup:restored") : tr("backup:stopped"), !ok);
    onChanged();
  };

  return (
    <Sheet label={tr("backup:restoreTitle")} onClose={starting || running ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{tr("backup:restoreTitle")}</h2>
        {running ? (
          <JobProgress title={tr("backup:restoring")} long={where === "new-remote"} onEnd={finished} />
        ) : ended ? (
          <>
            <p>{ended.ok ? tr("backup:doneDot") : tr("backup:stoppedPart")}</p>
            {!ended.ok && ended.error && <p className="err-text" role="alert">{serverText(ended)}</p>}
            {ended.notes.length > 0 && <ul className="plain-list">{ended.notes.map((n) => <li key={n}>{n}</li>)}</ul>}
            {ended.toBuild.length > 0 && <ModesToBuild modes={ended.toBuild} onLeave={onClose} />}
            {!ended.ok && where.startsWith("new") && <p className="muted small-note">{tr("backup:newNotFinished")}</p>}
            <div className="row">
              {opened && opened.sources.length > 1 && <button className="btn" onClick={() => setEnded(null)}>{tr("backup:another")}</button>}
              <button className="btn primary" onClick={onClose}>{tr("backup:done")}</button>
            </div>
          </>
        ) : (
          <>
            <div className="row">
              <BusyButton className={opened ? "btn" : "btn primary"} busy={opening} label={opened ? tr("backup:openAnother") : tr("backup:choose")} busyLabel={tr("backup:openingShort")} onClick={open} />
              {opened?.name && <span className="muted small-note mono">{opened.name}</span>}
            </div>
            {!opened && <p className="muted measure">{tr("backup:fileHelp")}</p>}
            {!opened && info?.kept_dir && <p className="muted small-note"><Trans t={tr} k="backup:keptDir" vars={{ dir: info.kept_dir }} components={{ path: <span className="mono" /> }} /></p>}
            {scope === "all" && opened?.app_prefs && <PrefsBack file={opened.file} prefs={opened.app_prefs} />}
            {opened && opened.sources.length > 1 && (
              <div className="pick-list" role="radiogroup" aria-label={tr("backup:whatToRestore")}>
                {opened.sources.map((s, i) => (
                  <label key={i} className="pick-row">
                    <input type="radio" name="restore-source" checked={i === index} onChange={() => pickSource(i)} />
                    <span className="grow">{srcName(s)}</span>
                    <span className="muted small-note">{s.source === "game" ? tr("backup:aGame") : tr("backup:aServer")} · {GAME[s.game]}</span>
                  </label>
                ))}
              </div>
            )}
            {src && (
              <>
                <p className="muted">
                  {[
                    src.source === "game" ? tr("backup:ofGame") : tr("backup:ofServer"),
                    GAME[src.game],
                    src.content === "full" ? tr("backup:full") : tr("backup:light"),
                    bytes(src.bytes),
                    src.components ? tr("backup:mods", { count: src.components }) : "",
                    src.maps ? tr("backup:downloads", { count: src.maps }) : "",
                    src.created && src.app_version
                      ? tr("backup:madeOnWith", { date: made(src.created), version: src.app_version })
                      : src.created
                        ? tr("backup:madeOn", { date: made(src.created) })
                        : src.app_version
                          ? tr("backup:withVersion", { version: src.app_version })
                          : "",
                  ].filter(Boolean).join(" · ")}
                </p>
                <div className="field">
                  <span>{tr("backup:restoreTo")}</span>
                  <div className="methods" role="radiogroup" aria-label={tr("backup:restoreTo")}>
                    <button type="button" className="method" role="radio" aria-checked={where === "new-local"} onClick={() => setWhere("new-local")}>
                      <span className="method-name">{tr("backup:newLocal")}</span>
                      <span className="method-blurb">{tr("backup:newLocalBlurb")}</span>
                    </button>
                    <button type="button" className="method" role="radio" aria-checked={where === "new-remote"} disabled={!machines.length} onClick={() => setWhere("new-remote")}>
                      <span className="method-name">{tr("backup:newRemote")}</span>
                      <span className="method-blurb">{machines.length ? tr("backup:newRemoteBlurb") : tr("backup:newRemoteNone")}</span>
                    </button>
                    <button type="button" className="method" role="radio" aria-checked={where === "server"} disabled={!over.length} onClick={() => setWhere("server")}>
                      <span className="method-name">{tr("backup:over")}</span>
                      <span className="method-blurb">{over.length ? tr("backup:overBlurb") : tr("backup:overNone", { game: GAME[src.game] })}</span>
                    </button>
                    {scope === "all" && <button type="button" className="method" role="radio" aria-checked={where === "game"} disabled={!games.includes(src.game)} onClick={() => setWhere("game")}>
                      <span className="method-name">{tr("backup:game", { game: GAME[src.game] })}</span>
                      <span className="method-blurb">{tr("backup:gameBlurb")}</span>
                    </button>}
                  </div>
                </div>
                {where.startsWith("new") && (
                  <label className="field">
                    <span>{tr("backup:name")}</span>
                    <input className="search" placeholder={tr("backup:namePlaceholder")} value={name} onChange={(e) => setName(capName(e.target.value))} />
                    <NameLeft name={name} />
                  </label>
                )}
                {where === "new-remote" && (
                  <label className="field">
                    <span>{tr("backup:machine")}<Info text={tr("backup:machineInfo")} /></span>
                    <select value={machine} onChange={(e) => setMachine(e.target.value)}>
                      {machines.map((m) => <option key={m.id} value={m.id}>{m.host} ({m.user})</option>)}
                    </select>
                  </label>
                )}
                {where === "server" && (
                  <label className="field">
                    <span>{tr("backup:server")}</span>
                    <select value={server} onChange={(e) => setServer(e.target.value)}>
                      <option value="">{tr("backup:pickOne")}</option>
                      {over.map((s) => <option key={s.id} value={s.id}>{s.name}{s.host ? tr("backup:onHostSuffix", { host: s.host }) : ""}</option>)}
                    </select>
                  </label>
                )}
                {src.source === "game" && where !== "game" && <p className="muted small-note">{tr("backup:gameKeepsServer")}</p>}
                {src.source === "server" && where === "game" && <p className="muted small-note">{tr("backup:serverToGame")}</p>}
                <div className="field">
                  <span>{tr("backup:restored2")}</span>
                  <PartChecks parts={partList} chosen={partSet} onChange={setParts} disabled={starting} />
                  {src.plugin_code && partSet.has("plugins") ? (
                    <label className="check-row">
                      <input type="checkbox" checked={pluginCode} disabled={starting} onChange={(e) => setPluginCode(e.target.checked)} />
                      <span>{tr("backup:pluginCode", { count: src.plugin_code })}<Info text={pluginCodeNote()} /></span>
                    </label>
                  ) : null}
                  {src.content === "full" && partSet.has("mods") && (
                    <label className="check-row">
                      <input type="checkbox" checked={updateMods} disabled={starting} onChange={(e) => setUpdateMods(e.target.checked)} />
                      <span>
                        {tr("backup:updateMods")}
                        <Info text={`${src.app_version && info?.app_version && src.app_version !== info.app_version ? tr("backup:madeWith", { version: src.app_version }) : ""}${tr("backup:updateModsInfo")}`} />
                      </span>
                    </label>
                  )}
                  {src.content === "full" && partSet.has("mods") && <small>{tr("backup:modsFromSetup")}</small>}
                  <small>{tr("backup:cfgWarning")}</small>
                </div>
                {src.secrets && src.secrets_kept && <p className="muted small-note">{tr("backup:keptCopy")}</p>}
                {src.secrets && !src.secrets_kept && (
                  <div className="field">
                    <span>{tr("backup:pwTitle")}<Info text={passwordsNote()} /></span>
                    <input className="search" type="password" autoComplete="off" placeholder={tr("backup:pwPlaceholder")} disabled={skipSecrets} value={pw} onChange={(e) => { setPw(e.target.value); setProblem(""); }} />
                    <label className="check-row">
                      <input type="checkbox" checked={skipSecrets} onChange={(e) => { setSkipSecrets(e.target.checked); setProblem(""); }} />
                      <span>{tr("backup:withoutThem")}</span>
                    </label>
                  </div>
                )}
                {problem && <p className="err-text" role="alert">{problem}</p>}
                <div className="row">
                  <BusyButton className="btn primary" busy={starting} disabled={!!why} label={tr("backup:restore")} busyLabel={tr("backup:startingShort")} onClick={restore} />
                  <button className="btn" disabled={starting} onClick={onClose}>{tr("backup:cancel")}</button>
                  {why && <span className="muted small-note">{why}</span>}
                </div>
              </>
            )}
          </>
        )}
      </div>
    </Sheet>
  );
}
