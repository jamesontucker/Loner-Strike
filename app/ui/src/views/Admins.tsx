import { useCallback, useEffect, useRef, useState } from "react";
import { getJson, isAbort, isSharedId, postJson, targetKey, useActions, useQueuedSave } from "../api";
import type { Online } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { setAdminList, sharedRole, useGameState } from "../queries";
import { TabLink } from "./goto";
import { NeedsSetup } from "./MatchMode";
import { ShareList } from "./ShareList";
import { LinkHelp, SupporterVip } from "./Roles"; // P5: community roles
import { useDirty, useNav } from "../store";
import { tr, Trans, serverText, fmtDate } from "../i18n";

type Role = "owner" | "admin" | "moderator" | "vip";
type Person = { id: string; name: string; role: Role; expires: string | null; note: string; expired: boolean };
type Perks = { armor: boolean; defuse: boolean; nades: boolean; money: number; tag: boolean; chat: boolean; host: boolean };
type AbilityKey = "gear" | "hook" | "jump" | "respawn" | "noclip" | "god" | "tp" | "tag";
type Abilities = Record<AbilityKey, Role[]> & { every_mode: boolean };
/** A ban: for good, or for a set time with the minutes left (the app puts those back after a restart) */
type Ban = { kind: "id" | "ip"; value: string; left?: number; by?: string };
type Seen = { id: string; name: string; aka: string[]; first: number; last: number; visits: number };
type RoleSettings = { donate: string; perks: Perks; abilities: Abilities };
type Data = { people: Person[]; donate: string; perks: Perks; abilities: Abilities; bans: Ban[]; today: string; users_ini: boolean; seen: Seen[] };
type Reply = Data | { ok: false; error: string };

const ROLES = (): { id: Role; name: string; what: string }[] => ([
  { id: "owner", name: tr("admins:roles.owner"), what: tr("admins:roles.everythingIncludingServerSettingsConsole") },
  { id: "admin", name: tr("admins:roles.admin"), what: tr("admins:roles.kickBanSlayChangeMaps") },
  { id: "moderator", name: tr("admins:roles.moderator"), what: tr("admins:roles.kickSlayMovePlayersBetween") },
  { id: "vip", name: "VIP", what: tr("admins:roles.aReservedSlotTheVip") },
]);
const roleName = (r: Role) => ROLES().find((x) => x.id === r)?.name ?? r;

/** The ability grid's columns, lowest role first. */
const COLUMNS: Role[] = ["vip", "moderator", "admin", "owner"];

/** What each ability does and how players use it. unfair: off in modes it would break. */
const ABILITIES = (): { key: AbilityKey; name: string; what: string; how: string; unfair?: boolean }[] => ([
  { key: "gear", name: tr("admins:abilities.spawnGear"), what: tr("admins:abilities.theArmorDefuseKitGrenades"), how: tr("admins:abilities.givenAutomatically") },
  { key: "hook", name: tr("admins:abilities.grapplingHook"), what: tr("admins:abilities.shootsARopeAndPulls"), how: tr("admins:abilities.bindAKeyToHook") },
  { key: "jump", name: tr("admins:abilities.doubleJump"), what: tr("admins:abilities.oneMoreJumpInMid"), how: tr("admins:abilities.pressJumpAgainInThe"), unfair: true },
  { key: "respawn", name: tr("admins:abilities.respawn"), what: tr("admins:abilities.comeBackOnceARound"), how: tr("admins:abilities.sayRespawnWhileDead"), unfair: true },
  { key: "noclip", name: tr("admins:abilities.noclip"), what: tr("admins:abilities.flyThroughWallsEndsWhen"), how: tr("admins:abilities.sayNoclipToSwitchIt"), unfair: true },
  { key: "god", name: tr("admins:abilities.godMode"), what: tr("admins:abilities.nothingCanHurtThemEnds"), how: tr("admins:abilities.sayGodToSwitchIt"), unfair: true },
  { key: "tp", name: tr("admins:abilities.saveAndTeleport"), what: tr("admins:abilities.saveASpotAndJump"), how: tr("admins:abilities.saySaveThenTp") },
  { key: "tag", name: tr("admins:abilities.chatTag"), what: tr("admins:abilities.theirRoleInFrontOf"), how: tr("admins:abilities.shownAutomatically") },
]);

/** Admin powers per role (from the role's AMX Mod X flags; not changeable here). */
const POWERS = (): Record<Role, string> => ({
  vip: tr("admins:powers.none"),
  moderator: tr("admins:powers.kickSlayVotes"),
  admin: tr("admins:powers.alsoBansAndMaps"),
  owner: tr("admins:powers.everything"),
});

const BAN_TIMES = (): [number, string][] => ([[0, tr("admins:banTimes.forGood")], [30, tr("admins:banTimes.minutes", { count: 30 })], [180, tr("admins:banTimes.hours", { count: 3 })], [1440, tr("admins:banTimes.days", { count: 1 })], [10080, tr("admins:banTimes.weeks", { count: 1 })]]);
const MONEY = [0, 300, 500, 1000, 2000];
const STEAMID = /^STEAM_[0-5]:[01]:\d{1,10}$/;

/** YYYY-MM-DD n days after day. */
function addDays(day: string, n: number) {
  const d = new Date(`${day}T00:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}

function niceDate(day: string, today: string) {
  const d = new Date(`${day}T00:00:00Z`);
  const sameYear = day.slice(0, 4) === today.slice(0, 4);
  return fmtDate(d, { day: "numeric", month: "short", year: sameYear ? undefined : "numeric", timeZone: "UTC" });
}

function expiry(p: Person, today: string) {
  if (!p.expires) return "";
  if (p.expired) return tr("admins:expired");
  return tr("admins:roleUntil", { role: roleName(p.role), date: niceDate(p.expires, today) });
}

function ago(t: number) {
  const s = Date.now() / 1000 - t;
  if (s < 3600) return tr("admins:ago.justNow");
  if (s < 86400) return tr("common:units.hAgo", { n: Math.floor(s / 3600) });
  if (s < 86400 * 30) return tr("common:units.dAgo", { n: Math.floor(s / 86400) });
  return fmtDate(t * 1000, { day: "numeric", month: "short", year: "numeric" });
}

/** What the "Give…" menu offers: a role, and for VIP how long. */
const GIVE = (): { key: string; label: string; role: Role; days?: number }[] => ([
  { key: "vip30", label: tr("admins:give.vipFor30Days"), role: "vip", days: 30 },
  { key: "vip90", label: tr("admins:give.vipFor90Days"), role: "vip", days: 90 },
  { key: "vip", label: tr("admins:give.vipForGood"), role: "vip" },
  { key: "moderator", label: tr("admins:give.moderator"), role: "moderator" },
  { key: "admin", label: tr("admins:give.admin"), role: "admin" },
  { key: "owner", label: tr("admins:give.owner"), role: "owner" },
]);

type Draft = { id: string; name: string; role: Role; expires: string; note: string; was?: string };
const EMPTY: Draft = { id: "", name: "", role: "vip", expires: "", note: "" };

const TABS = (): [Tab, string][] => ([["people", tr("admins:tabs.adminsVips")], ["abilities", tr("admins:tabs.whatEachRoleGets")], ["vip", tr("admins:tabs.vipDonations")]]);
type Tab = "people" | "abilities" | "vip";

export function Admins({ data, installed }: { data: Online | null; installed?: string[] }) {
  const ask = useConfirm();
  const toast = useToast();
  const [d, setD] = useState<Data | null>(null);
  const [failed, setFailed] = useState("");
  const [draft, setDraft] = useState<Draft | null>(null);
  // the editor as it opened, to tell whether anything was typed since
  const [draftBase, setDraftBase] = useState("");
  const editing = draft !== null && JSON.stringify(draft) !== draftBase;
  // leaving the page (or another server tab) asks first
  useDirty("admins-editor", editing);
  // a dedicated server: the host has no powers there until they add themselves
  const dedicated = useNav((s) => s.server) !== null;
  const leaveEditor = async () => !editing || (await ask(tr("admins:admins.leaveWithoutSavingYourChanges"), { ok: tr("admins:admins.leaveWithoutSaving"), danger: true }));
  const openDraft = async (next: Draft) => {
    if (!(await leaveEditor())) return;
    setDraft(next);
    setDraftBase(JSON.stringify(next));
  };
  const [donate, setDonate] = useState<string | null>(null);
  const [tab, setTabRaw] = useState<Tab>(() => {
    try {
      const t = localStorage.getItem("ls.adminTab") as Tab;
      return TABS().some(([id]) => id === t) ? t : "people";
    } catch {
      return "people";
    }
  });
  const setTab = async (t: Tab) => {
    if (t !== tab && !(await leaveEditor())) return;
    setTabRaw(t);
    try {
      localStorage.setItem("ls.adminTab", t);
    } catch {
      /* private window */
    }
  };

  // a failed reload keeps the page (and says so); the error only replaces it before anything loaded
  const loaded = useRef(false);
  const load = () =>
    getJson<Reply>("/api/admins")
      .then((r) => {
        if ("people" in r) {
          loaded.current = true;
          setD(r);
          setFailed("");
        } else if (loaded.current) toast(serverText({ ...r }), true);
        else setFailed(serverText(r));
      })
      .catch((e) => {
        if (isAbort(e)) return;
        if (loaded.current) toast(tr("admins:admins.couldntReachTheApp"), true);
        else setFailed(tr("admins:admins.couldntReachTheApp"));
      });
  useEffect(() => {
    load();
  }, []);

  const queue = useQueuedSave<RoleSettings>();
  const { run, busy: busyKey } = useActions();
  const act = (what: string, fn: () => Promise<unknown>, label: string) => run(`admins:${targetKey()}:${what}`, fn, label);
  const busy = (what: string) => busyKey(`admins:${targetKey()}:${what}`);
  /** Posts a change; the answer is the new list. */
  const send = async (path: string, body: unknown, done?: string) => {
    const r = await postJson<Reply>(path, body).catch(() => null);
    if (!r) return toast(tr("admins:admins.couldntReachTheApp"), true), false;
    if (!("people" in r)) return toast(r.error ? serverText(r) : tr("admins:admins.couldntSaveThatTryAgain"), true), false;
    setD(r);
    // the Players page's menus read the same list
    setAdminList(r);
    if (done) toast(done);
    return true;
  };

  if (!d)
    return (
      <div className="stack narrow">
        <SectionHead title={tr("admins:admins.admins")} />
        {failed ? <LoadError text={failed} onRetry={() => (setFailed(""), load())} /> : <Skeleton />}
      </div>
    );

  const save = () => act("save", async () => {
    if (!draft) return;
    const ok = await send("/api/admins/person", { ...draft, id: draft.id.trim(), expires: draft.expires || null }, tr("admins:admins.savedTakesEffectRightAway"));
    if (ok) setDraft(null);
  }, draft?.name || draft?.id.trim() ? tr("admins:busy.saving", { player: draft?.name || draft?.id.trim() }) : tr("admins:busy.savingThem"));
  const remove = async (p: Person) => (await ask(tr("admins:admins.takeOffTheList", { player: p.name || p.id }), { ok: tr("admins:admins.remove"), danger: true })) && act(`remove:${p.id}`, () => send("/api/admins/remove", { id: p.id }, tr("admins:admins.removed")), tr("admins:removingName", { name: p.name || p.id }));
  const settings = (change: (s: RoleSettings) => RoleSettings, done?: string) =>
    queue({ donate: d.donate, perks: d.perks, abilities: d.abilities }, change, (full) => send("/api/admins/settings", full, done));
  // each control is off while its own change is saving; different ones still queue up
  const setPerks = (p: Partial<Perks>) => act(`perk:${Object.keys(p).join(",")}`, () => settings((s) => ({ ...s, perks: { ...s.perks, ...p } })), tr("admins:admins.savingVipPerks"));
  const saveDonate = () => act("donate", () => settings((s) => ({ ...s, donate: donate ?? s.donate }), tr("admins:admins.saved")).then((ok) => ok && setDonate(null)), tr("admins:admins.savingTheDonateLink"));
  const toggle = (key: AbilityKey, role: Role, on: boolean) =>
    act(`ability:${key}:${role}`, () => settings((s) => {
      const now = s.abilities[key].filter((r) => r !== role);
      return { ...s, abilities: { ...s.abilities, [key]: on ? [...now, role] : now } };
    }), tr("admins:admins.savingWhatEachRoleGets"));
  const noHook = !!installed && !installed.includes("addon-hook");

  const people = [...d.people].sort((a, b) => ROLES().findIndex((r) => r.id === a.role) - ROLES().findIndex((r) => r.id === b.role) || (a.name || a.id).localeCompare(b.name || b.id));

  return (
    <div className="stack narrow">
      <SectionHead docs="admins" title={tr("admins:admins.admins")} note={<><Trans t={tr} k="admins:admins.whoHasAdminPowersOr" components={{ TabLink: <TabLink tab="moderation" sub="bans">{""}</TabLink> }} /></>} />
      <div className="chips admin-tabs" role="tablist" aria-label={tr("admins:admins.adminsSections")}>
        {TABS().map(([id, label]) => (
          <button key={id} role="tab" className="chip" aria-selected={tab === id} onClick={() => setTab(id)}>
            {label}
            {id === "people" && d.people.length > 0 && <i className="tab-n">{d.people.length}</i>}
          </button>
        ))}
      </div>
      {tab === "people" && (
      <div>
        <SectionHead title={tr("admins:tabs.adminsVips")} note={tr("admins:admins.givePeopleAdminPowersOr")}>
          <button className="btn primary" onClick={() => openDraft({ ...EMPTY })}>{tr("admins:admins.addSomeone")}</button>
        </SectionHead>
        <ShareList list="admins" onShared={load} />
        {!d.users_ini && <NeedsSetup className="err-text" text={tr("admins:admins.amxModXIsntSet")} />}
        {draft && <Editor draft={draft} setDraft={setDraft} today={d.today} onSave={save} saving={busy("save")} />}
        <ul className="people">
          {people.map((p) => (
            <li key={p.id} className={p.expired ? "expired" : ""}>
              <div className="person">
                <span className="person-name">
                  {p.name || p.id}
                  <i className={`role-badge ${p.role}`}>{roleName(p.role)}</i>
                </span>
                <span className="person-sub">
                  <span className="mono">{p.id}</span>
                  {p.expires && <span className={p.expired ? "err-text" : ""}> · {expiry(p, d.today)}</span>}
                  {p.note && <span> · {serverText(p, "note")}</span>}
                </span>
              </div>
              <div className="row">
                {p.role === "vip" && (
                  <BusyButton
                    busy={busy(`extend:${p.id}`)}
                    label={tr("admins:admins.n30Days")}
                    busyLabel={tr("admins:admins.saving")}
                    onClick={() => act(`extend:${p.id}`, () => send("/api/admins/person", { ...p, expires: addDays(p.expired || !p.expires ? d.today : p.expires, 30), was: p.id }, tr("admins:admins.added30DaysFor", { player: p.name || p.id })), tr("admins:admins.adding30DaysFor", { player: p.name || p.id }))}
                  />
                )}
                <button className="btn" onClick={() => openDraft({ id: p.id, name: p.name, role: p.role, expires: p.expires ?? "", note: p.note, was: p.id })}>{tr("admins:admins.edit")}</button>
                <BusyButton className="btn danger" busy={busy(`remove:${p.id}`)} label={tr("admins:admins.remove")} busyLabel={tr("admins:admins.removing")} onClick={() => remove(p)} />
              </div>
            </li>
          ))}
          {!people.length && <li className="empty">{dedicated ? tr("admins:admins.nobodyYetAddYourselfAs") : tr("admins:admins.nobodyYetAsTheHost")}</li>}
        </ul>
        <p className="muted small-note">
          <Trans t={tr} k="admins:admins.peopleAreRecognizedByTheir" components={{ b: <b /> }} />
        </p>
      </div>
      )}

      {tab === "abilities" && (
      <div>
        <SectionHead title={tr("admins:tabs.whatEachRoleGets")} note={tr("admins:admins.tickTheAbilitiesEachRole")} />
        <div className="ability-wrap">
          <table className="ability-grid">
            <thead>
              <tr>
                <th scope="col">{tr("admins:admins.ability")}</th>
                {COLUMNS.map((r) => <th key={r} scope="col">{roleName(r)}</th>)}
              </tr>
            </thead>
            <tbody>
              {ABILITIES().map((a) => (
                <tr key={a.key}>
                  <th scope="row">
                    <span className="ability-name">
                      {a.name}
                      {a.unfair && (
                        <>
                          <i className="role-badge">{tr("admins:admins.someModes")}</i>
                          <Info text={tr("admins:admins.offInModesItWould")} />
                        </>
                      )}
                    </span>
                    <span className="ability-what">{a.what}</span>
                    <span className="ability-how">{a.how}</span>
                    {a.key === "hook" && noHook && <span className="ability-how err-text"><Trans t={tr} k="admins:admins.theHookAddOnIsnt" components={{ TabLink: <TabLink tab="mods">{""}</TabLink> }} /></span>}
                  </th>
                  {COLUMNS.map((r) => (
                    <td key={r}>
                      {/* the whole cell is the tap target */}
                      <label className="ability-cell">
                        <input
                          type="checkbox"
                          checked={d.abilities[a.key].includes(r)}
                          disabled={busy(`ability:${a.key}:${r}`)}
                          onChange={(e) => toggle(a.key, r, e.target.checked)}
                          aria-label={tr("admins:nameForRole", { name: a.name, role: roleName(r) })}
                        />
                      </label>
                    </td>
                  ))}
                </tr>
              ))}
              <tr className="ability-powers">
                <th scope="row">
                  <span className="ability-name">{tr("admins:admins.adminPowers")}</span>
                  <span className="ability-what">{tr("admins:admins.kickBanChangeMapsAnd")}</span>
                </th>
                {COLUMNS.map((r) => <td key={r}>{POWERS()[r]}</td>)}
              </tr>
            </tbody>
          </table>
        </div>
        <div className="settings">
          <Perk
            label={tr("admins:admins.allowInEveryMode")}
            note={tr("admins:admins.doubleJumpRespawnNoclipAnd")}
            on={d.abilities.every_mode}
            busy={busy("ability:every_mode")}
            set={(v) => act("ability:every_mode", () => settings((s) => ({ ...s, abilities: { ...s.abilities, every_mode: v } })), tr("admins:admins.savingWhatEachRoleGets"))}
          />
        </div>
        <p className="muted small-note">
          <Trans t={tr} k="admins:admins.aPlayerCountsAsTheir" components={{ b: <b /> }} />
        </p>
      </div>
      )}

      {tab === "vip" && (
      <div>
        <SectionHead title={tr("admins:tabs.vipDonations")} note={tr("admins:admins.whatSpawnGearGivesAnd")} />
        <div className="panel vip-note">
          <p>
            <Trans t={tr} k="admins:admins.lonerStrikeDoesntTakePayments" components={{ b: <b /> }} />
          </p>
        </div>
        <div className="settings">
          <div className="setting">
            <span className="name"><Trans t={tr} k="admins:admins.donateLinkShownWhenSomeone" components={{ span: <span className="note" /> }} /></span>
            <div className="row">
              <input className="search" placeholder="https://ko-fi.com/yourname" value={donate ?? d.donate} onChange={(e) => setDonate(e.target.value)} aria-label={tr("admins:admins.donateLink")} />
              {donate !== null && donate !== d.donate && <BusyButton className="btn primary" busy={busy("donate")} label={tr("admins:admins.save")} busyLabel={tr("admins:admins.saving")} onClick={saveDonate} />}
            </div>
          </div>
          <Perk label={tr("admins:admins.freeArmorAndHelmet")} note={tr("admins:admins.everySpawn")} on={d.perks.armor} busy={busy("perk:armor")} set={(v) => setPerks({ armor: v })} />
          <Perk label={tr("admins:admins.defuseKit")} note={tr("admins:admins.forVipsOnTheCt")} on={d.perks.defuse} busy={busy("perk:defuse")} set={(v) => setPerks({ defuse: v })} />
          <Perk label={tr("admins:admins.freeGrenades")} note={tr("admins:admins.heFlashAndSmokeEach")} on={d.perks.nades} busy={busy("perk:nades")} set={(v) => setPerks({ nades: v })} />
          <div className="setting">
            <span className="name"><Trans t={tr} k="admins:admins.extraMoneyAddedAtThe" components={{ span: <span className="note" /> }} /></span>
            <div className="seg" role="group" aria-label={tr("admins:admins.extraMoney")}>
              {MONEY.map((m) => (
                <button key={m} type="button" aria-pressed={d.perks.money === m} disabled={busy("perk:money")} onClick={() => setPerks({ money: m })}>{m ? `$${m}` : tr("admins:admins.off")}</button>
              ))}
            </div>
          </div>
          <Perk label={tr("admins:admins.vipOnTheScoreboard")} note={tr("admins:admins.theScoreboardsVipColumn")} on={d.perks.tag} busy={busy("perk:tag")} set={(v) => setPerks({ tag: v })} />
          <Perk label={tr("admins:admins.chatTags")} note={tr("admins:admins.aGreenTagInFront")} on={d.perks.chat} busy={busy("perk:chat")} set={(v) => setPerks({ chat: v })} />
          <Perk label={tr("admins:admins.youGetThePerksToo")} note={tr("admins:admins.asTheHostYoureCounted")} on={d.perks.host} busy={busy("perk:host")} set={(v) => setPerks({ host: v })} />
        </div>
        <p className="muted small-note">
          {tr("admins:admins.toKeepThingsFairModes")}
        </p>
        {/* P5: Loner-Strike supporters' VIP, and how /link works */}
        <SupporterVip />
        <LinkHelp compact />
      </div>
      )}
    </div>
  );
}

function Perk({ label, note, on, set, busy }: { label: string; note: string; on: boolean; set: (v: boolean) => void; busy?: boolean }) {
  return (
    <div className="setting">
      <span className="name">{label}<span className="note">{note}</span></span>
      <Switch on={on} onChange={set} label={label} disabled={busy} />
    </div>
  );
}

function Editor({ draft, setDraft, today, onSave, saving }: { draft: Draft; setDraft: (d: Draft | null) => void; today: string; onSave: () => void; saving: boolean }) {
  const set = (p: Partial<Draft>) => setDraft({ ...draft, ...p });
  const validId = STEAMID.test(draft.id.trim().toUpperCase());
  // the form opens above a list that can be long: bring it into view, ready to type
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = box.current;
    if (!el) return;
    el.scrollIntoView({ behavior: "smooth", block: "start" });
    el.querySelector<HTMLInputElement>("input")?.focus({ preventScroll: true });
  }, [draft.was]);
  return (
    <div className="panel editor" ref={box}>
      <h3>{draft.was ? tr("admins:editor.edit", { player: draft.name || draft.was }) : tr("admins:editor.addSomeone")}</h3>
      <div className="editor-grid">
        <label className="field">
          <span>{tr("admins:editor.steamid")}<Info text={tr("admins:editor.aSteamAccountsPermanentId")} /></span>
          <input className="search mono" placeholder={tr("admins:editor.steam0112345")} value={draft.id} onChange={(e) => set({ id: e.target.value })} />
          <small>
            <Trans t={tr} k="admins:editor.theyCanFindItBy" components={{ b: <b /> }} />
            {draft.id && !validId && <span className="err-text"> {tr("admins:editor.thatDoesntLookLikeA")}</span>}
          </small>
        </label>
        <label className="field">
          <span>{tr("admins:editor.name")}</span>
          <input className="search" placeholder={tr("admins:editor.soYouKnowWhoIt")} value={draft.name} maxLength={32} onChange={(e) => set({ name: e.target.value })} />
        </label>
      </div>
      <div className="field">
        <span>{tr("admins:editor.role")}</span>
        <div className="seg" role="group" aria-label={tr("admins:editor.role")}>
          {ROLES().map((r) => (
            <button key={r.id} type="button" aria-pressed={draft.role === r.id} onClick={() => set({ role: r.id })}>{r.name}</button>
          ))}
        </div>
        <small>{ROLES().find((r) => r.id === draft.role)?.what}</small>
      </div>
      <div className="field">
        <span>{tr("admins:editor.howLong")}</span>
        <div className="row">
          <div className="seg" role="group" aria-label={tr("admins:editor.howLong")}>
            <button type="button" aria-pressed={!draft.expires} onClick={() => set({ expires: "" })}>{tr("admins:editor.forGood")}</button>
            {[7, 30, 90, 365].map((n) => (
              <button key={n} type="button" aria-pressed={draft.expires === addDays(today, n)} onClick={() => set({ expires: addDays(today, n) })}>
                {n === 365 ? tr("admins:editor.n1Year") : tr("admins:editor.days", { count: n })}
              </button>
            ))}
          </div>
          <input type="date" className="search date" value={draft.expires} min={today} onChange={(e) => set({ expires: e.target.value })} aria-label={tr("admins:editor.lastDay")} />
        </div>
        <small>{draft.expires ? tr("admins:editor.untilTheEndOf", { date: niceDate(draft.expires, today) }) : tr("admins:editor.noEndDate")}</small>
      </div>
      <label className="field">
        <span>{tr("admins:editor.note")}<Info text={tr("admins:editor.onlyForYouToRemember")} /></span>
        <input className="search" placeholder={tr("admins:editor.likeDonated5OnKo")} value={draft.note} maxLength={120} onChange={(e) => set({ note: e.target.value })} />
      </label>
      <div className="row">
        <BusyButton className="btn primary" busy={saving} disabled={!validId} label={tr("admins:editor.save")} busyLabel={tr("admins:admins.saving")} onClick={onSave} />
        <button className="btn" onClick={() => setDraft(null)}>{tr("admins:editor.cancel")}</button>
      </div>
    </div>
  );
}

// ---- bans and who has joined (the Moderation page) -----------------------------------------

/** What Moderation's Bans and Player history show. On a shared server the owner's app sends
 *  only the bans and who has joined (people stays empty: the admin list is the owner's). */
type ModList = { bans: Ban[]; seen: Seen[]; people: Person[]; today: string };

function useModList() {
  const toast = useToast();
  const shared = isSharedId(targetKey());
  const [d, setD] = useState<ModList | null>(null);
  const [failed, setFailed] = useState("");
  const loaded = useRef(false);
  const load = useCallback(() => {
    const oops = (msg: string) => (loaded.current ? toast(msg, true) : setFailed(msg));
    return getJson<Partial<Data> | { ok: false; error: string }>(shared ? "/api/admins/bans" : "/api/admins")
      .then((r) => {
        if (!("bans" in r) || !r.bans) return oops(("error" in r && r.error) || tr("admins:useModList.couldntLoadTheBans"));
        loaded.current = true;
        setD({ bans: r.bans, seen: r.seen ?? [], people: r.people ?? [], today: r.today ?? "" });
        setFailed("");
        // the Players page's menus read the same list
        if ("people" in r && r.people) setAdminList(r as Data);
      })
      .catch((e) => !isAbort(e) && oops(tr("admins:admins.couldntReachTheApp")));
  }, [shared, toast]);
  useEffect(() => {
    void load();
  }, [load]);
  /** Posts a change. Your own list comes back with the answer; a shared server's owner only says it worked. */
  const send = async (path: string, body: unknown, done?: string) => {
    const r = await postJson<Data | { ok?: boolean; error?: string }>(path, body).catch(() => null);
    if (!r) return toast(tr("admins:admins.couldntReachTheApp"), true), false;
    if ("people" in r) {
      setD({ bans: r.bans, seen: r.seen, people: r.people, today: r.today });
      setAdminList(r);
    } else if (r.ok && !r.error) void load();
    else return toast(r.error ? serverText(r) : tr("admins:admins.couldntSaveThatTryAgain"), true), false;
    if (done) toast(done);
    return true;
  };
  return { d, failed, load, send };
}

/** Same action keys as the Players page, so a ban shows running in both. */
function useAdminActions() {
  const { run, busy } = useActions();
  return {
    act: (what: string, fn: () => Promise<unknown>, label: string) => run(`admins:${targetKey()}:${what}`, fn, label),
    busy: (what: string) => busy(`admins:${targetKey()}:${what}`),
  };
}

/** Banning for good (a Moderator: up to a week), asked first. */
function useBanAsk(send: (path: string, body: unknown, done?: string) => Promise<boolean>) {
  const ask = useConfirm();
  const { act } = useAdminActions();
  return async (id: string, minutes: number, name?: string, after?: () => void) => {
    const player = name || id;
    // in the biggest whole unit: "for 3 hours", "for 1 week"
    const unit = !minutes ? "" : minutes % 10080 === 0 ? "Weeks" : minutes % 1440 === 0 ? "Days" : minutes % 60 === 0 ? "Hours" : "Minutes";
    const per: Record<string, number> = { Weeks: 10080, Days: 1440, Hours: 60 };
    const count = minutes / (per[unit] ?? 1);
    const question = minutes ? tr(`admins:useBanAsk.banFor${unit}`, { player, count }) : tr("admins:useBanAsk.banForGood", { player });
    const timed = minutes ? tr("admins:useBanAsk.timedBanKept") : "";
    if (!(await ask(question + timed, { ok: tr("admins:useBanAsk.ban"), danger: true }))) return;
    await act(`ban:${id.trim()}`, async () => {
      if (await send("/api/admins/ban", { id: id.trim(), minutes }, tr("admins:useBanAsk.banned"))) after?.();
    }, tr("admins:busy.banning", { player: name || id.trim() }));
  };
}

/** Lifting a ban (for good or for a set time), asked first: Bans and Player history. */
function useUnbanAsk(send: (path: string, body: unknown, done?: string) => Promise<boolean>) {
  const ask = useConfirm();
  const { act } = useAdminActions();
  return async (b: Ban, name?: string) => {
    const player = name || b.value;
    if (!(await ask(tr("admins:banList.unban2", { player }), { ok: tr("admins:banList.unban") }))) return;
    await act(`unban:${b.value}`, () => send("/api/admins/unban", { kind: b.kind, value: b.value }, tr("admins:banList.unbanned")), tr("admins:unbanningName", { name: player }));
  };
}

/** How long a ban for a set time has left: "45 min left", "3 h left", "6 days left" */
function timeLeft(min: number): string {
  if (min < 60) return tr("admins:banList.leftMinutes", { count: min });
  if (min < 2 * 1440) return tr("admins:banList.leftHours", { count: Math.ceil(min / 60) });
  return tr("admins:banList.leftDays", { count: Math.ceil(min / 1440) });
}

/** Moderation, Bans: who can't join, banning by SteamID, and lifting a ban. */
export function BanList() {
  const { d, failed, load, send } = useModList();
  const { busy } = useAdminActions();
  const ban = useBanAsk(send);
  const unban = useUnbanAsk(send);
  const mod = sharedRole() === "moderator";
  // a Moderator bans for up to a week (the owner's app holds them to it)
  const times = mod ? BAN_TIMES().filter(([m]) => m > 0) : BAN_TIMES();
  const [banId, setBanId] = useState("");
  const [banTime, setBanTime] = useState(times[0][0]);
  const head = <SectionHead title={tr("admins:banList.bans")} note={tr("admins:banList.peopleWhoCantJoinBan")} />;
  if (!d)
    return (
      <section>
        {head}
        {failed ? <LoadError text={failed} onRetry={() => void load()} /> : <Skeleton rows={3} />}
      </section>
    );
  return (
    <section>
      {head}
      <ShareList list="bans" onShared={() => void load()} />
      <div className="row ban-form">
        <input className="search" placeholder={tr("admins:banList.steamidLikeSteam01")} value={banId} onChange={(e) => setBanId(e.target.value)} aria-label={tr("admins:banList.steamidToBan")} />
        <Info text={tr("admins:banList.findSomeonesSteamidByTyping")} />
        <select value={banTime} onChange={(e) => setBanTime(Number(e.target.value))} aria-label={tr("admins:banList.howLong")}>
          {times.map(([m, l]) => <option key={m} value={m}>{l}</option>)}
        </select>
        <BusyButton className="btn danger" busy={busy(`ban:${banId.trim()}`)} disabled={!STEAMID.test(banId.trim())} label={tr("admins:banList.ban")} busyLabel={tr("admins:banList.banning")} onClick={() => ban(banId, banTime, undefined, () => setBanId(""))} />
      </div>
      <ul className="people">
        {d.bans.map((b) => {
          const who = d.people.find((p) => p.id === b.value) ?? d.seen.find((p) => p.id === b.value);
          return (
            <li key={b.kind + b.value}>
              <div className="person">
                <span className="person-name">{who?.name || <span className="mono">{b.value}</span>}</span>
                <span className="person-sub">
                  {b.kind === "ip" ? tr("admins:banList.ipAddress") : tr("admins:banList.steamid")}{who ? <> · <span className="mono">{b.value}</span></> : null}{" "}
                  {b.left != null ? `· ${timeLeft(b.left)}` : tr("admins:banList.forGood")}
                  {b.by ? tr("admins:banList.byName", { name: b.by }) : ""}
                </span>
              </div>
              {!mod && (
                <BusyButton
                  busy={busy(`unban:${b.value}`)}
                  label={tr("admins:banList.unban")}
                  busyLabel={tr("admins:banList.unbanning")}
                  onClick={() => unban(b, who?.name)}
                />
              )}
            </li>
          );
        })}
        {!d.bans.length && <li className="empty">{tr("admins:banList.nobodyIsBanned")}</li>}
      </ul>
      <p className="muted small-note">
        {tr("admins:banList.timedBansListed")}
        {mod ? tr("admins:banList.moderatorsBanForUpTo") : ""}
      </p>
    </section>
  );
}

/** Moderation, Player history: everyone who's joined, newest first, with a ban and (your own) a role in one click. */
export function PlayerHistory() {
  const ask = useConfirm();
  const { d, failed, load, send } = useModList();
  const { act, busy } = useAdminActions();
  const ban = useBanAsk(send);
  const unban = useUnbanAsk(send);
  const live = useGameState().state;
  const data = live?.online ? live : null;
  const role = sharedRole();
  const [q, setQ] = useState("");
  const head = <SectionHead title={tr("admins:playerHistory.playerHistory")} note={role ? tr("admins:playerHistory.everyoneWhosJoinedNewestFirst") : tr("admins:playerHistory.everyoneWhosJoinedNewestFirst2")} />;
  if (!d)
    return (
      <section>
        {head}
        {failed ? <LoadError text={failed} onRetry={() => void load()} /> : <Skeleton rows={4} />}
      </section>
    );

  const grant = async (pl: { steamid: string; name: string }, r: Role, days?: number) => {
    const existing = d.people.find((p) => p.id === pl.steamid);
    // admin powers are worth a second look before they're handed out
    if (r === "owner" && !(await ask(tr("admins:playerHistory.makeAnOwnerOwnersCan", { name: pl.name }), { ok: tr("admins:playerHistory.makeOwner") }))) return;
    if (r === "admin" && !(await ask(tr("admins:playerHistory.makeAnAdminAdminsCan", { name: pl.name }), { ok: tr("admins:playerHistory.makeAdmin") }))) return;
    act(`grant:${pl.steamid}`, () => send(
      "/api/admins/person",
      { id: pl.steamid, name: existing?.name || pl.name, role: r, expires: days ? addDays(d.today, days) : null, note: existing?.note ?? "", was: existing?.id },
      r === "vip" ? (days ? tr("admins:vip.forDays", { name: pl.name, count: days }) : tr("admins:vip.now", { name: pl.name })) : tr(r === "admin" ? "admins:vip.nowAdmin" : r === "owner" ? "admins:vip.nowOwner" : "admins:vip.nowModerator", { name: pl.name }),
    ), tr("admins:busy.givingRole", { player: pl.name }));
  };

  // who's playing now first, then everyone who's been here
  const humans = data ? data.players.filter((p) => !p.bot && !p.host && !!p.steamid && STEAMID.test(p.steamid)) : [];
  const players = [
    ...humans.map((h) => {
      const s = d.seen.find((x) => x.id === h.steamid);
      return { id: h.steamid!, name: h.name, aka: s?.aka ?? [], last: s?.last ?? 0, visits: s?.visits ?? 1, online: true };
    }),
    ...d.seen.filter((x) => !humans.some((h) => h.steamid === x.id)).map((x) => ({ ...x, online: false })),
  ];
  return (
    <section>
      {head}
      <input className="search full" type="search" placeholder={tr("admins:playerHistory.searchNamesOrSteamids")} value={q} onChange={(e) => setQ(e.target.value)} aria-label={tr("admins:playerHistory.searchPlayers")} />
      <ul className="people">
        {players
          .filter((pl) => !q.trim() || `${pl.name} ${pl.aka.join(" ")} ${pl.id}`.toLowerCase().includes(q.trim().toLowerCase()))
          .slice(0, 200)
          .map((pl) => {
            const listed = d.people.find((p) => p.id === pl.id);
            const banEntry = d.bans.find((b) => b.kind === "id" && b.value === pl.id);
            const banned = !!banEntry;
            return (
              <li key={pl.id}>
                <div className="person">
                  <span className="person-name">
                    <bdi>{pl.name}</bdi>
                    {pl.online && <i className="role-badge online">{tr("admins:playerHistory.playingNow")}</i>}
                    {listed && <i className={`role-badge ${listed.role}`}>{roleName(listed.role)}</i>}
                    {banEntry && <i className="role-badge banned">{banEntry.left != null ? tr("admins:playerHistory.bannedLeft", { left: timeLeft(banEntry.left) }) : tr("admins:playerHistory.banned")}</i>}
                  </span>
                  <span className="person-sub">
                    <span className="mono">{pl.id}</span>
                    {pl.last ? tr(pl.online ? "admins:playerHistory.joined" : "admins:playerHistory.lastSeen", { ago: ago(pl.last), count: pl.visits }) : ""}
                    {pl.aka.length > 0 && tr("admins:playerHistory.also", { names: pl.aka.slice(0, 3).join(", ") })}
                  </span>
                </div>
                <div className="row">
                  {/* roles on a shared server are its owner's (a banned player can't use one: Unban first) */}
                  {!role && (
                    <select
                      value=""
                      disabled={banned || busy(`grant:${pl.id}`)}
                      title={banned ? tr("admins:playerHistory.unbanFirst") : undefined}
                      aria-busy={busy(`grant:${pl.id}`)}
                      aria-label={tr("admins:busy.giveRole", { player: pl.name })}
                      onChange={(e) => {
                        const g = GIVE().find((x) => x.key === e.target.value);
                        if (g) grant({ steamid: pl.id, name: pl.name }, g.role, g.days);
                      }}
                    >
                      <option value="">{listed ? tr("admins:playerHistory.changeRole") : tr("admins:playerHistory.giveARole")}</option>
                      {GIVE().map((g) => <option key={g.key} value={g.key}>{g.label}</option>)}
                    </select>
                  )}
                  {banEntry && role !== "moderator" && (
                    <BusyButton busy={busy(`unban:${pl.id}`)} label={tr("admins:banList.unban")} busyLabel={tr("admins:banList.unbanning")} onClick={() => unban(banEntry, pl.name)} />
                  )}
                  {!banned && (
                    <BusyButton
                      className="btn danger"
                      busy={busy(`ban:${pl.id}`)}
                      label={role === "moderator" ? tr("admins:playerHistory.banForAWeek") : tr("admins:playerHistory.ban")}
                      busyLabel={tr("admins:banList.banning")}
                      onClick={() => ban(pl.id, role === "moderator" ? 10080 : 0, pl.name)}
                    />
                  )}
                </div>
              </li>
            );
          })}
        {!players.length && <li className="empty">{role && !d.today ? tr("admins:playerHistory.whoHasJoinedIsKept") : tr("admins:playerHistory.nobodyHasJoinedYetPeople")}</li>}
      </ul>
      <p className="muted small-note">
        {tr("admins:playerHistory.onlyPeopleJoiningThroughSteam")}
      </p>
    </section>
  );
}
