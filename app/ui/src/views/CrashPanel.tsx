// Crash tracking for a server (agent MCP): a badge ("3 crashes in 24 h") on the server's card and
// page, and on the Health tab the list (details and Copy), a warning for a module known to crash
// servers (the official Ham Sandwich), and Discord alerts through the server's status channel.
// Server: app/src-tauri/src/crashes.rs (the capture on the servers is Y's: docs/notes/Y.md).

import { useEffect, useState } from "react";
import { create } from "zustand";
import { copyText, getJson, postJson } from "../api";
import type { ServerInfo } from "../types";
import { BusyButton, Switch, useToast } from "../ui";
import { DocsLink } from "./DocsLink"; // P5
import { TabLink } from "./goto";
import { tr, Trans, serverText } from "../i18n";

/** How to get a Discord webhook link: the same words everywhere one is asked for (here and
 *  Website, downloads & Discord; the app's own error says the same, webstatus.rs clean_hook) */
export const HOOK_HOWTO = () => (tr("servers:hookHowto.inDiscordOpenTheChannels"));

export type Crash = {
  id: string;
  time: number;
  when: string;
  source: string;
  file: string;
  kind: string;
  map?: string | null;
  mode?: string | null;
  fault?: string | null;
  address?: string | null;
  module?: string | null;
  offset?: string | null;
  uptimeSec?: number | null;
  players?: number | null;
  bots?: number | null;
  stack: string[];
  marks: string[];
  lastLines: string[];
  atStop: boolean;
  note?: string | null;
  build?: Record<string, string>;
};
type Warning = { id: string; module: string; file?: string | null; message: string; fix: string };
type Report = { last24h: number; total: number; crashes: Crash[]; warnings: Warning[]; capture: string; alerts: { discord: boolean; discordLinked: boolean; local?: boolean }; error?: string };
type Summary = Record<string, { last24h: number; warnings: number }>;

/** The crash counts of every server, for the badges: one request for the whole list. */
const useSummary = create<{ s: Summary; at: number; load: () => void }>((set, get) => ({
  s: {},
  at: 0,
  load: () => {
    if (Date.now() - get().at < 60_000) return;
    set({ at: Date.now() });
    void getJson<Summary>("/api/crashes/summary")
      .then((s) => set({ s }))
      .catch(() => undefined);
  },
}));

/** "3 crashes in 24 h" (and a warning mark for a known-bad module); nothing when all is well. */
export function CrashBadge({ id, inline }: { id: string; inline?: boolean }) {
  const s = useSummary((x) => x.s[id]);
  const load = useSummary((x) => x.load);
  useEffect(() => {
    load();
    // (the app reads the servers in the background; ask again in a minute)
    const t = window.setInterval(load, 61_000);
    return () => window.clearInterval(t);
  }, [load]);
  if (!s || (!s.last24h && !s.warnings)) return null;
  const parts = [s.last24h ? tr("servers:crashBadge.crashes", { count: s.last24h }) : "", s.warnings ? tr("servers:crashBadge.crashProneModule") : ""].filter(Boolean);
  return (
    <span className={`live off-line crash-badge${inline ? " inline" : ""}`} title={tr("servers:crashBadge.seeHealthForTheDetails")}>
      {parts.join(" · ")}
    </span>
  );
}

/** One crash as text, for Copy (pasted into Discord or a bug report). */
export function crashText(server: string, c: Crash) {
  const lines = [`${server}: ${c.kind} at ${c.when}${c.map ? ` on ${c.map}` : ""}${c.mode ? ` (${c.mode})` : ""}`];
  if (c.fault) lines.push(`${c.fault}${c.address ? ` at ${c.address}` : ""}${c.module ? ` in ${c.module}${c.offset ? `+${c.offset}` : ""}` : ""}`);
  if (c.build) lines.push(`build: ${Object.entries(c.build).map(([k, v]) => `${k} ${v}`).join(", ")}`);
  if (c.stack.length) lines.push("stack:", ...c.stack.map((s) => `  ${s}`));
  if (c.marks.length) lines.push(tr("servers:crashText.lastMarks"), ...c.marks.map((s) => `  ${s}`));
  if (c.lastLines.length) lines.push(tr("servers:crashText.lastLogLines"), ...c.lastLines.map((s) => `  ${s}`));
  lines.push(`(${c.source}: ${c.file})`);
  return lines.join("\n");
}

function CrashRow({ server, c }: { server: string; c: Crash }) {
  const toast = useToast();
  const [open, setOpen] = useState(false);
  const what = [c.fault, c.module ? `in ${c.module}` : ""].filter(Boolean).join(" ");
  return (
    <li className={c.atStop ? "muted" : undefined}>
      <div className="row between">
        <div>
          <b>{c.when}</b>
          {c.map ? ` · ${c.map}` : ""}
          {c.kind !== "crash" ? ` · ${c.kind}` : ""}
          {what ? <span className="muted"> · {what}</span> : null}
          {c.atStop && <p className="muted small-note">{(c.note ? serverText(c, "note") : null) ?? tr("servers:crashRow.atAStopNotCounted")}</p>}
        </div>
        <div className="row">
          <button type="button" className="btn small" aria-expanded={open} onClick={() => setOpen(!open)}>
            {open ? tr("servers:crashRow.hide") : tr("servers:crashRow.details")}
          </button>
          <button type="button" className="btn small" onClick={async () => toast((await copyText(crashText(server, c))) ? tr("servers:crashRow.copied") : tr("servers:console.couldntCopyIt"), false)}>
            {tr("servers:crashRow.copy")}
          </button>
        </div>
      </div>
      {open && <pre className="crash-detail" style={{ maxHeight: 320, overflow: "auto", whiteSpace: "pre-wrap", fontSize: 12 }}>{crashText(server, c)}</pre>}
    </li>
  );
}

/** The Health tab's crash panel. */
export function CrashPanel({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const [r, setR] = useState<Report | null>(null);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [all, setAll] = useState(false);
  const load = async (fresh: boolean) => {
    setLoading(true);
    try {
      const v = await getJson<Report>(`/api/servers/${server.id}/crashes${fresh ? "?fresh=1" : ""}`);
      if (v.error) setError(serverText(v));
      else {
        setR(v);
        setError("");
      }
    } catch (e) {
      const status = (e as { status?: number })?.status;
      setError(status === 404 || status === 403 ? tr("servers:crashPanel.thisCopyOfLonerStrike") : tr("servers:post.couldntReachTheApp"));
    } finally {
      setLoading(false);
    }
  };
  useEffect(() => {
    void load(false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);
  const alerts = async (on: boolean) => {
    setSaving(true);
    try {
      const v = await postJson<Report>(`/api/servers/${server.id}/crashes/alerts`, { discord: on }).catch((): Report => ({ error: tr("servers:post.couldntReachTheApp") }) as Report);
      if (v.error) return toast(serverText({ ...v }), true);
      setR(v);
      toast(on ? tr("servers:crashPanel.newCrashesWillBePosted") : tr("servers:crashPanel.crashesWontBePostedTo"));
    } finally {
      setSaving(false);
    }
  };
  // a local server's Discord channel (a server on a Linux machine links it in Website, downloads & Discord)
  const [hook, setHook] = useState("");
  const [linking, setLinking] = useState(false);
  const link = async (url: string | null) => {
    setLinking(true);
    try {
      const v = await postJson<Report>(`/api/servers/${server.id}/crashes/discord`, { url }).catch((): Report => ({ error: tr("servers:post.couldntReachTheApp") }) as Report);
      if (v.error) return toast(serverText({ ...v }), true);
      setR(v);
      setHook("");
      toast(url ? tr("servers:crashPanel.linkedNowTurnOnPost") : tr("servers:crashPanel.theDiscordChannelIsUnlinked"));
    } finally {
      setLinking(false);
    }
  };
  const local = r?.alerts.local ?? !server.host;
  const shown = r ? (all ? r.crashes : r.crashes.slice(0, 10)) : [];
  return (
    <div className="panel">
      <div className="row between">
        <h3>{tr("servers:crashPanel.crashes")}</h3>
        <span className="row">
          <DocsLink to="crashes" what={tr("servers:crashPanel.crashTracking")} />
          <BusyButton className="btn small" busy={loading && !!r} label={tr("servers:crashPanel.checkAgain")} busyLabel={tr("servers:state.checking")} onClick={() => void load(true)} />
        </span>
      </div>
      {error && <p className="err-text small-note">{error}</p>}
      {!r && !error && (
        <p className="muted small-note">
          <span className="spinner" aria-hidden="true" />
          {server.host ? tr("servers:crashPanel.readingTheCrashFilesOn", { host: server.host }) : tr("servers:crashPanel.readingTheServersCrashFiles")}
        </p>
      )}
      {r && (
        <>
          {r.warnings.map((w) => (
            <div key={w.id} className="banner" role="alert" style={{ borderLeftColor: "#d9826b" }}>
              <div>
                <b>{w.module}</b>: {serverText(w, "message")} <span className="muted">{serverText(w, "fix")}</span>
              </div>
            </div>
          ))}
          <p className="muted small-note">
            {r.total === 0
              ? tr("servers:crashPanel.noCrashesRecorded")
              : tr(r.capture === "bot brain's crash log" ? "servers:crashPanel.inLast24hBrain" : "servers:crashPanel.inLast24h", { recent: r.last24h, total: r.total })}
          </p>
          {shown.length > 0 && (
            <ul className="upkeep crash-list">
              {shown.map((c) => (
                <CrashRow key={c.id} server={server.name} c={c} />
              ))}
            </ul>
          )}
          {r.crashes.length > 10 && (
            <button type="button" className="btn small" onClick={() => setAll(!all)}>
              {all ? tr("servers:crashPanel.showTheNewest10") : tr("servers:crashPanel.showAll", { count: r.crashes.length })}
            </button>
          )}
          <div className="row between">
            <div>
              <b>{tr("servers:crashPanel.postCrashesToDiscord")}</b>
              <p className="muted small-note">
                {r.alerts.discordLinked
                  ? (local ? tr("servers:crashPanel.newCrashesLinked") : tr("servers:crashPanel.newCrashesStatus"))
                  : local
                    ? tr("servers:crashPanel.pasteAChannelsWebhookUrl")
                    : <><Trans t={tr} k="servers:crashPanel.pasteAWebhookForThe" components={{ TabLink: <TabLink tab="webstatus">{""}</TabLink> }} /></>}
              </p>
            </div>
            {saving ? (
              <span className="muted small-note">
                <span className="spinner" aria-hidden="true" />
                {tr("servers:updates.saving")}
              </span>
            ) : (
              <Switch on={r.alerts.discord} label={tr("servers:crashPanel.postCrashesToDiscord")} disabled={!r.alerts.discordLinked && !r.alerts.discord} onChange={(v) => void alerts(v)} />
            )}
          </div>
          {local &&
            (r.alerts.discordLinked ? (
              <div className="row">
                <span className="muted small-note">{tr("servers:crashPanel.aDiscordChannelIsLinked")}</span>
                <BusyButton className="btn small" busy={linking} label={tr("servers:crashPanel.unlink")} busyLabel={tr("servers:updates.saving")} onClick={() => void link(null)} />
              </div>
            ) : (
              <div className="stack-tight">
                <p className="muted small-note">{HOOK_HOWTO()}</p>
                <div className="row" style={{ flexWrap: "nowrap" }}>
                  <input
                    className="search"
                    style={{ flex: 1, minWidth: 0, maxWidth: "none" }}
                    type="password"
                    autoComplete="off"
                    spellCheck={false}
                    placeholder={tr("servers:crashPanel.webhookUrlForTheChannel")}
                    aria-label={tr("servers:crashPanel.webhookUrlForCrashes")}
                    value={hook}
                    onChange={(e) => setHook(e.target.value)}
                  />
                  <BusyButton className="btn small" busy={linking} disabled={!hook.trim()} label={tr("servers:crashPanel.link")} busyLabel={tr("servers:updates.saving")} onClick={() => void link(hook)} />
                </div>
              </div>
            ))}
        </>
      )}
    </div>
  );
}
