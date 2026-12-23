import { Fragment, Suspense, useEffect, useRef, useState } from "react";
import { useModeGroups } from "../modeGroups";
import { MicSpamPage } from "./MicSpam";
import { useQuery } from "@tanstack/react-query";
import { DocsLink } from "./DocsLink";
import { create } from "zustand";
import { getJson, getJsonAt, ON_COMPUTER_ONLY, ON_THIS_COMPUTER, postJson, useActions, useOnce, usePoll } from "../api";
import { ownMaps, reloadServers, useAppInfo } from "../queries";
import { useDirty, useDirtyStore, useNav } from "../store";
import { gameTitle } from "../games";
import { restartPending, serverAddress, serverHost, type AppInfo, type MapInfo, type Online, type ServerInfo, type ServerList } from "../types";
import { HostingGuide, SizingTable, troubleFor } from "./HostingGuide";
import { copyText } from "../api";
import { JobProgress, UpdateProgress } from "./JobProgress";
import { BusyButton, Info, lazyPage, LoadError, OptionsInfo, PageBoundary, SectionHead, Sheet, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { Admins } from "./Admins";
import { BackupSheet, RestoreSheet, bytes as sizeText } from "./Backup";
import { AddShared, InviteModerator, ROLE_CAN, ROLE_NAME, ShareControl } from "./ShareControl";
import { Applications, LinkHelp, RolesCard } from "./Roles"; // P5: community roles
import { Bots } from "./Bots";
import { Friends } from "./Friends";
import { GetMore, ServerSkins } from "./GetMore";
import { Maps } from "./Maps";
import { Mods } from "./Mods";
import { PlayLive } from "./Play";
import { Players } from "./Players";
import { FUN_NOTE, MatchButtons, RULES_NOTE, SavedSettingsPage, SettingsPage, WithSaved } from "./Settings";
import { useServerStartMode } from "../stores/serverStart";
import type { Scan } from "./Setup";
import { Community } from "./Community";
import { ConsoleInput } from "./ConsoleInput";
import { DailyRestart, ServerExtras } from "./ServerExtras";
import { TabLink } from "./goto";
import { Sounds } from "./Sounds";
import { Welcome } from "./Welcome";
import { CrashBadge, CrashPanel } from "./CrashPanel"; // MCP: crash tracking
import "./servers.css";
import { capName, NameLeft } from "../serverName";
import { noteTab, resolveTab, SECTION_IDS, SECTION_TABS, sectionLabel, sectionOf, sectionWhy, TABS, type ServerTab } from "../serverSections";
import { SideNav, SideNavHost, type SideNavGroup, type SubNav } from "../SideNav";
import { useLiveAnswer } from "../serverLive";
import { englishText, tr, Trans, serverText } from "../i18n";
import { modeDescOf, modeName, shownAs } from "../gameText";
import { ServerMemory } from "./botmemory/ServerMemory";
import { NoGameHelp } from "./NoGameHelp";
import { ServerStatus } from "./ServerStatus";

/** A security check's reason (the backend sends English, by the item's id): the translation
 *  while it's still the English of one of its keys (rcon has two). */
const securityWhy = (i: { id: string; why: string }) => {
  const shared = `servers:security.${i.id}.whyShared`;
  return englishText(shared) === i.why ? tr(shared) : shownAs(`servers:security.${i.id}.why`, i.why);
};

// only servers that use it open this tab
const Hltv = lazyPage(() => import("./Hltv").then((m) => ({ default: m.Hltv })));
const Voice = lazyPage(() => import("./Voice").then((m) => ({ default: m.Voice })));
const ServerChatty = lazyPage(() => import("./ServerChatty").then((m) => ({ default: m.ServerChatty })));
const ServerBotVoices = lazyPage(() => import("./ServerBotVoices").then((m) => ({ default: m.ServerBotVoices })));
const PausedChip = lazyPage(() => import("./ServerBotVoices").then((m) => ({ default: m.PausedChip })));
const Addons = lazyPage(() => import("./Addons").then((m) => ({ default: m.Addons })));
const WebStatus = lazyPage(() => import("./WebStatus").then((m) => ({ default: m.WebStatus })));
const ServerContent = lazyPage(() => import("./tools/community/ServerContent")); // (community)

const GAME = () => ({ cstrike: tr("servers:game.counterStrike16"), czero: tr("servers:game.conditionZero") } as const);
const VISIBILITY = () => ([
  { id: "lan", name: tr("servers:visibility.thisNetwork"), note: tr("servers:visibility.onlyPeopleOnYourWi") },
  { id: "unlisted", name: tr("servers:visibility.anyoneWithTheAddress"), note: tr("servers:visibility.notInSteamsServerList") },
  { id: "listed", name: tr("servers:visibility.listedOnSteam"), note: tr("servers:visibility.inTheGamesOwnServer") },
] as const);
const STATE = () => ({ running: tr("servers:state.running"), stopped: tr("servers:state.stopped"), crashed: tr("servers:state.stoppedCrashed"), "setting-up": tr("servers:state.settingUp"), failed: tr("servers:state.setupDidntFinish"), checking: tr("servers:state.checking") });

/** "this computer" in the app window; on the phone, which computer that is. */
/** A failed setup on the phone: what's done at the computer. */
const FAILED_ON_COMPUTER = () => (tr("servers:failedOnComputer.tryingAgainRebuildingAndDeleting"));

/** How long a server on this computer keeps running (the switch's name is in AppSettings). */
const RUNS_WHILE = () => (tr("servers:runsWhile.aServerOnThisComputer"));
const PUBLIC_ADDRESS_INFO = () => (tr("servers:publicAddressInfo.aDomainNameThatPoints"));
const WHO_CAN_JOIN = () => (tr("servers:whoCanJoin.thisNetworkOnlyPeopleOn"));

type Reply = { ok?: boolean; error?: string; job?: string; id?: string; path?: string; note?: string | null; admins?: number; loner?: boolean; dir?: string | null; lines?: string[]; reply?: string; need_restart_game?: boolean; restart?: boolean; password?: string; public_address?: string | null; listing?: { ok: boolean; error?: string } | null; warnings?: string[] };
const post = (path: string, body: unknown = {}) =>
  postJson<Reply>(path, body)
    .then((r) => (r.error === "forbidden" ? { ...r, error: ON_COMPUTER_ONLY } : r))
    .catch((): Reply => ({ error: tr("servers:post.couldntReachTheApp") }));

function uptime(s: number) {
  if (s < 60) return tr("servers:uptime.justStarted");
  if (s < 3600) return tr("servers:upMin", { min: Math.floor(s / 60) });
  return tr("servers:upHMin", { h: Math.floor(s / 3600), min: Math.floor((s % 3600) / 60) });
}

/** The one question before deleting (or removing) a server: [question, button]. */
function deleteQuestion(s: ServerInfo): [string, string] {
  if (s.imported) return [tr("servers:deleteQuestion.removeFromLonerStrikeIts", { name: s.name }), tr("servers:maintenance.removeFromLonerStrike")];
  if (s.host) return [tr("servers:deleteQuestion.deleteStopsItAndDeletes", { name: s.name, host: s.host }), tr("servers:maintenance.deleteTheServer")];
  return [tr("servers:deleteQuestion.deleteItsFolderMapsSettings", { name: s.name }), tr("servers:maintenance.deleteTheServer")];
}
const wipeQuestion = (s: ServerInfo) =>
  tr("servers:wipeQuestion.rebuildFromScratchEverythingIn", { name: s.name, host: s.host });

// ---- start options saved while running: used after a restart -----------------------------

/** Server id: its uptime when the new start options were saved. Cleared once it restarts. */
const useRestartNeeded = create<{ at: Record<string, number>; mark: (id: string, up: number) => void; clear: (id: string) => void }>((set) => ({
  at: {},
  mark: (id, up) => set((s) => ({ at: { ...s.at, [id]: up } })),
  clear: (id) => set((s) => {
    if (!(id in s.at)) return s;
    const at = { ...s.at };
    delete at[id];
    return { at };
  }),
}));

const ACTION_LABEL: Record<string, string> = { start: "starting", stop: "stopping", restart: "restarting", join: "joining", retry: "settingUp", rebuild: "rebuilding", delete: "deleting", update: "updating" };
/** What prints the machine's host key fingerprints (run on the machine). */
const FINGERPRINT_COMMAND = "for f in /etc/ssh/ssh_host_*_key.pub; do ssh-keygen -lf $f; done";
/** The busy label for an action on a server: "Starting Friday night frags…". */
const actionLabel = (action: string, name: string) => tr(`servers:actionLabel.${ACTION_LABEL[action] ?? "working"}`, { name });

/** An unlisted server can't be joined from a game that's already open (it doesn't answer
 *  the game's lookups), so the game is closed and started again with the address. */
function useJoinRestart() {
  const ask = useConfirm();
  const toast = useToast();
  return async (s: ServerInfo) => {
    // closing the game is for the person at the computer
    if (!ON_THIS_COMPUTER) {
      toast(tr("servers:useJoinRestart.isUnlistedSoTheGame", { name: s.name }), true);
      return null;
    }
    if (!(await ask(tr("servers:useJoinRestart.counterStrikeIsOpenRestart", { name: s.name }), { ok: tr("servers:useJoinRestart.restartAndJoin") }))) return null;
    return post(joinPath(s), { restart: true });
  };
}

type Firewall = { needed?: boolean; ask?: boolean; rule?: string; error?: string };

/** Windows' firewall, the first time a server of this computer's starts (r62 Windows bench,
 *  finding 3; winfirewall.rs): what's about to happen, and a rule named "Loner-Strike game server"
 *  through Windows' administrator prompt, instead of Windows' own question naming the program by
 *  its build (before ReHLDS ls12 "The Half-Life Dedicated Server, Commit: …"; from ls12 "Loner-Strike game server").
 *  Start without it is there too.
 *  Resolves false when the player cancelled the start. */
export function useFirewallFirst() {
  const ask = useConfirm();
  const toast = useToast();
  return async (s: ServerInfo): Promise<boolean> => {
    if (s.host || s.shared || !ON_THIS_COMPUTER || !/Win/.test(navigator.platform)) return true;
    const fw = await getJsonAt<Firewall>(`/api/servers/${s.id}/firewall`, null).catch((): Firewall => ({}));
    if (!fw.needed || !fw.ask) return true;
    let added: Firewall | null = null;
    const go = await ask(tr("servers:firewall.ask", { name: s.name, rule: fw.rule ?? "Loner-Strike game server" }), {
      ok: tr("servers:firewall.without"),
      save: {
        label: tr("servers:firewall.allow"),
        busy: tr("servers:firewall.waiting"),
        failed: () => serverText(added ?? {}) || tr("servers:firewall.failed"),
        run: async () => {
          added = await postJson<Firewall>(`/api/servers/${s.id}/firewall`, { add: true }).catch((): Firewall => ({ error: tr("servers:firewall.failed") }));
          // (it didn't work or the prompt was closed: said, and the server starts anyway)
          if (added.error) toast(serverText(added), true);
          return true;
        },
      },
    });
    if (!go) return false;
    if (!added) await postJson(`/api/servers/${s.id}/firewall`, { add: false }).catch(() => null);
    return true;
  };
}

/** Where Join goes: your server's, or for one shared with you, through its owner's app
 *  (which gives yours the address and password; it's never shown) */
const joinPath = (s: ServerInfo) => (s.shared ? `/api/control/shared/${s.id}/join` : `/api/servers/${s.id}/join`);

/** Running, Stopped... or that the machine it's on didn't answer. */
function StateTag({ s, inline }: { s: ServerInfo; inline?: boolean }) {
  if (s.unreachable) return <span className={`live off-line${inline ? " inline" : ""}`}>{tr("servers:stateTag.cantReach")} {s.shared ? "it" : s.host}</span>;
  return (
    <span className={`live${inline ? " inline" : ""}${s.state === "running" ? " on" : s.state === "crashed" || s.state === "failed" ? " bad" : ""}`}>
      {STATE()[s.state]}
      {s.state === "running" ? ` · ${uptime(s.uptime)}` : ""}
    </span>
  );
}

/** A server's Loner-Strike parts waiting, in short: "plugins, bot brain". */
const updateWhat = (s: ServerInfo) => {
  const names = (s.outdated ?? []).map((p) => (p === "core" ? tr("servers:updateNote.part.core") : p === "foundation" ? tr("servers:updateNote.botBrain") : tr("servers:updateNote.part.mods")));
  return [...new Set(names)].join(tr("common:listSep"));
};
/** When they'll go in (by themselves, or not), and what waits for them. */
function UpdateWhen({ s }: { s: ServerInfo }) {
  return (
    <>
      {s.auto_update === false ? tr("servers:updateNote.automaticUpdatesAreOffFor") : s.auto_update_stopped ? tr("servers:updateNote.theyDidntGoInBy") : tr("servers:updateNote.theyGoInByThemselves")}
      {s.uploads_held && tr("servers:updateNote.uploadsOtherThanItsSettings")}
      {s.update_error && <span className="err-text" role="status"> {serverText(s.update_error)}</span>}
    </>
  );
}
/** Updates waiting that can go in now (not while it's set up, or setup failed). */
const updatesReady = (s: ServerInfo) => !s.updating && !s.update_queued && !!s.outdated?.length && s.state !== "setting-up" && s.state !== "failed";

/** Loner-Strike's updates for a server: going in now, or waiting (what, and when they'll go in). */
function UpdateNote({ s, busy, onUpdate }: { s: ServerInfo; busy: boolean; onUpdate: () => void }) {
  if (s.send_back_owed) return <p className="err-text small-note" role="status">{tr("servers:sendBack.short")}</p>;
  if (s.updating) return <UpdateProgress restarts={s.restarts_after} phase={s.update_phase} job={s.update_job} />;
  if (s.update_queued) return <p className="muted small-note" role="status">{tr("servers:updateNote.updatesWaitingTheirTurnAnother")}</p>;
  if (!updatesReady(s)) return null;
  return (
    <div className="row between update-note">
      <span className="muted small-note">
        {tr("servers:updateNote.updatesWaiting", { what: updateWhat(s) })}
        <UpdateWhen s={s} />
      </span>
      <BusyButton className="btn small" busy={busy} label={tr("servers:updateNote.updateNow")} busyLabel={tr("servers:servers.updating")} onClick={onUpdate} />
    </div>
  );
}

/** A Linux server whose update didn't go in on its machine and whose last good version isn't back
 *  there yet (the app keeps trying by itself): what happened in plain words, and the two ways out */
function SendBack({ s }: { s: ServerInfo }) {
  const [busy, setBusy] = useState<"" | "put-back" | "reinstall">("");
  const [said, setSaid] = useState("");
  const go = async (what: "put-back" | "reinstall") => {
    setBusy(what);
    setSaid("");
    const r = await postJson<{ ok?: boolean; error?: string }>(`/api/servers/${s.id}/${what}`, {}).catch(() => ({ error: tr("servers:post.couldntReachTheApp") }));
    setSaid(r.error ? serverText(r) : tr(what === "put-back" ? "servers:sendBack.putBackDone" : "servers:sendBack.reinstallGoing"));
    setBusy("");
    void reloadServers();
  };
  return (
    <div className="banner server-notice" role="alert">
      <div className="stack">
        <p>{tr("servers:sendBack.what")}</p>
        {s.send_back_why ? <p className="err-text">{serverText({ error: s.send_back_why })}</p> : s.update_error && <p className="err-text">{serverText(s.update_error)}</p>}
        <div className="row gap">
          <BusyButton className="btn small primary" busy={busy === "put-back"} disabled={!!busy || !!s.reinstalling || !!s.updating} label={tr("servers:sendBack.putBack")} busyLabel={tr("servers:sendBack.puttingBack")} onClick={() => void go("put-back")} />
          <BusyButton className="btn small" busy={busy === "reinstall" || !!s.reinstalling} disabled={!!busy || !!s.updating} label={tr("servers:sendBack.reinstall")} busyLabel={tr("servers:sendBack.reinstalling")} onClick={() => void go("reinstall")} />
        </div>
        <p className="muted small-note">{tr("servers:sendBack.how")}</p>
        {said && <p className="small-note" role="status">{said}</p>}
      </div>
    </div>
  );
}

const hiddenKey = (id: string) => `ls.server-updates.dismissed:${id}`;
function hiddenSig(id: string) {
  try { return localStorage.getItem(hiddenKey(id)); } catch { return null; }
}
/** The server page's one update notice, at its top: going in now, waiting its turn, or waiting
 *  (what, when, What's in them, Update now). Not on Health, which has the full Updates block. */
function ServerUpdates({ s, scan, busy, onUpdate, onHealth }: { s: ServerInfo; scan: Scan | null; busy: boolean; onUpdate: () => void; onHealth: () => void }) {
  const [open, setOpen] = useState(false);
  // × hides it until something new is waiting (Health's yellow count stays)
  const sig = [...(s.outdated ?? [])].sort().join(",");
  const [hidden, setHidden] = useState(() => hiddenSig(s.id));
  if (s.updating) return <div className="banner server-notice" role="status"><UpdateProgress restarts={s.restarts_after} phase={s.update_phase} job={s.update_job} /></div>;
  if (s.update_queued) return <div className="banner server-notice" role="status"><div>{tr("servers:serverPage.itsLonerStrikeUpdatesAre")}</div></div>;
  if (!updatesReady(s) || hidden === sig) return null;
  const hide = () => {
    try { localStorage.setItem(hiddenKey(s.id), sig); } catch { /* hidden for this visit only */ }
    setHidden(sig);
  };
  const name = (id: string) => (id === "core" ? tr("misc:files.core") : id === "foundation" ? tr("misc:files.foundation") : scan?.catalog.find((c) => c.id === id)?.name ?? id);
  return (
    <>
      <div className="files-bar server-notice" role="status">
        <span>
          {tr("servers:serverUpdates.waiting", { what: updateWhat(s) })} <span className="muted"><UpdateWhen s={s} /></span>
        </span>
        <span className="files-bar-actions">
          <button type="button" className="btn small" onClick={() => setOpen(true)}>{tr("servers:serverUpdates.whatsInThem")}</button>
          <BusyButton className="btn small primary" busy={busy} label={tr("servers:updateNote.updateNow")} busyLabel={tr("servers:servers.updating")} onClick={onUpdate} />
          <button type="button" className="files-bar-close" aria-label={tr("servers:serverUpdates.hide")} title={tr("servers:serverUpdates.hide")} onClick={hide}>×</button>
        </span>
      </div>
      {open && (
        <Sheet label={tr("servers:serverUpdates.title", { name: s.name })} onClose={() => setOpen(false)} className="sheet files-sheet">
          <div className="sheet-body">
            <h2>{tr("servers:serverUpdates.title", { name: s.name })}</h2>
            <p className="muted small-note">{tr("servers:serverUpdates.madeHere")}</p>
            <ul className="files-update-list">
              {(s.outdated ?? []).map((id) => <li key={id}>{name(id)}</li>)}
            </ul>
            <p className="muted small-note"><UpdateWhen s={s} /> {tr("servers:serverUpdates.settingsOnHealth")}</p>
            <div className="row">
              <BusyButton className="btn primary" busy={busy} label={tr("servers:updateNote.updateNow")} busyLabel={tr("servers:servers.updating")} onClick={() => { setOpen(false); onUpdate(); }} />
              <button type="button" className="btn" onClick={() => { setOpen(false); onHealth(); }}>{tr("servers:serverUpdates.openHealth")}</button>
              <button type="button" className="btn" onClick={() => setOpen(false)}>{tr("servers:serverUpdates.close")}</button>
            </div>
          </div>
        </Sheet>
      )}
    </>
  );
}

/** Loner-Strike's updates for a server, now: straight away, or (people playing) after asking. */
function useApplyUpdates(onChanged: () => void) {
  const ask = useConfirm();
  const toast = useToast();
  const { run } = useActions();
  type Applied = Reply & { people?: number | null; queued?: boolean };
  const apply = (id: string, body: unknown) => postJson<Applied>(`/api/servers/${id}/apply-updates`, body).catch((): Applied => ({ error: tr("servers:post.couldntReachTheApp") }));
  return (s: ServerInfo) => run(`${s.id}:apply-updates`, async () => {
    let r = await apply(s.id, {});
    if (r.ok === false) {
      const question = r.people == null ? tr("servers:useApplyUpdates.playingUnknown", { name: s.name }) : tr("servers:useApplyUpdates.playing", { count: r.people, name: s.name });
      if (!(await ask(question, { ok: tr("servers:useApplyUpdates.updateNow"), danger: true }))) return;
      r = await apply(s.id, { force: true });
    }
    if (r.error) return toast(serverText({ ...r }), true);
    toast(r.queued ? tr("servers:useApplyUpdates.updatesAfterTheOneGoing", { name: s.name }) : tr("servers:useApplyUpdates.updating", { name: s.name }));
    onChanged();
  }, tr("servers:useApplyUpdates.updatingBusy", { name: s.name }));
}

/** A server on a machine that didn't answer: why, the fix if one fits, and asking again. */
function Unreachable({ s, onGuide }: { s: ServerInfo; onGuide?: () => void }) {
  const { run, busy } = useActions();
  const tip = troubleFor(s.unreachable);
  return (
    <div className="unreachable" role="status">
      <p className="err-text">{s.unreachable}</p>
      {tip && <p className="small-note"><b>{tip.q}.</b> <span className="muted">{tip.a}</span></p>}
      <div className="row">
        <BusyButton className="btn small" busy={busy(`${s.id}:recheck`)} label={tr("servers:unreachable.tryAgain")} busyLabel={tr("servers:state.checking")} onClick={() => run(`${s.id}:recheck`, () => reloadServers(), tr("servers:unreachable.checkingBusy", { host: s.host }))} />
        {onGuide ? (
          <button className="btn small" onClick={onGuide}>{tr("servers:unreachable.troubleshooting")}</button>
        ) : (
          ON_THIS_COMPUTER && <span className="muted small-note">{tr("servers:unreachable.moreFixesInAllServers")}</span>
        )}
      </div>
    </div>
  );
}

/** Every server, and making or adding one. Opening a server shows its own page. */
export function Servers({ scan, list, loadError, onOpen, onChanged }: { scan: Scan | null; list: ServerList | null; loadError?: boolean; onOpen: (id: string) => void; onChanged: () => void }) {
  const ask = useConfirm();
  const toast = useToast();
  const [creating, setCreating] = useState(false);
  // Add one you already run (AddExisting)
  const [importing, setImporting] = useState(false);
  const noGameRef = useRef(false);
  // New server in the sidebar: this page, with its window open
  const focus = useNav((s) => s.focus);
  useEffect(() => {
    if (focus !== "new" && focus !== "guide" && focus !== "add") return;
    useNav.getState().clearFocus();
    if (!ON_THIS_COMPUTER) return;
    // the hosting guide's troubleshooting, from an unreachable server's page
    if (focus === "guide") openGuide();
    else if (focus === "add") setImporting(true);
    else if (noGameRef.current) document.querySelector("[data-testid=no-game-help]")?.scrollIntoView({ block: "center" });
    else setCreating(true);
  }, [focus]);
  // Add a shared server: the invite to start with ("" for none), or null when closed
  const [addingShared, setAddingShared] = useState<string | null>(null);
  // an invite pasted anywhere on this page opens it, filled in
  useEffect(() => {
    if (!ON_THIS_COMPUTER) return;
    const onPaste = (e: ClipboardEvent) => {
      const t = e.clipboardData?.getData("text")?.trim() ?? "";
      const inField = (e.target as HTMLElement | null)?.closest("input, textarea, [contenteditable]");
      if (t.startsWith("LS1.") && !inField) setAddingShared(t);
    };
    window.addEventListener("paste", onPaste);
    return () => window.removeEventListener("paste", onPaste);
  }, []);
  // backups of servers (the whole app: Settings, Backup & restore)
  const [exporting, setExporting] = useState(false);
  const [restoring, setRestoring] = useState(false);
  const guide = useRef<HTMLDetailsElement>(null);
  const openGuide = () => {
    if (guide.current) guide.current.open = true;
    requestAnimationFrame(() => document.getElementById("hosting-trouble")?.scrollIntoView({ behavior: "smooth", block: "start" }));
  };
  // from New server: the whole guide, from the top
  const showGuide = () => {
    if (guide.current) guide.current.open = true;
    requestAnimationFrame(() => guide.current?.scrollIntoView({ behavior: "smooth", block: "start" }));
  };

  const { run: once, busy } = useActions();
  const joinRestart = useJoinRestart();
  const firewallFirst = useFirewallFirst();
  const act = async (s: ServerInfo, action: string) => {
    if (action === "delete") {
      const [q, ok] = deleteQuestion(s);
      if (!(await ask(q, { ok, danger: true }))) return;
    }
    if (action === "rebuild" && !(await ask(wipeQuestion(s), { ok: tr("servers:servers.wipeAndRebuild"), danger: true }))) return;
    // the list doesn't know who's on, so stopping always asks
    if (action === "stop" && !(await ask(tr("servers:sharedCard.stopAsk", { name: s.name }), { ok: tr("servers:servers.stopTheServer"), danger: true }))) return;
    if (action === "start" && !(await firewallFirst(s))) return;
    return once(`${s.id}:${action}`, async () => {
    let r: Reply | null = await post(action === "join" ? joinPath(s) : `/api/servers/${s.id}/${action}`);
    if (r.need_restart_game) r = await joinRestart(s);
    if (!r) return;
    if (r.error) return toast(serverText({ ...r }), true);
    if (action === "retry") toast(tr("servers:servers.tryingAgainItCarriesOn"));
    if (action === "rebuild") toast(tr("servers:servers.rebuildingOnItTakes5", { host: s.host }));
    if (action === "join") toast(tr("servers:servers.joining", { name: s.name }));
    if (action === "delete") toast(r.note ? serverText(r, "note") : tr(s.imported ? "servers:servers.serverRemoved" : "servers:servers.serverDeleted", { name: s.name }), !!r.note);
    onChanged();
  }, actionLabel(action, s.name));
  };
  // Loner-Strike's updates for a server: now, or (people playing) after asking
  const updateNow = useApplyUpdates(onChanged);
  const waiting = (list?.servers ?? []).filter((s) => !s.shared && s.outdated?.length && !s.updating && !s.update_queued);
  const updateAll = () => once("servers:apply-updates", async () => {
    for (const s of waiting) await updateNow(s);
  }, tr("servers:servers.updatingServers"));
  const installed = (scan?.installs ?? []).flatMap((i) => i.games.filter((g) => g.installed).map((g) => g.id));
  // the games found, Loner-Strike in them or not (a server is made from one that has it)
  const found = (scan?.installs ?? []).flatMap((i) => i.games.map((g) => g.id));
  // B-W1 (c13 Windows bench): a server is made from the player's own game, so without one the page
  // says so up front (with where to get it) rather than offering a form that's refused at the end
  const noGame = !!scan && installed.length === 0;
  // H1 (c13 Arch bench): a game found but not set up yet is told apart from no game at all
  const notSetUp = noGame && found.length > 0;
  const openSetup = useNav((st) => st.setSetupOpen);
  noGameRef.current = noGame;
  // your own servers, and ones friends shared with you (control/)
  const own = (list?.servers ?? []).filter((s) => !s.shared);
  const shared = (list?.servers ?? []).filter((s) => s.shared);

  return (
    <div className="stack">
      <SectionHead docs="servers" title={tr("servers:servers.servers")} note={tr("servers:servers.optionalDedicatedServersThatRun", { RUNS_WHILE: RUNS_WHILE() })}>
        {ON_THIS_COMPUTER && <button className="btn" onClick={() => setAddingShared("")} title={tr("servers:servers.pasteAModeratorOrAdmin")}>{tr("servers:servers.addASharedServer")}</button>}
        {ON_THIS_COMPUTER && <button className="btn" onClick={() => setImporting(true)} data-testid="add-existing" title={tr("servers:addExisting.tip")}>{tr("servers:servers.addOneYouAlreadyRun")}</button>}
        {ON_THIS_COMPUTER && <button className="btn primary" disabled={noGame} title={notSetUp ? tr("servers:servers.needsSetup") : noGame ? tr("servers:servers.needsGame") : undefined} onClick={() => setCreating(true)}>{tr("servers:servers.newServer")}</button>}
      </SectionHead>

      {!list && (loadError ? <LoadError text={tr("servers:servers.couldntLoadYourServers")} onRetry={() => void reloadServers()} /> : <Skeleton rows={4} />)}

      {notSetUp ? (
        <section className="panel" data-testid="host-not-set-up">
          <h3>{tr("servers:servers.notSetUpTitle")}</h3>
          <p className="measure">{tr("servers:servers.notSetUpText", { game: gameTitle(found[0]) })}</p>
          {ON_THIS_COMPUTER && (
            <div className="row">
              <button className="btn primary" onClick={() => openSetup(true)}>{tr("servers:servers.setItUp")}</button>
            </div>
          )}
        </section>
      ) : (
        noGame && <NoGameHelp title={tr("servers:servers.noGameTitle")} need={tr("servers:servers.needsGameLong")} />
      )}

      {list && own.length === 0 && !noGame && (
        <div className="panel">
          <h3>{shared.length ? tr("servers:servers.noServersOfYourOwn") : tr("servers:servers.noServersYet")}</h3>
          <p className="muted measure">
            {tr("servers:servers.yourOwnGameAlreadyHosts")}
            {!ON_THIS_COMPUTER && tr("servers:servers.makeOneFromTheComputer")}
          </p>
          {ON_THIS_COMPUTER && (
            <div className="row">
              <button className="btn primary" onClick={() => setCreating(true)}>{tr("servers:servers.newServer")}</button>
              <button className="btn" onClick={() => setAddingShared("")}>{tr("servers:servers.addASharedServer")}</button>
            </div>
          )}
        </div>
      )}

      {waiting.length > 1 && (
        <div className="panel row between">
          <p className="muted">{tr("servers:servers.serversHaveLonerStrikeUpdates", { count: waiting.length })}</p>
          <BusyButton className="btn primary" busy={busy("servers:apply-updates")} label={tr("servers:servers.updateAllNow")} busyLabel={tr("servers:servers.updating")} onClick={updateAll} />
        </div>
      )}

      <div className="server-list">
        {own.map((s) => (
          <div key={s.id} className="server">
            <div className="server-head">
              <div>
                <h3>{s.name}</h3>
                <p className="muted">
                  {GAME()[s.game]} · {s.host ? tr("servers:servers.on", { serverHost: serverHost(s) }) : s.public_address ? tr("servers:servers.at", { serverAddress: serverAddress(s) }) : tr("servers:servers.port", { port: s.port })} · {VISIBILITY().find((v) => v.id === s.visibility)?.name}
                  {s.imported ? tr("servers:servers.addedFromYourOwnFolder") : ""}
                </p>
              </div>
              {/* (state and crash count stacked on the right, not spread across the card) */}
              <div className="server-state">
                <StateTag s={s} />
                {!s.shared && <CrashBadge id={s.id} />}
              </div>
            </div>
            {s.error && <p className="err-text">{serverText(s)}</p>}
            <UpdateNote s={s} busy={busy(`${s.id}:apply-updates`)} onUpdate={() => updateNow(s)} />
            {s.restart_needs_app && <p className="muted small-note">{tr(ON_THIS_COMPUTER ? "servers:servers.theDailyRestartOnlyHappens" : "servers:servers.theDailyRestartOnlyHappensRemote")}</p>}
            {s.unreachable && s.state !== "setting-up" && <Unreachable s={s} onGuide={ON_THIS_COMPUTER ? openGuide : undefined} />}
            {s.state === "setting-up" ? (
              <JobProgress server={s.id} long={!!s.host} onEnd={(ok) => { toast(ok ? tr("servers:servers.isReady", { name: s.name }) : tr("servers:servers.settingUpStoppedItSays", { name: s.name }), !ok); onChanged(); }} />
            ) : s.state === "failed" ? (
              ON_THIS_COMPUTER ? (
                <div className="row">
                  <BusyButton className="btn primary" busy={busy(`${s.id}:retry`)} label={tr("servers:servers.tryAgain")} busyLabel={tr("servers:servers.tryingAgain")} onClick={() => act(s, "retry")} />
                  <button className="btn" onClick={() => onOpen(s.id)}>{tr("servers:servers.open")}</button>
                  {s.host && <BusyButton busy={busy(`${s.id}:rebuild`)} label={tr("servers:servers.wipeAndRebuild")} busyLabel={tr("servers:servers.wiping")} onClick={() => act(s, "rebuild")} />}
                  <BusyButton className="btn danger" busy={busy(`${s.id}:delete`)} label={s.imported ? tr("servers:servers.remove") : tr("servers:servers.delete")} busyLabel={s.imported ? tr("servers:servers.removing") : tr("servers:servers.deleting")} onClick={() => act(s, "delete")} />
                </div>
              ) : (
                <div className="row">
                  <button className="btn" onClick={() => onOpen(s.id)}>{tr("servers:servers.open")}</button>
                  <span className="muted small-note">{FAILED_ON_COMPUTER()}</span>
                </div>
              )
            ) : (
              <div className="row">
                <button className="btn primary" onClick={() => onOpen(s.id)}>{tr("servers:servers.open")}</button>
                {s.state === "running" ? (
                  <>
                    <BusyButton busy={busy(`${s.id}:join`)} label={ON_THIS_COMPUTER ? tr("servers:servers.join") : tr("servers:servers.joinOnTheComputer")} busyLabel={tr("servers:servers.joiningBusy")} onClick={() => act(s, "join")} />
                    <BusyButton className="btn danger" busy={busy(`${s.id}:stop`)} disabled={!!s.updating} label={tr("servers:servers.stop")} busyLabel={tr("servers:servers.stopping")} onClick={() => act(s, "stop")} />
                  </>
                ) : (
                  <BusyButton busy={busy(`${s.id}:start`)} disabled={!!s.unreachable || !!s.updating} label={tr("servers:servers.start")} busyLabel={tr("servers:servers.starting")} onClick={() => act(s, "start")} />
                )}
                {ON_THIS_COMPUTER && <BusyButton className="btn danger push" busy={busy(`${s.id}:delete`)} disabled={!!s.updating} label={s.imported ? tr("servers:servers.remove") : tr("servers:servers.delete")} busyLabel={s.imported ? tr("servers:servers.removing") : tr("servers:servers.deleting")} onClick={() => act(s, "delete")} />}
              </div>
            )}
          </div>
        ))}
      </div>

      {shared.length > 0 && (
        <section className="stack-tight" aria-labelledby="shared-with-you">
          <h2 id="shared-with-you">{tr("servers:servers.sharedWithYou")}</h2>
          <div className="server-list">
            {shared.map((s) => <SharedCard key={s.id} s={s} onOpen={onOpen} onChanged={onChanged} />)}
          </div>
          <p className="muted small-note measure">{tr("servers:servers.theseRunOnTheirOwners")}</p>
        </section>
      )}

      {/* the less common ones, under the list rather than crowding the heading */}
      {ON_THIS_COMPUTER && (
        <div className="row server-more">
          {list && list.servers.length > 0 && <button className="btn" onClick={() => setExporting(true)}>{tr("servers:servers.backUpServers")}</button>}
          <button className="btn" onClick={() => setRestoring(true)}>{tr("servers:servers.restoreABackup")}</button>
        </div>
      )}

      <WhereToHost />
      <GoodPractice />
      {ON_THIS_COMPUTER && (
        <details className="where-to-host" ref={guide}>
          <summary><h2>{tr("servers:servers.settingUpALinuxServer")}</h2><span className="muted">{tr("servers:servers.stepByStepFromRenting")}</span><DocsLink to="vps" what={tr("servers:servers.settingUpALinuxServer2")} /></summary>
          <HostingGuide />
        </details>
      )}

      {creating && (
        <NewServer
          servers={list?.servers ?? []}
          games={installed}
          onClose={() => setCreating(false)}
          onGuide={() => { setCreating(false); showGuide(); }}
          onCreated={() => { setCreating(false); onChanged(); }}
        />
      )}
      {addingShared !== null && <AddShared initial={addingShared} onClose={() => setAddingShared(null)} onAdded={async (id) => { setAddingShared(null); await reloadServers(); onOpen(id); }} />}
      {importing && <AddExisting onClose={() => setImporting(false)} onDone={() => { setImporting(false); onChanged(); }} />}
      {exporting && <BackupSheet scope="servers" onClose={() => setExporting(false)} />}
      {restoring && <RestoreSheet scope="servers" servers={list?.servers ?? []} onClose={() => setRestoring(false)} onChanged={onChanged} />}
    </div>
  );
}

type Tab = ServerTab;
/** The live tabs a stopped server on this computer sets up before it starts */
const SAVED_TABS: Tab[] = ["match", "fun", "addons", "bots", "micspam"];
/** The tabs a server shared with you opens, by your role there (the owner's app decides
 *  what actually goes through; these are the pages that role uses). Mods need setup on
 *  the owner's side, so they aren't here yet. The rest show dimmed. */
const SHARED_TABS: Record<"admin" | "moderator", Tab[]> = {
  admin: ["overview", "extras", "modes", "bots", "match", "fun", "players", "moderation", "stats", "welcome", "share", "maps", "sounds"],
  moderator: ["overview", "players", "moderation", "stats"],
};
/** The tabs a server shows at all: Website, downloads & Discord only for a Linux server, Shared control only on this computer. */
function tabsShown(s: ServerInfo): Tab[] {
  return TABS().filter((t) => (!t.remote || !!s.host) && ((t.id !== "share" && t.id !== "creations") || ON_THIS_COMPUTER)).map((t) => t.id);
}
/** The tabs you can use: all of yours, or your role's. */
function tabsFor(s: ServerInfo): Tab[] {
  return s.shared ? SHARED_TABS[s.shared.role] : tabsShown(s);
}
/** Who a dimmed tab is for. */
const lockedFor = (t: Tab) => (SHARED_TABS.admin.includes(t) ? tr("servers:lockedFor.adminsOnly") : tr("servers:lockedFor.ownerOnly"));

// the tab last open, kept when you switch to another server
let lastTab: Tab | null = null;
/** Where a server's page opens: the tab you were on (if this server has it), else Overview;
 *  a Moderator starts on Players, or Moderation while the server is stopped. */
function firstTab(s: ServerInfo): Tab {
  if (lastTab && tabsFor(s).includes(lastTab)) return lastTab;
  if (s.shared?.role === "moderator") return s.state === "running" ? "players" : "moderation";
  return "overview";
}

type RunningJob = { title: string; done: string; retry?: () => void };

/** A server a friend shared with you, in the list: your role, and what it lets you do here. */
function SharedCard({ s, onOpen, onChanged }: { s: ServerInfo; onOpen: (id: string) => void; onChanged: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const role = s.shared!.role;
  const reachable = s.shared!.reachable;
  const act = async (action: "start" | "stop" | "restart") => {
    if (action !== "start" && !(await ask((action === "stop" ? tr("servers:sharedCard.stopAsk", { name: s.name }) : tr("servers:sharedCard.restartAsk", { name: s.name })), { ok: action === "stop" ? tr("servers:servers.stopTheServer") : tr("servers:serverPage.restartServer"), danger: true }))) return;
    return run(`${s.id}:${action}`, async () => {
    const r = await post(`/api/servers/${s.id}/${action}`);
    if (r.error) return toast(serverText({ ...r }), true);
    toast(action === "start" ? tr("servers:sharedCard.starting", { name: s.name }) : action === "stop" ? tr("servers:sharedCard.stopped", { name: s.name }) : tr("servers:sharedCard.restarting", { name: s.name }));
    onChanged();
  }, actionLabel(action, s.name));
  };
  const joinRestart = useJoinRestart();
  const join = () => run(`${s.id}:join`, async () => {
    let r: Reply | null = await post(joinPath(s));
    if (r.need_restart_game) r = await joinRestart(s);
    if (!r) return;
    if (r.error) return toast(serverText({ ...r }), true);
    toast(tr("servers:servers.joining", { name: s.name }));
  }, tr("servers:servers.joining", { name: s.name }));
  const leave = async () => {
    if (!(await ask(tr("servers:sharedCard.takeOffYourListTo", { name: s.name }), { ok: tr("servers:sharedCard.takeItOff"), danger: true }))) return;
    return run(`${s.id}:leave`, async () => {
    const r = await post(`/api/control/shared/${s.id}/leave`);
    if (r.error) return toast(serverText({ ...r }), true);
    toast(tr("servers:sharedCard.isOffYourList", { name: s.name }));
    onChanged();
  });
  };
  return (
    <div className={`server shared-server role-${role}`}>
      <div className="server-head">
        <div>
          <h3>{s.name} <span className={`tag role-${role}`}>{role === "admin" ? tr("servers:sharedCard.admin") : tr("servers:sharedCard.moderator")}</span></h3>
          <p className="muted">
            {GAME()[s.game]} {tr("servers:sharedCard.sharedWithYou")}{s.connect ? ` · ${s.connect}` : ""}{s.map ? ` · ${s.map}` : ""}
          </p>
        </div>
        {reachable ? <StateTag s={s} /> : <span className="live off-line">{tr("servers:sharedCard.cantReachIt")}</span>}
      </div>
      {!reachable && <p className="muted small-note">{s.shared!.why}</p>}
      <div className="row">
        <button className="btn primary" disabled={!reachable} onClick={() => onOpen(s.id)}>{tr("servers:sharedCard.open")}</button>
        {reachable && s.state === "running" && <BusyButton busy={busy(`${s.id}:join`)} label={tr("servers:sharedCard.join")} busyLabel={tr("servers:servers.joiningBusy")} onClick={join} />}
        {reachable && role === "admin" && s.state !== "checking" && (s.state === "running" ? (
          <>
            <BusyButton busy={busy(`${s.id}:restart`)} disabled={!!s.updating} label={tr("servers:sharedCard.restart")} busyLabel={tr("servers:serverPage.restarting")} onClick={() => act("restart")} />
            <BusyButton className="btn danger" busy={busy(`${s.id}:stop`)} disabled={!!s.updating} label={tr("servers:sharedCard.stop")} busyLabel={tr("servers:servers.stopping")} onClick={() => act("stop")} />
          </>
        ) : (
          <BusyButton busy={busy(`${s.id}:start`)} disabled={!!s.updating} label={tr("servers:sharedCard.start")} busyLabel={tr("servers:servers.starting")} onClick={() => act("start")} />
        ))}
        <BusyButton className="btn push" busy={busy(`${s.id}:leave`)} label={tr("servers:sharedCard.takeOffMyList")} busyLabel={tr("servers:servers.removing")} onClick={leave} />
      </div>
    </div>
  );
}

/** One server's own control panel. Every request from here names the server. */
export function ServerPage(props: {
  server: ServerInfo;
  others: ServerInfo[];
  data: Online | null;
  reason: string;
  app: AppInfo | null;
  scan: Scan | null;
  maps: MapInfo[];
  refresh: () => void;
  reloadMaps: () => void;
  reloadApp: () => void;
  onChanged: () => void;
  onBack: () => void;
}) {
  const ask = useConfirm();
  // (every map, for the Maps tab; the rest only offer the server's own game's)
  const { server: s, others, data, reason, app, scan, maps: allMaps, refresh, reloadMaps, reloadApp, onChanged, onBack } = props;
  const maps = ownMaps(allMaps);
  const toast = useToast();
  const [tab, setTabRaw] = useState<Tab>(() => firstTab(props.server));
  const setTab = (t: Tab) => {
    lastTab = t;
    noteTab(t);
    setTabRaw(t);
  };
  // the map browser, opened from the Maps tab
  const [getMaps, setGetMaps] = useState(false);
  const [job, setJob] = useState<RunningJob | null>(null);
  const running = s.state === "running";
  const off = !!s.unreachable;
  // a server a friend shared with you: your role there (null: yours)
  const role = s.shared?.role ?? null;
  const allowed = tabsFor(s);
  const shown = tabsShown(s);
  const locked = !allowed.includes(tab);
  const shownKey = shown.join(",");
  useEffect(() => {
    if (!shownKey.split(",").includes(tab)) setTabRaw("overview");
  }, [shownKey, tab]);

  // unsaved edits on a tab: asked about before they're thrown away
  const dirty = useDirtyStore((st) => Object.values(st.dirty).some(Boolean));
  const leaveOk = async () => !dirty || (await ask(tr("servers:serverPage.yourChangesHereArentSaved"), { ok: tr("servers:serverPage.leaveWithoutSaving"), danger: true }));
  const pick = async (t: Tab) => {
    if (t !== tab && (await leaveOk())) {
      setTab(t);
      setGetMaps(false);
    }
  };
  // a tab asked for from elsewhere: a link on another tab, or the phone's Players button (openServerTab)
  const focus = useNav((st) => st.focus);
  useEffect(() => {
    if (!focus?.startsWith("tab:")) return;
    useNav.getState().clearFocus();
    // (a tab's id, an older name for one, or a section's name: its tab you had open, else its first)
    const t = resolveTab(focus.slice(4), shown, allowed);
    if (t) void pick(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focus]);
  const back = async () => {
    if (await leaveOk()) onBack();
  };
  // what needs a look, on its tab and its section: reports waiting (Moderation), Loner-Strike
  // updates waiting (Health)
  const reportsOn = allowed.includes("moderation") && !off && !(s.shared && !s.shared.reachable);
  const reportsQ = useQuery({
    queryKey: ["reports", s.id],
    queryFn: ({ signal }) => getJsonAt<{ reports?: { done: boolean }[] }>("/api/community/reports", s.id, signal).then((r) => (r.reports ?? []).filter((x) => !x.done).length),
    enabled: reportsOn,
    refetchInterval: 60_000,
    retry: 0,
  });
  // (handled on the Moderation tab: the count follows when you leave it)
  const wasTab = useRef(tab);
  useEffect(() => {
    if (wasTab.current === "moderation" && tab !== "moderation" && reportsOn) void reportsQ.refetch();
    wasTab.current = tab;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tab]);
  const updatesWaiting = !role && !s.updating && !s.update_queued ? (s.outdated?.length ?? 0) : 0;
  const attn: Partial<Record<Tab, { n: number; why: string }>> = {
    moderation: { n: reportsOn ? (reportsQ.data ?? 0) : 0, why: tr("servers:sections.attn.reports", { count: reportsQ.data ?? 0 }) },
    health: { n: updatesWaiting, why: tr("servers:sections.attn.updates", { count: updatesWaiting }) },
  };
  const bar = SECTION_IDS.map((id) => ({
    id,
    label: sectionLabel(id),
    why: sectionWhy(id),
    tabs: SECTION_TABS[id].filter((t) => shown.includes(t)).map((t) => ({ id: t, label: TABS().find((x) => x.id === t)!.label, locked: allowed.includes(t) ? undefined : lockedFor(t), attn: attn[t] })),
  })).filter((x) => x.tabs.length > 0);
  // the list: each section a heading, its tabs the items (a locked one dimmed, a count where something waits)
  const navGroups: SideNavGroup[] = bar.map((x) => ({
    id: x.id,
    label: x.label,
    items: x.tabs.map((t) => ({ id: t.id, label: t.label, muted: t.locked, badge: t.attn?.n ? <span className="attn" title={t.attn.why} aria-label={t.attn.why}>{t.attn.n}</span> : undefined })),
  }));
  // (the open tab's own parts, given by its page)
  const [inner, setInner] = useState<SubNav | null>(null);

  // new start options wait for a restart: until the uptime starts again, or it stops
  const restartAt = useRestartNeeded((st) => st.at[s.id]);
  const clearRestart = useRestartNeeded((st) => st.clear);
  useEffect(() => {
    if (restartAt !== undefined && (!running || s.uptime < restartAt)) clearRestart(s.id);
  }, [restartAt, running, s.uptime, s.id, clearRestart]);

  const { run: once, busy: busyKey } = useActions();
  const joinRestart = useJoinRestart();
  const firewallFirst = useFirewallFirst();
  // the mode it starts in (a server starts in the one it was last in)
  const [startModes, setStartModes] = useState<{ modes: { id: string; name: string }[]; mode: string } | null>(null);
  // (the modes in their groups, as every mode list: modeGroups.ts)
  const modeGroups = useModeGroups(s.id);
  const [startMode, setStartModeRaw] = useState<string | null>(null);
  const noteStartMode = useServerStartMode((st) => st.set);
  const setStartMode = (m: string) => {
    setStartModeRaw(m);
    noteStartMode(s.id, m);
  };
  useEffect(() => {
    if (running) return;
    // (with the panel header: only the app's own pages can send it)
    fetch(`/api/servers/${s.id}/modes`, { credentials: "same-origin", headers: { "X-Panel": "1" } })
      .then((r) => r.json() as Promise<{ modes?: { id: string; name: string }[]; mode?: string }>)
      .then((r) => setStartModes(r.modes?.length ? { modes: [...r.modes].sort((a, b) => modeName(a).localeCompare(modeName(b))), mode: r.mode ?? "classic" } : null))
      .catch(() => setStartModes(null));
  }, [s.id, running]);
  // same keys as the server list, so a spinner follows the server, not the page
  const busy = (action: string) => busyKey(`${s.id}:${action}`);
  // its Loner-Strike updates, now (the notice at the top)
  const applyUpdates = useApplyUpdates(onChanged);
  const humans = data?.state.humans ?? 0;
  const act = async (action: string) => {
    if (action === "delete") {
      const [q, ok] = deleteQuestion(s);
      if (!(await ask(q, { ok, danger: true }))) return;
    }
    if (action === "forget" && !(await ask(tr("servers:deleteQuestion.removeFromThisComputer", { name: s.name, host: s.host ?? "" }), { ok: tr("servers:maintenance.removeFromThisComputer") }))) return;
    if (action === "stop" || action === "restart") {
      // who's on comes from the live connection; without one, stopping asks anyway
      const q = humans > 0
        ? tr(action === "stop" ? "servers:serverPage.playingAskStop" : "servers:serverPage.playingAskRestart", { count: humans, name: s.name })
        : action === "stop" && !data ? tr("servers:sharedCard.stopAsk", { name: s.name }) : null;
      if (q && !(await ask(q, { ok: action === "stop" ? tr("servers:servers.stopTheServer") : tr("servers:serverPage.restartServer"), danger: true }))) return;
    }
    if (action === "start" && !(await firewallFirst(s))) return;
    return once(`${s.id}:${action}`, async () => {
    const startIn = action === "start" && startMode && startMode !== startModes?.mode ? { mode: startMode } : {};
    let r: Reply | null = await post(action === "join" ? joinPath(s) : `/api/servers/${s.id}/${action}`, startIn);
    if (r.need_restart_game) r = await joinRestart(s);
    if (!r) return;
    if (r.error) return toast(serverText({ ...r }), true);
    if (action === "join") toast(tr("servers:servers.joining", { name: s.name }));
    if (action === "start") toast((startIn.mode ? tr("servers:serverPage.startingIn", { name: s.name, mode: ((m) => (m ? modeName(m) : startIn.mode))(startModes?.modes.find((m) => m.id === startIn.mode)) }) : tr("servers:sharedCard.starting", { name: s.name })));
    if (action === "restart") clearRestart(s.id);
    if (action === "update" && r.job) setJob({ title: tr("servers:serverPage.updatingValvesServerFiles"), done: tr("servers:serverPage.valvesServerFilesAreUp"), retry: () => act("update") });
    if (action === "delete" || action === "forget") return onBack(), onChanged();
    onChanged();
    setTimeout(refresh, 1500);
  }, actionLabel(action, s.name));
  };

  const modePick = startModes && (
    <label className="start-mode">
      <span className="muted">{tr("servers:serverPage.startIn")}</span>
      <select value={startMode ?? startModes.mode} onChange={(e) => setStartMode(e.target.value)} aria-label={tr("servers:serverPage.modeTheServerStartsIn")}>
        {/* (in their groups, as every mode list: modeGroups.ts) */}
        {modeGroups.group(startModes.modes, (m) => m).map((g) => {
          const opts = g.items.map((m) => <option key={m.id} value={m.id}>{modeName(m)}</option>);
          return g.id ? <optgroup key={g.id} label={g.label}>{opts}</optgroup> : opts;
        })}
      </select>
      <OptionsInfo name={tr("mods:gameMode")} current={startMode ?? startModes.mode} options={modeGroups.group(startModes.modes, (m) => m).flatMap((g) => g.items.map((m) => ({ value: m.id, label: modeName(m), note: modeDescOf(m.id), group: g.label || undefined })))} />
    </label>
  );

  // reinstall everything that's on the server, keeping its settings
  const rebuild = async () => {
    if (!(await ask(tr("servers:serverPage.reinstallLonerStrikeAndIts", { name: s.name }), { ok: tr("servers:serverPage.reinstall") }))) return;
    once(`${s.id}:reinstall`, reinstall, tr("servers:serverPage.reinstallingLonerStrikeOn", { name: s.name }));
  };
  const reinstall = async () => {
    const components = (app?.game?.installed ?? []).filter((c) => c !== "foundation" && c !== "core");
    const r = await post("/api/setup/install", { hl: s.dir, games: [s.game], components, repair: true });
    if (r.error) return toast(serverText({ ...r }), true);
    setJob({ title: tr("servers:serverPage.reinstallingLonerStrikeAndIts"), done: tr("servers:serverPage.lonerStrikeAndItsMods", { name: s.name }), retry: reinstall });
  };
  // a server on another machine: wipe it and set it up again with the same details
  // (same key as the server list's Rebuild, so either shows it's under way)
  const wipeRebuild = async () => {
    if (!(await ask(wipeQuestion(s), { ok: tr("servers:servers.wipeAndRebuild"), danger: true }))) return;
    await once(`${s.id}:rebuild`, async () => {
    const r = await post(`/api/servers/${s.id}/rebuild`);
    if (r.error) return toast(serverText({ ...r }), true);
    toast(tr("servers:servers.rebuildingOnItTakes5", { host: s.host }));
    onChanged();
    onBack();
    }, tr("servers:busy.wiping", { name: s.name }));
  };

  // running but not answering: the header says so, as the top bar does (serverLive.ts)
  const answer = useLiveAnswer(running && !off, !!data, s.id);
  // a live tab waits for the server's answer; after a few seconds it says why it's waiting
  // a stopped server on this computer: its Game tabs set what it starts with (the next start's
  // files, saved.rs, as Play's pages do with no game; checked on a bench server: applied at its
  // start, each map and a mode switch). One on another machine still waits (saved.rs refuses it).
  const startsWithSaved = !running && !s.host && !role && !off && s.loner && s.ready && (s.state === "stopped" || s.state === "crashed");
  const setUpBeforeStart = startsWithSaved && SAVED_TABS.includes(tab);
  const needsLive = !locked && TABS().find((t) => t.id === tab)?.live && !data && !setUpBeforeStart;
  const [slow, setSlow] = useState(false);
  const [tries, setTries] = useState(0);
  useEffect(() => {
    setSlow(false);
    if (!needsLive || !running) return;
    const t = setTimeout(() => setSlow(true), 4000);
    return () => clearTimeout(t);
  }, [needsLive, running, tab, tries]);

  // what waits for a restart: the app's own record (kept across reloads) when it sends one,
  // plus what this page saw saved since
  const waiting = restartPending(s);
  const filesWait = waiting.files;
  const optionsWait = waiting.options || restartAt !== undefined;
  const restartBar = running && !off && role !== "moderator" && (filesWait || optionsWait);
  if (s.shared && !s.shared.reachable) {
    return (
      <div className="stack">
        <div className="server-top">
          <button className="link back" onClick={back}>{tr("servers:serverPage.allServers")}</button>
          <h2 className="server-title"><bdi>{s.name}</bdi> <span className={`tag role-${s.shared.role}`}>{ROLE_NAME()[s.shared.role]}</span></h2>
        </div>
        <div className="banner" role="status">
          <span>{tr("servers:serverPage.cantReachThisSharedServer", { why: s.shared.why })}</span>
        </div>
      </div>
    );
  }
  return (
    <div className="stack">
      {/* its one update notice (the app-wide Files bar and the top bar leave it to this; Health
          has the full Updates block instead) */}
      {!role && s.send_back_owed && <SendBack s={s} />}
      {!role && tab !== "health" && <ServerUpdates s={s} scan={scan} busy={busy("apply-updates")} onUpdate={() => applyUpdates(s)} onHealth={() => void pick("health")} />}
      <div className="server-top">
        <button className="link back" onClick={back}>{tr("servers:serverPage.allServers")}</button>
        <div className="row between">
          <div>
            <h2 className="server-title"><bdi>{s.name}</bdi>{role && <> <span className={`tag role-${role}`}>{ROLE_NAME()[role]}</span></>}{s.bot_voice_paused != null && <> <Suspense fallback={null}><PausedChip ms={s.bot_voice_paused} /></Suspense></>}</h2>
            <p className="muted">
              {/* each part keeps its " ·" after it, so a line never starts with a lone separator */}
              {(role ? [tr("servers:servers.sharedWithYou"), GAME()[s.game], s.connect] : [s.host ? tr("servers:serverPage.linuxServer") : tr("servers:serverPage.dedicatedServer"), GAME()[s.game], s.host || s.public_address ? serverAddress(s) : tr("servers:portNumber", { port: s.port })])
                .filter(Boolean)
                .map((part, i) => <span key={i} style={{ whiteSpace: "nowrap" }}>{part} · </span>)}
              <span style={{ whiteSpace: "nowrap" }}>{answer === "quiet" ? <span className="live inline off-line" title={tr("servers:stateTag.notAnsweringWhy")}>{tr("servers:stateTag.notAnswering")}</span> : <StateTag s={s} inline />}</span>{!role && <> <CrashBadge id={s.id} inline /></>}
            </p>
          </div>
          <div className="row">
            {role && running && ON_THIS_COMPUTER && <BusyButton className="btn primary" busy={busy("join")} label={tr("servers:serverPage.join")} busyLabel={tr("servers:servers.joiningBusy")} onClick={() => act("join")} />}
            {role === "moderator" || (role && s.state === "checking") ? null : role === "admin" ? (
              running ? (
                <>
                  <BusyButton busy={busy("restart")} label={tr("servers:serverPage.restart")} busyLabel={tr("servers:serverPage.restarting")} onClick={() => act("restart")} />
                  <BusyButton className="btn danger" busy={busy("stop")} label={tr("servers:serverPage.stop")} busyLabel={tr("servers:servers.stopping")} onClick={() => act("stop")} />
                </>
              ) : (
                <>{modePick}<BusyButton className="btn primary" busy={busy("start")} label={tr("servers:serverPage.startTheServer")} busyLabel={tr("servers:servers.starting")} onClick={() => act("start")} /></>
              )
            ) : running ? (
              <>
                <BusyButton className="btn primary" busy={busy("join")} label={ON_THIS_COMPUTER ? tr("servers:serverPage.join") : tr("servers:servers.joinOnTheComputer")} busyLabel={tr("servers:servers.joiningBusy")} onClick={() => act("join")} />
                <BusyButton busy={busy("restart")} disabled={!!s.updating} label={tr("servers:serverPage.restart")} busyLabel={tr("servers:serverPage.restarting")} onClick={() => act("restart")} />
                <BusyButton className="btn danger" busy={busy("stop")} disabled={!!s.updating} label={tr("servers:serverPage.stop")} busyLabel={tr("servers:servers.stopping")} onClick={() => act("stop")} />
              </>
            ) : s.state === "setting-up" ? null : s.state === "failed" ? (
              // (setup didn't finish: carrying on is the way forward, not starting it; that's
              // done at the computer)
              ON_THIS_COMPUTER ? <BusyButton className="btn primary" busy={busy("retry")} label={tr("servers:serverPage.tryAgain")} busyLabel={tr("servers:servers.tryingAgain")} onClick={() => act("retry")} /> : <span className="muted small-note">{FAILED_ON_COMPUTER()}</span>
            ) : (
              <>{modePick}<BusyButton className="btn primary" busy={busy("start")} disabled={off || !!s.updating} label={tr("servers:serverPage.startTheServer")} busyLabel={tr("servers:servers.starting")} onClick={() => act("start")} /></>
            )}
            <DocsLink to="server-tabs" what={tr("servers:serverPage.yourServer")} small={false} />
          </div>
        </div>
      </div>
      {/* its sections down the left: each a heading, its tabs the items; a tab whose page has parts
          of its own (Rotation & extras, Rules, Sounds) shows them under it (SideNavHost) */}
      <SideNav className="server-nav" viewClassName="stack" label={tr("servers:sectionsOf", { name: s.name })} current={tab} onPick={(t) => void pick(t as Tab)} groups={navGroups} sub={inner}>
      <SideNavHost.Provider value={setInner}>
      {bar.find((x) => x.id === sectionOf(tab))?.why && (
        <p className="sec-why muted">
          {bar.find((x) => x.id === sectionOf(tab))!.why}
          {/* whose these are: this server's own, and where your game's are (UX audit B, P5) */}
          {!role && (sectionOf(tab) === "game" || sectionOf(tab) === "library") && <span data-testid="server-scope"> · {tr("servers:scope.own", { name: s.name, where: tr(sectionOf(tab) === "library" ? "nav:hub.library" : "nav:hub.play") })}</span>}
        </p>
      )}
      {!role && s.state === "setting-up" && (
        <div className="banner" role="status">
          <JobProgress server={s.id} long={!!s.host} onEnd={() => void reloadServers()} />
        </div>
      )}
      {!role && data?.state.safemode && (
        <div className="banner" role="status">
          <div>{tr("servers:serverPage.itsPlayingClassicNowPicking", { safemode: data.state.safemode })}</div>
        </div>
      )}
      {role && (
        <div className="banner" role="status">
          <div>
            <p>{role === "admin" ? tr("servers:serverPage.youreAdminShared") : tr("servers:serverPage.youreModeratorShared")}</p>
            <details className="role-can">
              <summary>{tr("servers:serverPage.whatYouCanDo")}</summary>
              <ul className="plain-list">
                {ROLE_CAN()[role].map((c) => <li key={c}>{c}</li>)}
              </ul>
            </details>
          </div>
        </div>
      )}

      {restartBar && (
        <div className="files-bar server-restart-bar" role="status">
          <span>
            {filesWait && optionsWait
              ? tr("servers:serverPage.newFilesAndStartOptions")
              : filesWait
                ? tr("servers:serverPage.newFilesAreOnThe")
                : tr("servers:serverPage.newStartOptionsAreSaved")}
          </span>
          <span className="files-bar-actions">
            <BusyButton className="btn small primary" busy={busy("restart")} disabled={!!s.updating} label={tr("servers:serverPage.restartNow")} busyLabel={tr("servers:serverPage.restarting")} onClick={() => act("restart")} />
          </span>
        </div>
      )}
      {off && <Unreachable s={s} onGuide={ON_THIS_COMPUTER ? async () => { if (await leaveOk()) useNav.getState().go("servers", "guide"); } : undefined} />}
      {s.error && <p className="err-text">{serverText(s)}</p>}
      {s.service_problem ? <p className="err-text">{s.service_problem}</p> : s.service_stale && <p className="muted small-note">{tr("servers:serverPage.theServersSettingsWillBe")}</p>}
      {!s.loner && !role && <AddLoner server={s} onDone={() => { onChanged(); reloadApp(); }} />}
      {job && (
        <JobProgress
          title={job.title}
          onEnd={(ok) => { if (ok) setJob(null); toast(ok ? job.done : tr("servers:serverPage.thatStoppedTheBarShows"), !ok); reloadApp(); onChanged(); }}
          onClose={() => setJob(null)}
          onRetry={job.retry && (() => { const again = job.retry!; setJob(null); again(); })}
        />
      )}

      {needsLive ? (
        <div className="waiting">
          <h2>{TABS().find((t) => t.id === tab)!.label}</h2>
          {!running ? (
            <>
              <p className="muted">{s.state === "checking" ? tr("servers:serverPage.checkingWhetherTheServerIs") : off ? tr("servers:serverPage.thisNeedsTheServerRunning", { host: s.host ?? tr("servers:serverPage.itsOwnersLonerStrike") }) : role === "moderator" ? tr("servers:serverPage.thisNeedsTheServerRunning2") : stoppedNote(tab)}</p>
              {/* a stopped server's Modes tab picks the mode it starts in (the same pick as "Start in" in the header) */}
              {tab === "modes" && !off && role !== "moderator" && s.state !== "checking" && startModes && (
                <div className="seg start-mode-cards" role="group" aria-label={tr("servers:serverPage.startsInMode")}>
                  {modeGroups.group(startModes.modes, (m) => m).map((g) => (
                    <Fragment key={g.id || "all"}>
                      {g.id && <span className="start-mode-group">{g.label}</span>}
                      {g.items.map((m) => (
                        <button key={m.id} type="button" title={modeDescOf(m.id)} aria-pressed={(startMode ?? startModes.mode) === m.id} onClick={() => setStartMode(m.id)}>{modeName(m)}</button>
                      ))}
                    </Fragment>
                  ))}
                </div>
              )}
              {role !== "moderator" && s.state !== "checking" && <BusyButton className="btn primary" busy={busy("start")} disabled={off} label={tr("servers:serverPage.startTheServer")} busyLabel={tr("servers:servers.starting")} onClick={() => act("start")} />}
            </>
          ) : !slow ? (
            <p className="muted"><span className="spinner" aria-hidden="true" />{tr("servers:serverPage.connectingToTheServer")}</p>
          ) : (
            <>
              <p className="muted">{reason || tr("servers:serverPage.theServerIsntAnsweringYet")}</p>
              <div className="row">
                <button className="btn primary" onClick={() => { refresh(); setTries((n) => n + 1); }}>{tr("servers:serverPage.tryAgain")}</button>
                <button className="btn" onClick={() => setTab("overview")}>{tr("servers:serverPage.openTheConsole")}</button>
              </div>
            </>
          )}
        </div>
      ) : (
        <>
          {locked ? (
            <div className="panel">
              <h3>{TABS().find((t) => t.id === tab)!.label}</h3>
              <p className="muted">
                {lockedFor(tab) === tr("servers:lockedFor.ownerOnly") ? tr("servers:serverPage.onlyTheServersOwnerUses") : tr("servers:serverPage.onlyTheServersOwnerAnd")} {role === "admin" ? tr("servers:serverPage.youreAdminHere") : tr("servers:serverPage.youreModeratorHere")}
              </p>
              {role && (
                <>
                  <p className="muted small-note">{tr("servers:serverPage.whatYouCanDo2")}</p>
                  <ul className="plain-list">
                    {ROLE_CAN()[role].map((c) => <li key={c}>{c}</li>)}
                  </ul>
                </>
              )}
            </div>
          ) : (
          // (a tab that fails leaves the page and its bar, so the other tabs are still a click away)
          <PageBoundary key={tab}>
          {setUpBeforeStart && (
            <div className="banner" role="status" data-testid="starts-with">
              <span>{tr("servers:startsWith.note", { name: s.name })}</span>
              <BusyButton className="btn small primary" busy={busy("start")} disabled={!!s.updating} label={tr("servers:serverPage.startTheServer")} busyLabel={tr("servers:servers.starting")} onClick={() => act("start")} />
            </div>
          )}
          {tab === "overview" && !role && <ServerStatus s={s} data={data} answer={answer} visibility={VISIBILITY().find((v) => v.id === s.visibility)?.name ?? ""} onTab={(t) => void pick(t)} />}
          {tab === "overview" && !role && <NextSteps server={s} onTab={(t) => void pick(t)} />}
          {tab === "overview" && (s.shared && s.maxplayers === undefined ? <Skeleton rows={3} /> : <ServerDetails key={s.shared ? "loaded" : s.id} server={s} maps={maps} onChanged={onChanged} />)}
          {tab === "join" && (
            <Friends data={data} refresh={refresh} server={{ name: s.name, visibility: s.visibility }} settings={<><JoinSettings key={s.id} server={s} onChanged={onChanged} /><OwnCopies key={`own-${s.id}`} server={s} onChanged={onChanged} /></>} />
          )}
          {tab === "health" && (
            <HealthTab server={s} others={others} installed={app?.game?.installed ?? []} act={act} rebuild={rebuild} wipeRebuild={wipeRebuild} busy={busy} onChanged={onChanged} />
          )}
          {tab === "modes" && data && <PlayLive data={data} maps={maps} refresh={refresh} openMaps={() => setTab("maps")} />}
          {tab === "maps" && !getMaps && <Maps current={data?.state.map} live={!!data} maps={allMaps} reload={reloadMaps} refresh={refresh} getMore={() => setGetMaps(true)} />}
          {tab === "maps" && getMaps && <GetMore server only={["maps"]} title={tr("servers:serverPage.getMaps")} back={{ label: tr("servers:serverPage.backToMaps"), go: () => setGetMaps(false) }} onInstalled={reloadMaps} />}
          {tab === "skins" && <ServerSkins />}
          {/* what a server can send players: maps, weapon skins and player models */}
          {tab === "more" && <GetMore server onInstalled={reloadMaps} />}
          {tab === "bots" && (data || setUpBeforeStart) && <Bots data={data} refresh={refresh} talkExtra={!role && !s.shared ? <p className="muted small-note">{tr("bots:serverChat.movedHint")}</p> : undefined} />}
          {tab === "micspam" && data && <MicSpamPage data={data} refresh={refresh} server={!role && !s.shared ? "own" : "shared"} />}
          {tab === "micspam" && !data && setUpBeforeStart && <WithSaved>{(d, saved) => <MicSpamPage data={d} refresh={refresh} saved={saved} server="own" />}</WithSaved>}
          {tab === "match" && !data && setUpBeforeStart && <SavedSettingsPage cat={2} />}
          {tab === "fun" && !data && setUpBeforeStart && <SavedSettingsPage cat={3} />}
          {tab === "addons" && !data && setUpBeforeStart && <Addons data={null} refresh={refresh} />}
          {/* AI Conversation: each server its own switch (the owner's) */}
          {tab === "match" && data && (
            <SettingsPage docs="live-pages" title={tr("servers:serverPage.rules")} note={RULES_NOTE(data)} data={data} cat={2} refresh={refresh} pickMode>
              <MatchButtons refresh={refresh} />
            </SettingsPage>
          )}
          {tab === "fun" && data && <SettingsPage docs="live-pages" title={tr("servers:serverPage.funEffects")} note={FUN_NOTE(data)} data={data} cat={3} refresh={refresh} pickMode />}
          {tab === "addons" && data && <Addons data={data} refresh={refresh} />}
          {tab === "players" && data && <Players data={data} refresh={refresh} />}
          {tab === "mods" && (
            <Mods
              app={app}
              scan={scan}
              running={!!data}
              onChanged={() => { reloadApp(); onChanged(); }}
              openSetup={() => {}}
              top={!role && ON_THIS_COMPUTER && <CopyMods server={s} others={others} onStarted={(title) => setJob({ title, done: tr("servers:serverPage.modsCopiedTo", { name: s.name }) })} />}
            />
          )}
          {tab === "admins" && <Admins data={data} />}
          {tab === "welcome" && <Welcome target={s.id} />}
          {tab === "sounds" && <Sounds target={s.id} />}
          {tab === "extras" && <ServerExtras target={s.id} />}
          {tab === "creations" && !role && ON_THIS_COMPUTER && <PageBoundary><Suspense fallback={<Skeleton rows={4} />}><ServerContent server={s} /></Suspense></PageBoundary>}
          {tab === "webstatus" && s.host && <PageBoundary><Suspense fallback={<Skeleton rows={4} />}><WebStatus server={s} /></Suspense></PageBoundary>}
          {tab === "ai" && (
            <PageBoundary>
              <Suspense fallback={<Skeleton rows={3} />}>
                <div className="stack">
                  <ServerChatty server={s} />
                  {s.host && <ServerBotVoices server={s} />}
                  {/* its bots remembering its players: its own switch and Clear (botmemory.rs) */}
                  {!role && <ServerMemory server={s.id} name={s.name} />}
                  <Voice server={s} />
                </div>
              </Suspense>
            </PageBoundary>
          )}
          {tab === "hltv" && <PageBoundary><Suspense fallback={<Skeleton rows={4} />}><Hltv server={s} /></Suspense></PageBoundary>}
          {tab === "moderation" && <Community key="moderation" target={s.id} part="moderation" />}
          {tab === "stats" && <Community key="stats" target={s.id} part="stats" />}
          {tab === "share" && !role && <ShareControl server={s} />}
          {tab === "share" && role === "admin" && <InviteModerator server={s} />}
          {/* P5: Loner-Strike roles (claim and switches for the owner; applications for the owner and Admins) */}
          {tab === "share" && !role && <RolesCard server={s} />}
          {tab === "share" && (!role || role === "admin") && <Applications server={s} />}
          {tab === "share" && (!role || role === "admin") && <LinkHelp compact />}
          </PageBoundary>
          )}
        </>
      )}
      </SideNavHost.Provider>
      </SideNav>
    </div>
  );
}

type NextStep = { id: "mode" | "maps" | "join" | "admin"; done: boolean; tab: Tab };
/** A new server's next steps (the mockup's Overview card): what a first-time host does after
 *  making one, each done from what the server really has (GET /api/servers/<id>/next-steps, the
 *  same for agents), each a link to its tab. Gone once all are done. */
function NextSteps({ server, onTab }: { server: ServerInfo; onTab: (t: Tab) => void }) {
  const q = useQuery({
    queryKey: ["nextSteps", server.id],
    queryFn: ({ signal }) => getJsonAt<{ steps?: NextStep[]; done?: boolean }>(`/api/servers/${server.id}/next-steps`, server.id, signal),
    // (back on Overview after doing one: it's ticked off)
    refetchOnMount: "always",
    retry: 0,
    enabled: !server.unreachable,
  });
  const steps = q.data?.steps ?? [];
  if (!steps.length || q.data?.done || steps.every((x) => x.done)) return null;
  const left = steps.filter((x) => !x.done).length;
  return (
    <section className="panel next-steps" aria-label={tr("servers:nextSteps.title")}>
      <div className="row between">
        <h3>{tr("servers:nextSteps.title")}</h3>
        <span className="muted small-note">{tr("servers:nextSteps.left", { count: left, total: steps.length })}</span>
      </div>
      <ul className="next-steps-list">
        {steps.map((x) => (
          <li key={x.id} className={x.done ? "done" : undefined}>
            <span className="next-step-mark" aria-hidden="true">{x.done ? "✓" : ""}</span>
            {x.done ? (
              <span>
                {tr(`servers:nextSteps.${x.id}`)} <span className="sr-only">({tr("servers:nextSteps.doneWord")})</span>
              </span>
            ) : (
              <button type="button" className="link" onClick={() => onTab(x.tab)}>
                {tr(`servers:nextSteps.${x.id}`)} →
              </button>
            )}
            {!x.done && <small className="muted">{tr(`servers:nextSteps.${x.id}Note`)}</small>}
          </li>
        ))}
      </ul>
    </section>
  );
}

/** For an imported server without Loner-Strike: put the basics on it. */
function AddLoner({ server, onDone }: { server: ServerInfo; onDone: () => void }) {
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const [running, setRunning] = useState(false);
  // a running server on this computer has its files open: the install is refused
  const localRunning = !server.host && server.state === "running";
  const install = () => run(`${server.id}:add-loner`, async () => {
    const r = await post("/api/setup/install", { hl: server.dir, games: [server.game], components: [] });
    if (r.error) return toast(serverText({ ...r }), true);
    setRunning(true);
  }, tr("servers:addLoner.addingLonerStrikeTo", { name: server.name }));
  const start = async () => {
    if (!(await ask(tr("servers:addLoner.addLonerStrikeToThis"), { ok: tr("servers:addLoner.addLonerStrike") }))) return;
    install();
  };
  if (!ON_THIS_COMPUTER) return null;
  return running ? (
    <JobProgress
      title={tr("servers:addLoner.addingLonerStrike")}
      onEnd={(ok) => { if (ok) setRunning(false); toast(ok ? tr("servers:addLoner.lonerStrikeIsOnThe") : tr("servers:addLoner.addingLonerStrikeStoppedThe"), !ok); onDone(); }}
      onClose={() => setRunning(false)}
      onRetry={() => { setRunning(false); install(); }}
    />
  ) : (
    <div className="banner">
      <div>{tr("servers:addLoner.thisServerDoesntHaveLoner")}</div>
      <div className="row">
        <BusyButton className="btn primary" busy={busy(`${server.id}:add-loner`)} disabled={localRunning} label={tr("servers:addLoner.addLonerStrike")} busyLabel={tr("servers:addLoner.adding")} onClick={start} />
        {localRunning && <span className="muted small-note">{tr("servers:addLoner.stopTheServerFirst")}</span>}
      </div>
    </div>
  );
}

/** A number field that keeps what's typed (even empty) until Save checks it. */
function useNumber(initial: number) {
  const [text, setText] = useState(String(initial));
  return { text, setText, value: text.trim() === "" ? NaN : Number(text) };
}
/** Why a number is out of its range, or "" when it's fine. */
const numberProblem = (v: number, min: number, max: number, what: string) =>
  !Number.isInteger(v) || v < min || v > max ? tr("servers:wholeNumber", { what, min, max }) : "";
const clampText = (text: string, min: number, max: number) => {
  const v = Math.round(Number(text));
  return text.trim() === "" || isNaN(v) ? text : String(Math.min(max, Math.max(min, v)));
};

function ServerDetails({ server, maps, onChanged }: { server: ServerInfo; maps: MapInfo[]; onChanged: () => void }) {
  const toast = useToast();
  const mark = useRestartNeeded((st) => st.mark);
  // a server shared with you: an Admin changes the basics, a Moderator only sees them
  const sharedRole = server.shared?.role ?? null;
  // (the owner changes them here or on their phone)
  const ro = sharedRole === "moderator";
  const [name, setName] = useState(server.name);
  const [map, setMap] = useState(server.map);
  const slots = useNumber(server.maxplayers);
  const port = useNumber(server.port);
  const [listenIp, setListenIp] = useState(server.listen_ip ?? "");
  const [extra, setExtra] = useState(server.extra_args ?? "");
  const [tick, setTick] = useState(server.tick_rate ?? 300);
  const [folders, setFolders] = useState((server.extra_folders ?? []).join("\n"));
  // (a sys_ticrate typed in the extra start options wins over the pick)
  const tickTyped = /(^|\s)[+-]?sys_ticrate\b/i.test(extra);
  // null: not picked, so it follows who can join (on for listed servers)
  const [botsEmpty, setBotsEmpty] = useState<boolean | null>(server.bots_when_empty_set ? !!server.bots_when_empty : null);
  const botsShown = botsEmpty ?? server.visibility === "listed";
  const [keep, setKeep] = useState(!!server.keep_running);
  const [joins, setJoins] = useState(server.notify_joins !== false);
  const [problem, setProblem] = useState<{ name?: string; slots?: string; port?: string }>({});
  // the port is part of how the running server was started: changed only while it's stopped
  const portLocked = server.state === "running";
  const setPortText = port.setText;
  useEffect(() => {
    if (portLocked) setPortText(String(server.port));
  }, [portLocked, server.port, setPortText]);
  const portMin = server.host ? 27015 : 1024;
  const portMax = server.host ? 27019 : 65000;

  // what was last saved, to tell whether anything changed since
  const now = JSON.stringify([name, map, slots.text, port.text, listenIp, extra, tick, botsEmpty, keep, joins, folders]);
  const [base, setBase] = useState(now);
  const dirty = !ro && now !== base;
  useDirty("server-settings", dirty);

  const { run, busy } = useActions();
  const saving = busy(`${server.id}:save`);
  const save = () => {
    const bad = {
      name: name.trim() ? "" : tr("servers:serverDetails.giveTheServerAName"),
      slots: numberProblem(slots.value, 2, 32, tr("servers:serverDetails.playerSlots")),
      port: portLocked ? "" : numberProblem(port.value, portMin, portMax, tr("servers:serverDetails.port")),
    };
    setProblem(bad);
    if (bad.name || bad.slots || bad.port) return;
    const sent = now;
    run(`${server.id}:save`, async () => {
      const bots = botsEmpty === null ? {} : { bots_when_empty: botsEmpty };
      // a shared server: only what a helper changes (the owner's app drops anything else too)
      const body = sharedRole
        ? { name: name.trim(), map, maxplayers: slots.value, ...bots }
        : { name: name.trim(), map, maxplayers: slots.value, port: portLocked ? server.port : port.value, listen_ip: listenIp, ...(ON_THIS_COMPUTER ? { extra_args: extra } : {}), tick_rate: tick, // (the per-server switches only once changed here: until then they follow the app's setting)
          ...(server.host || keep === !!server.keep_running ? {} : { keep_running: keep }), ...(joins === (server.notify_joins !== false) ? {} : { notify_joins: joins }), ...bots,
          // (the owner at the computer only: the phone's are dropped by the app anyway)
          ...(server.host && ON_THIS_COMPUTER ? { extra_folders: folders.split("\n").map((f) => f.trim()).filter(Boolean) } : {}) };
      const r = await post(`/api/servers/${server.id}`, body);
      if (r.error) return toast(serverText({ ...r }), true);
      setBase(sent);
      // (an uptime of 0 means it's unknown: a restart couldn't be told apart, so no bar)
      if (r.restart && server.uptime > 0) mark(server.id, server.uptime);
      toast(r.restart ? tr("servers:serverDetails.savedRestartItToUse", { name }) : tr("servers:serverDetails.saved", { name }));
      onChanged();
    }, server.host ? tr("servers:joinSettings.savingAndUploadingTo", { name: server.name }) : tr("servers:joinSettings.saving", { name: server.name }));
  };

  // the maps on the server, and the current one even if it isn't among them
  const mapNames = [...new Set([...maps.map((m) => m.name), map].filter(Boolean))].sort((a, b) => a.localeCompare(b));
  return (
    <div className="server-details">
      <div className="panel">
        <h3>{tr("servers:serverDetails.settings")}</h3>
        {ro && <p className="muted small-note">{tr("servers:serverDetails.moderatorsSeeTheseTheOwner")}</p>}
        <label className="field">
          <span>{tr("servers:serverDetails.name")}</span>
          <input
            className="search" disabled={ro} value={name}
            onChange={(e) => { setName(capName(e.target.value)); setProblem((p) => ({ ...p, name: "" })); }}
            aria-invalid={!!problem.name} aria-describedby={problem.name ? "serverNameProblem" : undefined}
          />
          <NameLeft name={name} />
          {problem.name && <small className="err-text" id="serverNameProblem">{problem.name}</small>}
        </label>
        {!sharedRole && (
          <p className="muted small-note">
            <Trans t={tr} k={server.password ? "servers:serverDetails.visibilityPasswordChange" : "servers:serverDetails.visibilityChange"} vars={{ visibility: VISIBILITY().find((v) => v.id === server.visibility)?.name ?? "" }} components={{ TabLink: <TabLink tab="join">{""}</TabLink> }} />
          </p>
        )}
        <div className="row">
          <label className="field">
            <span>{tr("servers:serverDetails.startingMap")}<Info text={tr("servers:serverDetails.theMapTheServerLoads")} /></span>
            {mapNames.length > 1 ? (
              <select disabled={ro} value={map} onChange={(e) => setMap(e.target.value)}>
                {mapNames.map((m) => <option key={m} value={m}>{m}</option>)}
              </select>
            ) : (
              <input className="search" disabled={ro} value={map} onChange={(e) => setMap(e.target.value.trim())} spellCheck={false} />
            )}
          </label>
          <label className="field">
            <span>{tr("servers:serverDetails.playerSlots")}<Info text={tr("servers:serverDetails.theMostPlayersTheServer")} /></span>
            <input
              className="search narrow" type="number" disabled={ro} min={2} max={32} value={slots.text}
              onChange={(e) => { slots.setText(e.target.value); setProblem((p) => ({ ...p, slots: "" })); }}
              onBlur={() => slots.setText(clampText(slots.text, 2, 32))}
              aria-invalid={!!problem.slots}
            />
          </label>
        </div>
        {problem.slots && <p className="err-text small-note">{problem.slots}</p>}
        <div className="setting">
          <span className="name">{tr("servers:serverDetails.botsPlayOnAnEmpty")}<Info text={tr("servers:serverDetails.keepsBotsPlayingWhenNobodys")} /></span>
          <Switch on={botsShown} disabled={ro} label={tr("servers:serverDetails.botsPlayOnAnEmpty")} onChange={setBotsEmpty} />
        </div>
        {!sharedRole && <div className="setting">
          <span className="name">{tr("servers:serverDetails.tellMeWhenSomeoneJoins")}<span className="note">{tr(ON_THIS_COMPUTER ? "servers:serverDetails.aNotificationOnWhenA" : "servers:serverDetails.aNotificationOnWhenARemote")}</span></span>
          <Switch on={joins} disabled={ro} label={tr("servers:serverDetails.tellMeWhenSomeoneJoins2")} onChange={setJoins} />
        </div>}
        {!sharedRole && !server.host && <div className="setting">
          <span className="name"><Trans t={tr} k="servers:serverDetails.keepRunningAfterIClose" components={{ span: <span className="note" /> }} /></span>
          <Switch on={keep} disabled={ro} label={tr("servers:serverDetails.keepRunningAfterIClose2")} onChange={setKeep} />
        </div>}
        {!sharedRole && <details className="advanced">
          <summary>{tr("servers:serverDetails.advanced")}</summary>
          <div className="stack-tight">
            <div className="row">
              <label className="field">
                <span>{tr("servers:serverDetails.port")}<Info text={server.host ? tr("servers:serverDetails.thePortPlayersConnectTo") : tr("servers:serverDetails.eachServerNeedsItsOwn")} /></span>
                <input
                  className="search narrow" type="number" disabled={ro || portLocked} min={portMin} max={portMax} value={portLocked ? String(server.port) : port.text}
                  aria-describedby={portLocked && !ro ? "serverPortLocked" : undefined}
                  onChange={(e) => { port.setText(e.target.value); setProblem((p) => ({ ...p, port: "" })); }}
                  onBlur={() => port.setText(clampText(port.text, portMin, portMax))}
                  aria-invalid={!!problem.port}
                />
              </label>
              {!server.host && (
                <label className="field">
                  <span>{tr("servers:serverDetails.listenAddress")}<Info text={tr(ON_THIS_COMPUTER ? "servers:serverDetails.leaveEmptyToAnswerOn" : "servers:serverDetails.leaveEmptyToAnswerOnRemote")} /></span>
                  <input className="search" disabled={ro} placeholder={tr("servers:serverDetails.allAddresses")} value={listenIp} onChange={(e) => setListenIp(e.target.value.trim())} spellCheck={false} />
                </label>
              )}
            </div>
            {portLocked && !ro && <p className="muted small-note" id="serverPortLocked">{tr("servers:serverDetails.stopTheServerToChange")}</p>}
            {problem.port && <p className="err-text small-note">{problem.port}</p>}
            <label className="field">
              <span>{tr("servers:serverDetails.tickRate")}<Info text={tr("servers:serverDetails.howManyTimesASecond")} /></span>
              <select disabled={ro || tickTyped} value={tick} onChange={(e) => setTick(Number(e.target.value))} aria-describedby={tickTyped ? "serverTickTyped" : undefined}>
                <option value={100}>100</option>
                <option value={300}>{tr("servers:serverDetails.n300Recommended")}</option>
                <option value={500}>500</option>
                <option value={1000}>1000</option>
              </select>
            </label>
            {tickTyped && <p className="muted small-note" id="serverTickTyped">{tr("servers:serverDetails.setByTheExtraStart")}</p>}
            <label className="field">
              <span>{tr("servers:serverDetails.extraStartOptions")}<Info text={tr("servers:serverDetails.addedToTheServersCommand")} /></span>
              <input className="search" disabled={ro || !ON_THIS_COMPUTER} placeholder={ON_THIS_COMPUTER ? tr("servers:serverDetails.likePingboost2SysTicrate") : tr("servers:serverDetails.none")} value={extra} onChange={(e) => setExtra(e.target.value)} spellCheck={false} aria-describedby={ON_THIS_COMPUTER ? undefined : "serverExtraPhone"} />
              {!ON_THIS_COMPUTER && <small id="serverExtraPhone">{tr("servers:serverDetails.changeTheseOnTheComputer")}</small>}
            </label>
            {server.host && (
              <label className="field">
                <span>{tr("servers:serverDetails.otherFolders")}<Info text={tr("servers:serverDetails.otherFoldersInfo")} /></span>
                <textarea className="search" rows={2} disabled={ro || !ON_THIS_COMPUTER} placeholder="/mnt/maps" value={folders} onChange={(e) => setFolders(e.target.value)} spellCheck={false} />
              </label>
            )}
            {server.host && !ro && ON_THIS_COMPUTER && !!server.suggested_folders?.length && (
              <div className="banner" role="status">
                <div>
                  <p>{tr("servers:serverDetails.foundLinked")}</p>
                  <ul>{server.suggested_folders.map((f) => <li key={f}><code>{f}</code> <button className="btn small" onClick={() => setFolders((t) => (t.split("\n").map((x) => x.trim()).includes(f) ? t : (t.trim() ? `${t.trim()}\n${f}` : f)))}>{tr("servers:serverDetails.allowFolder")}</button></li>)}</ul>
                  <p className="muted small-note">{tr("servers:serverDetails.foundLinkedHow")}</p>
                </div>
                <button className="btn small" onClick={() => void post(`/api/servers/${server.id}`, { dismiss_suggested: true }).then(() => onChanged())}>{tr("servers:serverDetails.notThese")}</button>
              </div>
            )}
            {server.host && !ro && ON_THIS_COMPUTER && !!server.blocked_links?.length && (
              <div className="banner" role="status">
                <div>
                  <p>{tr("servers:serverDetails.blockedLinks")}</p>
                  <ul>{server.blocked_links.map((l) => <li key={l}><code>{l}</code></li>)}</ul>
                  <p className="muted small-note">{tr("servers:serverDetails.blockedLinksHow")}</p>
                </div>
                <button className="btn small" onClick={() => void post(`/api/servers/${server.id}`, { dismiss_blocked: true }).then(() => onChanged())}>{tr("servers:serverDetails.gotIt")}</button>
              </div>
            )}
            <ConsolePassword server={server} />
          </div>
        </details>}
        {!ro && (
          <div className="row">
            <BusyButton className="btn primary" busy={saving} label={tr("servers:serverDetails.saveChanges")} busyLabel={server.host ? tr("servers:joinSettings.savingAndUploading") : tr("servers:updates.saving")} onClick={save} />
            {dirty && !saving && <span className="muted small-note">{tr("servers:serverDetails.unsavedChanges")}</span>}
          </div>
        )}
      </div>
      <Console server={server} />
    </div>
  );
}

/** Who can join: who finds and reaches the server, its join password, its public address and
 *  the Loner-Strike list. The one place these are changed (the Who can join tab). */
function JoinSettings({ server, onChanged }: { server: ServerInfo; onChanged: () => void }) {
  const toast = useToast();
  const mark = useRestartNeeded((st) => st.mark);
  const [vis, setVis] = useState(server.visibility);
  const [password, setPassword] = useState(server.password ?? "");
  const [publicAddr, setPublicAddr] = useState(server.public_address ?? "");
  const [listed, setListed] = useState(!!server.ls_listed);
  const snapshot = (pa: string) => JSON.stringify([vis, password, pa, listed]);
  const now = snapshot(publicAddr);
  const [base, setBase] = useState(now);
  const dirty = now !== base;
  useDirty("server-join", dirty);
  const { run, busy } = useActions();
  const saving = busy(`${server.id}:save-join`);
  const save = () => {
    const sent = now;
    run(`${server.id}:save-join`, async () => {
      const r = await post(`/api/servers/${server.id}`, { visibility: vis, password, public_address: publicAddr, ls_listed: listed });
      if (r.error) return toast(serverText({ ...r }), true);
      // the address as saved (a trailing dot dropped, say)
      const saved = typeof r.public_address === "string" ? r.public_address : r.public_address === null ? "" : publicAddr;
      setPublicAddr(saved);
      setBase(saved === publicAddr ? sent : snapshot(saved));
      // (an uptime of 0 means it's unknown: a restart couldn't be told apart, so no bar)
      if (r.restart && server.uptime > 0) mark(server.id, server.uptime);
      // just put on the server list: what the list said after checking the server
      if (r.listing && !r.listing.ok) toast(tr("servers:joinSettings.savedButIsntOnThe", { server: server.name, error: r.listing.error }), true);
      else if (r.listing?.ok) toast(tr("servers:joinSettings.savedIsOnTheLoner", { name: server.name }));
      else toast(r.restart ? tr("servers:joinSettings.savedRestartTheServerTo") : tr("servers:joinSettings.saved"));
      onChanged();
    }, server.host ? tr("servers:joinSettings.savingAndUploadingTo", { name: server.name }) : tr("servers:joinSettings.saving", { name: server.name }));
  };
  const makePassword = () => {
    const w = ["alpha", "bravo", "delta", "echo", "foxtrot", "kilo", "lima", "oscar", "sierra", "tango", "victor", "zulu"];
    setPassword(`${w[Math.floor(Math.random() * w.length)]}-${100 + Math.floor(Math.random() * 900)}`);
  };
  return (
    <div className="panel">
      {/* (the tab's own heading already says Who can join) */}
      <h3>{tr("servers:joinSettings.joinSettings")}</h3>
      <div className="field">
        <span>{tr("servers:joinSettings.whoFindsIt")}<Info text={WHO_CAN_JOIN()} /></span>
        <div className="seg" role="group" aria-label={tr("servers:tabs.whoCanJoin")}>
          {VISIBILITY().filter((v) => v.id !== "lan" || !server.host || vis === "lan").map((v) => (
            <button key={v.id} type="button" aria-pressed={vis === v.id} onClick={() => setVis(v.id)}>{v.name}</button>
          ))}
        </div>
        <small>{VISIBILITY().find((v) => v.id === vis)?.note}.</small>
      </div>
      <label className="field">
        <span>{tr("servers:joinSettings.joinPassword")}<Info text={tr("servers:joinSettings.playersTypeThisToGet")} /></span>
        <div className="row">
          <input className="search" maxLength={24} placeholder={tr("servers:joinSettings.none")} value={password} onChange={(e) => setPassword(e.target.value.replace(/[^A-Za-z0-9_-]/g, ""))} spellCheck={false} autoComplete="off" />
          <button type="button" className="btn" onClick={makePassword}>{tr("servers:joinSettings.makeOne")}</button>
        </div>
        <small>{tr("servers:joinSettings.lettersNumbersAnd")}</small>
      </label>
      <label className="field">
        <span>{tr("servers:joinSettings.publicAddress")}<Info text={PUBLIC_ADDRESS_INFO()} /></span>
        <input className="search" maxLength={253} placeholder={tr("servers:joinSettings.playExampleCom")} value={publicAddr} onChange={(e) => setPublicAddr(e.target.value.replace(/\s/g, "").toLowerCase())} spellCheck={false} autoComplete="off" />
        <small>{tr("servers:joinSettings.optional")}</small>
      </label>
      <div className="setting">
        <span className="name"><Trans t={tr} k="servers:joinSettings.onTheLonerStrikeServer" components={{ span: <span className="note" /> }} /></span>
        <Switch on={listed} label={tr("servers:joinSettings.onTheLonerStrikeServer2")} onChange={setListed} />
      </div>
      <div className="row">
        <BusyButton className="btn primary" busy={saving} label={tr("servers:joinSettings.save")} busyLabel={server.host ? tr("servers:joinSettings.savingAndUploading") : tr("servers:updates.saving")} onClick={save} />
        {dirty && !saving && <span className="muted small-note">{tr("servers:joinSettings.unsavedChanges")}</span>}
      </div>
    </div>
  );
}

/** "Allow players with their own copy of the game" (Reunion on the server), and how the owner's
 *  claim from their own copy went. Off by default; it applies from the next start. */
function OwnCopies({ server, onChanged }: { server: ServerInfo; onChanged: () => void }) {
  const toast = useToast();
  const mark = useRestartNeeded((st) => st.mark);
  const { run, busy } = useActions();
  const [on, setOn] = useState(!!server.own_copies);
  useEffect(() => setOn(!!server.own_copies), [server.own_copies]);
  const key = `${server.id}:own-copies`;
  const change = (v: boolean) => run(key, async () => {
    setOn(v);
    const r = await post(`/api/servers/${server.id}`, { own_copies: v });
    if (r.error) {
      setOn(!v);
      return toast(serverText({ ...r }), true);
    }
    if (r.restart && server.uptime > 0) mark(server.id, server.uptime);
    const warnings = r.warnings ?? [];
    if (warnings.length) toast(warnings.join(" "), true);
    else toast(v ? tr("servers:ownCopies.onFromTheNextStart") : tr("servers:ownCopies.offFromTheNextStart"));
    onChanged();
  }, tr("servers:updates.saving"));
  const claim = server.owner_claim;
  const own = server.own_reunion;
  if (server.shared) return null;
  return (
    <div className="panel">
      <div className="setting">
        <span className="name"><Trans t={tr} k="servers:ownCopies.allowPlayersWithTheirOwn" components={{ span: <span className="note" /> }} /></span>
        <Switch on={on} disabled={busy(key)} label={tr("servers:ownCopies.allowPlayersWithTheirOwn2")} onChange={change} />
      </div>
      {busy(key) && <p className="muted small-note"><span className="spinner" aria-hidden="true" /> {tr("servers:updates.saving")}</p>}
      {own?.state === "safe" && <p className="muted small-note">{tr("servers:ownCopies.ownReunionSafe")}</p>}
      {own?.state === "unknown" && <p className="err-text small-note">{tr("servers:ownCopies.ownReunionUnknown")}</p>}
      {own?.state === "unsafe" && (
        <div className="err-text small-note" role="status">
          <p>{tr("servers:ownCopies.ownReunionUnsafe")}</p>
          <ul>{(own.settings ?? []).map((s) => <li key={s}><code className="mono">{s === "SteamIdHashSalt" ? `${s} = …` : s}</code>{s === "SteamIdHashSalt" && <> {tr("servers:ownCopies.ownReunionSalt")}</>}</li>)}</ul>
        </div>
      )}
      {claim?.state === "waiting" && <p className="muted small-note">{tr("servers:ownCopies.claimWaiting", { secs: claim.left ?? 0 })}</p>}
      {claim?.state === "claimed" && <p className="muted small-note">{tr("servers:ownCopies.claimDone")}</p>}
      {claim?.state === "refused" && <p className="err-text small-note">{tr(claim.why === "other id" ? "servers:ownCopies.claimOtherId" : "servers:ownCopies.claimRefused")}</p>}
      {claim?.state === "expired" && <p className="err-text small-note">{tr("servers:ownCopies.claimExpired")}</p>}
    </div>
  );
}

/** The Health tab: updates, the machine's security check, backups, the daily restart, and
 *  repairing or deleting the server. */
function HealthTab({ server, others, installed, act, rebuild, wipeRebuild, busy, onChanged }: {
  server: ServerInfo; others: ServerInfo[]; installed: string[]; act: (a: string) => void; rebuild: () => void; wipeRebuild: () => void; busy: (action: string) => boolean; onChanged: () => void;
}) {
  return (
    <div className="stack">
      <SectionHead docs="server-upkeep" title={tr("servers:healthTab.health")} note={tr("servers:healthTab.keepingTheServerUpTo")} />
      {(server.loner || !server.imported) && <Updates server={server} act={act} busy={busy} onChanged={onChanged} />}
      {server.host && <SecurityPanel key={server.id} server={server} />}
      {!server.shared && <CrashPanel key={`crash-${server.id}`} server={server} />}
      {ON_THIS_COMPUTER && <BackupPanel server={server} others={others} onChanged={onChanged} />}
      <DailyRestart target={server.id} />
      {ON_THIS_COMPUTER ? (
        <Maintenance server={server} installed={installed} act={act} rebuild={rebuild} wipeRebuild={wipeRebuild} busy={busy} />
      ) : (
        <p className="muted small-note">{tr("servers:healthTab.backingUpToAFile")}</p>
      )}
    </div>
  );
}

/** Loner-Strike's updates for the server (waiting, going in, by themselves or not) and Valve's server files. */
function Updates({ server, act, busy, onChanged }: { server: ServerInfo; act: (a: string) => void; busy: (action: string) => boolean; onChanged: () => void }) {
  const toast = useToast();
  const applyUpdates = useApplyUpdates(onChanged);
  const { run, busy: busyKey } = useActions();
  const [auto, setAuto] = useState(server.auto_update !== false);
  useEffect(() => setAuto(server.auto_update !== false), [server.auto_update]);
  const setAutoUpdate = (v: boolean) => run(`${server.id}:auto-update`, async () => {
    setAuto(v);
    const r = await post(`/api/servers/${server.id}`, { auto_update: v });
    if (r.error) {
      setAuto(!v);
      return toast(serverText({ ...r }), true);
    }
    toast(v ? tr("servers:updates.itUpdatesByItselfWhen") : tr("servers:updates.itUpdatesOnlyWhenYou"));
    onChanged();
  }, tr("servers:updates.saving"));
  const running = server.state === "running";
  const upToDate = !server.updating && !server.update_queued && !server.outdated?.length;
  return (
    <div className="panel">
      <h3>{tr("servers:updates.updates")}</h3>
      {server.loner && (
        <>
          <UpdateNote s={server} busy={busy("apply-updates")} onUpdate={() => applyUpdates(server)} />
          {upToDate && <p className="muted small-note">{tr("servers:updates.itsLonerStrikePluginsAnd")}</p>}
          <div className="setting">
            <span className="name"><Trans t={tr} k="servers:updates.updateByItselfWhenNobodys" components={{ span: <span className="note" /> }} /></span>
            <Switch on={auto} disabled={busyKey(`${server.id}:auto-update`)} label={tr("servers:updates.updateByItselfWhenNobodys2")} onChange={setAutoUpdate} />
          </div>
        </>
      )}
      {!server.imported && (
        <ul className="upkeep">
          <li>
            <div>
              <b>{tr("servers:updates.updateValvesServerFiles")}</b>
              <p className="muted">{tr("servers:updates.getsTheLatestVersionOf")}{running ? tr("servers:updates.stopTheServerFirst") : ""}</p>
            </div>
            <BusyButton className="btn" busy={busy("update")} disabled={running || !!server.updating} label={tr("servers:updates.update")} busyLabel={tr("servers:servers.updating")} onClick={() => act("update")} />
          </li>
        </ul>
      )}
    </div>
  );
}

/** The console (RCON) password, for HLSW and other server tools. */
function ConsolePassword({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const [shown, setShown] = useState<string | null>(null);
  const [typed, setTyped] = useState("");
  const { run, busy } = useActions();
  const show = () => {
    if (shown !== null) return setShown(null);
    return run(`${server.id}:rcon:show`, async () => {
      const r = await postJson<Reply>(`/api/servers/${server.id}/rcon-password/show`).catch((): Reply => ({ error: tr("servers:post.couldntReachTheApp") }));
      if (r.error) return toast(serverText({ ...r }), true);
      setShown(r.password ?? "");
    }, tr("servers:consolePassword.gettingSConsolePassword", { name: server.name }));
  };
  const change = (password?: string) => run(`${server.id}:rcon`, async () => {
    const r = await postJson<Reply>(`/api/servers/${server.id}/rcon-password`, password ? { password } : {}).catch((): Reply => ({ error: tr("servers:post.couldntReachTheApp") }));
    if (r.error) return toast(serverText({ ...r }), true);
    // (the phone never gets it back: it's shown on the computer)
    setShown(r.password ?? null);
    setTyped("");
    toast(tr("servers:consolePassword.consolePasswordChanged"));
  }, tr("servers:consolePassword.changingSConsolePassword", { name: server.name }));
  const changing = busy(`${server.id}:rcon`);
  // the phone makes a new random one; showing it or typing your own is done at the computer
  if (!ON_THIS_COMPUTER) {
    return (
      <div className="field">
        <span>{tr("servers:consolePassword.consolePassword")}<Info text={tr("servers:consolePassword.theRconPasswordForRunning")} /></span>
        <div className="row">
          <BusyButton className="btn small" busy={changing} label={tr("servers:consolePassword.makeARandomOne")} busyLabel={tr("servers:consolePassword.changing")} onClick={() => change()} />
        </div>
        <small>{tr("servers:consolePassword.toSeeItOrType")}</small>
      </div>
    );
  }
  return (
    <div className="field">
      <span>{tr("servers:consolePassword.consolePassword")}<Info text={tr("servers:consolePassword.theRconPasswordForRunning")} /></span>
      <div className="row">
        <code className="secret">{shown ?? "••••••••••••"}</code>
        <BusyButton className="btn small" busy={busy(`${server.id}:rcon:show`)} label={shown === null ? tr("servers:consolePassword.show") : tr("servers:consolePassword.hide")} busyLabel={tr("servers:consolePassword.showing")} onClick={show} />
        <BusyButton className="btn small" busy={changing} label={tr("servers:consolePassword.makeARandomOne")} busyLabel={tr("servers:consolePassword.changing")} onClick={() => change()} />
      </div>
      <form className="row" onSubmit={(e) => { e.preventDefault(); if (typed.length >= 8) change(typed); }}>
        <input className="search" placeholder={tr("servers:consolePassword.orTypeYourOwn8")} maxLength={32} value={typed} onChange={(e) => setTyped(e.target.value.replace(/[^A-Za-z0-9_-]/g, ""))} spellCheck={false} autoComplete="off" />
        <BusyButton className="btn small" busy={changing} label={tr("servers:consolePassword.set")} busyLabel={tr("servers:consolePassword.setting")} disabled={typed.length < 8} onClick={() => change(typed)} />
      </form>
    </div>
  );
}

/** Another server's modes and add-ons, installed on this one too (its settings stay). */
function CopyMods({ server, others, onStarted }: { server: ServerInfo; others: ServerInfo[]; onStarted: (title: string) => void }) {
  const toast = useToast();
  const sources = others.filter((o) => o.game === server.game && o.ready && o.loner && !o.shared);
  const [from, setFrom] = useState(sources[0]?.id ?? "");
  const { run, busy } = useActions();
  if (!server.loner || !sources.length) return null;
  const source = sources.find((o) => o.id === from) ?? sources[0];
  const have = new Set(server.installed ?? []);
  const missing = (source.installed ?? []).filter((c) => c !== "foundation" && c !== "core" && !have.has(c));
  // a running server on this computer has its files open: the install is refused
  const localRunning = !server.host && server.state === "running";
  const copy = () => run(`${server.id}:copy-mods`, async () => {
    if (!missing.length) return toast(tr("servers:copyMods.alreadyHasEverythingHas", { server: server.name, source: source.name }));
    const r = await post("/api/setup/install", { hl: server.dir, games: [server.game], components: missing });
    if (r.error) return toast(serverText({ ...r }), true);
    onStarted(tr("servers:copyMods.copying", { count: missing.length, server: source.name }));
  }, tr("servers:copyMods.copyingModsTo", { name: server.name }));
  return (
    <div className="panel">
      <h3>{tr("servers:copyMods.copyModsFromAnotherServer")}</h3>
      <p className="muted measure">{tr("servers:copyMods.installsTheModesAndAdd")}{server.host ? tr("servers:copyMods.newModsLoadAfterA") : ""}</p>
      <div className="row">
        <select value={source.id} onChange={(e) => setFrom(e.target.value)} aria-label={tr("servers:copyMods.copyFrom")}>
          {sources.map((o) => <option key={o.id} value={o.id}>{o.name}</option>)}
        </select>
        <span className="muted small-note">{missing.length ? tr("servers:copyMods.toAdd", { count: missing.length }) : tr("servers:copyMods.nothingToAdd")}</span>
        <BusyButton className="btn" busy={busy(`${server.id}:copy-mods`)} label={tr("servers:copyMods.copyMods")} busyLabel={tr("servers:servers.starting")} disabled={!missing.length || localRunning} onClick={copy} />
      </div>
      {localRunning && missing.length > 0 && <p className="muted small-note">{tr("servers:addLoner.stopTheServerFirst")}</p>}
    </div>
  );
}

/** What a stopped server's live-only tab says: why it's empty, and what to do (U-108) */
function stoppedNote(tab: string): string {
  if (tab === "modes") return tr("servers:serverPage.stoppedModes");
  if (tab === "bots") return tr("servers:serverPage.stoppedBots");
  if (tab === "match" || tab === "fun" || tab === "addons" || tab === "micspam") return tr("servers:serverPage.stoppedSettings");
  return tr("servers:serverPage.thisNeedsTheServerRunning3");
}

/** Backing this server up to a file, and restoring one over it (Backup.tsx). */
function BackupPanel({ server, others, onChanged }: { server: ServerInfo; others: ServerInfo[]; onChanged: () => void }) {
  const [open, setOpen] = useState<"backup" | "restore" | null>(null);
  return (
    <div className="panel">
      <h3>{tr("servers:backupPanel.backup")}</h3>
      <p className="muted small-note measure">
        {tr("servers:backupPanel.savesThisServersSettingsAdmins")}
      </p>
      <div className="row">
        <button className="btn" onClick={() => setOpen("backup")}>{tr("servers:backupPanel.backUpThisServer")}</button>
        <button className="btn" onClick={() => setOpen("restore")}>{tr("servers:servers.restoreABackup")}</button>
      </div>
      {open === "backup" && <BackupSheet only={[server.id]} onClose={() => setOpen(null)} />}
      {open === "restore" && <RestoreSheet to={{ where: "server", id: server.id }} servers={[server, ...others]} onClose={() => setOpen(null)} onChanged={onChanged} />}
    </div>
  );
}

type SecurityItem = { id: string; label: string; ok: boolean; why: string; fix: string | null };

/** A Linux server's security check: what's right on the machine, and a button for what the app
 * can put right (asking first where it matters). Read when the Overview opens. */
function SecurityPanel({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [items, setItems] = useState<SecurityItem[] | null>(null);
  const [error, setError] = useState("");
  const [checking, setChecking] = useState(false);
  const [restarting, setRestarting] = useState(false);
  const recheck = useRef(0);
  useEffect(() => () => window.clearTimeout(recheck.current), []);
  const check = async () => {
    setChecking(true);
    setRestarting(false);
    try {
      const r = await getJson<{ items?: SecurityItem[]; error?: string }>(`/api/servers/${server.id}/security`);
      if (r.error) setError(serverText(r));
      else {
        setItems(r.items ?? []);
        setError("");
      }
    } catch (e) {
      // (refused or not there: an app older than this page, until it restarts)
      const status = (e as { status?: number })?.status;
      setError(status === 404 || status === 403 ? tr("servers:securityPanel.thisCopyOfLonerStrike") : tr("servers:post.couldntReachTheApp"));
    } finally {
      setChecking(false);
    }
  };
  useEffect(() => {
    void check();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);
  const fixLabel = (f: string) => (f === "reboot" ? tr("servers:securityPanel.restartTheMachine") : f === "logs" ? tr("servers:securityPanel.cleanUpLogsNow") : f === "passwords" ? tr("servers:securityPanel.turnOffPasswordLogins") : tr("servers:securityPanel.fixIt"));
  const fixDone = (f: string) => (f === "logs" ? tr("servers:securityPanel.logsCleanedUp") : f === "passwords" ? tr("servers:securityPanel.passwordLoginsTurnedOff") : tr("servers:securityPanel.fixed"));
  const fix = async (item: SecurityItem) => {
    if (item.fix === "reboot" && !(await ask(tr("servers:securityPanel.restartTheMachineNowThe", { host: server.host }), { ok: tr("servers:securityPanel.restartTheMachine"), danger: true }))) return;
    if (item.fix === "passwords" && !(await ask(tr("servers:securityPanel.turnOffSshPasswordLogins"), { ok: tr("servers:securityPanel.turnOffPasswordLogins"), danger: true }))) return;
    run(`${server.id}:security:${item.id}`, async () => {
    type FixReply = { items?: SecurityItem[]; rebooting?: boolean; error?: string };
    const r = await postJson<FixReply>(`/api/servers/${server.id}/security/fix`, { item: item.fix }).catch((): FixReply => ({ error: tr("servers:post.couldntReachTheApp") }));
    if (r.error) return toast(serverText({ ...r }), true);
    if (r.rebooting) {
      toast(tr("servers:securityPanel.isRestarting", { host: server.host }));
      setItems(null);
      setRestarting(true);
      recheck.current = window.setTimeout(() => void check(), 120000);
      return;
    }
    if (r.items) setItems(r.items);
    toast(fixDone(item.fix ?? ""));
    }, item.fix === "reboot" ? tr("servers:securityPanel.restartingTheMachine") : item.fix === "logs" ? tr("servers:securityPanel.cleaningUpLogs") : tr("servers:securityPanel.fixingItOnTheMachine"));
  };
  const bad = (items ?? []).filter((i) => !i.ok);
  return (
    <div className="panel">
      <div className="row between">
        <h3>{tr("servers:securityPanel.securityAndHealth")}</h3>
        <BusyButton className="btn small" busy={checking} label={tr("servers:securityPanel.checkAgain")} busyLabel={tr("servers:state.checking")} onClick={() => void check()} />
      </div>
      {error && <p className="err-text small-note">{error}</p>}
      {restarting && !items && <p className="muted small-note">{tr("servers:securityPanel.isRestartingItsCheckedAgain", { host: server.host })}</p>}
      {!items && !error && !restarting && <p className="muted small-note"><span className="spinner" aria-hidden="true" />{tr("servers:securityPanel.checkingTheMachine")}</p>}
      {items && (
        <>
          <p className="muted small-note">{bad.length ? tr("servers:securityPanel.needLook", { count: bad.length }) : tr("servers:securityPanel.everythingLonerStrikeChecksLooks")}</p>
          <ul className="upkeep security-list">
            {items.map((i) => (
              <li key={i.id}>
                <div>
                  <b>{shownAs(`servers:security.${i.id}.label`, i.label)}</b> <span className={`live${i.ok ? " on" : ""} inline`}>{i.ok ? tr("servers:securityPanel.good") : tr("servers:securityPanel.needsALook")}</span>
                  {!i.ok && <p className="muted">{securityWhy(i)}</p>}
                </div>
                {!i.ok && i.fix && (
                  <BusyButton className="btn small" busy={busy(`${server.id}:security:${i.id}`)} label={fixLabel(i.fix)} busyLabel={i.fix === "reboot" ? tr("servers:serverPage.restarting") : i.fix === "logs" ? tr("servers:securityPanel.cleaningUp") : tr("servers:securityPanel.fixing")} onClick={() => fix(i)} />
                )}
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

/** Reinstalling, rebuilding and deleting a server (on the computer running Loner-Strike). */
function Maintenance({ server, installed, act, rebuild, wipeRebuild, busy }: { server: ServerInfo; installed: string[]; act: (a: string) => void; rebuild: () => void; wipeRebuild: () => void; busy: (action: string) => boolean }) {
  const running = server.state === "running";
  return (
    <div className="panel">
      <h3>{tr("servers:maintenance.repairOrRemove")}</h3>
      {server.updating ? <p className="muted small-note">{tr("servers:maintenance.itsLonerStrikeUpdatesAre")}</p> : running && (server.host || server.loner) && <p className="muted small-note">{server.host ? tr("servers:maintenance.stopToRebuild") : tr("servers:maintenance.stopToReinstall")}</p>}
      <ul className="upkeep">
        {server.loner && !server.host && (
          <li>
            <div><b>{tr("servers:maintenance.reinstallLonerStrikeAndIts")}</b><p className="muted">{installed.length > 2 ? tr("servers:maintenance.reinstallsExtra", { count: installed.length - 2 }) : tr("servers:maintenance.reinstallsBuiltIn")}</p></div>
            <BusyButton className="btn" busy={busy("reinstall")} disabled={running || !!server.updating} label={tr("servers:maintenance.reinstall")} busyLabel={tr("servers:maintenance.reinstalling")} onClick={rebuild} />
          </li>
        )}
        {server.host && (
          <li>
            <div><b>{tr("servers:servers.wipeAndRebuild")}</b><p className="muted"><Trans t={tr} k="servers:maintenance.tryRepairInTheMods" vars={{ host: server.host }} components={{ TabLink: <TabLink tab="mods">{""}</TabLink> }} /></p></div>
            <BusyButton className="btn danger" busy={busy("rebuild")} disabled={running || !!server.updating} label={tr("servers:servers.wipeAndRebuild")} busyLabel={tr("servers:servers.wiping")} onClick={wipeRebuild} />
          </li>
        )}
        {server.host && (
          <li data-testid="forget-server">
            <div><b>{tr("servers:maintenance.removeFromThisComputer")}</b><p className="muted">{tr("servers:maintenance.removeFromThisComputerText", { host: server.host })}</p></div>
            <BusyButton className="btn" busy={busy("forget")} disabled={!!server.updating} label={tr("servers:maintenance.remove")} busyLabel={tr("servers:servers.removing")} onClick={() => act("forget")} />
          </li>
        )}
        <li>
          <div>
            <b>{server.imported ? tr("servers:maintenance.removeFromLonerStrike") : tr("servers:maintenance.deleteTheServer")}</b>
            <p className="muted">
              {server.imported
                ? tr("servers:maintenance.takesItOffTheList")
                : server.host
                  ? tr("servers:maintenance.stopsItAndDeletesIts", { host: server.host })
                  : tr("servers:maintenance.deletesItsFolderMapsSettings")}
            </p>
          </div>
          <BusyButton className="btn danger" busy={busy("delete")} disabled={!!server.updating} label={server.imported ? tr("servers:maintenance.remove") : tr("servers:maintenance.delete")} busyLabel={server.imported ? tr("servers:servers.removing") : tr("servers:servers.deleting")} onClick={() => act("delete")} />
        </li>
      </ul>
    </div>
  );
}

function Console({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const [lines, setLines] = useState<string[]>([]);
  // commands sent from here and their replies: kept after the log, which each poll replaces
  const [sent, setSent] = useState<string[]>([]);
  const [failed, setFailed] = useState(false);
  const [cmd, setCmd] = useState("");
  const box = useRef<HTMLDivElement>(null);
  // off: the console stays where you scrolled it while new lines come in
  const [follow, setFollow] = useState(true);
  usePoll(() =>
    getJson<Reply>(`/api/servers/${server.id}/console`)
      .then((r) => {
        if (r.error && !r.lines) return setFailed(true);
        setFailed(false);
        setLines(r.lines ?? []);
      })
      .catch(() => setFailed(true)), 2000, [server.id]);
  // Clear: the view starts after the last line there was (the server's log stays as it is)
  const [clearedAfter, setClearedAfter] = useState<string | null>(null);
  const fresh = (() => {
    if (clearedAfter === null) return lines;
    const at = lines.lastIndexOf(clearedAfter);
    return at >= 0 ? lines.slice(at + 1) : lines;
  })();
  const shown = [...fresh, ...sent];
  const clear = () => {
    setClearedAfter(lines.length ? lines[lines.length - 1] : "");
    setSent([]);
  };
  useEffect(() => {
    if (follow) box.current?.scrollTo({ top: box.current.scrollHeight });
  }, [lines, sent, follow]);
  const once = useOnce();
  const send = () => once("send", async () => {
    const c = cmd.trim();
    if (!c || server.state !== "running") return;
    const r = await post(`/api/servers/${server.id}/console/send`, { command: c });
    if (r.error) return toast(serverText({ ...r }), true);
    setCmd("");
    setSent((l) => [...l, `] ${c}`, ...(r.reply?.trim() ? r.reply.trim().split("\n") : [])].slice(-200));
  });
  const copy = async () => toast((await copyText(shown.filter((l) => l.trim()).join("\n"))) ? tr("servers:console.consoleCopied") : tr("servers:console.couldntCopyIt"), false);
  return (
    <div className="panel">
      <div className="row between">
        <h3>{tr("servers:console.console")}</h3>
        <div className="console-tools">
          <label className="follow-toggle small-note">
            <input type="checkbox" checked={follow} onChange={(e) => setFollow(e.target.checked)} /> {tr("servers:console.followNewLines")}
          </label>
          <button type="button" className="btn small" disabled={!shown.length} onClick={() => void copy()}>{tr("servers:console.copy")}</button>
          <button type="button" className="btn small" disabled={!shown.length} title={tr("servers:console.clearsWhatsShownHereThe")} onClick={clear}>{tr("servers:console.clear")}</button>
        </div>
      </div>
      <div className="console" ref={box} role="log" aria-live="off">
        {shown.length
          ? shown.filter((l) => l.trim()).map((l, i) => <ConsoleLine key={i} line={l} />)
          : failed
            ? tr("servers:console.cantReadTheConsoleRight")
            : clearedAfter !== null
              ? <span className="cl cl-sys">{tr("servers:console.clearedNewLinesShowUp")}</span>
            : server.state === "running"
              ? tr("servers:console.waitingForTheServersConsole")
              : tr("servers:console.nothingYetStartTheServer")}
      </div>
      {failed && shown.length > 0 && <p className="muted small-note">{tr("servers:console.cantReadTheConsoleRight2")}</p>}
      {server.shared && <p className="muted small-note">{server.shared.role === "admin" ? tr("servers:console.mostCommandsWorkSentOne") : tr("servers:console.aModeratorsCommandsSayKick")}</p>}
      <form className="row console-form" onSubmit={(e) => { e.preventDefault(); send(); }}>
        <ConsoleInput serverId={server.id} running={server.state === "running"} value={cmd} onChange={setCmd} />
        <button
          className="btn"
          type="submit"
          disabled={server.state !== "running"}
          title={server.state !== "running" ? tr("servers:console.startTheServerFirst") : undefined}
          aria-describedby={server.state !== "running" ? `console-why-${server.id}` : undefined}
        >
          {tr("servers:console.send")}
        </button>
        {server.state !== "running" && <span id={`console-why-${server.id}`} className="muted small-note">{tr("servers:console.startTheServerFirst")}</span>}
      </form>
    </div>
  );
}

// "*DEAD*(Terrorist) Coyote : watch out", "[ZZZ] Weasel : kkkkk head"
const CHAT_LINE = /^(\*DEAD\*\s*)?(\((?:Terrorist|Counter-Terrorist|Spectator)\)\s*)?(.{1,40}?) : (.*)$/;
// a command typed here or by a helper, as the server logged it (the password already hidden)
const RCON_LINE = /^rcon \d+ "[^"]*" (.*)$/;
const JOIN_LINE = /\b(connected|entered the game|has joined|joined the game)\b/i;
const LEAVE_LINE = /\b(disconnected|left the game|was kicked|dropped)\b/i;
const MAP_LINE = /^(?:Started map "?([\w.$-]+)|Changelevel to ([\w.$-]+)|Mapchange to ([\w.$-]+)|-+ ?([\w.$-]+) ?-+$)/i;
const KILL_LINE = /^(.{1,40}?) killed (.{1,40}?)(?: with (\w+))?\.?$/;
/** One console line, laid out by what it is: chat (team, speaker, words), a command sent from
 *  the app, a kill, someone joining or leaving, a new map, an error, or the server's own words. */
function ConsoleLine({ line }: { line: string }) {
  if (line.startsWith("] ")) return <div className="cl cl-cmd"><span className="cl-mark">&gt;</span>{line.slice(2)}</div>;
  const rc = RCON_LINE.exec(line);
  if (rc) return <div className="cl cl-cmd"><span className="cl-mark">&gt;</span>{rc[1]}</div>;
  if (/^Rcon from /.test(line)) return null;
  const map = MAP_LINE.exec(line);
  if (map) return <div className="cl cl-map"><span>{map[1] ?? map[2] ?? map[3] ?? map[4]}</span></div>;
  const m = CHAT_LINE.exec(line);
  if (m) {
    const team = m[2] ? (m[2].includes("Counter") ? "ct" : m[2].includes("Terrorist") ? "t" : "spec") : "";
    return (
      <div className="cl cl-chat">
        {m[1] && <span className="cl-tag cl-tag-dead">{tr("servers:consoleLine.dead")}</span>}
        {team && <span className={`cl-tag cl-tag-${team}`}>{team === "ct" ? tr("servers:consoleLine.ct") : team === "t" ? tr("servers:consoleLine.t") : tr("servers:consoleLine.spec")}</span>}
        <span className={`cl-who${team ? ` cl-who-${team}` : ""}`}>{m[3]}</span>
        <span className="cl-say">{m[4]}</span>
      </div>
    );
  }
  const k = KILL_LINE.exec(line);
  if (k) return <div className="cl cl-kill"><b>{k[1]}</b> {tr("servers:consoleLine.killed")} <b>{k[2]}</b>{k[3] && <span className="cl-weapon">{k[3]}</span>}</div>;
  if (/\b(error|failed|couldn't|can't|unknown command|bad rcon)\b/i.test(line)) return <div className="cl cl-err">{line}</div>;
  if (JOIN_LINE.test(line)) return <div className="cl cl-join">{line}</div>;
  if (LEAVE_LINE.test(line)) return <div className="cl cl-leave">{line}</div>;
  if (/^(L \d|\[\w[\w ]*\]|Server |Executing |Loading |Scrolling |\s|\*\*\*|Metamod|AMX|ReGameDLL|ReHLDS)/.test(line)) return <div className="cl cl-sys">{line}</div>;
  return <div className="cl">{line}</div>;
}

/** A tip from the hosting guide's troubleshooting under an SSH error, when one fits. */
function ErrorWithFix({ error }: { error: string }) {
  const tip = troubleFor(error);
  return (
    <div className="inline-error" role="alert">
      <p className="err-text">{error}</p>
      {tip && <p className="small-note"><b>{tip.q}.</b> <span className="muted">{tip.a}</span></p>}
    </div>
  );
}

function NewServer({ servers, games, onClose, onGuide, onCreated }: { servers: ServerInfo[]; games: string[]; onClose: () => void; onGuide: () => void; onCreated: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const [name, setName] = useState("");
  // (the game the app is on first, when it's installed here: cz-pass Z-14)
  const appGame = useAppInfo().data?.game?.id;
  const [game, setGame] = useState<"cstrike" | "czero">(appGame === "czero" && games.includes("czero") ? "czero" : games.includes("cstrike") || !games.length ? "cstrike" : "czero");
  const [template, setTemplate] = useState(games.includes(game) ? "local" : "fresh");
  const [vis, setVis] = useState<string>("unlisted");
  const [password, setPassword] = useState("");
  // where it runs: this computer, or a Linux machine (a VPS) reached over SSH
  const [where, setWhere] = useState<"here" | "vps">("here");
  const [host, setHost] = useState("");
  // no guess: it's ubuntu on some hosts and root on others, and a wrong one just fails
  const [user, setUser] = useState("");
  const [key, setKey] = useState("");
  // the machine as first seen: its fingerprint to confirm before anything is set up
  const [probe, setProbe] = useState<{ fingerprint: string; known: boolean; arch: string; x86: boolean; used: { port: number; by: string; hltv?: boolean }[] } | null>(null);
  // its game port on that machine: the first free one, or one the player picks
  const [port, setPort] = useState("");
  // machines the app's servers are on already: picked instead of typing it all again
  type Machine = { host: string; user: string; key: string; ssh_port: number; servers: { name: string; port: number }[] };
  const [machines, setMachines] = useState<Machine[]>([]);
  useEffect(() => {
    if (!ON_THIS_COMPUTER) return;
    getJson<{ machines?: Machine[] }>("/api/servers/machines").then((r) => setMachines(r.machines ?? [])).catch(() => setMachines([]));
  }, []);
  const [checkErr, setCheckErr] = useState("");
  const [makeErr, setMakeErr] = useState("");
  const { run, busy } = useActions();
  const checking = busy("new-server:check");
  const sending = busy("new-server:make");

  // the first field of what's shown: the address for a VPS, else the name
  const nameBox = useRef<HTMLInputElement>(null);
  const hostBox = useRef<HTMLInputElement>(null);
  const first = useRef(true);
  useEffect(() => {
    if (first.current) return void (first.current = false);
    (where === "vps" ? hostBox : nameBox).current?.focus();
  }, [where]);

  // typed-in details aren't thrown away by a stray click or Escape
  const filled = !!(name.trim() || host || key || password);
  const close = async () => {
    if (sending) return;
    if (!filled || (await ask(tr("servers:newServer.closeWithoutMakingTheServer"), { ok: tr("servers:newServer.closeWithoutMakingIt"), danger: true }))) onClose();
  };
  const machineChanged = () => {
    setProbe(null);
    setCheckErr("");
    setPort("");
  };
  // (a pasted address may come with spaces or a comma after it)
  // (not a final dot: it's typed on the way to "play.example.com"; the app drops one left at the end)
  const cleanHost = (h: string) => h.trim().replace(/^[\s,;/]+|[\s,;/]+$/g, "");
  const useMachine = (i: string) => {
    const m = machines[Number(i)];
    if (!m) return;
    setHost(m.host);
    setUser(m.user);
    setKey(m.key);
    machineChanged();
  };

  const check = () => run("new-server:check", async () => {
    setProbe(null);
    setCheckErr("");
    type Probe = { error?: string; fingerprint?: string; known?: boolean; arch?: string; x86?: boolean; port?: number | null; used?: { port: number; by: string; hltv?: boolean }[] };
    const r = await postJson<Probe>("/api/servers/remote/probe", { name, game, host, user, key }).catch((): Probe => ({ error: tr("servers:post.couldntReachTheApp") }));
    if (r.error || !r.fingerprint) return setCheckErr(r.error ? serverText(r) : tr("servers:newServer.couldntCheckTheServer"));
    setProbe({ fingerprint: r.fingerprint, known: !!r.known, arch: r.arch ?? "", x86: !!r.x86, used: r.used ?? [] });
    setPort(r.port ? String(r.port) : "");
  }, tr("servers:newServer.connectingTo", { host }));
  const pickKey = async () => {
    const r = await post("/api/servers/pick-key");
    if (r.error) return toast(serverText({ ...r }), true);
    if (r.path) {
      setKey(String(r.path));
      machineChanged();
    }
  };
  const templates = [
    ...(games.includes(game) ? [{ id: "local", name: tr("servers:newServer.myGame"), note: tr("servers:newServer.sameModesSettingsAdminsAnd") }] : []),
    ...servers.filter((s) => s.game === game && s.ready && !s.shared).map((s) => ({ id: s.id, name: s.name, note: tr("servers:newServer.copyThisServersSetup") })),
    { id: "fresh", name: tr("servers:newServer.startFresh"), note: tr("servers:newServer.theBasicsClassicDeathmatchKnife") },
  ];
  const create = () => run("new-server:make", async () => {
    setMakeErr("");
    const r = where === "vps"
      ? await post("/api/servers/remote", { name, game, template, visibility: vis, password, host, user, key, host_key: probe?.fingerprint ?? "", port: port ? Number(port) : null })
      : await post("/api/servers", { name, game, template, visibility: vis, password });
    if (r.error) return setMakeErr(serverText(r));
    // the setup runs inside the app: closing this window is fine, quitting stops it
    toast(where === "vps"
      ? tr("servers:newServer.settingUpOnItTakes", { host })
      : tr("servers:newServer.settingUpTheServerIt"));
    onCreated();
  }, where === "vps" ? tr("servers:newServer.startingTheSetupOn", { host }) : tr("servers:newServer.startingTheServerSetup"));

  // why Make the server can't be pressed yet
  const portBad = where === "vps" && !!probe && (!/^\d+$/.test(port) || Number(port) < 27015 || Number(port) > 27019 || probe.used.some((u) => u.port === Number(port)));
  const why = !games.length ? tr("servers:servers.needsGame") : where === "vps" && !probe ? tr("servers:newServer.checkTheMachineFirst") : where === "vps" && probe && !probe.x86 ? tr("servers:newServer.thisMachineCantRunThe") : portBad ? tr("servers:newServer.pickAFreePort") : !name.trim() ? tr("servers:newServer.giveItAName") : "";
  return (
    <Sheet label={tr("servers:newServer.newServer")} onClose={close} className="sheet new-server">
      <div className="sheet-body">
        <h2>{tr("servers:newServer.newServer")}</h2>
        {ON_THIS_COMPUTER && (
          <div className="field">
            <span>{tr("servers:newServer.whereItRuns")}<Info text={tr("servers:newServer.thisComputerALinuxServer")} /></span>
            <div className="seg" role="group" aria-label={tr("servers:newServer.whereItRuns")}>
              <button type="button" aria-pressed={where === "here"} onClick={() => setWhere("here")}>{tr("servers:newServer.thisComputer")}</button>
              <button type="button" aria-pressed={where === "vps"} onClick={() => { setWhere("vps"); if (vis === "lan") setVis("unlisted"); }}>{tr("servers:newServer.aLinuxServerVps")}</button>
            </div>
          </div>
        )}
        {where === "vps" && (
          <>
            <p className="muted small-note">
              <Trans t={tr} k="servers:newServer.dontHaveAMachineOr" components={{ button: <button type="button" className="link inline" onClick={async () => { if (!filled || (await ask(tr("servers:newServer.closeThisAndOpenThe"), { ok: tr("servers:newServer.openTheGuide") }))) onGuide(); }} /> }} />
            </p>
            {machines.length > 0 && (
              <label className="field">
                <span>{tr("servers:newServer.useAMachineYouAlready")}<Info text={tr("servers:newServer.anotherServerOnTheSame")} /></span>
                <select value="" onChange={(e) => useMachine(e.target.value)} aria-label={tr("servers:newServer.useAMachineYouAlready")}>
                  <option value="">{tr("servers:newServer.pickOneOrTypeA")}</option>
                  {machines.map((m, i) => (
                    <option key={`${m.host}-${i}`} value={i}>{m.host} ({m.servers.map((x) => x.name).join(", ")})</option>
                  ))}
                </select>
              </label>
            )}
            <label className="field">
              <span>{tr("servers:newServer.address")}<Info text={tr("servers:newServer.theMachinesPublicIpAddress")} /></span>
              <input ref={hostBox} className="search" placeholder={tr("servers:newServer.like1462352010")} value={host} onChange={(e) => { setHost(cleanHost(e.target.value)); machineChanged(); }} spellCheck={false} />
            </label>
            <label className="field">
              <span>{tr("servers:newServer.user")}<Info text={tr("servers:newServer.theAccountYouLogIn")} /></span>
              <input className="search" placeholder={tr("servers:newServer.ubuntuOrRoot")} value={user} onChange={(e) => { setUser(e.target.value.trim()); machineChanged(); }} spellCheck={false} />
              {user === "root" && <small>{tr("servers:newServer.worksTheGameServerThen")}</small>}
            </label>
            <div className="field">
              <span>{tr("servers:newServer.sshKey")}<Info text={tr("servers:newServer.thePrivateKeyYouLog")} /></span>
              <div className="row">
                <input className="search grow" placeholder={tr("servers:newServer.pickYourKeyFile")} value={key} onChange={(e) => { setKey(e.target.value); machineChanged(); }} spellCheck={false} />
                <button className="btn" type="button" onClick={pickKey}>{tr("servers:newServer.browse")}</button>
              </div>
            </div>
            <div className="field">
              <span>{tr("servers:newServer.machinesIdentity")}<Info text={tr("servers:newServer.everySshServerHasA")} /></span>
              {!probe ? (
                <>
                  <div className="row">
                    <BusyButton className="btn" busy={checking} disabled={!host || !key || !user} label={tr("servers:newServer.checkTheMachine")} busyLabel={tr("servers:newServer.connecting")} onClick={check} />
                    {(!host || !key || !user) && <span className="muted small-note">{tr("servers:newServer.fillInTheAddressUser")}</span>}
                  </div>
                  {checkErr && <ErrorWithFix error={checkErr} />}
                </>
              ) : (
                <div className="probe">
                  <code>{probe.fingerprint}</code>
                  {!probe.x86 ? (
                    <ErrorWithFix error={tr("servers:busy.wrongArch", { arch: probe.arch })} />
                  ) : probe.known ? (
                    <p className="muted small-note">{tr("servers:newServer.matchesWhatThisComputersSsh", { host })}</p>
                  ) : (
                    <p className="muted small-note"><Trans t={tr} k="servers:newServer.firstTimeFingerprint" vars={{ host, command: FINGERPRINT_COMMAND }} components={{ code: <code /> }} /></p>
                  )}
                </div>
              )}
            </div>
            {probe?.x86 && (
              <label className="field" data-testid="new-server-port">
                <span>{tr("servers:newServer.port")}<Info text={tr("servers:newServer.thePortPlayersConnectTo")} /></span>
                <input className="search narrow" inputMode="numeric" value={port} onChange={(e) => setPort(e.target.value.replace(/\D/g, "").slice(0, 5))} aria-label={tr("servers:newServer.port")} />
                <small>
                  {probe.used.length
                    ? tr("servers:newServer.usedOnThisMachine", { ports: probe.used.map((u) => tr(u.hltv ? "servers:newServer.portUsedByHltv" : "servers:newServer.portUsedBy", { port: u.port, server: u.by })).join(", ") })
                    : tr("servers:newServer.nothingElseOfYoursRuns")}
                  {portBad && port ? tr("servers:newServer.pickAFreePortFrom") : ""}
                </small>
              </label>
            )}
          </>
        )}
        <label className="field">
          <span>{tr("servers:newServer.name")}</span>
          <input ref={nameBox} className="search" autoFocus placeholder={tr("servers:newServer.likeFridayNightFrags")} value={name} onChange={(e) => setName(capName(e.target.value))} />
          <NameLeft name={name} />
          <small>{tr("servers:newServer.shownInTheServerBrowser")}</small>
        </label>
        <div className="field">
          <span>{tr("servers:newServer.game")}</span>
          <div className="seg" role="group" aria-label={tr("servers:newServer.game")}>
            {(["cstrike", "czero"] as const).map((g) => (
              <button key={g} type="button" aria-pressed={game === g} onClick={() => { setGame(g); setTemplate(games.includes(g) ? "local" : "fresh"); }}>{GAME()[g]}</button>
            ))}
          </div>
        </div>
        <div className="field">
          <span>{tr("servers:newServer.setItUpLike")}<Info text={tr("servers:newServer.whatTheNewServerStarts")} /></span>
          <div className="methods">
            {templates.map((t) => (
              <button key={t.id} type="button" className="method" role="radio" aria-checked={template === t.id} onClick={() => setTemplate(t.id)}>
                <span className="method-name">{t.name}</span>
                <span className="method-blurb">{t.note}</span>
              </button>
            ))}
          </div>
        </div>
        <div className="field">
          <span>{tr("servers:tabs.whoCanJoin")}<Info text={WHO_CAN_JOIN()} /></span>
          <div className="seg" role="group" aria-label={tr("servers:tabs.whoCanJoin")}>
            {/* (a server on a VPS isn't on your network) */}
            {VISIBILITY().filter((v) => v.id !== "lan" || where !== "vps").map((v) => (
              <button key={v.id} type="button" aria-pressed={vis === v.id} onClick={() => setVis(v.id)}>{v.name}</button>
            ))}
          </div>
          <small>
            {tr("servers:newServer.youCanChangeItLater", { note: VISIBILITY().find((v) => v.id === vis)?.note })}
            {where === "here" && vis !== "lan" && tr("servers:newServer.friendsOutsideYourHomeNetwork")}
          </small>
        </div>
        <label className="field">
          <span>{tr("servers:newServer.joinPassword")}<Info text={tr("servers:newServer.playersTypeThisToGet")} /></span>
          <input className="search" maxLength={24} placeholder={tr("servers:newServer.none")} value={password} onChange={(e) => setPassword(e.target.value.replace(/[^A-Za-z0-9_-]/g, ""))} spellCheck={false} autoComplete="off" />
        </label>
        <p className="muted">
          {where === "vps"
            ? tr("servers:newServer.connectsToTheMachineInstalls")
            : tr("servers:newServer.downloadsValvesFreeServerWith", { runsWhileNote: RUNS_WHILE() })}
        </p>
        {makeErr && <ErrorWithFix error={makeErr} />}
        <div className="row new-server-actions">
          <BusyButton className="btn primary" busy={sending} disabled={!!why} label={tr("servers:newServer.makeTheServer")} busyLabel={tr("servers:newServer.makingTheServer")} onClick={create} />
          <button className="btn" type="button" onClick={close}>{tr("servers:newServer.cancel")}</button>
          {why && <span className="muted small-note">{why}</span>}
        </div>
      </div>
    </Sheet>
  );
}

/** Add one you already run: where it runs first (a Linux machine, or a folder on this computer). */
function AddExisting({ onClose, onDone }: { onClose: () => void; onDone: () => void }) {
  const ask = useConfirm();
  const [where, setWhere] = useState<"vps" | "here">("vps");
  // what's typed in isn't thrown away by a stray click or Escape; nothing is closed mid-way
  const state = useRef({ filled: false, busy: false });
  const close = async () => {
    if (state.current.busy) return;
    if (!state.current.filled || (await ask(tr("servers:importServer.closeWithoutAddingTheServer"), { ok: tr("servers:importServer.closeWithoutAddingIt"), danger: true }))) onClose();
  };
  const report = (filled: boolean, busy: boolean) => { state.current = { filled, busy }; };
  return (
    <Sheet label={tr("servers:importServer.addAServerYouAlready")} onClose={close} className="sheet new-server">
      <div className="sheet-body">
        <h2>{tr("servers:importServer.addAServerYouAlready")}</h2>
        <div className="field">
          <span>{tr("servers:addExisting.whereItRuns")}</span>
          <div className="seg" role="group" aria-label={tr("servers:addExisting.whereItRuns")}>
            <button type="button" aria-pressed={where === "vps"} onClick={() => setWhere("vps")}>{tr("servers:addExisting.onALinuxMachine")}</button>
            <button type="button" aria-pressed={where === "here"} onClick={() => setWhere("here")}>{tr("servers:addExisting.inAFolderHere")}</button>
          </div>
        </div>
        {where === "vps" ? <AdoptServers report={report} onClose={onClose} onDone={onDone} /> : <ImportServer report={report} onClose={onClose} onDone={onDone} />}
      </div>
    </Sheet>
  );
}

function ImportServer({ report, onClose, onDone }: { report: (filled: boolean, busy: boolean) => void; onClose: () => void; onDone: () => void }) {
  const toast = useToast();
  const [dir, setDir] = useState("");
  const { run, busy } = useActions();
  const going = busy("server:import");
  useEffect(() => report(!!dir.trim(), going), [dir, going, report]);
  const pick = async () => {
    const r = await post("/api/servers/pick-folder");
    if (r.dir) setDir(r.dir);
    else if (r.error) toast(serverText({ ...r }), true);
  };
  const go = () => run("server:import", async () => {
    const r = await post("/api/servers/import", { dir });
    if (r.error) return toast(serverText({ ...r }), true);
    toast(r.admins ? tr("servers:importServer.addedMoved", { count: r.admins }) : tr("servers:importServer.added"));
    onDone();
  }, tr("servers:importServer.addingTheServer"));
  return (
    <>
      <p className="muted measure">{tr("servers:importServer.pickTheFolderWithHlds")}</p>
      <ul className="bring">
        <li>{tr("servers:importServer.theServersNameAndPassword")}</li>
        <li>{tr("servers:importServer.adminsAndVipsListedBy")}</li>
        <li>{tr("servers:importServer.bansMapsAndYourPlugins")}</li>
      </ul>
      <div className="row">
        <input className="search grow" placeholder={tr("servers:importServer.serverFolder")} value={dir} onChange={(e) => setDir(e.target.value)} spellCheck={false} />
        <button className="btn" onClick={pick}>{tr("servers:importServer.browse")}</button>
      </div>
      <p className="muted">{tr("servers:importServer.onAMacTheFolder")}</p>
      <div className="row">
        <BusyButton className="btn primary" busy={going} disabled={!dir.trim()} label={tr("servers:importServer.addServer")} busyLabel={tr("servers:addLoner.adding")} onClick={go} />
        <button className="btn" onClick={onClose}>{tr("servers:importServer.cancel")}</button>
      </div>
    </>
  );
}

type FoundServer = {
  id: string; name: string; game: string; port: number | null; running: boolean; visibility: string;
  bytes: number; files: number; outdated: boolean | null; hltv: boolean; voice: boolean; ai: boolean; website: boolean;
  status: "ok" | "added" | "taken" | "unsupported"; why: string;
};

/** Servers that already run on a Linux machine, made by Loner-Strike on another computer (or before a
 * reinstall): found there, then added here as they are (adopt.rs). */
function AdoptServers({ report, onClose, onDone }: { report: (filled: boolean, busy: boolean) => void; onClose: () => void; onDone: () => void }) {
  const toast = useToast();
  const [host, setHost] = useState("");
  const [user, setUser] = useState("");
  const [key, setKey] = useState("");
  const [probe, setProbe] = useState<{ fingerprint: string; known: boolean; arch: string; x86: boolean } | null>(null);
  const [found, setFound] = useState<FoundServer[] | null>(null);
  const [picked, setPicked] = useState<string[]>([]);
  const [err, setErr] = useState("");
  const [adding, setAdding] = useState(false);
  // what was found, brought into view (it's under the machine's fields)
  const foundRef = useRef<HTMLElement>(null);
  useEffect(() => {
    if (found) foundRef.current?.scrollIntoView({ block: "start", behavior: "smooth" });
  }, [found]);
  type Machine = { host: string; user: string; key: string; ssh_port: number; servers: { name: string; port: number }[] };
  const [machines, setMachines] = useState<Machine[]>([]);
  useEffect(() => {
    getJson<{ machines?: Machine[] }>("/api/servers/machines").then((r) => setMachines(r.machines ?? [])).catch(() => setMachines([]));
  }, []);
  const { run, busy } = useActions();
  const checking = busy("adopt:check");
  const looking = busy("adopt:scan");
  const starting = busy("adopt:add");
  useEffect(() => report(!!(host || key), adding || starting), [host, key, adding, starting, report]);
  const changed = () => { setProbe(null); setFound(null); setPicked([]); setErr(""); };
  const cleanHost = (h: string) => h.trim().replace(/^[\s,;/]+|[\s,;/]+$/g, "");
  const useMachine = (i: string) => {
    const m = machines[Number(i)];
    if (!m) return;
    setHost(m.host); setUser(m.user); setKey(m.key); changed();
  };
  const pickKey = async () => {
    const r = await post("/api/servers/pick-key");
    if (r.error) return toast(serverText({ ...r }), true);
    if (r.path) { setKey(String(r.path)); changed(); }
  };
  const machine = () => ({ host, user, key, host_key: probe?.fingerprint ?? "" });
  const check = () => run("adopt:check", async () => {
    changed();
    type Probe = { error?: string; fingerprint?: string; known?: boolean; arch?: string; x86?: boolean };
    const r = await postJson<Probe>("/api/servers/remote/probe", { name: "", game: "cstrike", host, user, key }).catch((): Probe => ({ error: tr("servers:post.couldntReachTheApp") }));
    if (r.error || !r.fingerprint) return setErr(r.error ? serverText(r) : tr("servers:newServer.couldntCheckTheServer"));
    setProbe({ fingerprint: r.fingerprint, known: !!r.known, arch: r.arch ?? "", x86: !!r.x86 });
  }, tr("servers:newServer.connectingTo", { host }));
  const scan = () => run("adopt:scan", async () => {
    setErr(""); setFound(null);
    type Scan = { error?: string; servers?: FoundServer[] };
    const r = await postJson<Scan>("/api/servers/remote/scan", machine()).catch((): Scan => ({ error: tr("servers:post.couldntReachTheApp") }));
    if (r.error || !r.servers) return setErr(r.error ? serverText(r) : tr("servers:adoptServers.couldntLook"));
    setFound(r.servers);
    setPicked(r.servers.filter((f) => f.status === "ok").map((f) => f.id));
  }, tr("servers:adoptServers.looking", { host }));
  const add = () => run("adopt:add", async () => {
    setErr("");
    const r = await post("/api/servers/remote/adopt", { ...machine(), ids: picked });
    if (r.error) return setErr(serverText(r));
    setAdding(true);
  }, tr("servers:adoptServers.adding"));
  const offered = (found ?? []).filter((f) => f.status === "ok");
  const chosen = offered.filter((f) => picked.includes(f.id));
  const total = chosen.reduce((n, f) => n + f.bytes, 0);
  if (adding) {
    return (
      <div className="stack-tight" data-testid="adopt-progress">
        <JobProgress
          title={tr("servers:adoptServers.copyingTitle", { count: chosen.length, host })}
          onEnd={(ok) => {
            if (!ok) return;
            toast(tr("servers:adoptServers.added", { count: chosen.length }));
            onDone();
          }}
          onClose={onClose}
        />
      </div>
    );
  }
  return (
    <>
      <p className="muted measure">{tr("servers:adoptServers.intro")}</p>
      {machines.length > 0 && (
        <label className="field">
          <span>{tr("servers:newServer.useAMachineYouAlready")}</span>
          <select value="" onChange={(e) => useMachine(e.target.value)} aria-label={tr("servers:newServer.useAMachineYouAlready")}>
            <option value="">{tr("servers:newServer.pickOneOrTypeA")}</option>
            {machines.map((m, i) => <option key={`${m.host}-${i}`} value={i}>{m.host} ({m.servers.map((x) => x.name).join(", ")})</option>)}
          </select>
        </label>
      )}
      <label className="field">
        <span>{tr("servers:newServer.address")}<Info text={tr("servers:newServer.theMachinesPublicIpAddress")} /></span>
        <input className="search" autoFocus placeholder={tr("servers:newServer.like1462352010")} value={host} onChange={(e) => { setHost(cleanHost(e.target.value)); changed(); }} spellCheck={false} />
      </label>
      <label className="field">
        <span>{tr("servers:newServer.user")}<Info text={tr("servers:adoptServers.userInfo")} /></span>
        <input className="search" placeholder={tr("servers:newServer.ubuntuOrRoot")} value={user} onChange={(e) => { setUser(e.target.value.trim()); changed(); }} spellCheck={false} />
      </label>
      <div className="field">
        <span>{tr("servers:newServer.sshKey")}<Info text={tr("servers:newServer.thePrivateKeyYouLog")} /></span>
        <div className="row">
          <input className="search grow" placeholder={tr("servers:newServer.pickYourKeyFile")} value={key} onChange={(e) => { setKey(e.target.value); changed(); }} spellCheck={false} />
          <button className="btn" type="button" onClick={pickKey}>{tr("servers:newServer.browse")}</button>
        </div>
      </div>
      <div className="field">
        <span>{tr("servers:newServer.machinesIdentity")}<Info text={tr("servers:newServer.everySshServerHasA")} /></span>
        {!probe ? (
          <div className="row">
            <BusyButton className="btn" busy={checking} disabled={!host || !key || !user} label={tr("servers:newServer.checkTheMachine")} busyLabel={tr("servers:newServer.connecting")} onClick={check} />
            {(!host || !key || !user) && <span className="muted small-note">{tr("servers:newServer.fillInTheAddressUser")}</span>}
          </div>
        ) : (
          <div className="probe">
            <code>{probe.fingerprint}</code>
            {!probe.x86 ? (
              <ErrorWithFix error={tr("servers:busy.wrongArch", { arch: probe.arch })} />
            ) : probe.known ? (
              <p className="muted small-note">{tr("servers:newServer.matchesWhatThisComputersSsh", { host })}</p>
            ) : (
              <p className="muted small-note"><Trans t={tr} k="servers:newServer.firstTimeFingerprint" vars={{ host, command: FINGERPRINT_COMMAND }} components={{ code: <code /> }} /></p>
            )}
          </div>
        )}
      </div>
      {probe?.x86 && !found && (
        <div className="row">
          <BusyButton className="btn primary" busy={looking} label={tr("servers:adoptServers.lookForServers")} busyLabel={tr("servers:adoptServers.lookingShort")} onClick={scan} />
          <span className="muted small-note">{tr("servers:adoptServers.lookReadsOnly")}</span>
        </div>
      )}
      {err && <ErrorWithFix error={err} />}
      {found && (
        <section ref={foundRef} className="stack-tight" data-testid="adopt-found" aria-labelledby="adopt-found-h">
          <h3 id="adopt-found-h">{found.length ? tr("servers:adoptServers.foundOn", { count: found.length, host }) : tr("servers:adoptServers.noneOn", { host })}</h3>
          {!found.length && <p className="muted measure">{tr("servers:adoptServers.noneWhy")}</p>}
          {found.map((f) => (
            <label key={f.id} className={`adopt-row${f.status === "ok" ? "" : " muted"}`}>
              <input type="checkbox" disabled={f.status !== "ok"} checked={picked.includes(f.id)} onChange={(e) => setPicked((p) => (e.target.checked ? [...p, f.id] : p.filter((x) => x !== f.id)))} />
              <span className="grow">
                <b>{f.name}</b>{" "}
                <span className="muted">{tr("servers:adoptServers.facts", { game: GAME()[f.game as "cstrike" | "czero"] ?? f.game, port: f.port ?? "?", state: f.running ? tr("servers:adoptServers.running") : tr("servers:adoptServers.stopped"), who: VISIBILITY().find((v) => v.id === f.visibility)?.name ?? f.visibility, size: sizeText(f.bytes) })}</span>
                {f.status === "ok" && f.outdated && <small className="block">{tr("servers:adoptServers.olderVersion")}</small>}
                {f.status !== "ok" && <small className="block">{f.why}</small>}
              </span>
            </label>
          ))}
          {offered.length > 0 && (
            <div className="panel stack-tight" data-testid="adopt-what">
              <h4>{tr("servers:adoptServers.whatHappens")}</h4>
              <ul className="bring">
                <li>{tr("servers:adoptServers.willList")}</li>
                <li>{tr("servers:adoptServers.willCopy", { size: sizeText(total) })}</li>
                <li>{tr("servers:adoptServers.keepsRunning")}</li>
                {chosen.some((f) => f.outdated) && <li>{tr("servers:adoptServers.thenUpdate")}</li>}
              </ul>
              <h4>{tr("servers:adoptServers.wontHappen")}</h4>
              <ul className="bring">
                <li>{tr("servers:adoptServers.noNewServers")}</li>
                <li>{tr(chosen.some((f) => f.outdated) ? "servers:adoptServers.noMachineChangesOlder" : "servers:adoptServers.noMachineChanges")}</li>
                {chosen.some((f) => f.website) && <li>{tr("servers:adoptServers.websiteStays")}</li>}
                {chosen.some((f) => f.ai) && <li>{tr("servers:adoptServers.aiStays")}</li>}
              </ul>
              <p className="small-note">{tr("servers:adoptServers.otherComputer")}</p>
            </div>
          )}
          <div className="row new-server-actions">
            <BusyButton className="btn primary" busy={starting} disabled={!chosen.length} label={tr("servers:adoptServers.addThem", { count: chosen.length })} busyLabel={tr("servers:adoptServers.adding")} onClick={add} />
            <button className="btn" type="button" onClick={onClose}>{tr("servers:importServer.cancel")}</button>
            <BusyButton className="btn" busy={looking} label={tr("servers:adoptServers.lookAgain")} busyLabel={tr("servers:adoptServers.lookingShort")} onClick={scan} />
          </div>
        </section>
      )}
    </>
  );
}

const HOSTS = () => ([
  {
    name: tr("servers:hosts.thisComputer"),
    cost: tr("servers:hosts.free"),
    body: tr("servers:hosts.makeAServerHereFriends"),
    you: tr("servers:hosts.nothingExtra"),
  },
  {
    name: tr("servers:hosts.aSparePcAtHome"),
    cost: tr("servers:hosts.free"),
    body: tr("servers:hosts.anOldWindowsPcOr"),
    you: tr("servers:hosts.leaveItOnAndOpen"),
  },
  {
    name: tr("servers:hosts.freeCloudServers"),
    cost: tr("servers:hosts.free"),
    body: tr("servers:hosts.oracleCloudsAlwaysFreeTier"),
    you: tr("servers:hosts.signUpACardIs"),
  },
  {
    name: tr("servers:hosts.rentedServer"),
    cost: tr("servers:hosts.monthly"),
    body: tr("servers:hosts.hetznerDigitaloceanVultrAndOvh"),
    you: tr("servers:hosts.buyAnUbuntuPlanOpen"),
  },
]);

/** Where to run a server, and how big; folded away until opened. */
/** Running a server well: the practical things that keep it safe, reachable and smooth. */
const GOOD_PRACTICE = (): { title: string; points: string[] }[] => ([
  {
    title: tr("servers:goodPractice.keepItSafe"),
    points: [
      tr("servers:goodPractice.updateLonerStrikeWhenIt"),
      tr("servers:goodPractice.neverGiveOutTheConsole"),
      tr("servers:goodPractice.useAJoinPasswordFor"),
      tr("servers:goodPractice.onlyInstallModsMapsAnd"),
    ],
  },
  {
    title: tr("servers:goodPractice.letTheRightPeopleIn"),
    points: [
      tr("servers:goodPractice.thisNetworkOnlyYourWi"),
      tr("servers:goodPractice.friendsOutsideYourNetworkNeed"),
      tr("servers:goodPractice.onWindowsAllowLonerStrike"),
    ],
  },
  {
    title: tr("servers:goodPractice.shareTheWorkSharedControl"),
    points: [
      tr("servers:goodPractice.inviteOnlyPeopleYouTrust"),
      tr("servers:goodPractice.makeSomeoneAnAdminWhen"),
      tr("servers:goodPractice.lookAtWhatPeopleChanged"),
      tr("servers:goodPractice.friendsReachYourAppOn"),
    ],
  },
  {
    title: tr("servers:goodPractice.keepItRunningSmoothly"),
    points: [
      tr("servers:goodPractice.backUpAServerBefore"),
      tr("servers:goodPractice.botsCostCpuOnA"),
      tr("servers:goodPractice.aDailyRestartKeepsA"),
      tr("servers:goodPractice.dontGiveEveryoneAdminA"),
    ],
  },
]);

function GoodPractice() {
  return (
    <details className="where-to-host">
      <summary><h2>{tr("servers:goodPractice.runningAServerWell")}</h2><span className="muted">{tr("servers:goodPractice.keepingItSafeLettingThe")}</span><DocsLink to="running-a-server" what={tr("servers:goodPractice.runningAServer")} /></summary>
      <section className="stack-tight">
        <div className="host-grid">
          {GOOD_PRACTICE().map((g) => (
            <div key={g.title} className="panel host">
              <h3>{g.title}</h3>
              <ul className="plain-list good-practice">
                {g.points.map((p) => <li key={p}>{p}</li>)}
              </ul>
            </div>
          ))}
        </div>
      </section>
    </details>
  );
}

function WhereToHost() {
  return (
    <details className="where-to-host">
      <summary><h2>{tr("servers:whereToHost.whereToHost")}</h2><span className="muted">{tr("servers:whereToHost.freeAndPaidPlacesAnd")}</span><DocsLink to="vps-size" what={tr("servers:whereToHost.whereToHost2")} /></summary>
      <section className="stack-tight">
      <div className="host-grid">
        {HOSTS().map((h) => (
          <div key={h.name} className="panel host">
            <div className="row between">
              <h3>{h.name}</h3>
              <span className="tag">{h.cost}</span>
            </div>
            <p>{h.body}</p>
            <p className="muted"><b>{tr("servers:whereToHost.whatYouDo")}</b> {h.you}</p>
          </div>
        ))}
      </div>
      <div className="panel">
        <h3>{tr("servers:whereToHost.howBigAServerYou")}</h3>
        <SizingTable />
        <p className="muted measure">
          {tr("servers:whereToHost.theGameUsesOneCore")}
        </p>
        <p className="muted measure">
          {tr("servers:whereToHost.portsUdpServersOnThis")}
        </p>
      </div>
      </section>
    </details>
  );
}
