import { useEffect, useRef, useState, type ReactNode } from "react";
import { ControlRoute } from "./ShareControl";
import { HOOK_HOWTO } from "./CrashPanel";
import { copyText, getJson, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import type { ServerInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { useDirty } from "../store";
import { TabLink } from "./goto";
import { tr, Trans, serverText } from "../i18n";

type Mode = "caddy" | "tunnel";
type Settings = { enabled: boolean; domain: string; origins: string[]; counter: boolean; mode: Mode; fastdl: boolean };
type Live = { online: boolean; name?: string; map?: string; players?: number; bots?: number; max_players?: number };
type Status = {
  host: string | null;
  settings: Settings;
  /** a tunnel token is saved on this computer (the token itself never comes back) */
  token_saved: boolean;
  /** the app runs its own cloudflared for this server */
  own_tunnel: boolean;
  /** a Cloudflare Tunnel set up by hand on the machine (cloudflared.service) */
  existing_tunnel: "running" | "stopped" | null;
  /** the status service's port on the machine (a tunnel's hostname points at it) */
  port: number;
  suggested_domain: string | null;
  state: "off" | "running" | "not_answering";
  reason: string | null;
  live: Live | null;
  status_url: string | null;
  visit_url: string | null;
  /** the address players download from with fast downloads on */
  fastdl_url: string | null;
  /** which Discord links are saved (the links never come back), and the address people join */
  discord: { live: boolean; busy: boolean; address: string | null };
};
type Reply = { ok?: boolean; error?: string; port?: number; port_moved?: boolean };
type Hook = "live" | "busy";
/** a Discord link: newly pasted text, or "remove" to take the saved one away */
type Form = { domain: string; origins: string; counter: boolean; mode: Mode; fastdl: boolean; token: string; live: string; busy: string; drop: Record<Hook, boolean> };

const post = (path: string, body: unknown = {}) => postJson<Reply>(path, body).catch((): Reply => ({ error: tr("webStatus:post.couldntReachTheApp") }));
const USUAL_PORT = 8090;
const HOOK_HELP = () => (tr("webStatus:hookHelp.keptOnThisComputerAnd"));
/** shared control listens this far above the status service (control/agent.rs PORT_OFFSET) */
const CONTROL_OFFSET = 1000;

/** The sites that usually go with a status address: status.example.com gives
 *  https://example.com and https://www.example.com. */
function sitesFor(domain: string): string[] {
  const labels = domain.trim().toLowerCase().replace(/^https?:\/\//, "").replace(/[/.]+$/, "").split(".").filter(Boolean);
  if (labels.length < 2) return [];
  const parent = (labels.length > 2 ? labels.slice(1) : labels).join(".");
  return [`https://${parent}`, `https://www.${parent}`];
}

/** The page's name, the same as its tab (Servers.tsx) */
const TITLE = () => (tr("webStatus:title.websiteDownloadsDiscord"));

const originList = (text: string) => text.split(/[\s,]+/).map((o) => o.trim()).filter(Boolean);

/** Website, downloads & Discord for a server on a Linux machine: a small service on the machine
 *  for the Discord messages (needs nothing else) and, at an address of the host's own, fast
 *  downloads, shared control for helpers, and the live status and visit counter for their site. */
export function WebStatus({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [st, setSt] = useState<Status | null>(null);
  const [form, setForm] = useState<Form | null>(null);
  const [failed, setFailed] = useState("");
  const key = (what: string) => `webstatus:${server.id}:${what}`;
  const installing = busy(key("install"));
  const turningOff = busy(key("off"));
  const working = installing || turningOff;
  const dirty = useRef(false);
  const [isDirty, setIsDirty] = useState(false);
  const markDirty = (v: boolean) => {
    dirty.current = v;
    setIsDirty(v);
  };
  useDirty("webstatus", isDirty);

  const load = async () => {
    const r = await getJson<Status & { error?: string }>(`/api/servers/${server.id}/webstatus`).catch(() => null);
    if (!r || !r.settings) return setFailed(r?.error || tr("webStatus:post.couldntReachTheApp"));
    setFailed("");
    setSt(r);
    if (!dirty.current) {
      const s = r.settings;
      // nothing entered yet: the usual sites for the address, ready to change
      const origins = s.origins.length ? s.origins : s.domain ? sitesFor(s.domain) : [];
      setForm({ domain: s.domain, origins: origins.join("\n"), counter: s.counter, mode: s.mode, fastdl: s.fastdl, token: "", live: "", busy: "", drop: { live: false, busy: false } });
    }
  };
  useEffect(() => {
    markDirty(false);
    setSt(null);
    setForm(null);
    let t = 0;
    let live = true;
    // it asks the internet each time, so not too often
    const tick = async () => {
      if (!document.hidden) await load();
      if (live) t = window.setTimeout(tick, 15000);
    };
    tick();
    return () => {
      live = false;
      clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);

  const set = (patch: Partial<Form>) => {
    markDirty(true);
    setForm((f) => (f ? { ...f, ...patch } : f));
  };
  // the address picked and no sites yet: the usual ones for it
  const fillSites = () => {
    if (form && !form.origins.trim()) {
      const sites = sitesFor(form.domain);
      if (sites.length) set({ origins: sites.join("\n") });
    }
  };

  // a saved secret, for the eye: the app shows them in its own window only, never on the
  // phone (there the eye shows just what was typed)
  const secret = async (kind: string) => {
    const r = await postJson<{ value?: string | null }>(`/api/servers/${server.id}/webstatus/secret`, { kind }).catch(() => ({ value: null }));
    return r.value ?? null;
  };
  const install = () => {
    if (!form || !st || working) return;
    const again = st.settings.enabled;
    run(key("install"), async () => {
      // a Discord link goes only when it's new or taken away; otherwise the saved one stays
      const hook = (h: Hook) => (form[h].trim() ? form[h] : form.drop[h] ? "" : undefined);
      const r = await post(`/api/servers/${server.id}/webstatus`, { enabled: true, domain: form.domain, origins: originList(form.origins), counter: form.counter, mode: form.mode, fastdl: form.fastdl, token: form.token, discord_live: hook("live"), discord_busy: hook("busy") });
      if (r.error) {
        toast(serverText({ ...r }), true);
        load();
        return;
      }
      markDirty(false);
      if (r.port_moved && form.mode === "tunnel") toast(tr("webStatus:webStatus.theServiceMovedToPort", { port: r.port }), true);
      else toast(again ? tr("webStatus:webStatus.theServiceIsUpdated") : form.mode === "caddy" && form.domain.trim() ? tr("webStatus:webStatus.theServiceIsSetUp") : tr("webStatus:webStatus.theServiceIsSetUp2"));
      load();
    }, again ? tr("webStatus:webStatus.updatingTheServiceOn", { name: server.name }) : tr("webStatus:webStatus.settingUpTheServiceOn", { name: server.name }));
  };
  const turnOff = async () => {
    if (!form || !st || working) return;
    if (!(await ask(tr("webStatus:webStatus.turnOffTheServiceFast"), { ok: tr("webStatus:webStatus.turnItOff"), danger: true }))) return;
    return run(key("off"), async () => {
      // only turns it off: edits not saved yet stay in the form, unsaved
      const s = st.settings;
      const r = await post(`/api/servers/${server.id}/webstatus`, { enabled: false, domain: s.domain, origins: s.origins, counter: s.counter, mode: s.mode, fastdl: s.fastdl });
      if (r.error) return toast(serverText({ ...r }), true);
      toast(dirty.current ? tr("webStatus:webStatus.theServiceIsOffYour") : tr("webStatus:webStatus.theServiceIsOff"));
      load();
    }, tr("webStatus:webStatus.turningOffTheServiceOn", { name: server.name }));
  };

  if (!st || !form) {
    return (
      <div className="stack">
        <SectionHead docs="website-status" title={TITLE()} />
        {failed ? <LoadError text={failed} onRetry={load} /> : <Skeleton rows={4} />}
      </div>
    );
  }

  const saved = st.settings;
  const hasAddress = !!form.domain.trim();
  const domain = form.domain.trim().toLowerCase() || tr("webStatus:webStatus.yourAddress");
  const tunnel = form.mode === "tunnel";
  const usesExisting = tunnel && st.existing_tunnel === "running" && !st.own_tunnel;
  const service = `http://localhost:${st.port}`;
  const tag = installing ? tr("webStatus:webStatus.settingUp") : turningOff ? tr("webStatus:webStatus.turningOff") : st.state === "running" ? tr("webStatus:webStatus.running") : st.state === "not_answering" ? tr("webStatus:webStatus.notAnswering") : tr("webStatus:webStatus.off");

  return (
    <div className="stack hltv">
      <SectionHead
        docs="website-status"
        title={TITLE()}
        note={tr("webStatus:webStatus.aSmallServiceOnThe")}
      />
      {failed && <p className="muted small-note" role="status">{tr("webStatus:webStatus.cantReachTheAppShowing")}</p>}

      <div className="hltv-grid">
        <div className="panel">
          <div className="row between">
            <h3>{tr("webStatus:webStatus.service")}</h3>
            <span className={`live${st.state === "running" && !working ? " on" : ""}`}>{tag}</span>
          </div>
          {!saved.enabled ? (
            <p className="muted">{tr("webStatus:webStatus.itsOffFillInThe")}</p>
          ) : st.state === "running" && !saved.domain ? (
            <>
              <p className="muted">{tr("webStatus:webStatus.runningOnTheServerIt")}</p>
              <Health id={server.id} />
            </>
          ) : st.state === "running" ? (
            <>
              <dl className="hltv-facts">
                <Fact label={tr("webStatus:webStatus.game")}>
                  {st.live?.online ? tr(st.live.bots ? "webStatus:webStatus.playingOnBots" : "webStatus:webStatus.playingOn", { name: st.live.name, players: st.live.players, max_players: st.live.max_players, map: st.live.map, count: st.live.bots }) : tr("webStatus:webStatus.thePageWorksTheGame")}
                </Fact>
              </dl>
              <Health id={server.id} />
              <div className="hltv-addresses">
                {st.status_url && saved.origins.length > 0 && <CopyRow label={tr("webStatus:webStatus.statusPageAddress")} value={st.status_url} />}
                {st.visit_url && <CopyRow label={tr("webStatus:webStatus.visitCounterAddress")} value={st.visit_url} />}
                {saved.fastdl && st.fastdl_url && <CopyRow label={tr("webStatus:webStatus.fastDownloads")} value={st.fastdl_url} />}
                {saved.origins.length > 0 && (
                  <p className="muted small-note">
                    {st.visit_url ? tr("webStatus:webStatus.pasteStatusAndCounter") : tr("webStatus:webStatus.pasteTheStatusPageAddress")}
                  </p>
                )}
              </div>
            </>
          ) : (
            <>
              {st.reason && <p className="err-text">{serverText(st, "reason")}</p>}
              <p className="muted small-note">{tr("webStatus:webStatus.checkedFromThisComputerEvery")}</p>
            </>
          )}
          {saved.enabled && (
            <div className="row">
              <BusyButton className="btn danger" busy={turningOff} disabled={working} label={tr("webStatus:webStatus.turnOff")} busyLabel={tr("webStatus:webStatus.turningOffBusy")} onClick={turnOff} />
            </div>
          )}
        </div>

        <div className="panel">
          <h3>{tr("webStatus:webStatus.settings")}</h3>
          <fieldset className="plain">
          <div className="field">
            <span>{tr("webStatus:webStatus.discord")}<Info text={HOOK_HELP()} /></span>
            <small>
              {tr("webStatus:webStatus.keepsAMessageInA", { hookHowto: HOOK_HOWTO() })}
              {!st.discord.address && <> <Trans t={tr} k="webStatus:webStatus.setAPublicAddressFor" components={{ TabLink: <TabLink tab="join">{""}</TabLink> }} /></>}
            </small>
          </div>
          <HookField id="live" label={tr("webStatus:webStatus.liveStatusMessage")} what={tr("webStatus:webStatus.theChannelForTheLive")} reveal={() => secret("live")} saved={st.discord.live} value={form.live} drop={form.drop.live} disabled={working} onChange={(v) => set({ live: v })} onDrop={(d) => set({ drop: { ...form.drop, live: d } })} />
          <HookField id="busy" label={tr("webStatus:webStatus.whenPeopleComeOn")} what={tr("webStatus:webStatus.theChannelPeopleChatIn")} reveal={() => secret("busy")} saved={st.discord.busy} value={form.busy} drop={form.drop.busy} disabled={working} onChange={(v) => set({ busy: v })} onDrop={(d) => set({ drop: { ...form.drop, busy: d } })} />

          <label className="field">
            <span>{tr("webStatus:webStatus.address")}<Info text={tr("webStatus:webStatus.aNameOnADomain")} /></span>
            <input className="search" placeholder={st.suggested_domain ?? "files.example.com"} value={form.domain} onChange={(e) => set({ domain: e.target.value })} onBlur={fillSites} spellCheck={false} autoComplete="off" />
            <small>{tr("webStatus:webStatus.neededForFastDownloadsShared")}</small>
          </label>

          {hasAddress && (
            <div className="field">
              <span>{tr("webStatus:webStatus.howItsReached")}</span>
              <div className="seg" role="group" aria-label={tr("webStatus:webStatus.howItsReached")}>
                <button type="button" aria-pressed={!tunnel} onClick={() => set({ mode: "caddy" })}>{tr("webStatus:webStatus.itsOwnHttpsCaddy")}</button>
                <button type="button" aria-pressed={tunnel} onClick={() => set({ mode: "tunnel" })}>{tr("webStatus:webStatus.cloudflareTunnel")}</button>
              </div>
              <small>
                {tunnel
                  ? tr("webStatus:webStatus.cloudflareCarriesTheAddressTo")
                  : tr("webStatus:webStatus.theServerAnswersOnIts")}
              </small>
            </div>
          )}

          {!hasAddress ? null : !tunnel ? (
            <div className="hltv-addresses">
              <p className="muted small-note">
                {st.host ? tr("webStatus:webStatus.dnsRecordAt", { domain, ip: st.host }) : tr("webStatus:webStatus.dnsRecordAtServer", { domain })}
              </p>
              <p className="muted small-note">
                {tr("webStatus:webStatus.theAppOpensTcp80")}
              </p>
            </div>
          ) : usesExisting ? (
            <div className="hltv-addresses">
              <p className="muted">{tr("webStatus:webStatus.usingTheCloudflareTunnelAlready")}</p>
              <p className="muted small-note"><Trans t={tr} k="webStatus:webStatus.inCloudflareTheTunnelsPublic" vars={{ domain, service }} components={{ code: <code /> }} /></p>
              {st.port !== USUAL_PORT && <PortNote port={st.port} />}
              <ControlRoute domain={domain} port={st.port + CONTROL_OFFSET} />
            </div>
          ) : (
            <div className="hltv-addresses">
              {st.existing_tunnel === "stopped" && (
                <p className="err-text small-note">{tr("webStatus:webStatus.theresACloudflareTunnelOn")}</p>
              )}
              <ol className="muted small-note">
                <li>{tr("webStatus:webStatus.inCloudflareOpenZeroTrust")}</li>
                <li><Trans t={tr} k="webStatus:webStatus.addAPublicHostnameWith" vars={{ domain, service }} components={{ code: <code /> }} /></li>
                <li>{tr("webStatus:webStatus.onTheInstallConnectorPage")}</li>
              </ol>
              {st.port !== USUAL_PORT && <PortNote port={st.port} />}
              <ControlRoute domain={domain} port={st.port + CONTROL_OFFSET} />
              <label className="field">
                <span>{tr("webStatus:webStatus.tunnelToken")}<Info text={tr("webStatus:webStatus.keptOnThisComputerAnd")} /></span>
                <SecretInput id="token" placeholder={st.token_saved ? tr("webStatus:webStatus.saved") : tr("webStatus:webStatus.pasteTheToken")} value={form.token} onChange={(v) => set({ token: v })} label={tr("webStatus:webStatus.tunnelToken")} saved={st.token_saved && ON_THIS_COMPUTER ? () => secret("token") : undefined} />
              </label>
            </div>
          )}

          <div className="setting">
            <span className="name">{tr("webStatus:webStatus.fastDownloads")}<span className="note">{hasAddress ? tr("webStatus:webStatus.playersGetMissingMapsSounds") : tr("webStatus:webStatus.playersGetMissingMapsSounds2")}</span></span>
            <Switch on={form.fastdl} disabled={working || (!hasAddress && !form.fastdl)} onChange={(v) => set({ fastdl: v })} label={tr("webStatus:webStatus.fastDownloads")} />
          </div>

          <div className="field">
            <span>{tr("webStatus:webStatus.sitesThatMayShowIt")}<Info text={tr("webStatus:webStatus.yourSitesAddressBrowsersOnly")} /></span>
            <textarea className="invite" style={{ minHeight: 84 }} placeholder={hasAddress ? "https://example.com" : tr("webStatus:webStatus.enterAnAddressAboveFirst")} value={form.origins} disabled={!hasAddress && !form.origins.trim()} onChange={(e) => set({ origins: e.target.value })} spellCheck={false} aria-label={tr("webStatus:webStatus.sitesThatMayShowIt2")} />
            <small>{tr("webStatus:webStatus.onlyForShowingTheServers")}</small>
            {hasAddress && <PagesPreviews onAdd={(o) => set({ origins: [...originList(form.origins).filter((x) => x !== o), o].join("\n") })} />}
          </div>

          <div className="setting">
            <span className="name"><Trans t={tr} k="webStatus:webStatus.visitCounterCountsEachVisit" components={{ span: <span className="note" /> }} /></span>
            <Switch on={form.counter} disabled={working || (!form.origins.trim() && !form.counter)} onChange={(v) => set({ counter: v })} label={tr("webStatus:webStatus.visitCounter")} />
          </div>

          </fieldset>
          {!ON_THIS_COMPUTER && (st.token_saved || st.discord.live || st.discord.busy) && <p className="muted small-note">{tr("webStatus:webStatus.savedTokensAndLinksShow")}</p>}
          <div className="row">
            <BusyButton
              className="btn primary"
              busy={installing}
              disabled={working}
              label={saved.enabled ? tr("webStatus:webStatus.saveAndUpdate") : tr("webStatus:webStatus.install")}
              busyLabel={saved.enabled ? tr("webStatus:webStatus.updatingTheService") : tr("webStatus:webStatus.settingUpTheService")}
              onClick={install}
            />
            {isDirty && !working && <span className="muted small-note">{tr("webStatus:webStatus.unsavedChanges")}</span>}
          </div>
          {installing && <p className="muted small-note">{tunnel && usesExisting ? tr("webStatus:webStatus.settingUpInstallsService") : tr("webStatus:webStatus.settingUpInstalls", { name: tunnel ? "cloudflared" : "Caddy" })}</p>}
        </div>
      </div>
    </div>
  );
}

/** One Discord webhook link: pasted once, then only "Saved" with a way to take it away. */
function HookField({ id, label, what, saved, value, drop, disabled, onChange, onDrop, reveal }: { id: "live" | "busy"; label: string; what: string; saved: boolean; value: string; drop: boolean; disabled: boolean; onChange: (v: string) => void; onDrop: (d: boolean) => void; reveal: () => Promise<string | null> }) {
  return (
    <label className="field">
      <span>{label}</span>
      <div className="row">
        <SecretInput id={id} placeholder={drop ? tr("webStatus:hookField.removedWhenYouSave") : saved ? tr("webStatus:hookField.saved") : tr("webStatus:hookField.webhookUrlFor", { what })} value={value} disabled={disabled || drop} onChange={onChange} label={label} saved={saved && ON_THIS_COMPUTER ? reveal : undefined} />
        {saved && !value && (
          <button type="button" className="btn small" disabled={disabled} onClick={() => onDrop(!drop)}>
            {drop ? tr("webStatus:hookField.keep") : tr("webStatus:hookField.remove")}
          </button>
        )}
      </div>
    </label>
  );
}

/** A field for a secret, hidden as you paste it, with an eye to check what's there. A saved
 *  secret never comes back from the app, so there's only ever what was just typed to show. */
function SecretInput({ id, value, onChange, placeholder, label, disabled, saved }: { id: "token" | "live" | "busy"; value: string; onChange: (v: string) => void; placeholder: string; label: string; disabled?: boolean; saved?: () => Promise<string | null> }) {
  const [shown, setShown] = useState(false);
  // the saved one, asked for when the eye opens on an empty field (shown, not put in the form)
  const [peek, setPeek] = useState<string | null>(null);
  const toggle = async () => {
    if (shown) return setShown(false);
    if (!value && saved) setPeek(await saved());
    setShown(true);
  };
  const showing = shown && !value && peek ? peek : value;
  return (
    <div className="reveal">
      <input className="search" type={shown ? "text" : "password"} placeholder={placeholder} value={showing} readOnly={showing !== value} disabled={disabled} onChange={(e) => onChange(e.target.value)} spellCheck={false} autoComplete="off" aria-label={label} />
      <button type="button" className="btn small" disabled={disabled || (!value && !saved)} aria-pressed={shown} aria-label={shown ? tr(`webStatus:secretHide.${id}`) : tr(`webStatus:secretShow.${id}`)} title={shown ? tr("webStatus:secretInput.hide") : tr("webStatus:secretInput.show")} onClick={toggle}>
        <svg width="18" height="14" viewBox="0 0 18 14" aria-hidden="true">
          <path d="M1 7c2-3.6 4.8-5.5 8-5.5S15 3.4 17 7c-2 3.6-4.8 5.5-8 5.5S3 10.6 1 7z" />
          <circle cx="9" cy="7" r="2.4" />
          {shown && <path d="M2.5 1.5l13 11" />}
        </svg>
      </button>
    </div>
  );
}

function PortNote({ port }: { port: number }) {
  return <p className="muted small-note"><Trans t={tr} k="webStatus:portNote.portInUse" vars={{ usualPort: USUAL_PORT, port }} components={{ code: <code /> }} /></p>;
}

/** Adds https://*.<project>.pages.dev, for a site on Cloudflare Pages and its previews. */
function PagesPreviews({ onAdd }: { onAdd: (origin: string) => void }) {
  const [open, setOpen] = useState(false);
  const [name, setName] = useState("");
  const clean = name.trim().toLowerCase().replace(/\.pages\.dev$/, "");
  const ok = /^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$/.test(clean);
  if (!open) return <button type="button" className="btn small" style={{ justifySelf: "start" }} onClick={() => setOpen(true)}>{tr("webStatus:pagesPreviews.addCloudflarePagesPreviews")}</button>;
  return (
    <div className="row">
      <input className="search" placeholder={tr("webStatus:pagesPreviews.pagesProjectName")} value={name} onChange={(e) => setName(e.target.value)} spellCheck={false} autoComplete="off" aria-label={tr("webStatus:pagesPreviews.pagesProjectName")} />
      <button type="button" className="btn small" disabled={!ok} onClick={() => { onAdd(`https://*.${clean}.pages.dev`); setOpen(false); setName(""); }}>{tr("webStatus:pagesPreviews.add")}</button>
      <button type="button" className="btn small" onClick={() => setOpen(false)}>{tr("webStatus:pagesPreviews.cancel")}</button>
    </div>
  );
}

type Check = { ok: boolean; why?: string };
type HealthReply = { control?: Check | null; fastdl?: Check | null; discord?: Record<string, Check>; error?: string };

/** The rest of what's set up, tried from outside when the page opens: shared control, fast
 * downloads, the Discord links. */
function Health({ id }: { id: string }) {
  const [h, setH] = useState<HealthReply | null>(null);
  const [checking, setChecking] = useState(false);
  const check = async () => {
    setChecking(true);
    try {
      setH(await getJson<HealthReply>(`/api/servers/${id}/webstatus/health`));
    } catch {
      setH({ error: tr("webStatus:post.couldntReachTheApp") });
    } finally {
      setChecking(false);
    }
  };
  useEffect(() => {
    void check();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [id]);
  const rows: [string, Check][] = [];
  if (h?.control) rows.push([tr("webStatus:health.sharedControl"), h.control]);
  if (h?.fastdl) rows.push([tr("webStatus:health.fastDownloads"), h.fastdl]);
  for (const [k, c] of Object.entries(h?.discord ?? {})) rows.push([k === "live" ? tr("webStatus:health.discordLiveMessage") : tr("webStatus:health.discordPosts"), c]);
  if (!checking && h && !h.error && !rows.length) return null;
  return (
    <div className="health">
      {h?.error && <p className="err-text small-note">{serverText(h)}</p>}
      {!h && checking && <p className="muted small-note"><span className="spinner" aria-hidden="true" />{tr("webStatus:health.checkingTheRestFromOutside")}</p>}
      {rows.length > 0 && (
        <dl className="hltv-facts">
          {rows.map(([label, c]) => (
            <Fact key={label} label={label}>
              {c.ok ? <span className="live on">{tr("webStatus:health.working")}</span> : <span className="err-text">{tr("webStatus:health.notWorking", { why: serverText(c, "why") })}</span>}
            </Fact>
          ))}
        </dl>
      )}
      {h && <BusyButton className="btn" busy={checking} label={tr("webStatus:health.checkAgain")} busyLabel={tr("webStatus:health.checking")} onClick={() => void check()} />}
    </div>
  );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>{children}</dd>
    </div>
  );
}

function CopyRow({ label, value }: { label: string; value: string }) {
  const toast = useToast();
  const copy = async () => {
    if (await copyText(value)) toast(tr("webStatus:copyRow.copied"));
    else toast(tr("webStatus:copyRow.couldntCopySelectTheText"), true);
  };
  return (
    <div className="copy-row">
      <span className="muted">{label}</span>
      <div>
        <code className="hltv-cmd" title={value}>{value}</code>
        <button className="btn small" onClick={copy}>{tr("webStatus:copyRow.copy")}</button>
      </div>
    </div>
  );
}
