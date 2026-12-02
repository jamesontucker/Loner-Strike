import { useEffect, useRef, useState } from "react";
import { copyText, currentTarget, isSharedId, postJson, targetKey, useActions } from "../api";
import { Menu, type MenuGroup, type MenuItem } from "../menu";
import { setAdminList, sharedRole, useAdminList } from "../queries";
import type { AdminList, AdminReply, AdminRole, Online, Player } from "../types";
import { BusyButton, SectionHead, useAskText, useCommand, useConfirm, useToast } from "../ui";
import { ck, failed, MuteControl, OFFLINE, STEAMID, type Data as CommunityData, type Err } from "./MuteControl";
import { TabLink } from "./goto";
import { tr, useT, serverText } from "../i18n";

const WEAPONS = (): [string, string][] => [
  ["weapon_ak47", "AK-47"], ["weapon_m4a1", "M4A1"], ["weapon_awp", "AWP"], ["weapon_deagle", tr("players:desertEagle")],
  ["weapon_scout", "Scout"], ["weapon_m249", "M249"], ["weapon_mp5navy", "MP5"], ["weapon_p90", "P90"],
  ["weapon_xm1014", tr("players:autoShotgun")], ["weapon_sg552", "SG-552"], ["weapon_aug", "AUG"], ["weapon_g3sg1", "G3SG1"],
  ["weapon_elite", tr("players:dualElites")], ["nades", tr("players:grenadePack")], ["armor", tr("players:kevlarAndHelmet")],
];

// What a player action says while it's sent: [on the button, in the top bar before the name]
const DOING = (): Record<string, [string, string]> => ({
  god: [tr("players:switching"), tr("players:switchingGodModeFor")], noclip: [tr("players:switching"), tr("players:switchingNoclipFor")], heal: [tr("players:healing"), "Healing"],
  money: [tr("players:giving"), tr("players:giving16000To")], respawn: [tr("players:respawning"), "Respawning"], team: [tr("players:switching"), tr("players:switchingTheTeamOf")],
  give: [tr("players:giving"), tr("players:givingAWeaponTo")], bring: [tr("players:bringing"), "Bringing"], goto: [tr("players:going"), tr("players:goingTo")], freeze: [tr("players:freezing"), "Freezing"],
  slap: [tr("players:slapping"), "Slapping"], slay: [tr("players:slaying"), "Slaying"], kick: [tr("players:kicking"), "Kicking"],
});

/** Ban lengths offered for someone playing now: [minutes (0 for good), how it reads after "Ban"] */
// (keys: translated when shown)
const BANS: [number, string][] = [[60, "ban1h"], [1440, "ban1d"], [10080, "ban1w"], [0, "banForever"]];
const ROLE_NAME: Record<AdminRole, string> = { owner: "roleOwner", admin: "roleAdmin", moderator: "roleModerator", vip: "roleVip" };

/** YYYY-MM-DD n days after day (as the Admins page counts them). */
function addDays(day: string, n: number) {
  const d = new Date(`${day}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}
const dayDate = (day: string) => new Date(`${day}T00:00:00Z`).toLocaleDateString([], { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
const shortDate = (t: number) => new Date(t * 1000).toLocaleDateString([], { day: "numeric", month: "short", year: "numeric" });

export function Players({ data, refresh }: { data: Online; refresh: () => void }) {
  const { t } = useT("players");
  const ask = useConfirm();
  const askText = useAskText();
  const toast = useToast();
  const run = useCommand(refresh);
  const { run: once, busy } = useActions();
  const key = (what: string) => `players:${targetKey()}:${what}`;
  const all = (what: string, command: string, args: string[], label: string) => once(key(what), () => run(command, args), label);
  const [open, setOpen] = useState<number | null>(null);
  const [gun, setGun] = useState(WEAPONS()[0][0]);
  // who the lists show: everyone, only people, or only bots
  const [who, setWho] = useState<"all" | "people" | "bots">("all");
  const counted = data.players.filter((p) => p.team === "T" || p.team === "CT" || p.team === "SPEC");
  const nBots = counted.filter((p) => p.bot).length;
  const teams: [string, string, string][] = [["T", "Terrorists", "t"], ["CT", "Counter-Terrorists", "ct"], ["SPEC", "Spectators", "spec"]];

  const admins = useAdminList();
  const roster = admins.data;
  // someone new joins: their visits and other names come from the list the app reads then
  const joined = data.players.filter((p) => !p.bot && p.steamid && STEAMID.test(p.steamid)).map((p) => p.steamid).sort().join(",");
  const lastJoined = useRef(joined);
  useEffect(() => {
    if (joined === lastJoined.current) return;
    lastJoined.current = joined;
    if (joined) admins.refetch();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [joined]);
  // the same action keys as the Admins page and the mute controls, so both show it running
  const adminKey = (what: string) => `admins:${targetKey()}:${what}`;
  const later = () => setTimeout(refresh, 250);

  const act = async (p: Player, a: string) => {
    if (a === "kick") return kick(p);
    const doing = a === "freeze" && p.frozen ? "Unfreezing" : DOING()[a]?.[1] ?? t("sendingTo");
    once(key(`${p.uid}:${a}`), () => run("gm_player", [String(p.uid), a], true), `${doing} ${p.name}…`);
  };
  // a button for one player's action
  const pb = (p: Player, a: string, label: string, className?: string) => (
    <BusyButton className={className} busy={busy(key(`${p.uid}:${a}`))} label={label} busyLabel={a === "freeze" && p.frozen ? t("unfreezing") : DOING()[a]?.[0] ?? t("sending")} onClick={() => act(p, a)} />
  );

  const kick = async (p: Player) => {
    // a bot never reads the reason
    const reason = p.bot
      ? (await ask(t("kickAsk", { name: p.name }), { ok: t("kick"), danger: true })) ? "" : null
      : await askText(t("kickAsk", { name: p.name }), { label: t("reasonOptional"), placeholder: t("theySeeThisAsThey"), max: 64 }, { ok: t("kick"), danger: true });
    if (reason === null) return;
    once(key(`${p.uid}:kick`), async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/admins/kick", { uid: p.uid, reason }).catch(() => OFFLINE);
      if (r.error) return toast(serverText(r), true);
      toast(`Kicked ${p.name}`);
      later();
    }, `Kicking ${p.name}…`);
  };
  /** Posts an Admins change; the answer is the new list, shared with the Admins page. */
  const sendAdmin = async (path: string, body: unknown): Promise<AdminList | null> => {
    const r = await postJson<AdminReply>(path, body).catch(() => null);
    if (!r) return toast(t("couldnTReachTheApp"), true), null;
    // a shared server's owner sends back only that it worked, not their Admins list
    if (!("people" in r)) return (r as { ok?: boolean }).ok ? (r as unknown as AdminList) : (toast(r.error || t("couldnTSaveThatTry"), true), null);
    setAdminList(r);
    return r;
  };
  const ban = async (p: Player, minutes: number) => {
    const id = p.steamid!;
    const how = t(BANS.find(([m]) => m === minutes)?.[1] ?? "banForever");
    const more = minutes ? t("aTimedBanAlsoEnds") : isSharedId(targetKey()) ? t("anAdminOrTheOwner") : t("youCanLiftItUnder");
    if (!(await ask(t("banAsk", { name: p.name, how, more }), { ok: t("ban"), danger: true }))) return;
    once(adminKey(`ban:${id}`), async () => {
      if (!(await sendAdmin("/api/admins/ban", { id, minutes }))) return;
      toast(`Banned ${p.name} ${how}`);
      later();
    }, `Banning ${p.name}…`);
  };
  const grant = async (p: Player, role: "admin" | "vip", days?: number) => {
    if (!roster) return;
    const id = p.steamid!;
    const existing = roster.people.find((x) => x.id === id);
    if (role === "admin" && !(await ask(t("makeAdminAsk", { name: p.name }), { ok: t("makeAdmin") }))) return;
    once(adminKey(`grant:${id}`), async () => {
      const r = await sendAdmin("/api/admins/person", { id, name: existing?.name || p.name, role, expires: days ? addDays(roster.today, days) : null, note: existing?.note ?? "", was: existing?.id });
      if (r) toast(role === "admin" ? `${p.name} is now an admin` : days ? `${p.name} is a VIP for ${days} days` : `${p.name} is now a VIP`);
    }, role === "admin" ? `Making ${p.name} an admin…` : `Making ${p.name} a VIP…`);
  };
  const unrole = async (p: Player, role: AdminRole) => {
    const id = p.steamid!;
    if (!(await ask(t("removeRoleAsk", { name: p.name, role: t(ROLE_NAME[role]) }), { ok: t("removeRole"), danger: true }))) return;
    once(adminKey(`remove:${id}`), async () => {
      if (await sendAdmin("/api/admins/remove", { id })) toast(`${p.name} is a normal player again`);
    }, `Removing ${p.name}'s role…`);
  };
  // the map's time left, as a mute's length (a map without a time limit gets an hour)
  const st = data.state;
  const mapMinutes = st.timelimit > 0 && st.timeleft > 0 ? Math.ceil(st.timeleft / 60) + 1 : 0;
  const muteChat = (p: Player) => {
    const id = p.steamid!;
    once(ck(`mute:${id}`), async () => {
      const r = await postJson<CommunityData | Err>("/api/community/gag", { id, name: p.name, minutes: mapMinutes || 60, chat: true, voice: false }).catch(() => OFFLINE);
      if (failed(r)) return toast(serverText(r), true);
      toast(mapMinutes ? `${p.name} can't chat until this map ends` : `${p.name} can't chat for an hour`);
    }, `Muting ${p.name}…`);
  };
  const copyId = async (p: Player) => {
    if (await copyText(p.steamid!)) toast(t("steamidCopied"));
    else toast(`Couldn't copy it. Their SteamID is ${p.steamid}`, true);
  };

  /** The row's "…" menu: everything you can do to this player, grouped. */
  const menuFor = (p: Player): MenuGroup[] => {
    const id = p.steamid && STEAMID.test(p.steamid) ? p.steamid : "";
    const mod = sharedRole() === "moderator";
    const local = !currentTarget();
    const item = (a: string, label: string, extra: Partial<MenuItem> = {}): MenuItem => ({
      label,
      on: () => act(p, a),
      busy: busy(key(`${p.uid}:${a}`)),
      busyLabel: a === "freeze" && p.frozen ? t("unfreezing") : DOING()[a]?.[0] ?? t("sending"),
      ...extra,
    });
    const why = p.bot
      ? t("botsHaveNoSteamidSo")
      : t("noSteamidTheyShowAs");
    const role = id ? roster?.people.find((x) => x.id === id) : undefined;
    const seen = id ? roster?.seen.find((x) => x.id === id) : undefined;
    const roleBusy = busy(adminKey(`grant:${id}`)) || busy(adminKey(`remove:${id}`));
    const groups: MenuGroup[] = [
      {
        title: t("moderation"),
        items: [
          // Kick and Ban are also on the row, which shows them running
          { label: t("kick"), on: () => kick(p), disabled: busy(key(`${p.uid}:kick`)), danger: true },
          // a Moderator bans for up to a week
          ...BANS.filter(([m]) => m > 0 || !mod).map(([m, how]): MenuItem => ({ label: t("banHow", { how: t(how) }), on: () => ban(p, m), disabled: busy(adminKey(`ban:${id}`)), danger: true, show: !!id })),
          { label: mapMinutes ? t("muteChatForThisMap") : t("muteChatFor1Hour"), on: () => muteChat(p), busy: busy(ck(`mute:${id}`)), busyLabel: t("muting"), show: !!id },
          item("slay", "Slay", { danger: true, show: !!p.alive && !mod }),
          item("slap", "Slap", { show: !!p.alive && !mod }),
        ],
        note: id ? undefined : why,
      },
    ];
    // in-game roles on a shared server are the owner's (Admins on their Loner-Strike)
    if (id && !sharedRole()) {
      const now = role && !role.expired ? role : undefined;
      groups.push({
        title: t("roles"),
        items: roster
          ? [
              { label: t("makeAdmin"), on: () => grant(p, "admin"), busy: roleBusy, busyLabel: t("saving"), show: now?.role !== "admin" && now?.role !== "owner" },
              { label: t("makeVipFor30Days"), on: () => grant(p, "vip", 30), busy: roleBusy, busyLabel: t("saving") },
              { label: t("makeVipForGood"), on: () => grant(p, "vip"), busy: roleBusy, busyLabel: t("saving"), show: !(now?.role === "vip" && !now.expires) },
              { label: t("removeRole"), on: () => unrole(p, role!.role), busy: roleBusy, busyLabel: t("removing"), danger: true, show: !!role },
            ]
          : [],
        note: !roster
          ? admins.isError ? t("couldnTLoadRolesOpen") : t("loadingRoles")
          : now
            ? `${now.expires ? t("roleUntil", { role: t(ROLE_NAME[now.role]), date: dayDate(now.expires) }) : t("roleIs", { role: t(ROLE_NAME[now.role]) })}${roster.users_ini ? "" : ` ${t("lonerStrikeIsnTSet")}`}`
            : roster.users_ini ? undefined : t("lonerStrikeIsnTSet"),
      });
    }
    // (gm_player: the owner's and Admins')
    if (!mod) groups.push({
      title: t("helpAndFun"),
      items: [
        item("respawn", "Respawn"),
        item("heal", t("healAndArmor"), { show: !!p.alive }),
        item("money", t("give16000")),
        item("team", t("switchTeam")),
        item("freeze", p.frozen ? "Unfreeze" : "Freeze", { show: !!p.alive }),
        // on a server there's no "you" to bring them to
        item("bring", t("bringToMe"), { show: local && !!p.alive }),
        item("goto", t("goToThem"), { show: local && !!p.alive }),
      ],
    });
    if (id) {
      const aka = seen?.aka.filter((n) => n !== p.name) ?? [];
      groups.push({
        title: t("info"),
        items: [{ label: t("copySteamid"), on: () => copyId(p) }],
        note: (
          <>
            <span className="mono">{id}</span>
            <br />
            {seen ? t("seen", { count: seen.visits, date: shortDate(seen.first) }) : roster ? t("noEarlierVisitsOnRecord") : ""}
            {aka.length > 0 && <><br />{aka.length > 5 ? t("akaMore", { names: aka.slice(0, 5).join(", "), count: aka.length - 5 }) : t("aka", { names: aka.join(", ") })}</>}
          </>
        ),
      });
    }
    return groups;
  };
  const roleOf = (p: Player) => {
    const r = p.steamid ? roster?.people.find((x) => x.id === p.steamid && !x.expired) : undefined;
    return r?.role;
  };
  /** Kick, Ban and the "…" menu at the end of a row. */
  const rowActions = (p: Player) => {
    if (p.host) return null;
    const id = p.steamid && STEAMID.test(p.steamid) ? p.steamid : "";
    return (
      <>
        <BusyButton className="btn small danger" busy={busy(key(`${p.uid}:kick`))} label={t("kick")} busyLabel={t("kicking")} onClick={() => kick(p)} />
        {id && (
          <Menu
            className="btn small danger"
            label={t("ban")}
            ariaLabel={`Ban ${p.name}`}
            items={BANS.filter(([m]) => m > 0 || sharedRole() !== "moderator").map(([m, how]) => ({ label: t("banHow", { how: t(how) }), on: () => ban(p, m), busy: busy(adminKey(`ban:${id}`)), busyLabel: t("banning") }))}
          />
        )}
        <Menu className="btn small pmore" label="…" caret={false} wide ariaLabel={t("moreActions", { name: p.name })} groups={menuFor(p)} />
      </>
    );
  };

  return (
    <div className="stack">
      <div>
        <SectionHead
          title={t("players")}
          note={
            <>
              {sharedRole() === "moderator" ? t("kickBanAndMuteAre") : t("selectSomeoneForGodMode")}{" "}
              Reports, the chat log and bans are under <TabLink tab="moderation">{t("moderation")}</TabLink>.
            </>
          }
        />
        <div className="player-actions">
          {sharedRole() !== "moderator" && <div className="row" role="group" aria-labelledby="pa-everyone">
            <span className="pa-label" id="pa-everyone">{t("everyone")}</span>
            <BusyButton busy={busy(key("all:respawn"))} label={t("respawnTheDead")} busyLabel={t("respawning")} onClick={() => all("all:respawn", "gm_player", ["all", "respawn"], t("respawningTheDead"))} />
            <BusyButton busy={busy(key("all:heal"))} label={t("healEveryone")} busyLabel={t("healing")} onClick={() => all("all:heal", "gm_player", ["all", "heal"], t("healingEveryone"))} />
            <BusyButton
              busy={busy(key("team:swap"))}
              label={t("swapTeams")}
              busyLabel={t("swapping")}
              onClick={async () => (await ask(t("swapEveryoneToTheOther"), { ok: t("swapTeams") })) && all("team:swap", "gm_team", ["swap"], t("swappingTeams"))}
            />
          </div>}
          {/* on a server there's no "you" in the game */}
          {!currentTarget() && (
            <div className="row" role="group" aria-labelledby="pa-you">
              <span className="pa-label" id="pa-you">{t("you")}</span>
              <BusyButton busy={busy(key("team:t"))} label={t("joinTerrorists")} busyLabel={t("joining")} onClick={() => all("team:t", "gm_team", ["t"], t("joiningTheTerrorists"))} />
              <BusyButton busy={busy(key("team:ct"))} label={t("joinCounterTerrorists")} busyLabel={t("joining")} onClick={() => all("team:ct", "gm_team", ["ct"], t("joiningTheCounterTerrorists"))} />
              <BusyButton busy={busy(key("team:spec"))} label={t("spectate")} busyLabel={t("moving")} onClick={() => all("team:spec", "gm_team", ["spec"], t("movingYouToSpectators"))} />
            </div>
          )}
          {nBots > 0 && nBots < counted.length && (
            <div className="row" role="group" aria-labelledby="pa-show">
              <span className="pa-label" id="pa-show">{t("show")}</span>
              {([["all", "Everyone", counted.length], ["people", "People", counted.length - nBots], ["bots", "Bots", nBots]] as const).map(([id, label, n]) => (
                <button key={id} className="chip" aria-pressed={who === id} onClick={() => setWho(id)}>
                  {label} <span className="chip-n">{n}</span>
                </button>
              ))}
            </div>
          )}
        </div>
      </div>
      <div className="teams">
        {teams.map(([team, title, cls]) => {
          const list = data.players.filter((p) => p.team === team && (who === "all" || (who === "bots") === !!p.bot)).sort((a, b) => b.frags - a.frags);
          if (!list.length && team === "SPEC") return null;
          return (
            <div key={team} className={`team ${cls}`}>
              <h3>
                {title} <span>{list.length}</span>
              </h3>
              {list.length > 0 && (
                <div className="prow-line" aria-hidden="true">
                  <div className="prow prow-head">
                    <span>{t("name")}</span>
                    <span>{t("health")}</span>
                    <span className="num">{t("money")}</span>
                    <span className="num kd">K/D</span>
                  </div>
                  <span className="prow-act" />
                </div>
              )}
              <ul>
                {list.map((p) => (
                  <li key={p.uid} className={p.alive ? "" : "dead"}>
                    <div className="prow-line">
                      <button className="prow" aria-expanded={open === p.uid} onClick={() => setOpen(open === p.uid ? null : p.uid)}>
                        <span className="pname">
                          {p.name}
                          {p.host ? <small>you</small> : null}
                          {p.bot ? <i className="flag bot" title={t("aBot")}>bot</i> : null}
                          {p.god ? <i className="flag">god</i> : null}
                          {p.noclip ? <i className="flag">noclip</i> : null}
                          {p.frozen ? <i className="flag">frozen</i> : null}
                          {roleOf(p) && <i className={`role-badge ${roleOf(p)}`}>{t(ROLE_NAME[roleOf(p)!])}</i>}
                        </span>
                        <span className={`hp${p.hp && p.hp < 35 ? " low" : ""}`} role="meter" aria-label={t("health")} aria-valuenow={Math.max(0, p.hp)} aria-valuemin={0} aria-valuemax={Math.max(100, p.hp)}>
                          <i style={{ width: `${Math.min(100, p.hp)}%` }} />
                        </span>
                        <span className="num"><span className="ls-sr">{t("money")} </span>${p.money.toLocaleString()}</span>
                        <span className="num kd"><span className="ls-sr">{t("killsAndDeaths")} </span>{p.frags}/{p.deaths}</span>
                      </button>
                      <div className="prow-act">{rowActions(p)}</div>
                    </div>
                    {open === p.uid && (
                      <div className="pactions">
                        {/* god mode, weapons and the rest are for the owner and Admins */}
                        {sharedRole() !== "moderator" && <>
                        <div className="row">
                          {pb(p, "god", p.god ? t("godModeOff") : t("godMode"))}
                          {pb(p, "noclip", p.noclip ? t("noclipOff") : "Noclip")}
                          {pb(p, "heal", t("healAndArmor"))}
                          {pb(p, "money", t("give16000"))}
                          {pb(p, "respawn", "Respawn")}
                          {pb(p, "team", t("switchTeam"))}
                        </div>
                        <div className="row">
                          <select value={gun} onChange={(e) => setGun(e.target.value)} aria-label={t("weapon")}>
                            {WEAPONS().map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                          </select>
                          <BusyButton busy={busy(key(`${p.uid}:give`))} label={t("give")} busyLabel={t("giving")} onClick={() => once(key(`${p.uid}:give`), () => run("gm_player", [String(p.uid), "give", gun], true), `Giving ${WEAPONS().find(([v]) => v === gun)?.[1] ?? "a weapon"} to ${p.name}…`)} />
                        </div>
                        {!p.host && (
                          <div className="row">
                            {/* on a server there's no "you" to bring them to */}
                            {!currentTarget() && pb(p, "bring", t("bringToMe"))}
                            {!currentTarget() && pb(p, "goto", t("goToThem"))}
                            {pb(p, "freeze", p.frozen ? "Unfreeze" : "Freeze")}
                            {pb(p, "slap", "Slap")}
                            {pb(p, "slay", "Slay", "btn danger")}
                          </div>
                        )}
                        </>}
                        {!p.host && !p.bot && p.steamid && <MuteControl steamid={p.steamid} name={p.name} />}
                      </div>
                    )}
                  </li>
                ))}
                {!list.length && <li className="empty">{t("nobodyYet")}</li>}
              </ul>
            </div>
          );
        })}
      </div>
      <Feed data={data} />
    </div>
  );
}

function Feed({ data }: { data: Online }) {
  const { t } = useT("players");
  const events = [...data.events].reverse().slice(0, 40);
  return (
    <div>
      <SectionHead title={t("feed")} note={t("killsChatAndRoundResults")} />
      <ul className="feed">
        {events.map((e) => (
          <li key={e.seq}>
            <time>{timeOf(e.time)}</time>
            <span>{line(e)}</span>
          </li>
        ))}
        {!events.length && <li className="empty">{t("nothingYetKillsAndChat")}</li>}
      </ul>
    </div>
  );
}

const team = (t: unknown) => (String(t).toLowerCase() === "t" ? "t" : String(t).toLowerCase() === "ct" ? "ct" : "");

function line(e: Record<string, unknown>) {
  const s = (k: string) => String(e[k] ?? "");
  if (s("kind") === "kill") {
    if (!s("killer")) return <><b className={team(e.vteam)}>{s("victim")}</b> <span className="quiet">died</span></>;
    return (
      <>
        <b className={team(e.kteam)}>{s("killer")}</b> <span className="wpn">{s("weapon")}</span> <b className={team(e.vteam)}>{s("victim")}</b>
        {Number(e.hs) ? <span className="hs">headshot</span> : null}
      </>
    );
  }
  if (s("kind") === "chat")
    return (
      <>
        <b className={team(e.team)}>{s("name")}</b>
        {Number(e.teamonly) ? <span className="quiet"> (team)</span> : null}: {s("text")}
      </>
    );
  return <span className="quiet">{s("text")}</span>;
}

function timeOf(t: number) {
  return t ? new Date(t * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" }) : "";
}
