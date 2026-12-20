import { useEffect, useState, type ReactNode } from "react";
import { copyText, getJson, HttpError, isAbort, ON_THIS_COMPUTER, postJson, targetKey, useActions, usePoll } from "../api";
import { useAppInfo, useServers } from "../queries";
import { gameTitle } from "../games";
import { useNav } from "../store";
import { serverAddress, serverHost, type Online } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, useCommand, useConfirm, useToast } from "../ui";
import { TabLink } from "./goto";
import { capName, NameLeft } from "../serverName";
import { serverText, hasText, tr, Trans, type Vars } from "../i18n";
import { ShareButton } from "../share/ShareButton";
import { card } from "../share/cards";

const F = (k: string, v?: Vars) => tr(`friends:${k}`, v);

export type Share = {
  installed: boolean;
  connected: boolean;
  claim: { code: string; url: string; step: string; error: string } | null;
  phase: "off" | "starting" | "online" | "error";
  error: string;
  address: { host: string | null; ip: string | null; port: number } | null;
  account: string;
  name: string;
  password: string;
  method: "playit" | "tailscale";
  tailscale: { installed: boolean; state?: string; ip?: string | null; name?: string | null };
  port: number;
  /** the port the playit tunnel is for right now (another game's or server's when it differs) */
  shared_port?: number;
  ok?: boolean;
};
export type Direct = { on: boolean; address: string | null; error: string | null; shared_address: boolean; port?: number };
type VLans = Partial<Record<"zerotier" | "radmin" | "hamachi", string>>;

type Method = "lan" | "direct" | "playit" | "tailscale" | "zerotier" | "radmin" | "hamachi";

const METHODS: { id: Method; name: string; blurb: string; tag?: string }[] = [
  // (blurb and tag: friends:method.<id>; a translated name, where there is one, too)
  { id: "lan", name: "This network", blurb: "", tag: "LAN party" },
  { id: "direct", name: "Direct", blurb: "", tag: "UPnP" },
  { id: "playit", name: "playit.gg", blurb: "" },
  { id: "tailscale", name: "Tailscale", blurb: "" },
  { id: "zerotier", name: "ZeroTier", blurb: "" },
  { id: "radmin", name: "Radmin VPN", blurb: "", tag: "Windows only" },
  { id: "hamachi", name: "Hamachi", blurb: "" },
];

/** The computer running Loner-Strike, for steps that differ on a Mac and on Windows
 *  (null on a phone, where it isn't known). */
const OS: "mac" | "windows" | null = !ON_THIS_COMPUTER ? null : /Mac/.test(navigator.platform) ? "mac" : /Win/.test(navigator.platform) ? "windows" : null;

/** The game friends need: the one the page is about (CZ for a Condition Zero game or server: cz-pass Z-15) */
export function useGameName() {
  const id = useAppInfo().data?.game?.id;
  return id ? gameTitle(id) : "Counter-Strike";
}

/** Where friends outside this network reach a game or server on `port`, as Who can join's
 *  Direct and playit.gg steps work it out (each serves one game or server at a time): Direct's
 *  address (or the server's own public address, host:port), else playit's while it shares this port. */
export function outsideAddress(sh: Share | null, direct: Direct | null, port: number, publicAddress?: string | null): { address: string; how: "direct" | "playit" } | null {
  if (direct?.on && direct.address && (direct.port ?? port) === port && !direct.shared_address) return { address: publicAddress || direct.address, how: "direct" };
  const tunnelHere = sh?.shared_port === undefined || sh.shared_port === port;
  if (sh && sh.method === "playit" && sh.phase === "online" && tunnelHere && sh.address) return { address: `${sh.address.ip || sh.address.host}:${sh.address.port}`, how: "playit" };
  return null;
}

/** What the top bar says while a sharing action runs. */
const SHARE_LABEL = ["connect", "disconnect", "cancel", "start", "stop", "server", "method"];


export function inviteText(game: string, name: string, pw: string, addr: string, intro: string[], lanTab: boolean) {
  return [
    name ? F("invite.joinNamed", { game, name }) : F("invite.join", { game }),
    ...(intro.length ? ["", ...intro] : []),
    "",
    ...(lanTab ? [F("invite.lanTab")] : [
      F("invite.browser"),
      `steam://connect/${addr}${pw ? "/" + pw : ""}`,
      "",
      F("invite.console"),
    ]),
    `${pw ? `password ${pw}; ` : ""}connect ${addr}`,
    ...(pw ? ["", F("invite.password", { pw })] : []),
    "",
    F("invite.firstTime"),
  ].join("\n");
}

async function copy(text: string, toast: (t: string, e?: boolean) => void) {
  if (await copyText(text)) toast(F("copied"));
  else toast(F("copyFailed"), true);
}

const noAddress = () => F("noAddress");

function loadMethod(): Method {
  try {
    const m = localStorage.getItem("ls.method") as Method | null;
    if (m && METHODS.some((x) => x.id === m)) return m;
    return localStorage.getItem("ls.lan") === "1" ? "lan" : "playit";
  } catch {
    return "playit";
  }
}

/** Your own game: how it differs from a dedicated server, and a way to make one. */
/** "My squad": the people (not bots) in the game now, with the map; the player marked. */
function squadCard(d: Online) {
  const map = d.state?.map ? tr("share:squad.onMap", { map: d.state.map }) : tr("share:squad.inGame");
  const members = d.players.filter((p) => !p.bot).map((p) => ({ name: p.name, status: p.uid === d.me?.uid ? tr("share:squad.me") : map, you: p.uid === d.me?.uid }));
  return card("squad", { kicker: tr("share:squad.kicker"), title: tr("share:squad.title"), members, sub: d.state?.map ? tr("share:squad.onMap", { map: d.state.map }) : undefined });
}

function OwnGameNote() {
  return (
    <div className="panel">
      <h3>{F("which.title")}</h3>
      <p className="muted measure">{F("which.yours")}</p>
      <p className="muted measure">{F("which.dedicated")}</p>
      <div className="row">
        {ON_THIS_COMPUTER && <button className="btn" onClick={() => useNav.getState().go("servers", "new")}>{F("which.make")}</button>}
        <a className="btn" href="https://lonerstrike.com/docs#lan-which" target="_blank" rel="noreferrer">{F("which.which")}</a>
      </div>
    </div>
  );
}

/** server: when it's a dedicated server's page (its name and who it lets in). settings: that
 *  page's own Who can join form, shown in place of the name and password form here. */
export function Friends({ data, refresh, server, settings }: { data: Online | null; refresh: () => void; server?: { name: string; visibility: string }; settings?: ReactNode }) {
  const ask = useConfirm();
  const toast = useToast();
  const run = useCommand(refresh);
  const [sh, setSh] = useState<Share | null>(null);
  const [missing, setMissing] = useState(false);
  const [method, setMethodRaw] = useState<Method>(loadMethod);
  const [name, setName] = useState<string | null>(null);
  const [pw, setPw] = useState<string | null>(null);
  const [lanAddr, setLanAddr] = useState<string | null>(null);
  const [lanErr, setLanErr] = useState(false);
  const [direct, setDirect] = useState<Direct | null>(null);
  const [directErr, setDirectErr] = useState(false);
  // the first load of sharing failed (a later miss keeps what's shown)
  const [loadErr, setLoadErr] = useState(false);
  const { run: once, busy: busyKey } = useActions();
  const key = (what: string) => `friends:${targetKey()}:${what}`;
  const busy = (what: string) => busyKey(key(what));
  const directBusy = busy("direct");
  const [vlans, setVlans] = useState<VLans>({});
  // a server on a rented machine: friends connect straight to its address
  const open = useNav((n) => n.server);
  const servers = useServers().data;
  const mine = server && open ? servers?.servers.find((x) => x.id === open) : undefined;
  const vps = mine?.host ? mine : undefined;
  const game = useGameName();

  useEffect(() => {
    getJson<{ ip: string | null; port: number }>("/api/app/lan")
      .then((r) => {
        setLanAddr(r.ip ? `${r.ip}:${r.port}` : null);
        setLanErr(!r.ip);
      })
      .catch((e) => !isAbort(e) && setLanErr(true));
    getJson<Direct>("/api/app/direct").then((d) => (setDirect(d), setDirectErr(false))).catch((e) => !isAbort(e) && setDirectErr(true));
  }, []);
  const [tries, setTries] = useState(0);
  usePoll(() =>
    Promise.all([
      getJson<Share>("/api/share")
        .then((s) => ("phase" in s ? (setSh(s), setLoadErr(false)) : setMissing(true)))
        // an app without sharing at all; otherwise a missed poll keeps what's shown
        .catch((e: unknown) => {
          if (e instanceof HttpError && e.status === 404) setMissing(true);
          else if (!isAbort(e)) setLoadErr(true);
        }),
      getJson<VLans>("/api/app/vlans").then(setVlans).catch(() => setVlans({})),
    ]), 3000, [tries]);

  const act = async (action: string, extra: Record<string, unknown> = {}) => {
    let out: Share | null = null;
    await once(key(action), async () => {
      const r = await postJson<Share & { error?: string }>("/api/share", { action, ...extra }).catch(() => null);
      if (!r || (r.ok === false && r.error)) return toast(serverText(r) || F("changeFailed"), true);
      setSh(r);
      out = r;
    }, F(`busy.${SHARE_LABEL.includes(action) ? action : "other"}`));
    return out as Share | null;
  };
  const setMethod = (m: Method) => {
    setMethodRaw(m);
    try { localStorage.setItem("ls.method", m); } catch { /* private window */ }
    if (m === "playit" || m === "tailscale") act("method", { method: m });
  };
  const setDirectOn = (on: boolean) => once(key("direct"), async () => {
    const r = await postJson<Direct>("/api/app/direct", { on }).catch(() => null);
    if (!r) return toast(F("unreachable"), true);
    setDirect(r);
    if (r.error) toast(serverText(r), true);
  }, on ? F("opening") : F("closing"));

  const title = server ? F("titleServer") : F("title");
  if (missing) return <div className="stack"><SectionHead docs="friends" title={title} />{settings}<p className="muted">{F("notInVersion")}</p></div>;
  if (!sh)
    return (
      <div className="stack">
        <SectionHead docs="friends" title={title} />
        {settings}
        {loadErr ? <LoadError text={F("loadFailed")} onRetry={() => (setLoadErr(false), setTries((n) => n + 1))} /> : <Skeleton />}
      </div>
    );

  const serverName = name ?? sh.name;
  const password = pw ?? sh.password;
  const friends = data ? data.players.filter((p) => !p.bot && !p.host).map((p) => p.name) : [];
  const st = data?.state;
  const full = !!st && st.humans + st.bots >= st.maxplayers;

  // playit and Direct each serve one game or server at a time
  const here = sh.port;
  const playitElsewhere = sh.phase !== "off" && sh.shared_port !== undefined && sh.shared_port !== here;
  const directHere = !!direct?.on && (direct.port ?? here) === here;
  const directElsewhere = !!direct?.on && !directHere;
  const lanOnly = server?.visibility === "lan";

  // address + intro text + whether friends see it in the LAN tab, per method
  let address = "";
  let live = false;
  let intro: string[] = [];
  let lanTab = false;
  let steps: ReactNode = null;

  const vlanSteps = (app: string, site: string, url: string, extra: ReactNode, idHint: string) => {
    const ip = vlans[method as "zerotier" | "radmin" | "hamachi"];
    address = ip ?? "";
    live = !!ip;
    lanTab = true;
    intro = [F("vlan.intro", { app, site })];
    return (
      <ol className="steps">
        <li className={ip ? "done" : "now"}>
          <strong>{F("vlan.install", { app })}<Info text={F(`vlanInfo.${method}`)} /></strong>
          <p>{ip ? F("vlan.running") : <><Trans t={tr} k="friends:vlan.download" vars={{ app }} components={{ link: <a href={url} target="_blank" rel="noreferrer" /> }} /> {extra}</>}</p>
        </li>
        <li className={ip ? "done" : "now"}>
          <strong>{F("vlan.make")}</strong>
          <p>{idHint}</p>
        </li>
        <li className={ip ? "now" : ""}>
          <strong>{F("vlan.start")}</strong>
          <p><Trans t={tr} k="friends:vlan.seeLan" vars={{ app }} components={{ b: <b /> }} /></p>
        </li>
      </ol>
    );
  };

  if (method === "lan") {
    address = lanAddr ?? "";
    live = !!lanAddr;
    lanTab = true;
    steps = (
      <ol className="steps">
        <li className={lanErr ? "now" : "done"}><strong>{F("lan.same")}</strong><p>{F("lan.sameNote")}</p>{lanErr && <p className="err-text">{noAddress()}</p>}</li>
        <li className={data ? "done" : "now"}><strong>{server ? F("lan.startServer") : F("lan.startGame")}</strong>{OS === "mac" ? <p>{F("lan.mac")}</p> : OS === "windows" ? <p>{F("lan.windows")}</p> : null}</li>
        <li className={data ? "now" : ""}><strong>{F("lan.join")}</strong><p><Trans t={tr} k={serverName ? "friends:lan.joinNoteNamed" : "friends:lan.joinNote"} vars={{ name: serverName, game }} components={{ b: <b /> }} /></p></li>
      </ol>
    );
  } else if (method === "direct") {
    // a server with a public address (a home server's dynamic DNS name, say) shares that
    address = directHere && direct?.address ? (mine?.public_address ? serverAddress(mine) : direct.address) : "";
    // a shared address (carrier-grade NAT) can't be reached from outside, open port or not
    live = !!address && !direct?.shared_address;
    steps = (
      <ol className="steps">
        <li className={direct?.on ? "done" : "now"}>
          <strong>{F("direct.open")}<Info text={F("direct.openInfo")} /></strong>
          <p>{F("direct.note")}</p>
          {directElsewhere && <p className="muted">{F(server ? "direct.elsewhereServer" : "direct.elsewhereGame", { port: direct?.port })}</p>}
          {directHere ? (
            <BusyButton className="btn danger" busy={directBusy} label={F("direct.stop")} busyLabel={F("direct.stopping")} onClick={() => setDirectOn(false)} />
          ) : (
            <BusyButton className="btn primary" busy={directBusy} label={F("direct.start")} busyLabel={F("direct.asking")} onClick={() => setDirectOn(true)} />
          )}
          {direct?.error && <p className="err-text">{serverText(direct)}</p>}
          {directErr && !direct && <p className="err-text">{noAddress()}</p>}
          {direct?.shared_address && (
            <p className="err-text">{F("direct.shared")}</p>
          )}
        </li>
        <li className={live ? "now" : ""}>
          <strong>{F("direct.send")}</strong>
          <p>{settings ? F("direct.sendNoteWho") : F("direct.sendNoteServer")}</p>
        </li>
      </ol>
    );
  } else if (method === "playit") {
    const isLive = sh.method === "playit" && sh.phase === "online" && !playitElsewhere;
    address = isLive && sh.address ? `${sh.address.ip || sh.address.host}:${sh.address.port}` : "";
    live = isLive;
    steps = (
      <ol className="steps">
        <li className={sh.connected ? "done" : "now"}>
          <strong>{F("playit.account")}<Info text={F("playit.accountInfo")} /></strong>
          <p>{sh.connected ? F("playit.done") : <Trans t={tr} k="friends:playit.signUp" components={{ link: <a href="https://playit.gg/login/create" target="_blank" rel="noreferrer" /> }} />}</p>
        </li>
        <li className={sh.connected ? "done" : "now"}>
          <strong>{F("playit.connect")}</strong>
          {sh.connected ? (
            <p>{F("playit.done")} <BusyButton className="btn small" busy={busy("disconnect")} label={F("playit.disconnect")} busyLabel={F("playit.disconnecting")} onClick={async () => (await ask(F("playit.disconnectAsk"), { ok: F("playit.disconnect"), danger: true })) && act("disconnect")} /></p>
          ) : sh.claim?.step === "failed" ? (
            <><p className="err-text">{sh.claim.error}</p><BusyButton className="btn primary" busy={busy("connect")} label={F("playit.retry")} busyLabel={F("playit.connecting")} onClick={() => act("connect")} /></>
          ) : sh.claim ? (
            <><p><a href={sh.claim.url} target="_blank" rel="noreferrer">{F("playit.approve")}</a>{F("playit.comeBack")} {sh.claim.step === "approve" ? <><span className="spinner" aria-hidden="true" />{F("playit.waitingApprove")}</> : F("playit.waitingPage")}</p><BusyButton busy={busy("cancel")} label={F("playit.cancel")} busyLabel={F("playit.canceling")} onClick={() => act("cancel")} /></>
          ) : (
            <BusyButton className="btn primary" busy={busy("connect")} label={F("playit.connectBtn")} busyLabel={F("playit.connecting")} onClick={async () => { const r = await act("connect"); if (r?.claim) window.open(r.claim.url, "_blank"); }} />
          )}
        </li>
        <li className={isLive ? "done" : sh.connected ? "now" : ""}>
          <strong>{F("playit.share")}</strong>
          <p>{sh.connected ? F("playit.onlyOpen") : F("playit.onceConnected")}</p>
          {playitElsewhere && <p className="muted">{F(server ? "playit.elsewhereServer" : "playit.elsewhereGame")}</p>}
          {sh.connected && (isLive || (sh.phase === "starting" && !playitElsewhere)
            ? <BusyButton className="btn danger" busy={busy("stop")} disabled={busy("start")} label={F("playit.stopSharing")} busyLabel={F("playit.stopping")} onClick={() => act("stop")} />
            : <BusyButton className="btn primary" busy={busy("start")} disabled={busy("stop")} label={F("playit.startSharing")} busyLabel={F("playit.starting")} onClick={() => act("start")} />)}
          {/* still picking an address while starting is a wait, not a fault (sharing.rs read_tunnel) */}
          {sh.error && <p className={sh.phase === "starting" && sh.error.startsWith("playit.gg is still picking") ? "muted" : "err-text"}>{serverText(sh)}</p>}
        </li>
      </ol>
    );
  } else if (method === "tailscale") {
    const ts = sh.tailscale;
    const running = ts.state === "Running" && !!ts.ip;
    address = running ? `${ts.ip}:${sh.port}` : "";
    live = running;
    intro = [F("tailscale.intro")];
    steps = (
      <ol className="steps">
        <li className={ts.installed ? "done" : "now"}><strong>{F("tailscale.install")}<Info text={F("tailscale.installInfo")} /></strong><p>{ts.installed ? F("tailscale.installed") : <a href="https://tailscale.com/download" target="_blank" rel="noreferrer">{F("tailscale.download")}</a>}</p></li>
        <li className={running ? "done" : ts.installed ? "now" : ""}><strong>{F("tailscale.turnOn")}</strong><p>{running ? F("tailscale.connectedAs", { name: ts.name || ts.ip }) : ts.installed ? F(OS === "mac" ? "tailscale.openAppMac" : OS === "windows" ? "tailscale.openAppWindows" : "tailscale.openApp") : F("tailscale.after")}</p></li>
        <li className={running ? "now" : ""}><strong>{F("tailscale.letIn")}</strong><p><Trans t={tr} k="friends:tailscale.letInNote" components={{ link: <a href="https://login.tailscale.com/admin/machines" target="_blank" rel="noreferrer" /> }} /></p></li>
      </ol>
    );
  } else if (method === "zerotier") {
    steps = vlanSteps("ZeroTier", "zerotier.com", "https://www.zerotier.com/download/", null,
      F("vlan.zerotierHint"));
  } else if (method === "radmin") {
    steps = vlanSteps("Radmin VPN", "radmin-vpn.com", "https://www.radmin-vpn.com/",
      OS === "mac" ? <b>{F("vlan.radminMac")}</b> : null,
      F("vlan.radminHint"));
  } else if (method === "hamachi") {
    steps = vlanSteps("Hamachi", "vpn.net", "https://vpn.net/", <span className="muted">{F("vlan.hamachiFree")}</span>,
      F("vlan.hamachiHint"));
  }

  const text = address ? inviteText(game, serverName, password, address, intro, lanTab) : "";

  // the name and join password, the same for every way of connecting (a server's page has its own)
  const yourServer = settings ?? (
    <form
      className="panel"
      onSubmit={async (e) => {
        e.preventDefault();
        if (busy("server")) return;
        const p = password.trim();
        if (!/^[A-Za-z0-9_-]{0,24}$/.test(p)) return toast(F("server.pwRule"), true);
        const r = await act("server", { name: serverName.trim(), password: p });
        if (!r) return;
        // what the app saved shows from now on (it may have tidied it)
        setName(null);
        setPw(null);
        toast(server ? (data ? F("server.savedFor", { name: server.name }) : F("server.savedServer")) : data ? F("server.savedApplied") : F("server.savedGame"));
      }}
    >
      <h3>{F("server.title")}</h3>
      <label className="field">
        <span>{F("server.name")}<Info text={F("server.nameInfo")} /></span>
        <input className="search" placeholder={F("server.namePlaceholder")} value={serverName} onChange={(e) => setName(capName(e.target.value))} />
        <NameLeft name={serverName} />
      </label>
      <label className="field">
        <span>{F("server.pw")}<Info text={F("server.pwInfo")} /></span>
        <div className="row">
          <input className="search" maxLength={24} placeholder={F("server.pwPlaceholder")} spellCheck={false} value={password} onChange={(e) => setPw(e.target.value)} />
          <button type="button" className="btn" onClick={() => {
            const w = ["alpha", "bravo", "delta", "echo", "foxtrot", "kilo", "lima", "oscar", "sierra", "tango", "victor", "zulu"];
            setPw(`${w[Math.floor(Math.random() * w.length)]}-${100 + Math.floor(Math.random() * 900)}`);
          }}>{F("server.makeOne")}</button>
        </div>
        <small>{F("server.pwNote")}</small>
      </label>
      <BusyButton className="btn primary" type="submit" busy={busy("server")} label={F("server.save")} busyLabel={F("server.saving")} />
    </form>
  );

  if (vps) {
    const at = serverAddress(vps);
    const invite = inviteText(game, serverName, password, at, [], false);
    return (
      <div className="stack">
        <SectionHead docs="friends" title={title} note={F("vps.note", { name: vps.name, host: serverHost(vps), game })} />
        <div className="friends">
          <div className="panel">
            <span className={`live ${vps.state === "running" ? "on" : ""}`}>{vps.state === "running" ? F("vps.canJoin") : F("vps.startServer")}</span>
            <div className="address">{at}</div>
            <div className="row">
              <button className="btn" onClick={() => copy(at, toast)}>{F("vps.copyAddress")}</button>
            </div>
            <p className="muted small-note">
              {F("vps.firewall", { port: vps.port })}
            </p>
            <h3>{F("sendThis")}</h3>
            <textarea className="invite" readOnly value={invite} aria-label={F("sendThis")} />
            <div className="row">
              <button className="btn primary" onClick={() => copy(invite, toast)}>{F("copyMessage")}</button>
            </div>
          </div>
          <div className="stack">{yourServer}</div>
        </div>
      </div>
    );
  }

  return (
    <div className="stack">
      <SectionHead docs="friends" title={title} note={server ? F("noteServer", { name: server.name, game }) : F("note", { game })}>
        {data && data.players.some((p) => !p.bot) && <ShareButton label={tr("share:squad.share")} card={() => squadCard(data)} />}
      </SectionHead>
      {!server && <OwnGameNote />}
      {lanOnly && method !== "lan" && (
        <div className="banner"><div>{F("lanOnly")}</div></div>
      )}
      <div className="methods" role="radiogroup" aria-label={F("how")}>
        {METHODS.map((m) => (
          <button key={m.id} role="radio" aria-checked={method === m.id} className="method" onClick={() => setMethod(m.id)}>
            <span className="method-name">{hasText(`friends:method.${m.id}.name`) ? F(`method.${m.id}.name`) : m.name}{m.tag && !(m.id === "radmin" && OS === "windows") && <i>{F(`method.${m.id}.tag`)}</i>}</span>
            <span className="method-blurb">{F(`method.${m.id}.blurb`)}</span>
          </button>
        ))}
      </div>
      <div className="friends">
        <div>
          {steps}
          <p className="muted small-note">
            <Trans t={tr} k="friends:cantGetIn" components={{ link: <a href="https://lonerstrike.com/docs#friends-cant-join" target="_blank" rel="noreferrer" /> }} />
          </p>
        </div>
        <div className="stack">
          {yourServer}

          {live && address && (
            <div className="panel">
              <span className={`live ${data ? "on" : ""}`}>{data ? F("vps.canJoin") : F("startGame")}</span>
              <div className="address">{address}</div>
              {full && st && st.bots === 0 && (
                <div className="banner">
                  <div>{server ? <Trans t={tr} k="friends:fullServer" components={{ tab: <TabLink tab="overview">{""}</TabLink> }} /> : F("fullGame")}</div>
                </div>
              )}
              {full && st && st.bots > 0 && (
                <div className="banner">
                  <div>{F("fullBots")}</div>
                  <BusyButton
                    className="btn primary"
                    busy={busy("make-room")}
                    label={F("makeRoom")}
                    busyLabel={F("makingRoom")}
                    onClick={() => once(key("make-room"), () => run("gm_bots", ["count", String(Math.max(0, Math.min(st.bots, st.maxplayers - st.humans - 2)))]), F("kicking"))}
                  />
                </div>
              )}
              {friends.length > 0 && <p>{F("inGame", { names: friends.join(", ") })}</p>}
              <h3>{F("sendThis")}</h3>
              <textarea className="invite" readOnly value={text} aria-label={F("sendThis")} />
              <div className="row">
                <button className="btn primary" onClick={() => copy(text, toast)}>{F("copyMessage")}</button>
                <button className="btn" onClick={() => copy(address, toast)}>{F("vps.copyAddress")}</button>
              </div>
            </div>
          )}
          {!(live && address) && (
            <div className="panel">
              <h3>{F("sendThis")}</h3>
              <p className="muted">{F("inviteHere")}</p>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
