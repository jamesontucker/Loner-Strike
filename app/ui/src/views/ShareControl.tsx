import { useEffect, useState } from "react";
import { copyText, getJson, getJsonAt, postJson, useActions } from "../api";
import { queryClient, reloadServers } from "../queries";
import type { ServerInfo, ServerList } from "../types";
import { BusyButton, Info, OptionsInfo, Sheet, Switch, useConfirm, useToast } from "../ui";
import { openTab } from "./goto";
import { describeRoles, previewInvite } from "./communityRoles"; // P5: community roles
import { DocsLink } from "./DocsLink"; // P5
import { tr, Trans, serverText, fmtDate } from "../i18n";

/**
 * Shared control (control/ in the app): friends with Loner-Strike help run a server from
 * their own app, as an Admin or a Moderator. The owner's side is the Share control tab;
 * the friend's is Add a shared server.
 */

type Role = "admin" | "moderator";
type Member = { id: string; name: string; role: Role; steam: string; added: string; seen: number | null; invited_by: string; via_app?: boolean };
type Activity = { id?: string; at: number; who: string; member: string; role: Role; path: string; body: Record<string, unknown> | null; can_undo?: boolean; undone?: boolean };
type OpenInvite = { id: string; role: Role; steam: string; expires: number; by: string; via_app?: boolean };
/** mode "server": a Linux server whose shared control runs on the server itself (helpers reach it at url) */
type Control = {
  members?: Member[]; invites?: OpenInvite[]; addresses?: string[]; port?: number; listening?: number | null; activity?: Activity[]; error?: string;
  mode?: "server"; url?: string | null; domain?: string; tunnel?: boolean; reachable?: boolean; reach_error?: string | null;
};
type Reply = { ok?: boolean; error?: string; invite?: string; id?: string; name?: string | null; role?: Role; address?: string; port?: number; need_restart_game?: boolean; left_bans?: boolean };

const post = (path: string, body: unknown = {}) => postJson<Reply>(path, body).catch((): Reply => ({ error: tr("sharing:post.couldntReachTheApp") }));

export const ROLE_NAME = (): Record<Role, string> => ({ admin: tr("sharing:roleName.admin"), moderator: tr("sharing:roleName.moderator") });
const ROLE_NOTE = (): Record<Role, string> => ({
  admin: tr("sharing:roleNote.settingsModesRulesAndBots"),
  moderator: tr("sharing:roleNote.kickBanUpTo7"),
});
/** What each role does, as a short list (the role banner on a shared server's page). */
export const ROLE_CAN = (): Record<Role, string[]> => ({
  admin: [
    tr("sharing:roleCan.changeTheSettingsModesRules"),
    tr("sharing:roleCan.addMapsAndSoundsAnd"),
    tr("sharing:roleCan.startStopAndRestartThe"),
    tr("sharing:roleCan.kickBanAndMutePlayers"),
    tr("sharing:roleCan.inviteModerators"),
  ],
  moderator: [
    tr("sharing:roleCan.kickPlayersAndBanOr"),
    tr("sharing:roleCan.readReportsTheChatLog"),
    tr("sharing:roleCan.changeOrRestartTheMap"),
    tr("sharing:roleCan.seeTheConsoleAndSend"),
  ],
});
const OWNER_ONLY = () => (tr("sharing:ownerOnly.passwordsAndWebhooksTheMachine"));

/** A change's name in the log, for Undo: its own id (older entries: who and when) */
const keyOf = (a: Activity) => a.id ?? `${a.member}:${a.at}`;

/** "20261107-142233" -> "7 Nov 2026" */
function made(stamp: string) {
  const m = /^(\d{4})(\d{2})(\d{2})/.exec(stamp ?? "");
  return m ? fmtDate(new Date(Number(m[1]), Number(m[2]) - 1, Number(m[3])), { day: "numeric", month: "short", year: "numeric" }) : "";
}

/** "in 23 hours", "in 40 minutes" */
function until(unix: number) {
  const s = unix - Date.now() / 1000;
  if (s <= 0) return tr("sharing:untilNow");
  return s < 3600 ? tr("sharing:inMinutes", { count: Math.max(1, Math.round(s / 60)) }) : tr("sharing:inHours", { count: Math.round(s / 3600) });
}

/** A new invite: hidden like a password until the eye shows it; Copy copies it either way. */
export function InviteBox({ invite, note }: { invite: string; note: string }) {
  const toast = useToast();
  const [shown, setShown] = useState(false);
  const copy = async () => toast((await copyText(invite)) ? tr("sharing:inviteBox.inviteCopied") : tr("sharing:inviteBox.couldntCopyItShowIt"), false);
  return (
    <div className="invite-box">
      <div className="reveal">
        <code className="mono invite-code" aria-label={shown ? tr("sharing:inviteBox.invite") : tr("sharing:inviteBox.inviteHidden")}>{shown ? invite : `LS1.${"•".repeat(24)}`}</code>
        <button type="button" className="btn small" aria-pressed={shown} aria-label={shown ? tr("sharing:inviteBox.hideTheInvite") : tr("sharing:inviteBox.showTheInvite")} title={shown ? tr("sharing:inviteBox.hide") : tr("sharing:inviteBox.show")} onClick={() => setShown((v) => !v)}>
          <svg width="18" height="14" viewBox="0 0 18 14" aria-hidden="true">
            <path d="M1 7c2-3.6 4.8-5.5 8-5.5S15 3.4 17 7c-2 3.6-4.8 5.5-8 5.5S3 10.6 1 7z" />
            <circle cx="9" cy="7" r="2.4" />
            {shown && <path d="M2.5 1.5l13 11" />}
          </svg>
        </button>
      </div>
      <div className="row">
        <button className="btn primary" onClick={copy}>{tr("sharing:inviteBox.copyInvite")}</button>
        <span className="muted small-note">{note}</span>
      </div>
    </div>
  );
}

/** "3 minutes ago", "yesterday", "12 Nov" */
export function ago(unix: number | null | undefined) {
  if (!unix) return tr("sharing:ago.never");
  const s = Date.now() / 1000 - unix;
  if (s < 90) return tr("sharing:ago.justNow");
  if (s < 3600) return tr("sharing:timeAgo.minutes", { count: Math.round(s / 60) });
  if (s < 86400) return tr("sharing:timeAgo.hours", { count: Math.round(s / 3600) });
  if (s < 172800) return tr("sharing:ago.yesterday");
  return fmtDate(unix * 1000, { day: "numeric", month: "short" });
}

const CMD_WORDS = (): Record<string, string> => ({
  gm_map: tr("sharing:cmdWords.changedTheMapTo"), gm_mode: tr("sharing:cmdWords.switchedTheModeTo"), gm_restartmap: tr("sharing:cmdWords.restartedTheMap"), gm_announce: tr("sharing:cmdWords.saidToEveryone"), gm_set: tr("sharing:cmdWords.set"),
  gm_bots: tr("sharing:cmdWords.changedTheBots"), gm_addon: tr("sharing:cmdWords.turnedAnAddOn"), gm_preset: tr("sharing:cmdWords.loadedThePreset"), gm_pause: tr("sharing:cmdWords.pausedOrUnpausedTheGame"), gm_team: tr("sharing:cmdWords.changedTeams"),
  gm_votemode: tr("sharing:cmdWords.startedAModeVote"), gm_player: tr("sharing:cmdWords.playerAction"), gm_do: tr("sharing:cmdWords.did"), gm_match: tr("sharing:cmdWords.match"), gm_nav: tr("sharing:cmdWords.botNavigation"),
});

/** What a change in the activity log was, in words. */
function describe(a: Activity) {
  const b = (a.body ?? {}) as Record<string, unknown>;
  const p = a.path;
  const args = Array.isArray(b.args) ? (b.args as unknown[]).map(String).join(" ") : "";
  if (p === "/api/cmd") {
    const cmd = String(b.cmd ?? "");
    return `${CMD_WORDS()[cmd] ?? tr("sharing:describe.sent", { cmd })}${args ? ` ${args}` : ""}`.trim();
  }
  if (/^\/api\/servers\/[^/]+$/.test(p)) return tr("sharing:describe.changedTheServersSettings", { settings: Object.keys(b).join(", ") || tr("sharing:describe.nothing") });
  const action = p.match(/^\/api\/servers\/[^/]+\/(start|stop|restart)$/)?.[1];
  if (action) return { start: tr("sharing:describe.startedTheServer"), stop: tr("sharing:describe.stoppedTheServer"), restart: tr("sharing:describe.restartedTheServer") }[action]!;
  if (p === "/api/admins/ban") {
    const minutes = Number(b.minutes);
    if (b.id == null) return minutes > 0 ? tr("sharing:describe.bannedAPlayerFor", { count: minutes }) : tr("sharing:describe.bannedAPlayerForGood");
    return minutes > 0 ? tr("sharing:describe.bannedFor", { who: String(b.id), count: minutes }) : tr("sharing:describe.bannedForGood", { who: String(b.id) });
  }
  if (p === "/api/admins/unban") return b.id == null ? tr("sharing:describe.liftedABan") : tr("sharing:describe.liftedTheBanOn", { player: String(b.id) });
  if (p === "/api/admins/kick") return tr("sharing:describe.kickedAPlayer");
  if (p === "/api/community/gag") return b.name == null ? tr("sharing:describe.mutedAPlayer") : tr("sharing:describe.muted", { who: String(b.name) });
  if (p === "/api/community/ungag") return tr("sharing:describe.unmutedAPlayer");
  if (p === "/api/gb/install") return tr("sharing:describe.installedADownloadFromGamebanana");
  if (p === "/api/gb/uninstall") return tr("sharing:describe.removedAGamebananaDownload");
  if (p.startsWith("/api/extras")) return tr("sharing:describe.changedTheRotationScheduleOr");
  if (p === "/api/welcome") return tr("sharing:describe.changedTheWelcomePage");
  if (p.startsWith("/api/sounds")) return tr("sharing:describe.changedTheSounds");
  if (p.startsWith("/api/servercontent")) return tr("sharing:describe.changedTheSkinsAndModels");
  if (p === "/api/app/mode-settings") {
    if (b.cvar == null) return tr("sharing:describe.changedAModeSetting");
    const vars = { cvar: String(b.cvar), value: String(b.value ?? ""), mode: String(b.mode ?? "") };
    return tr(b.mode == null ? "sharing:describe.setTo" : "sharing:describe.setFor", vars);
  }
  if (p === "/api/community/reports") return tr("sharing:describe.markedAReportHandledOr");
  if (p.startsWith("/api/community")) return tr("sharing:describe.changedStatsAndModeration");
  if (p === "/api/mapflag") return tr("sharing:describe.changedAMapsFavoriteOr");
  const roles = describeRoles(p, b); // P5
  if (roles) return roles;
  if (p === "/api/control/redeem") return tr("sharing:describe.acceptedAnInvite");
  if (p === "/api/control/invite") return tr("sharing:describe.madeAnInviteForA");
  if (/^\/api\/servers\/[^/]+\/console\/send$/.test(p)) return tr("sharing:describe.typedInTheConsole", { command: String(b.command ?? "").slice(0, 80) });
  if (p === "/api/chatwords") return tr("sharing:describe.changedTheChatCommands");
  if (p === "/api/modevote") return tr("sharing:describe.changedTheModesInThe");
  if (p.startsWith("/api/scrim")) return tr("sharing:describe.changedA5v5Match");
  // (one with no words for it yet: not its raw API path)
  return tr("sharing:describe.madeAChange");
}

/** Asked when an invite has no SteamID */
const NO_STEAM = () => (tr("sharing:noSteam.inviteWithoutTheirSteamidWithout"));

/** The Cloudflare route a tunnel needs for shared control (also shown in Website, downloads & Discord):
 * each value with a copy button, and where it goes in the list. */
export function ControlRoute({ domain, port }: { domain: string; port: number }) {
  const toast = useToast();
  const rows: [string, string][] = [
    [tr("sharing:controlRoute.hostname"), domain || tr("sharing:controlRoute.theServersAddress")],
    [tr("sharing:controlRoute.path"), "^/control/"],
    [tr("sharing:controlRoute.serviceUrl"), `http://127.0.0.1:${port}`],
  ];
  return (
    <div className="control-route">
      <p className="muted small-note">{tr("sharing:controlRoute.inCloudflareAddASecond")}</p>
      <dl>
        {rows.map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>
              <code className="mono">{v}</code>
              <button type="button" className="btn small" onClick={() => void copyText(v).then(() => toast(tr("sharing:controlRoute.copied", { what: k })))}>{tr("sharing:controlRoute.copy")}</button>
            </dd>
          </div>
        ))}
      </dl>
      <p className="muted small-note">{tr("sharing:controlRoute.dragAbove", { host: domain || "status" })}</p>
    </div>
  );
}

/** A Linux server's shared control: where helpers' apps reach it, and whether they can. Set up
 * and working, the Cloudflare steps fold away; not reachable, they're open with why. */
function ServerReach({ c }: { c: Control }) {
  if (!c.url) {
    return (
      <div className="stack-tight">
        <p className="muted small-note">{tr("sharing:serverReach.helpersConnectToTheServer")}</p>
        <div className="row">
          <button className="btn" onClick={() => openTab("webstatus")}>{tr("sharing:serverReach.setUpAnAddress")}</button>
        </div>
      </div>
    );
  }
  return (
    <div className="share-reach">
      <p className="muted small-note">
        <Trans t={tr} k="sharing:serverReach.helpersConnectAt" vars={{ url: c.url }} components={{ code: <code className="mono" /> }} />{" "}
        {c.reachable ? <span className="live on inline">{tr("sharing:serverReach.reachable")}</span> : <span className="live inline">{tr("sharing:serverReach.notReachableYet")}</span>}
      </p>
      {!c.reachable && (
        <>
          <p className="err-text small-note">{c.reach_error ? tr("sharing:serverReach.cantReachWhy", { error: c.reach_error }) : tr("sharing:serverReach.cantReach")}</p>
          <div className="row">
            <button className="btn small" onClick={() => openTab("webstatus")}>{tr("sharing:serverReach.openWebsiteDownloadsDiscord")}</button>
          </div>
        </>
      )}
      {c.tunnel && (c.reachable ? (
        <details className="advanced">
          <summary>{tr("sharing:serverReach.theCloudflareRouteItUses")}</summary>
          <ControlRoute domain={c.domain ?? ""} port={c.port ?? 0} />
        </details>
      ) : (
        <ControlRoute domain={c.domain ?? ""} port={c.port ?? 0} />
      ))}
      <p className="muted small-note">{tr("sharing:serverReach.onlyInvitePeopleYouTrust")}</p>
    </div>
  );
}

/** The owner's tab: who helps run this server, inviting someone, and what they changed. */
export function ShareControl({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const [c, setC] = useState<Control | null>(null);
  const [role, setRole] = useState<Role>("moderator");
  const [steam, setSteam] = useState("");
  const [addresses, setAddresses] = useState("");
  const [invite, setInvite] = useState("");
  // the new invite's id: cancelling that one (not another) clears it
  const [inviteId, setInviteId] = useState("");
  const [suggest, setSuggest] = useState<string[]>([]);
  // a notification when a helper starts, stops or restarts it, or adds or removes a download
  const [helperNotes, setHelperNotesState] = useState(server.notify_helpers !== false);
  const setHelperNotes = (v: boolean) => run(`${server.id}:notify`, async () => {
    setHelperNotesState(v);
    const r = await post(`/api/servers/${server.id}`, { notify_helpers: v });
    if (r.error) {
      toast(serverText({ ...r }), true);
      // it may have been saved before the error: the switch shows what's saved
      await reloadServers();
      const now = queryClient.getQueryData<ServerList>(["servers"])?.servers.find((x) => x.id === server.id);
      return setHelperNotesState(now ? now.notify_helpers !== false : !v);
    }
    void reloadServers();
  });
  const { run, busy } = useActions();
  const load = () =>
    getJsonAt<Control>(`/api/control/server/${server.id}`, null)
      .then((r) => {
        setC(r);
        if (r.addresses?.length) setAddresses((a) => a || r.addresses!.join(", "));
      })
      .catch(() => setC({ error: tr("sharing:post.couldntReachTheApp") }));
  useEffect(() => {
    load();
    // addresses this computer has that friends might reach: its network, virtual LANs
    Promise.all([getJson<{ ip?: string | null }>("/api/app/lan").catch(() => ({ ip: null })), getJson<Record<string, string>>("/api/app/vlans").catch(() => ({}))]).then(([lan, vlans]) => {
      const ips = [...Object.values(vlans).map((v) => String(v).split(":")[0]), lan.ip ?? ""].filter(Boolean);
      setSuggest([...new Set(ips)]);
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server.id]);

  const list = addresses.split(/[\s,]+/).map((a) => a.trim()).filter(Boolean);
  // a Linux server: helpers reach the server itself, at its website status address
  const onServer = c?.mode === "server";
  const make = async () => {
    if (!onServer && !list.length) return toast(tr("sharing:shareControl.addAtLeastOneAddress"), true);
    if (!steam.trim() && !(await ask(NO_STEAM(), { ok: tr("sharing:shareControl.inviteWithoutIt") }))) return;
    return run(`${server.id}:invite`, async () => {
    const r = await post(`/api/control/server/${server.id}/invite`, { role, steam: steam.trim(), addresses: list });
    if (r.error) return toast(serverText({ ...r }), true);
    setInvite(r.invite ?? "");
    setInviteId(r.id ?? "");
    setSteam("");
    load();
  }, tr("sharing:shareControl.makingAnInvite"));
  };
  const setMemberRole = async (m: Member, r: Role) => {
    if (r === "admin" && !(await ask(tr("sharing:shareControl.makeAnAdminTheyCan", { name: m.name }), { ok: tr("sharing:shareControl.makeThemAnAdmin") }))) return;
    return run(`member:${m.id}`, async () => {
    const x = await post(`/api/control/member/${m.id}`, { role: r, server: server.id });
    if (x.error) return toast(serverText({ ...x }), true);
    toast((r === "admin" ? tr("sharing:shareControl.isNowAdmin", { name: m.name }) : tr("sharing:shareControl.isNowModerator", { name: m.name })));
    load();
  }, tr("sharing:shareControl.changingSRole", { name: m.name }));
  };
  const remove = async (m: Member) => {
    if (!(await ask(tr("sharing:shareControl.takeAwaySAccessTo", { helper: m.name, server: server.name }), { ok: tr("sharing:shareControl.takeAwayAccess"), danger: true }))) return;
    let removed = false;
    await run(`member:${m.id}`, async () => {
      const x = await post(`/api/control/member/${m.id}/remove`, { server: server.id });
      if (x.error) return toast(serverText({ ...x }), true);
      removed = true;
      toast(x.left_bans ? tr("sharing:shareControl.noLongerHasAccessStopped", { helper: m.name, server: server.name }) : tr("sharing:shareControl.noLongerHasAccess", { name: m.name }));
      load();
    }, tr("sharing:shareControl.takingAwaySAccess", { name: m.name }));
    // they could still join with the password their game kept: a new one shuts them out
    if (!removed || !server.password || !(await ask(tr("sharing:shareControl.changeSJoinPasswordToo", { server: server.name, helper: m.name }), { ok: tr("sharing:shareControl.makeANewPassword") }))) return;
    await run(`member:${m.id}`, async () => {
      const pw = Array.from(crypto.getRandomValues(new Uint8Array(8)), (b) => "abcdefghjkmnpqrstuvwxyz23456789"[b % 31]).join("");
      const r = await post(`/api/servers/${server.id}`, { password: pw });
      if (r.error) return toast(serverText({ ...r }), true);
      // (stays up until closed, with a copy button: it's needed afterwards)
      toast(tr("sharing:shareControl.newJoinPasswordJoinIn", { pw }), false, { label: tr("sharing:shareControl.copy"), run: () => void copyText(pw) });
      void reloadServers();
    }, tr("sharing:shareControl.makingANewPassword"));
  };
  const cancel = async (i: OpenInvite) => {
    if (!(await ask(tr("sharing:shareControl.cancelThisInviteWhoeverHas"), { ok: tr("sharing:shareControl.cancelTheInvite"), danger: true }))) return;
    return run(`invite:${i.id}`, async () => {
    const r = await post(`/api/control/invite/${i.id}/cancel`, { server: server.id });
    if (r.error) return toast(serverText({ ...r }), true);
    toast(tr("sharing:shareControl.inviteCanceled"));
    if (i.id === inviteId) setInvite("");
    load();
  });
  };
  const undo = (a: Activity) => run(`undo:${keyOf(a)}`, async () => {
    const r = await post(`/api/control/server/${server.id}/undo`, { key: keyOf(a) });
    if (r.error) return toast(serverText({ ...r }), true);
    toast(tr("sharing:shareControl.undone"));
    load();
  }, tr("sharing:shareControl.undoing"));
  const openPort = async () => {
    const ok = await ask(
      tr("sharing:shareControl.openTcpPortOnYour", { port: c?.port ?? 27030 }),
      { ok: tr("sharing:shareControl.openThePort"), danger: true },
    );
    if (!ok) return;
    return run("share:upnp", async () => {
    const r = await post("/api/control/open-port");
    if (r.error) return toast(serverText({ ...r }), true);
    setAddresses((a) => (a.split(/[\s,]+/).includes(r.address!) ? a : [r.address, a].filter(Boolean).join(", ")));
    toast(tr("sharing:shareControl.yourRouterForwardsPortTo", { port: r.port, address: r.address }));
    load();
  }, tr("sharing:shareControl.askingYourRouter"));
  };
  const [portText, setPortText] = useState("");
  const [changingPort, setChangingPort] = useState(false);
  const setPort = async () => {
    const p = Number(portText);
    if (!Number.isInteger(p) || p < 1024 || p > 65535 || (p >= 27015 && p <= 27020)) return toast(tr("sharing:shareControl.pickAPortFrom1024"), true);
    if (members.length && !(await ask(tr("sharing:shareControl.moveSharingToPortEveryone", { port: p }), { ok: tr("sharing:shareControl.moveIt"), danger: true }))) return;
    return run("share:port", async () => {
    const r = await post("/api/control/port", { port: p });
    if (r.error) return toast(serverText({ ...r }), true);
    setPortText("");
    setChangingPort(false);
    toast(tr("sharing:shareControl.friendsAppsNowReachThis", { port: p }));
    load();
  });
  };

  const members = c?.members ?? [];
  return (
    <div className="stack">
      <section>
        <div className="section-head"><h2>{tr("sharing:shareControl.sharedControl")}</h2>
          <p>{tr("sharing:shareControl.friendsWhoHaveLonerStrike", { name: server.name, ownerOnlyNote: OWNER_ONLY() })}</p>
        </div>
        {c?.error && <p className="err-text">{serverText(c)}</p>}
        <div className="panel">
          <div className="row between">
            <h3 style={{ margin: 0 }}>
              {tr("sharing:shareControl.peopleWhoCanRunIt")} <DocsLink to="shared-control" what={tr("sharing:shareControl.sharedControl2")} />
            </h3>
            <label className="check-row">
              <Switch on={helperNotes} label={tr("sharing:shareControl.tellMeWhenHelpersStart")} disabled={busy(`${server.id}:notify`)} onChange={setHelperNotes} />
              <span className="small-note">{tr("sharing:shareControl.tellMeWhenHelpersStart")}</span>
            </label>
          </div>
          {!members.length && <p className="muted">{tr("sharing:shareControl.nobodyYetInviteSomeoneBelow")}</p>}
          {members.map((m) => (
            <div key={m.id} className="row between share-person">
              <div>
                <b>{m.name}</b> <span className={`tag role-${m.role}`}>{ROLE_NAME()[m.role]}</span>
                <p className="muted small-note">
                  {[
                    m.steam ?? "",
                    tr("sharing:shareControl.added", { date: made(m.added) }),
                    m.seen ? tr("sharing:shareControl.lastHere", { ago: ago(m.seen) }) : tr("sharing:shareControl.hasntConnectedYet"),
                    m.invited_by && m.invited_by !== "owner" ? tr("sharing:shareControl.invitedByAnAdmin") : "",
                    onServer && m.via_app ? tr("sharing:shareControl.connectsThroughThisComputer") : "",
                  ].filter(Boolean).join(" · ")}
                </p>
              </div>
              <div className="row">
                <select aria-label={tr("sharing:memberRole", { name: m.name })} value={m.role} disabled={busy(`member:${m.id}`)} onChange={(e) => setMemberRole(m, e.target.value as Role)}>
                  <option value="admin">{tr("sharing:shareControl.admin")}</option>
                  <option value="moderator">{tr("sharing:shareControl.moderator")}</option>
                </select>
                <OptionsInfo name={tr("sharing:shareControl.theirRole")} current={m.role} options={(["admin", "moderator"] as Role[]).map((r) => ({ value: r, label: ROLE_NAME()[r], note: ROLE_NOTE()[r] }))} />
                <BusyButton className="btn small danger" busy={busy(`member:${m.id}`)} label={tr("sharing:shareControl.remove")} busyLabel={tr("sharing:shareControl.removing")} onClick={() => remove(m)} />
              </div>
            </div>
          ))}
        </div>
      </section>

      <section className="panel">
        <h3>{tr("sharing:shareControl.inviteSomeone")}</h3>
        <div className="methods two" role="radiogroup" aria-label={tr("sharing:shareControl.theirRole")}>
          {(["admin", "moderator"] as Role[]).map((r) => (
            <button key={r} type="button" className="method" role="radio" aria-checked={role === r} onClick={() => setRole(r)}>
              <span className="method-name">{ROLE_NAME()[r]}</span>
              <span className="method-blurb">{ROLE_NOTE()[r]}</span>
            </button>
          ))}
        </div>
        <div className="row" style={{ marginTop: 12, alignItems: "start" }}>
          <label className="field" style={{ flex: "1 1 240px" }}>
            <span>{tr("sharing:shareControl.theirSteamidRecommended")}<Info text={tr("sharing:shareControl.makesThemAnInGame")} /></span>
            <input className="search" placeholder={tr("sharing:shareControl.steam0112345")} value={steam} onChange={(e) => setSteam(e.target.value.trim())} spellCheck={false} />
          </label>
          {!onServer && <div className="field" style={{ flex: "2 1 320px" }}>
            <label htmlFor="share-addresses">{tr("sharing:shareControl.whereFriendsReachThisComputer")}<Info text={tr("sharing:shareControl.theirLonerStrikeConnectsTo", { port: c?.port ?? 27030 })} /></label>
            <input id="share-addresses" className="search" placeholder={tr("sharing:shareControl.yourInternetAddressOrA")} value={addresses} onChange={(e) => setAddresses(e.target.value)} spellCheck={false} />
            <span className="row">
              <BusyButton className="btn small" busy={busy("share:upnp")} label={tr("sharing:shareControl.openThePortOnMy")} busyLabel={tr("sharing:shareControl.asking")} onClick={openPort} />
              <span className="muted small-note">{tr("sharing:shareControl.port")} {c?.port ?? 27030} {tr("sharing:shareControl.tcp")}{c?.listening || (!members.length && !c?.invites?.length) ? "" : tr("sharing:shareControl.notListeningAnotherProgramMay")}</span>
              {!changingPort && <button type="button" className="btn small" onClick={() => setChangingPort(true)}>{tr("sharing:shareControl.changePort")}</button>}
            </span>
            {changingPort && (
              <span className="row" style={{ alignItems: "center" }}>
                <span className="small-note">{tr("sharing:shareControl.newPort")}</span>
                <input className="search narrow" style={{ width: 110, flex: "none" }} type="number" min={1024} max={65535} placeholder={String(c?.port ?? 27030)} aria-label={tr("sharing:shareControl.sharingPort")} value={portText} onChange={(e) => setPortText(e.target.value)} autoFocus />
                <BusyButton className="btn small" busy={busy("share:port")} disabled={!portText} label={tr("sharing:shareControl.useIt")} busyLabel={tr("sharing:shareControl.moving")} onClick={setPort} />
                <button type="button" className="btn small" onClick={() => { setChangingPort(false); setPortText(""); }}>{tr("sharing:shareControl.cancel")}</button>
              </span>
            )}
            {suggest.length > 0 && (
              <small>
                {tr("sharing:shareControl.onThisComputer")}
                {suggest.map((s, i) => (
                  <span key={s}>
                    {i > 0 && ", "}
                    <button type="button" className="link inline" onClick={() => setAddresses((a) => (a.split(/[\s,]+/).includes(s) ? a : [a, s].filter(Boolean).join(", ")))}>{s}</button>
                  </span>
                ))}
              </small>
            )}
          </div>}
        </div>
        {onServer ? (
          <ServerReach c={c!} />
        ) : (
          <p className="muted small-note">
            {tr("sharing:shareControl.friendsReachThisComputerWhile")}
          </p>
        )}
        <div className="row">
          <BusyButton className="btn primary" busy={busy(`${server.id}:invite`)} disabled={onServer && !c?.url} label={tr("sharing:shareControl.makeAnInvite")} busyLabel={tr("sharing:shareControl.making")} onClick={make} />
        </div>
        {invite && <InviteBox invite={invite} note={tr("sharing:shareControl.sendItToThemHowever")} />}
        {!!c?.invites?.length && (
          <div className="share-invites">
            <b>{tr("sharing:shareControl.invitesNotUsedYet")}</b>
            {c.invites.map((i) => (
              <div key={i.id || i.expires} className="row between share-person">
                <span>
                  <span className={`tag role-${i.role}`}>{ROLE_NAME()[i.role]}</span>
                  <span className="muted small-note"> {i.steam ? `${i.steam} · ` : ""}{tr("sharing:shareControl.madeByRunsOut", { by: i.by, until: until(i.expires) })}</span>
                </span>
                {i.id && <BusyButton className="btn small danger" busy={busy(`invite:${i.id}`)} label={tr("sharing:shareControl.cancel")} busyLabel={tr("sharing:shareControl.canceling")} onClick={() => cancel(i)} />}
              </div>
            ))}
          </div>
        )}
      </section>

      <section className="panel">
        <h3>{tr("sharing:shareControl.whatPeopleChanged")}</h3>
        {!(c?.activity ?? []).length && <p className="muted">{tr("sharing:shareControl.nothingYet")}</p>}
        <div className="share-log">
          {(c?.activity ?? []).map((a) => (
            <div key={keyOf(a)} className="share-log-row">
              <span className="muted">{ago(a.at)}</span>
              <span><b>{a.who}</b> <span className={`tag role-${a.role}`}>{ROLE_NAME()[a.role]}</span></span>
              <span>{describe(a)}</span>
              <span>
                {a.undone ? <span className="tag">{tr("sharing:shareControl.undone2")}</span> : a.can_undo ? <BusyButton className="btn small" busy={busy(`undo:${keyOf(a)}`)} label={tr("sharing:shareControl.undo")} busyLabel={tr("sharing:shareControl.undoing")} onClick={() => undo(a)} /> : null}
              </span>
            </div>
          ))}
        </div>
      </section>
    </div>
  );
}

/** The friend's side: paste an invite, and the server joins your list. */
export function AddShared({ initial = "", onClose, onAdded }: { initial?: string; onClose: () => void; onAdded: (id: string) => void }) {
  const toast = useToast();
  const [invite, setInvite] = useState(initial);
  const [name, setName] = useState(() => {
    try {
      return localStorage.getItem("ls.sharedName") ?? "";
    } catch {
      return "";
    }
  });
  const [problem, setProblem] = useState("");
  // your Steam name, unless you typed one before
  useEffect(() => {
    if (name) return;
    getJson<Reply>("/api/control/whoami").then((r) => r.name && setName((n) => n || r.name!)).catch(() => {});
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const { run, busy } = useActions();
  const looks = invite.trim().startsWith("LS1.");
  // P5: what the invite says (the server and the role), shown before it's used
  const preview = looks ? previewInvite(invite) : null;
  const add = () => run("shared:add", async () => {
    setProblem("");
    try {
      localStorage.setItem("ls.sharedName", name.trim());
    } catch {
      // not remembered
    }
    const r = await post("/api/control/accept", { invite: invite.trim(), name: name.trim() });
    if (r.error) return setProblem(serverText(r));
    toast((r.role === "admin" ? tr("sharing:addShared.inYourServersAdmin", { name: r.name }) : tr("sharing:addShared.inYourServersModerator", { name: r.name })));
    onAdded(r.id!);
  }, tr("sharing:addShared.connectingToTheOwnersLoner"));
  return (
    <Sheet label={tr("sharing:addShared.joinAsModerator")} onClose={busy("shared:add") ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{preview?.role === "admin" ? tr("sharing:addShared.joinAsAdmin") : tr("sharing:addShared.joinAsModerator")}</h2>
        <p className="muted">{tr("sharing:addShared.someoneWhoRunsAServer")}</p>
        <label className="field">
          <span>{tr("sharing:addShared.invite")}</span>
          <textarea className="search invite-input" rows={3} placeholder={tr("sharing:addShared.lsBusy")} value={invite} onChange={(e) => { setInvite(e.target.value); setProblem(""); }} spellCheck={false} aria-invalid={!!problem || (!!invite.trim() && !looks)} />
          {invite.trim() && !looks && <small className="err-text">{tr("sharing:addShared.thatDoesntLookLikeAn")}</small>}
        </label>
        <label className="field">
          <span>{tr("sharing:addShared.yourName")}<Info text={tr("sharing:addShared.whatTheOwnerSeesIn")} /></span>
          <input className="search" maxLength={32} placeholder={tr("sharing:addShared.likeYourSteamName")} value={name} onChange={(e) => setName(e.target.value)} />
        </label>
        {preview && (
          <div className="roles-join" aria-label={tr("sharing:addShared.whatYoullBeAbleTo")}>
            <p>
              <Trans t={tr} k={preview.role === "admin" ? "sharing:addShared.youllJoinAdmin" : "sharing:addShared.youllJoinModerator"} vars={{ server: preview.server }} components={{ b: <b /> }} />
            </p>
            <ul>
              {ROLE_CAN()[preview.role].map((c) => <li key={c}>{c}</li>)}
            </ul>
            <p className="muted small-note">{tr("sharing:addShared.everythingYouChangeShowsIn", { ownerOnlyNote: OWNER_ONLY() })}</p>
          </div>
        )}
        {looks && !preview && <small className="err-text">{tr("sharing:addShared.thatInviteLooksCutOff")}</small>}
        {problem && <p className="err-text" role="alert">{problem}</p>}
        <div className="row">
          <BusyButton className="btn primary" busy={busy("shared:add")} disabled={!preview} label={preview?.role === "admin" ? tr("sharing:addShared.joinAsAdmin") : tr("sharing:addShared.joinAsModerator")} busyLabel={tr("sharing:addShared.joining")} onClick={add} />
          <button className="btn" disabled={busy("shared:add")} onClick={onClose}>{tr("sharing:addShared.cancel")}</button>
        </div>
      </div>
    </Sheet>
  );
}

/** A shared server's Admin inviting a Moderator (the owner's app makes the invite). */
export function InviteModerator({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const [steam, setSteam] = useState("");
  const [invite, setInvite] = useState("");
  const { run, busy } = useActions();
  const make = async () => {
    if (!steam.trim() && !(await ask(NO_STEAM(), { ok: tr("sharing:shareControl.inviteWithoutIt") }))) return;
    return run(`${server.id}:invite`, async () => {
    const r = await post("/api/control/invite", { steam: steam.trim() });
    if (r.error) return toast(serverText({ ...r }), true);
    setInvite(r.invite ?? "");
    setSteam("");
  }, tr("sharing:shareControl.makingAnInvite"));
  };
  return (
    <section className="panel">
      <h3>{tr("sharing:inviteModerator.inviteAModerator")}</h3>
      <p className="muted measure">{tr("sharing:inviteModerator.asAnAdminYouCan")}</p>
      <label className="field">
        <span>{tr("sharing:shareControl.theirSteamidRecommended")}<Info text={tr("sharing:inviteModerator.makesThemAnInGame")} /></span>
        <input className="search" placeholder={tr("sharing:inviteModerator.steam0112345")} value={steam} onChange={(e) => setSteam(e.target.value.trim())} spellCheck={false} />
      </label>
      <div className="row">
        <BusyButton className="btn primary" busy={busy(`${server.id}:invite`)} label={tr("sharing:shareControl.makeAnInvite")} busyLabel={tr("sharing:shareControl.making")} onClick={make} />
      </div>
      {invite && <InviteBox invite={invite} note={tr("sharing:inviteModerator.itWorksOnceForOne")} />}
    </section>
  );
}
