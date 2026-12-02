// Community roles in the app (P5; docs/notes/Roles.md, the routes are MCP's): on a server's
// Shared control page the "Loner-Strike roles" card (claim, the Discord owner code, the three
// switches) and the moderator applications (Create moderator invite, Revoke); an Admin of a
// shared server sees the applications only. Also the supporters' VIP settings (Admins › VIP &
// donations) and a short "Link your Steam account to Discord" help.

import { useCallback, useEffect, useState } from "react";
import { copyText, getJson, postJson, useActions } from "../api";
import type { ServerInfo } from "../types";
import { BusyButton, Info, LoadError, Switch, useConfirm, useToast } from "../ui";
import { InviteBox } from "./ShareControl";
import { DocsLink } from "./DocsLink";
import { actionsFor, answerPairs, codeShown, inTime, isState, sortApplications, STATE_TONE, STATE_WORD, type Application, type RolesServer, type RolesSettings } from "./communityRoles";
import { tr, Trans, serverText } from "../i18n";
import "./roles.css";

type Answer = { ok?: boolean; error?: string };
const post = <T extends Answer>(path: string, body: unknown = {}) => postJson<T>(path, body).catch((): T => ({ error: tr("moderation:get.couldntReachTheApp") }) as T);
const get = <T extends Answer>(path: string) => getJson<T>(path).catch((): T => ({ error: tr("moderation:get.couldntReachTheApp") }) as T);

const DISCORD = "https://discord.gg/K9eBHVVwZE";

/** How /link works, for players and for the people who run servers. */
export function LinkHelp({ compact }: { compact?: boolean }) {
  return (
    <details className="panel roles-link" open={!compact}>
      <summary>{tr("moderation:linkHelp.linkYourSteamAccountTo")}</summary>
      <ol>
        <li>
          <Trans t={tr} k="moderation:linkHelp.onAnyLonerStrikeServer" components={{ b: <b />, code: <code /> }} />
        </li>
        <li>
          {tr("moderation:linkHelp.inThe")}
          <a href={DISCORD} target="_blank" rel="noreferrer">
            {tr("moderation:linkHelp.lonerStrikeDiscord")}
          </a>
          <Trans t={tr} k="moderation:linkHelp.serverTypeLinkCodeAbcd" components={{ code: <code /> }} />
        </li>
      </ol>
      <p className="muted small-note">
        <Trans t={tr} k="moderation:linkHelp.thatTiesYourDiscordAccount" components={{ code: <code />, code2: <code /> }} />
      </p>
    </details>
  );
}

/** The owner's card: claim the server, the Discord owner code, the switches, unclaim. */
export function RolesCard({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [s, setS] = useState<RolesServer | null>(null);
  const [problem, setProblem] = useState("");
  const base = `/api/roles/server/${encodeURIComponent(server.id)}`;
  const load = useCallback(async () => {
    const r = await get<RolesServer & Answer>(base);
    if (r.error && r.claimed === undefined) setProblem(r.error);
    else {
      setProblem("");
      setS(r);
    }
  }, [base]);
  useEffect(() => {
    void load();
  }, [load]);

  const claim = () =>
    run(`roles:${server.id}:claim`, async () => {
      setProblem("");
      const r = await post<Answer & { owner_code?: string; expires?: number }>(`${base}/claim`);
      if (r.error) return setProblem(r.error);
      toast(tr("moderation:rolesCard.claimedFinishItInThe"));
      await load();
      if (r.owner_code) setS((x) => (x ? { ...x, owner_code: r.owner_code, owner_code_expires: r.expires ?? x.owner_code_expires } : x));
    }, tr("moderation:rolesCard.claimingTheServer"));
  const newCode = () =>
    run(`roles:${server.id}:code`, async () => {
      const r = await post<Answer & { owner_code?: string; expires?: number }>(`${base}/owner-code`);
      if (r.error) return toast(serverText({ ...r }), true);
      setS((x) => (x ? { ...x, owner_code: r.owner_code ?? null, owner_code_expires: r.expires ?? null } : x));
    }, tr("moderation:rolesCard.makingACode"));
  const setSetting = (k: keyof RolesSettings, v: boolean) =>
    run(`roles:${server.id}:${k}`, async () => {
      const now = s?.settings;
      if (!now) return;
      const r = await post<Answer & { settings?: RolesSettings }>(`${base}/settings`, { ...now, [k]: v });
      if (r.error) return toast(serverText({ ...r }), true);
      setS((x) => (x ? { ...x, settings: r.settings ?? { ...now, [k]: v } } : x));
    }, tr("moderation:modTab.saving"));
  const unclaim = async () => {
    if (
      !(await ask(
        tr("moderation:rolesCard.unclaimOpenApplicationsCloseAnd", { name: server.name }),
        { ok: tr("moderation:rolesCard.unclaim"), danger: true },
      ))
    )
      return;
    return run(`roles:${server.id}:unclaim`, async () => {
      const r = await post(`${base}/unclaim`);
      if (r.error) return toast(serverText({ ...r }), true);
      toast(tr("moderation:rolesCard.isUnclaimed", { name: server.name }));
      await load();
    }, tr("moderation:rolesCard.unclaiming"));
  };
  const copyCode = async (c: string) => toast((await copyText(`/server claim code:${codeShown(c)}`)) ? tr("moderation:rolesCard.copiedPasteItInThe") : tr("moderation:rolesCard.couldntCopyIt"));

  return (
    <section className="panel roles-card" aria-label={tr("moderation:rolesCard.lonerStrikeRoles")}>
      <div className="row">
        <h3 style={{ margin: 0 }}>{tr("moderation:rolesCard.lonerStrikeRoles")}</h3>
        <DocsLink to="moderate" what={tr("moderation:rolesCard.lonerStrikeRoles")} />
        {s?.claimed && <span className="tag roles-chip good">{tr("moderation:rolesCard.claimed")}</span>}
        {s?.official && <span className="tag roles-chip">{tr("moderation:rolesCard.officialServer")}</span>}
      </div>
      <p className="muted measure">
        <Trans t={tr} k="moderation:rolesCard.playersLinkTheirSteamAccount" components={{ b: <b /> }} />
      </p>
      {problem && (
        <p className="err-text" role="alert">
          {problem}
        </p>
      )}
      {!s && !problem && (
        <p className="muted small-note">
          <span className="spinner" aria-hidden="true" />
          {tr("moderation:rolesCard.reading")}
        </p>
      )}
      {s && !s.claimed && (
        <div className="row">
          <BusyButton className="btn primary" busy={busy(`roles:${server.id}:claim`)} label={tr("moderation:rolesCard.claimThisServer")} busyLabel={tr("moderation:rolesCard.claiming")} onClick={claim} />
          <span className="muted small-note">{tr("moderation:rolesCard.theServerHasToBe")}</span>
        </div>
      )}
      {s?.claimed && (
        <>
          {!s.owner_linked && (
            <div className="roles-code">
              <p>
                <Trans t={tr} k="moderation:rolesCard.oneMoreStepInThe" components={{ b: <b /> }} />
                <a href={DISCORD} target="_blank" rel="noreferrer">
                  {tr("moderation:rolesCard.lonerStrikeDiscord")}
                </a>
                {tr("moderation:rolesCard.typeTheLineBelowSo")}
              </p>
              {s.owner_code ? (
                <div className="row">
                  <code className="mono">/server claim code:{codeShown(s.owner_code)}</code>
                  <button type="button" className="btn small" onClick={() => void copyCode(s.owner_code!)}>
                    {tr("moderation:rolesCard.copy")}
                  </button>
                  <span className="muted small-note">{inTime(s.owner_code_expires) ? tr("moderation:rolesCard.worksOnceEnds", { when: inTime(s.owner_code_expires) }) : tr("moderation:rolesCard.worksOnceFor10Minutes")}</span>
                  <BusyButton className="btn small" busy={busy(`roles:${server.id}:code`)} label={tr("moderation:rolesCard.newCode")} busyLabel={tr("moderation:rolesCard.making")} onClick={newCode} />
                </div>
              ) : (
                <BusyButton className="btn small" busy={busy(`roles:${server.id}:code`)} label={tr("moderation:rolesCard.getACode")} busyLabel={tr("moderation:rolesCard.making")} onClick={newCode} />
              )}
            </div>
          )}
          {s.owner_linked && <p className="small-note">{tr("moderation:rolesCard.yourDiscordAccountIsLinked")}</p>}
          {s.settings && (
            <div className="settings">
              <RoleSwitch
                label={tr("moderation:rolesCard.takeModeratorApplications")}
                note={tr("moderation:rolesCard.playersCanApplyToModerate")}
                on={s.settings.applications}
                busy={busy(`roles:${server.id}:applications`)}
                set={(v) => setSetting("applications", v)}
              />
              <RoleSwitch
                label={tr("moderation:rolesCard.letLonerStrikeDiscordModerators")}
                note={tr("moderation:rolesCard.applicationsAlsoGoToThe")}
                on={s.settings.discord_mods_decide}
                busy={busy(`roles:${server.id}:discord_mods_decide`)}
                set={(v) => setSetting("discord_mods_decide", v)}
              />
              <RoleSwitch
                label={tr("moderation:rolesCard.honorLonerStrikeSupporters")}
                note={tr("moderation:rolesCard.supportersOnThisServerGet")}
                on={s.settings.honor_supporters}
                busy={busy(`roles:${server.id}:honor_supporters`)}
                set={(v) => setSetting("honor_supporters", v)}
              />
            </div>
          )}
          <div className="row">
            <BusyButton className="btn small danger" busy={busy(`roles:${server.id}:unclaim`)} label={tr("moderation:rolesCard.unclaim")} busyLabel={tr("moderation:rolesCard.unclaiming")} onClick={() => void unclaim()} />
          </div>
        </>
      )}
    </section>
  );
}

function RoleSwitch({ label, note, on, set, busy }: { label: string; note: string; on: boolean; set: (v: boolean) => void; busy: boolean }) {
  return (
    <div className="setting">
      <span className="name">
        {label}
        <span className="note">{note}</span>
      </span>
      <Switch on={on} onChange={set} label={label} disabled={busy} />
    </div>
  );
}

/** Approved applicants and the Moderators who came from them: invite, its state, revoke.
 *  The owner and a shared-control Admin see the same list (an Admin's requests go to the owner's app). */
export function Applications({ server }: { server: ServerInfo }) {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [list, setList] = useState<Application[] | null>(null);
  const [problem, setProblem] = useState("");
  /** an invite to pass on by hand, when the bot couldn't DM it (by application id) */
  const [handOver, setHandOver] = useState<Record<string, string>>({});
  const base = `/api/roles/server/${encodeURIComponent(server.id)}/applications`;
  const load = useCallback(async () => {
    const r = await get<Answer & { applications?: Application[] }>(base);
    if (r.error) return setProblem(r.error);
    setProblem("");
    setList(sortApplications((r.applications ?? []).filter((a) => a && typeof a.id === "string" && isState(a.state))));
  }, [base]);
  useEffect(() => {
    void load();
  }, [load]);

  const invite = (a: Application) =>
    run(`roles:app:${a.id}`, async () => {
      const r = await post<Answer & { dm?: boolean; invite?: string }>(`${base}/${encodeURIComponent(a.id)}/invite`, { name: a.discord_name });
      if (r.error) return toast(serverText({ ...r }), true);
      if (r.dm === false && r.invite) {
        setHandOver((h) => ({ ...h, [a.id]: r.invite! }));
        toast(tr("moderation:applications.hasDiscordDmsClosedCopy", { discord_name: a.discord_name }));
      } else toast(tr("moderation:applications.inviteSentToOnDiscord", { discord_name: a.discord_name }));
      await load();
    }, tr("moderation:applications.sendingInvite"));
  const revoke = async (a: Application) => {
    const what = a.state === "active" ? tr("moderation:applications.removeAsAModeratorTheir", { discord_name: a.discord_name }) : tr("moderation:applications.cancelSInviteItStops", { discord_name: a.discord_name });
    if (!(await ask(what, { ok: a.state === "active" ? tr("moderation:applications.remove") : tr("moderation:applications.cancelTheInvite"), danger: true }))) return;
    return run(`roles:app:${a.id}`, async () => {
      const r = await post(`${base}/${encodeURIComponent(a.id)}/revoke`, { name: a.discord_name });
      if (r.error) return toast(serverText({ ...r }), true);
      setHandOver(({ [a.id]: _gone, ...rest }) => rest);
      toast(a.state === "active" ? tr("moderation:applications.isntAModeratorAnyMore", { discord_name: a.discord_name }) : tr("moderation:applications.inviteCanceled"));
      await load();
    }, tr("moderation:applications.revoking"));
  };

  return (
    <section className="panel roles-apps" aria-label={tr("moderation:applications.moderatorApplications")}>
      <div className="row">
        <h3 style={{ margin: 0 }}>{tr("moderation:applications.moderatorApplications")}</h3>
        <span className="push" />
        <DocsLink to="moderate" what={tr("moderation:applications.moderatorApplications2")} />
        <BusyButton className="btn small" busy={busy(`roles:apps:${server.id}`)} label={tr("moderation:applications.checkAgain")} busyLabel={tr("moderation:applications.checking")} onClick={() => run(`roles:apps:${server.id}`, load, tr("moderation:applications.checkingApplications"))} />
      </div>
      <p className="muted measure">
        <Trans t={tr} k="moderation:applications.peopleWhoAppliedInThe" components={{ b: <b /> }} />
      </p>
      {problem && (
        <p className="err-text" role="alert">
          {problem}
        </p>
      )}
      {!list && !problem && (
        <p className="muted small-note">
          <span className="spinner" aria-hidden="true" />
          {tr("moderation:applications.readingApplications")}
        </p>
      )}
      {list && list.length === 0 && <p className="muted">{tr("moderation:applications.noApplicationsYet")}</p>}
      {list && list.length > 0 && (
        <ul className="roles-list">
          {list.map((a) => {
            const can = actionsFor(a);
            const left = inTime(a.invite?.expires);
            return (
              <li key={a.id} className="roles-app">
                <div className="row">
                  <b>{a.discord_name || tr("moderation:applications.someone")}</b>
                  <span className={`tag roles-chip ${STATE_TONE[a.state]}`}>{STATE_WORD()[a.state]}</span>
                  <span className="mono small-note">{a.steamid}</span>
                  <span className="muted small-note">
                    {a.official_link ? tr("moderation:applications.linkedOnAnOfficialServer") : a.linked_on ? tr("moderation:applications.linkedOn", { linked_on: a.linked_on }) : ""}
                    {!a.official_link && a.linked_on && <Info text={tr("moderation:applications.aLinkMadeOnA")} />}
                  </span>
                  <span className="push" />
                  {can.invite && <BusyButton className="btn small primary" busy={busy(`roles:app:${a.id}`)} label={tr("moderation:applications.createModeratorInvite")} busyLabel={tr("moderation:applications.sendingInvite")} onClick={() => invite(a)} />}
                  {can.revoke && (
                    <BusyButton className="btn small danger" busy={busy(`roles:app:${a.id}`)} label={a.state === "active" ? tr("moderation:applications.revoke") : tr("moderation:applications.cancelInvite")} busyLabel={tr("moderation:applications.revoking")} onClick={() => void revoke(a)} />
                  )}
                </div>
                {a.state === "invited" && <p className="small-note muted">{left ? tr("moderation:applications.waitingForThemToAccept", { when: left }) : tr("moderation:applications.waitingForThemToAccept2")}</p>}
                {a.state === "approved" && a.invite?.state === "expired" && <p className="small-note muted">{tr("moderation:applications.theirLastInviteRanOut")}</p>}
                {a.decided_by && <p className="small-note muted">{tr("moderation:applications.decidedBy", { decided_by: a.decided_by })}</p>}
                {handOver[a.id] && <InviteBox invite={handOver[a.id]} note={tr("moderation:applications.theirDiscordDmsAreClosed")} />}
                {(a.availability || answerPairs(a.answers).length > 0) && (
                  <details>
                    <summary>{tr("moderation:applications.theirApplication")}</summary>
                    <dl className="roles-answers">
                      {a.availability && (
                        <>
                          <dt>{tr("moderation:applications.whenTheyreAround")}</dt>
                          <dd>{a.availability}</dd>
                        </>
                      )}
                      {answerPairs(a.answers).map((p) => (
                        <div key={p.q}>
                          <dt>{p.q}</dt>
                          <dd>{p.a}</dd>
                        </div>
                      ))}
                    </dl>
                  </details>
                )}
              </li>
            );
          })}
        </ul>
      )}
    </section>
  );
}

/** The supporters' VIP (Admins › VIP & donations): off until the host turns it on. */
type Supporters = Answer & { claimed?: boolean; official?: boolean; honor?: boolean; tag?: boolean; scoreboard?: boolean; reserve?: boolean; slots?: number; joinmsg?: boolean };

export function SupporterVip() {
  const toast = useToast();
  const { run, busy } = useActions();
  const [d, setD] = useState<Supporters | null>(null);
  const [asked, setAsked] = useState(0);
  useEffect(() => {
    let gone = false;
    void get<Supporters>("/api/admins/supporters").then((r) => !gone && setD(r));
    return () => {
      gone = true;
    };
  }, [asked]);
  const set = (p: Partial<Supporters>) =>
    run(`supporters:${Object.keys(p)[0]}`, async () => {
      const r = await post<Supporters>("/api/admins/supporters", p);
      if (r.error) return toast(serverText({ ...r }), true);
      setD((x) => ({ ...x, ...p, ...r, error: undefined }));
    }, tr("moderation:supporterVip.savingSupporterVip"));
  const b = (k: keyof Supporters) => busy(`supporters:${k}`);
  if (!d)
    return (
      <p className="muted small-note">
        <span className="spinner" aria-hidden="true" />
        {tr("moderation:rolesCard.reading")}
      </p>
    );
  if (d.error && d.honor === undefined)
    return (
      <LoadError
        title={tr("moderation:supporterVip.theSupportersVipSettingsDidnt")}
        text={d.error === "Couldn't reach the app." ? tr("moderation:supporterVip.lonerStrikeDidntAnswerIf") : d.error}
        onRetry={() => (setD(null), setAsked((n) => n + 1))}
      />
    );
  const on = !!(d.official || d.honor);
  return (
    <div className="roles-vip">
      <h3>{tr("moderation:supporterVip.lonerStrikeSupporters")}</h3>
      <p className="muted measure">
        {tr("moderation:supporterVip.peopleWhoSupportLonerStrike")}
      </p>
      <div className="settings">
        {!d.official && (
          <div className="setting">
            <span className="name">
              {tr("moderation:rolesCard.honorLonerStrikeSupporters")}
              <span className="note">{d.claimed ? tr("moderation:supporterVip.offUnlessYouTurnIt") : tr("moderation:supporterVip.claimTheServerFirstUnder")}</span>
            </span>
            <Switch on={!!d.honor} onChange={(v) => set({ honor: v })} label={tr("moderation:rolesCard.honorLonerStrikeSupporters")} disabled={b("honor") || !d.claimed} />
          </div>
        )}
        {d.official && <p className="small-note">{tr("moderation:supporterVip.thisIsAnOfficialServer")}</p>}
        {on && (
          <>
            <SupPerk label={tr("moderation:supporterVip.vipTag")} note={tr("moderation:supporterVip.inChatInFrontOf")} on={!!d.tag} busy={b("tag")} set={(v) => set({ tag: v })} />
            <SupPerk label={tr("moderation:supporterVip.scoreboardMark")} note={tr("moderation:supporterVip.theScoreboardsVipColumn")} on={!!d.scoreboard} busy={b("scoreboard")} set={(v) => set({ scoreboard: v })} />
            <SupPerk label={tr("moderation:supporterVip.joinMessage")} note={tr("moderation:supporterVip.joinMessageExample")} on={!!d.joinmsg} busy={b("joinmsg")} set={(v) => set({ joinmsg: v })} />
            <div className="setting">
              <span className="name">
                <Trans t={tr} k="moderation:supporterVip.reservedSlotsKeptFreeFor" components={{ span: <span className="note" /> }} />
              </span>
              <div className="seg" role="group" aria-label={tr("moderation:supporterVip.reservedSlots")}>
                {[0, 1, 2].map((n) => (
                  <button key={n} type="button" aria-pressed={(d.slots ?? 0) === n} disabled={b("slots")} onClick={() => set({ slots: n, reserve: n > 0 })}>
                    {n === 0 ? tr("moderation:supporterVip.none") : n}
                  </button>
                ))}
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
}

function SupPerk({ label, note, on, set, busy }: { label: string; note: string; on: boolean; set: (v: boolean) => void; busy: boolean }) {
  return (
    <div className="setting">
      <span className="name">
        {label}
        <span className="note">{note}</span>
      </span>
      <Switch on={on} onChange={set} label={tr("moderation:supporterVip.supportersLabel", { label })} disabled={busy} />
    </div>
  );
}
