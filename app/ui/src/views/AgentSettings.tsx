import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { copyText, getJsonAt, postJson, useActions } from "../api";
import { queryClient } from "../queries";
import { BusyButton, Info, LoadError, SectionHead, Switch, useConfirm, useToast } from "../ui";
import { useT, serverText } from "../i18n";

// Settings > AI agents: Loner-Strike's Tools for coding agents (Claude Code and others) over
// MCP. The server side is app/src-tauri/src/mcp/; how to connect is in docs/MCP.md.

type Row = { n: number; at: number; tool: string; detail: string; outcome: "done" | "refused" | "failed"; note: string };
type Agents = {
  enabled: boolean;
  changes: boolean;
  running: boolean;
  port: number | null;
  url: string | null;
  token: string;
  error: string | null;
  keep: boolean;
  port_pref: number;
  port_note: string | null;
  setups: Setup[];
  userOnly?: string[];
  log: Row[];
};
type Setup = { client: string; label: string; kind: "stdio" | "http"; where: string; text: string };

const KEY = ["mcpAgents"];
// (keys: translated when shown)
const OUTCOME: Record<Row["outcome"], string> = { done: "agents:done", refused: "agents:notAllowed", failed: "agents:didnTWork" };

/** The AI agents section (computer only: it shows the token). */
export function AgentSettings() {
  const { t } = useT("agents");
  const q = useQuery({
    queryKey: KEY,
    queryFn: ({ signal }) => getJsonAt<Agents>("/api/mcp", null, signal),
    // the activity log fills in while agents work
    refetchInterval: (query) => (query.state.data?.enabled ? 4000 : false),
  });
  const a = q.data ?? null;
  const { run, busy } = useActions();
  const toast = useToast();
  const ask = useConfirm();
  const [showToken, setShowToken] = useState(false);
  const [client, setClient] = useState(() => {
    try { return localStorage.getItem("ls.mcpClient") || "claude-code"; } catch { return "claude-code"; }
  });
  const [http, setHttp] = useState(false);
  const [portText, setPortText] = useState<string | null>(null);

  type Answer = Partial<Agents> & { error?: string | null };
  const post = (path: string, body: unknown = {}) => postJson<Answer>(path, body).catch((): Answer => ({ error: t("couldnTReachTheApp") }));
  const save = (key: string, body: { enabled?: boolean; changes?: boolean; keep?: boolean; port?: number }, label: string) =>
    run(key, async () => {
      const r = await post("/api/mcp", body);
      if (r.enabled === undefined) return toast(r.error ?? t("couldnTChangeThatSetting"), true);
      queryClient.setQueryData(KEY, r);
      if (r.error) toast(serverText(r), true);
    }, label);
  const setOn = (enabled: boolean) => save("mcp:on", { enabled }, enabled ? t("turningOnAiAgents") : t("turningOffAiAgents"));
  const setChanges = async (changes: boolean) => {
    if (changes && !(await ask(t("letAiAgentsChangeThings"), { ok: t("allowChanges") }))) return;
    await save("mcp:changes", { changes }, t("savingTheSetting"));
  };
  const newToken = async () => {
    if (!(await ask(t("makeANewTokenHttp"), { ok: t("newToken"), danger: true }))) return;
    await run("mcp:token", async () => {
      const r = await post("/api/mcp/token");
      if (r.error && !r.token) return toast(serverText(r), true);
      queryClient.setQueryData(KEY, r);
      toast(t("newTokenMade"));
    }, t("makingANewToken"));
  };
  const clearLog = () => run("mcp:clear", async () => {
    const r = await post("/api/mcp/log/clear");
    if (r.token) queryClient.setQueryData(KEY, r);
  }, t("clearing"));
  const copy = async (s: Setup | undefined) => {
    if (s && (await copyText(s.text))) toast(s.where.startsWith("Run") ? t("copiedTerminal") : t("copiedInto", { where: s.where.split(" (")[0] }));
    else toast(t("couldnTCopySelectThe"), true);
  };
  const pickClient = (c: string) => {
    setClient(c);
    try { localStorage.setItem("ls.mcpClient", c); } catch { /* private window */ }
  };
  const clients = (a?.setups ?? []).filter((s) => s.kind === "stdio");
  const hasHttp = (a?.setups ?? []).some((s) => s.client === client && s.kind === "http");
  const setup = (a?.setups ?? []).find((s) => s.client === client && s.kind === (http && hasHttp ? "http" : "stdio")) ?? clients[0];
  const savePort = () => {
    const n = Number(portText);
    setPortText(null);
    if (!a || !portText || n === a.port_pref) return;
    if (!Number.isInteger(n) || n < 1024 || n > 65535) return toast(t("pickAPortFrom1024"), true);
    save("mcp:port", { port: n }, t("movingToTheNewPort"));
  };
  const log = [...(a?.log ?? [])].reverse();

  return (
    <section>
      <SectionHead docs="mcp" title={t("aiAgents")} note={t("letCodingAgentsLikeClaude")} />
      <div className="panel settings-list agent-settings">
        {q.isError && !a && <LoadError text={t("couldnTLoadThisSetting")} onRetry={() => q.refetch()} />}
        <div className="row between setting-line toggle">
          <div>
            <b>{t("letAiAgentsConnect")}</b>
            <p className="muted">{t("offUnlessYouTurnIt")}</p>
          </div>
          <Switch on={!!a?.enabled} label={t("letAiAgentsConnect")} disabled={!a || busy("mcp:on")} onChange={setOn} />
        </div>
        {a?.enabled && (
          <>
            <div className="row between setting-line toggle">
              <div>
                <b>{t("allowChanges")}</b>
                <p className="muted">{t("editMapsAndNavsStart")}</p>
              </div>
              <Switch on={a.changes} label={t("allowAiAgentsToChange")} disabled={busy("mcp:changes")} onChange={setChanges} />
            </div>
            {a.error && <p className="err-text">{a.error}</p>}
            {a.running && setup && (
              <div className="setting-line stack-tight">
                <div className="row between">
                  <div>
                    <b>{t("connectAnAgent")}</b>
                    <p className="muted">{t("setItUpOnceThe")}</p>
                  </div>
                  <div className="row nowrap">
                    <select value={setup.client} onChange={(e) => pickClient(e.target.value)} aria-label={t("yourAgent")}>
                      {clients.map((c) => <option key={c.client} value={c.client}>{c.label}</option>)}
                    </select>
                    <button className="btn primary" onClick={() => copy(setup)}>{t("copy")}</button>
                  </div>
                </div>
                <p className="muted">{setup.where}</p>
                <pre className="mono small agent-command" style={{ padding: "8px 10px", background: "rgba(0,0,0,.18)", borderRadius: 2, whiteSpace: "pre-wrap", margin: 0 }}>{setup.text}</pre>
                {hasHttp && (
                  <label className="row nowrap">
                    <input type="checkbox" checked={http} onChange={(e) => setHttp(e.target.checked)} /> Connect over HTTP with the token instead
                    <Info text={t("forAgentsThatCanT")} />
                  </label>
                )}
              </div>
            )}
            {a.running && (
              <div className="setting-line stack-tight">
                <div className="row between toggle">
                  <div>
                    <b>{t("keepTheSameTokenAcross")}</b>
                    <p className="muted">{t("forHttpSetupsOffA")}</p>
                  </div>
                  <Switch on={a.keep} label={t("keepTheSameTokenAcross")} disabled={busy("mcp:keep")} onChange={(keep) => save("mcp:keep", { keep }, t("savingTheSetting"))} />
                </div>
                <div className="row between">
                  <p className="muted">
                    Port{" "}
                    <input className="search narrow" type="number" min={1024} max={65535} aria-label={t("portForAiAgents")} value={portText ?? String(a.port_pref)} disabled={busy("mcp:port")} onChange={(e) => setPortText(e.target.value)} onBlur={savePort} onKeyDown={(e) => e.key === "Enter" && savePort()} />
                    {"  "}Token: <span className="mono">{showToken ? a.token : "•".repeat(12)}</span>{" "}
                    <button className="link inline" onClick={() => setShowToken((s) => !s)}>{showToken ? "Hide" : "Show"}</button>
                  </p>
                  <BusyButton className="btn" busy={busy("mcp:token")} label={t("newToken")} busyLabel={t("making")} onClick={newToken} />
                </div>
                {a.port_note && <p className="muted">{a.port_note}</p>}
              </div>
            )}
            <div className="setting-line stack-tight">
              <b>{t("whatAgentsCanTDo")}</b>
              <p className="muted">{t("agentsCanDoWhatYou")}</p>
              <ul className="muted" style={{ margin: 0, paddingLeft: 18 }}>
                {(a.userOnly ?? []).map((t) => <li key={t}>{t}</li>)}
              </ul>
              <p className="muted">{t("passwordsTokensAndKeysAre")}</p>
            </div>
            <div className="setting-line stack-tight">
              <div className="row between">
                <div>
                  <b>{t("whatAgentsDid")}</b>
                  <p className="muted">{t("sinceLonerStrikeStartedNewest")}</p>
                </div>
                {log.length > 0 && <BusyButton className="btn small" busy={busy("mcp:clear")} label={t("clear")} busyLabel={t("clearing")} onClick={clearLog} />}
              </div>
              {log.length === 0 ? (
                <p className="muted">{t("nothingYet")}</p>
              ) : (
                <ul className="agent-log" style={{ listStyle: "none", margin: 0, padding: 0, maxHeight: 260, overflowY: "auto", display: "grid", gap: 4 }}>
                  {log.map((r) => (
                    <li key={r.n} className={`agent-log-${r.outcome}`}>
                      <span className="muted">{new Date(r.at * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", second: "2-digit" })}</span>{" "}
                      <b>{r.tool}</b>
                      {r.detail && <span className="mono small"> {r.detail}</span>}
                      {r.outcome !== "done" && <span className={r.outcome === "failed" ? "err-text" : "muted"}> {t(OUTCOME[r.outcome])}{r.note ? `: ${r.note}` : ""}</span>}
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </>
        )}
      </div>
    </section>
  );
}
export default AgentSettings;
