import { useEffect, useRef, useState } from "react";
import { copyText, currentTarget, isSharedId, postJson, targetKey, useActions } from "../api";
import { Menu, type MenuGroup, type MenuItem } from "../menu";
import { setAdminList, sharedRole, useAdminList } from "../queries";
import type { AdminList, AdminReply, AdminRole, Online, Player } from "../types";
import { BusyButton, SectionHead, useAskText, useCommand, useConfirm, useToast } from "../ui";
import { ck, failed, MuteControl, OFFLINE, STEAMID, type Data as CommunityData, type Err } from "./MuteControl";
import { TabLink } from "./goto";
import { EditInPeople } from "./tools/people/editLink";
import { serverText, tr, Trans, useT, fmtDate, fmtNumber } from "../i18n";

const WEAPONS = (): [string, string][] => [
  ["weapon_ak47", "AK-47"], ["weapon_m4a1", "M4A1"], ["weapon_awp", "AWP"], ["weapon_deagle", tr("players:weapons.deagle")],
  ["weapon_scout", "Scout"], ["weapon_m249", "M249"], ["weapon_mp5navy", "MP5"], ["weapon_p90", "P90"],
  ["weapon_xm1014", tr("players:weapons.autoShotgun")], ["weapon_sg552", "SG-552"], ["weapon_aug", "AUG"], ["weapon_g3sg1", "G3SG1"],
  ["weapon_elite", tr("players:weapons.elites")], ["nades", tr("players:weapons.grenades")], ["armor", tr("players:weapons.armor")],
];

// What a player action says while it's sent: [on the button, the top bar's key ({{name}} is the player)]
const DOING = (): Record<string, [string, string]> => ({
  god: [tr("players:switching"), "busy.god"], noclip: [tr("players:switching"), "busy.noclip"], heal: [tr("players:healing"), "busy.heal"],
  money: [tr("players:giving"), "busy.money"], respawn: [tr("players:respawning"), "busy.respawn"], team: [tr("players:switching"), "busy.team"],
  give: [tr("players:giving"), "busy.weapon"], bring: [tr("players:bringing"), "busy.bring"], goto: [tr("players:going"), "busy.goTo"], freeze: [tr("players:freezing"), "busy.freeze"],
  slap: [tr("players:slapping"), "busy.slap"], slay: [tr("players:slaying"), "busy.slay"], kick: [tr("players:kicking"), "busy.kick"],
});

/** Ban lengths offered for someone playing now: [minutes (0 for good), the length's key
 *  (players:banFor.<key>, banAsk.<key>, banned.<key>: whole sentences per length)] */
const BANS: [number, string][] = [[60, "hour"], [1440, "day"], [10080, "week"], [0, "forever"]];
const ROLE_NAME: Record<AdminRole, string> = { owner: "roleOwner", admin: "roleAdmin", moderator: "roleModerator", vip: "roleVip" };

/** YYYY-MM-DD n days after day (as the Admins page counts them). */
function addDays(day: string, n: number) {
  const d = new Date(`${day}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}
const dayDate = (day: string) => fmtDate(new Date(`${day}T00:00:00Z`), { day: "numeric", month: "short", year: "numeric", timeZone: "UTC" });
const shortDate = (t: number) => fmtDate(t * 1000, { day: "numeric", month: "short", year: "numeric" });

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
  // (Jailbreak's teams are the prisoners and the guards)
  const jail = data.state.mode === "jailbreak";
  const teams: [string, string, string][] = [["T", t(jail ? "teamName.prisoners" : "teamName.t"), "t"], ["CT", t(jail ? "teamName.guards" : "teamName.ct"), "ct"], ["SPEC", t("teamName.spec"), "spec"]];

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
    const doing = a === "freeze" && p.frozen ? "busy.unfreeze" : DOING()[a]?.[1] ?? "busy.send";
    once(key(`${p.uid}:${a}`), () => run("gm_player", [String(p.uid), a], true), t(doing, { name: p.name }));
  };
  // a button for one player's action
  const pb = (p: Player, a: string, label: string, className?: string) => (
    <BusyButton className={className} busy={busy(key(`${p.uid}:${a}`))} label={label} busyLabel={a === "freeze" && p.frozen ? t("unfreezing") : DOING()[a]?.[0] ?? t("sending")} onClick={() => act(p, a)} />
  );

  const kick = async (p: Player) => {
    // a bot never reads the reason
    const reason = p.bot
      ? (await ask(t("kickAsk", { name: p.name }), { ok: t("kick"), danger: true })) ? "" : null
      : await askText(t("kickAsk", { name: p.name }), { label: t("kickReason"), placeholder: t("kickReasonNote"), max: 64 }, { ok: t("kick"), danger: true });
    if (reason === null) return;
    once(key(`${p.uid}:kick`), async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/admins/kick", { uid: p.uid, reason }).catch(() => OFFLINE);
      if (r.error) return toast(serverText(r), true);
      toast(tr("players:kickedName", { name: p.name }));
      later();
    }, tr("players:kickingName", { name: p.name }));
  };
  /** Posts an Admins change; the answer is the new list, shared with the Admins page. */
  const sendAdmin = async (path: string, body: unknown): Promise<AdminList | null> => {
    const r = await postJson<AdminReply>(path, body).catch(() => null);
    if (!r) return toast(t("unreachable"), true), null;
    // a shared server's owner sends back only that it worked, not their Admins list
    if (!("people" in r)) return (r as { ok?: boolean }).ok ? (r as unknown as AdminList) : (toast(serverText(r) || t("saveFailed"), true), null);
    setAdminList(r);
    return r;
  };
  const ban = async (p: Player, minutes: number) => {
    const id = p.steamid!;
    const how = BANS.find(([m]) => m === minutes)?.[1] ?? "forever";
    const more = minutes ? t("banNote.timedKept") : isSharedId(targetKey()) ? t("banNote.lift") : t("banNote.liftYou");
    if (!(await ask(t(`banAsk.${how}`, { name: p.name, more }), { ok: t("ban"), danger: true }))) return;
    once(adminKey(`ban:${id}`), async () => {
      if (!(await sendAdmin("/api/admins/ban", { id, minutes }))) return;
      toast(tr(`players:banned.${how}`, { name: p.name }));
      later();
    }, tr("players:banningName", { name: p.name }));
  };
  const grant = async (p: Player, role: "admin" | "vip", days?: number) => {
    if (!roster) return;
    const id = p.steamid!;
    const existing = roster.people.find((x) => x.id === id);
    if (role === "admin" && !(await ask(t("makeAdminAsk", { name: p.name }), { ok: t("makeAdmin") }))) return;
    once(adminKey(`grant:${id}`), async () => {
      const r = await sendAdmin("/api/admins/person", { id, name: existing?.name || p.name, role, expires: days ? addDays(roster.today, days) : null, note: existing?.note ?? "", was: existing?.id });
      if (r) toast(role === "admin" ? t("role.nowAdmin", { name: p.name }) : days ? t("role.vipFor", { name: p.name, count: days }) : t("role.nowVip", { name: p.name }));
    }, role === "admin" ? t("role.makingAdmin", { name: p.name }) : t("role.makingVip", { name: p.name }));
  };
  const unrole = async (p: Player, role: AdminRole) => {
    const id = p.steamid!;
    if (!(await ask(t("removeRoleAsk", { name: p.name, role: t(ROLE_NAME[role]) }), { ok: t("removeRole"), danger: true }))) return;
    once(adminKey(`remove:${id}`), async () => {
      if (await sendAdmin("/api/admins/remove", { id })) toast(t("role.removed", { name: p.name }));
    }, t("role.removing", { name: p.name }));
  };
  // the map's time left, as a mute's length (a map without a time limit gets an hour)
  const st = data.state;
  const mapMinutes = st.timelimit > 0 && st.timeleft > 0 ? Math.ceil(st.timeleft / 60) + 1 : 0;
  const muteChat = (p: Player) => {
    const id = p.steamid!;
    once(ck(`mute:${id}`), async () => {
      const r = await postJson<CommunityData | Err>("/api/community/gag", { id, name: p.name, minutes: mapMinutes || 60, chat: true, voice: false }).catch(() => OFFLINE);
      if (failed(r)) return toast(serverText(r), true);
      toast(mapMinutes ? t("mute.mapDone", { name: p.name }) : t("mute.hourDone", { name: p.name }));
    }, t("mute.busy", { name: p.name }));
  };
  const copyId = async (p: Player) => {
    if (await copyText(p.steamid!)) toast(t("steamidCopied"));
    else toast(t("copySteamIdFailed", { steamid: p.steamid }), true);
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
      ? t("noSteamId.bot")
      : t("noSteamId.lan");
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
          ...BANS.filter(([m]) => m > 0 || !mod).map(([m, how]): MenuItem => ({ label: t(`banFor.${how}`), on: () => ban(p, m), disabled: busy(adminKey(`ban:${id}`)), danger: true, show: !!id })),
          { label: mapMinutes ? t("mute.map") : t("mute.hour"), on: () => muteChat(p), busy: busy(ck(`mute:${id}`)), busyLabel: t("muting"), show: !!id },
          item("slay", t("menu.slay"), { danger: true, show: !!p.alive && !mod }),
          item("slap", t("menu.slap"), { show: !!p.alive && !mod }),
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
              { label: t("vip.days30"), on: () => grant(p, "vip", 30), busy: roleBusy, busyLabel: t("saving") },
              { label: t("vip.forever"), on: () => grant(p, "vip"), busy: roleBusy, busyLabel: t("saving"), show: !(now?.role === "vip" && !now.expires) },
              { label: t("removeRole"), on: () => unrole(p, role!.role), busy: roleBusy, busyLabel: t("removing"), danger: true, show: !!role },
            ]
          : [],
        note: !roster
          ? admins.isError ? t("rolesLoadFailed") : t("loadingRoles")
          : now
            ? `${now.expires ? t("roleUntil", { role: t(ROLE_NAME[now.role]), date: dayDate(now.expires) }) : t("roleIs", { role: t(ROLE_NAME[now.role]) })}${roster.users_ini ? "" : ` ${t("rolesNotSetUp")}`}`
            : roster.users_ini ? undefined : t("rolesNotSetUp"),
      });
    }
    // (gm_player: the owner's and Admins')
    if (!mod) groups.push({
      title: t("menu.help"),
      items: [
        item("respawn", t("menu.respawn")),
        item("heal", t("menu.heal"), { show: !!p.alive }),
        item("money", t("menu.money")),
        item("team", t("menu.team")),
        item("freeze", p.frozen ? t("menu.unfreeze") : t("menu.freeze"), { show: !!p.alive }),
        // on a server there's no "you" to bring them to
        item("bring", t("menu.bring"), { show: local && !!p.alive }),
        item("goto", t("menu.goTo"), { show: local && !!p.alive }),
      ],
    });
    if (id) {
      const aka = seen?.aka.filter((n) => n !== p.name) ?? [];
      groups.push({
        title: t("info"),
        items: [{ label: t("menu.copySteamId"), on: () => copyId(p) }],
        note: (
          <>
            <span className="mono">{id}</span>
            <br />
            {seen ? t("seen", { count: seen.visits, date: shortDate(seen.first) }) : roster ? t("noVisits") : ""}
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
            ariaLabel={tr("players:banName", { name: p.name })}
            items={BANS.filter(([m]) => m > 0 || sharedRole() !== "moderator").map(([m, how]) => ({ label: t(`banFor.${how}`), on: () => ban(p, m), busy: busy(adminKey(`ban:${id}`)), busyLabel: t("banning") }))}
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
              {sharedRole() === "moderator" ? t("actionsNote") : t("selectNote")}{" "}
              <Trans t={t} k="reportsUnder" components={{ tab: <TabLink tab="moderation">{null}</TabLink> }} />
            </>
          }
        />
        <div className="player-actions">
          {sharedRole() !== "moderator" && <div className="row" role="group" aria-labelledby="pa-everyone">
            <span className="pa-label" id="pa-everyone">{t("everyone")}</span>
            <BusyButton busy={busy(key("all:respawn"))} label={t("all.respawn")} busyLabel={t("respawning")} onClick={() => all("all:respawn", "gm_player", ["all", "respawn"], t("all.respawning"))} />
            <BusyButton busy={busy(key("all:heal"))} label={t("all.heal")} busyLabel={t("healing")} onClick={() => all("all:heal", "gm_player", ["all", "heal"], t("all.healing"))} />
            <BusyButton
              busy={busy(key("team:swap"))}
              label={t("all.swap")}
              busyLabel={t("swapping")}
              onClick={async () => (await ask(t("all.swapAsk"), { ok: t("all.swap") })) && all("team:swap", "gm_team", ["swap"], t("all.swapping"))}
            />
          </div>}
          {/* on a server there's no "you" in the game */}
          {!currentTarget() && (
            <div className="row" role="group" aria-labelledby="pa-you">
              <span className="pa-label" id="pa-you">{t("you")}</span>
              <BusyButton busy={busy(key("team:t"))} label={t(jail ? "join.prisoners" : "join.t")} busyLabel={t("joining")} onClick={() => all("team:t", "gm_team", ["t"], t(jail ? "join.joiningPrisoners" : "join.joiningT"))} />
              <BusyButton busy={busy(key("team:ct"))} label={t(jail ? "join.guards" : "join.ct")} busyLabel={t("joining")} onClick={() => all("team:ct", "gm_team", ["ct"], t(jail ? "join.joiningGuards" : "join.joiningCT"))} />
              <BusyButton busy={busy(key("team:spec"))} label={t("spectate")} busyLabel={t("moving")} onClick={() => all("team:spec", "gm_team", ["spec"], t("join.spectating"))} />
            </div>
          )}
          {nBots > 0 && nBots < counted.length && (
            <div className="row" role="group" aria-labelledby="pa-show">
              <span className="pa-label" id="pa-show">{t("show")}</span>
              {([["all", t("everyone"), counted.length], ["people", t("whoPeople"), counted.length - nBots], ["bots", t("whoBots"), nBots]] as const).map(([id, label, n]) => (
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
                          <bdi>{p.name}</bdi>
                          {p.host ? <small>{t("tag.you")}</small> : null}
                          {p.bot ? <i className="flag bot" title={t("aBot")}>{t("tag.bot")}</i> : null}
                          {p.warden ? <i className="flag">{t("tag.warden")}</i> : null}
                          {p.god ? <i className="flag">{t("tag.god")}</i> : null}
                          {p.noclip ? <i className="flag">{t("tag.noclip")}</i> : null}
                          {p.frozen ? <i className="flag">{t("tag.frozen")}</i> : null}
                          {roleOf(p) && <i className={`role-badge ${roleOf(p)}`}>{t(ROLE_NAME[roleOf(p)!])}</i>}
                        </span>
                        <span className={`hp${p.hp && p.hp < 35 ? " low" : ""}`} role="meter" aria-label={t("health")} aria-valuenow={Math.max(0, p.hp)} aria-valuemin={0} aria-valuemax={Math.max(100, p.hp)}>
                          <i style={{ width: `${Math.min(100, p.hp)}%` }} />
                        </span>
                        <span className="num"><span className="ls-sr">{t("money")} </span>${fmtNumber(p.money)}</span>
                        <span className="num kd"><span className="ls-sr">{t("killsDeaths")} </span>{p.frags}/{p.deaths}</span>
                      </button>
                      <div className="prow-act">{rowActions(p)}</div>
                    </div>
                    {open === p.uid && (
                      <div className="pactions">
                        {/* god mode, weapons and the rest are for the owner and Admins */}
                        {sharedRole() !== "moderator" && <>
                        <div className="row">
                          {pb(p, "god", p.god ? t("godModeOff") : t("godMode"))}
                          {pb(p, "noclip", p.noclip ? t("noclipOff") : t("menu.noclip"))}
                          {pb(p, "heal", t("menu.heal"))}
                          {pb(p, "money", t("menu.money"))}
                          {pb(p, "respawn", t("menu.respawn"))}
                          {pb(p, "team", t("menu.team"))}
                        </div>
                        <div className="row">
                          <select value={gun} onChange={(e) => setGun(e.target.value)} aria-label={t("weapon")}>
                            {WEAPONS().map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                          </select>
                          <BusyButton busy={busy(key(`${p.uid}:give`))} label={t("give")} busyLabel={t("giving")} onClick={() => once(key(`${p.uid}:give`), () => run("gm_player", [String(p.uid), "give", gun], true), tr("players:givingWeapon", { weapon: WEAPONS().find(([v]) => v === gun)?.[1] ?? tr("players:aWeapon"), name: p.name }))} />
                        </div>
                        {!p.host && (
                          <div className="row">
                            {/* on a server there's no "you" to bring them to */}
                            {!currentTarget() && pb(p, "bring", t("menu.bring"))}
                            {!currentTarget() && pb(p, "goto", t("menu.goTo"))}
                            {pb(p, "freeze", p.frozen ? t("menu.unfreeze") : t("menu.freeze"))}
                            {pb(p, "slap", t("menu.slap"))}
                            {pb(p, "slay", t("menu.slay"), "btn danger")}
                          </div>
                        )}
                        </>}
                        {!p.host && !p.bot && p.steamid && <MuteControl steamid={p.steamid} name={p.name} />}
                        {/* (a bot in your own game: who they are, in Bot people) */}
                        {p.bot && !currentTarget() && <div className="row"><EditInPeople name={p.name} /></div>}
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
      <SectionHead title={t("feed")} note={t("feedNote")} />
      <ul className="feed">
        {events.map((e) => (
          <li key={e.seq}>
            <time>{timeOf(e.time)}</time>
            <span>{line(e)}</span>
          </li>
        ))}
        {!events.length && <li className="empty">{t("feedNone")}</li>}
      </ul>
    </div>
  );
}

const team = (t: unknown) => (String(t).toLowerCase() === "t" ? "t" : String(t).toLowerCase() === "ct" ? "ct" : "");

function line(e: Record<string, unknown>) {
  const s = (k: string) => String(e[k] ?? "");
  if (s("kind") === "kill") {
    if (!s("killer")) return <><b className={team(e.vteam)}>{s("victim")}</b> <span className="quiet">{tr("players:killFeed.died")}</span></>;
    return (
      <>
        <b className={team(e.kteam)}>{s("killer")}</b> <span className="wpn">{s("weapon")}</span> <b className={team(e.vteam)}>{s("victim")}</b>
        {Number(e.hs) ? <span className="hs">{tr("players:killFeed.headshot")}</span> : null}
      </>
    );
  }
  if (s("kind") === "chat")
    return (
      <>
        <b className={team(e.team)}>{s("name")}</b>
        {Number(e.teamonly) ? <span className="quiet"> {tr("players:killFeed.team")}</span> : null}: {s("text")}
      </>
    );
  return <span className="quiet">{s("text")}</span>;
}

function timeOf(t: number) {
  return t ? fmtDate(t * 1000, { hour: "2-digit", minute: "2-digit" }) : "";
}
