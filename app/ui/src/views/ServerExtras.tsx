import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useModeGroups } from "../modeGroups";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { SideNav, type SideNavGroup } from "../SideNav";
import { getJson, isAbort, isSharedId, ON_THIS_COMPUTER, postJson, targetKey, useActions, useQueuedSave } from "../api";
import { ownMaps, useAppInfo, useServers } from "../queries";
import { useDirty, useNav } from "../store";
import type { MapInfo } from "../types";
import { BusyButton, Info, LoadError, OptionsInfo, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { NeedsSetup, setupPlace } from "./MatchMode";
import { ShareList } from "./ShareList";
import { FastdlMirror } from "./FastdlMirror";
import { ChatWords } from "./ChatWords";
import { RotationMaps } from "./MapCopy";
import { openTab, takeSub, TabLink } from "./goto";
import { tr, Trans, serverText } from "../i18n";
import { modeDescOf, modeName as shownMode } from "../gameText";

type Color = "default" | "green" | "red" | "blue" | "grey";
type Ad = { text: string; color: Color };
/** Modes A to Z, for the pickers. */
/** Modes sorted by the name shown (translated). */

type Settings = {
  rotation_random: boolean;
  rtv_cycle: boolean;
  ads: { on: boolean; minutes: number; random: boolean; prefix: string; messages: Ad[]; credit: boolean };
  afk: { on: boolean; spec: number; kick: number };
  ping: { on: boolean; max: number; checks: number };
  fastdl: string;
  joins: { on: boolean; country: boolean; skip_bots: boolean };
  votes: { kick: boolean; ban: boolean; percent: number; min_players: number; ban_minutes: number; cooldown: number; kick_bots: boolean };
  empty: { on: boolean; minutes: number; map: string; mode: string };
};
type Data = {
  settings: Settings;
  /** main_error: the main rotation couldn't be read (a server on another machine that didn't answer) */
  rotation: { file: string; main: string[]; main_error?: string | null; modes: Record<string, string[]> };
  modes: { id: string; name: string }[];
  current_mode: string;
  plugin: boolean;
  dedicated: boolean;
  geoip: boolean;
  schedule: { on: boolean; time: string; needs_app?: boolean } | null;
};
type Reply = Data | { ok: false; error: string };
const failed = (r: Reply | { error?: string }): r is { ok: false; error: string } => "error" in r && !!r.error;

const COLORS = (): { id: Color; name: string; css: string }[] => ([
  { id: "default", name: tr("serverExtras:colors.normal"), css: "var(--chat-default)" },
  { id: "green", name: tr("serverExtras:colors.green"), css: "var(--chat-green)" },
  { id: "red", name: tr("serverExtras:colors.red"), css: "var(--chat-red)" },
  { id: "blue", name: tr("serverExtras:colors.blue"), css: "var(--chat-blue)" },
  { id: "grey", name: tr("serverExtras:colors.gray"), css: "var(--chat-grey)" },
]);
const PLACEHOLDERS = (): [string, string][] => ([
  ["{server}", tr("serverExtras:placeholders.theServersName")],
  ["{map}", tr("serverExtras:placeholders.theMap")],
  ["{nextmap}", tr("serverExtras:placeholders.theNextMap")],
  ["{players}", tr("serverExtras:placeholders.players")],
  ["{timeleft}", tr("serverExtras:placeholders.timeLeftOnTheMap")],
]);
const SAMPLE = (): Record<string, string> => ({ "{server}": tr("serverExtras:sample.fridayNightFrags"), "{map}": "de_dust2", "{nextmap}": "cs_office", "{players}": "9/16", "{timeleft}": "12:30" });
const EXAMPLES = () => ([tr("serverExtras:examples.joinOurDiscordDiscordGg"), tr("serverExtras:examples.rulesNoCheatingNoSpawn"), tr("serverExtras:examples.sayRtvToVoteFor"), tr("serverExtras:examples.likeTheServerSayDonate")]);
const MINUTES = [1, 2, 3, 5, 10, 15];
const AFK_SPEC = [60, 90, 120, 180, 300];
const AFK_KICK = [0, 60, 120, 180, 300];
const PING_MAX = [150, 200, 250, 300, 400];
const PING_CHECKS = [3, 5, 10];
const VOTE_PERCENT = [51, 60, 66, 75];
const VOTE_MIN = [2, 3, 4, 6];
const BAN_MINUTES = [15, 30, 60, 180, 1440];
const VOTE_COOLDOWN = [0, 2, 3, 5, 10];
const EMPTY_MINUTES = [2, 5, 10, 30];
const MAP_NAME = /^[A-Za-z0-9_.$-]{1,31}$/;
const URL_OK = /^https?:\/\/[^\s/."'`;\\<>{}|^][^\s"'`;\\<>{}|^]*$/;

const mins = (m: number) => (m >= 60 && m % 60 === 0 ? tr("serverExtras:units.hours", { count: m / 60 }) : tr("common:units.min", { n: m }));
const secs = (s: number) => (s < 60 ? tr("common:units.sec", { n: s }) : s % 60 ? tr("common:units.minSec", { min: Math.floor(s / 60), sec: s % 60 }) : tr("common:units.min", { n: s / 60 }));

/** Small line icons (no arrow characters in the copy). */
function Glyph({ d }: { d: string }) {
  return (
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2} strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}
/** Action keys for this page, per game or server. */
const xk = (what: string) => `extras:${targetKey()}:${what}`;

const UP = () => ("M6 15l6-6 6 6");
const DOWN = () => ("M6 9l6 6 6-6");
const CROSS = () => ("M6 6l12 12M18 6L6 18");

/** Map rotation, chat messages, away and ping kicks, and fast downloads for the game or server being managed. */
type ExtrasTab = "rotation" | "chat" | "commands" | "kickers" | "people" | "schedule" | "downloads";
const EXTRAS_TABS = (): [ExtrasTab, string][] => ([
  ["rotation", tr("serverExtras:extrasTabs.mapRotation")],
  ["chat", tr("serverExtras:extrasTabs.chatMessages")],
  ["commands", tr("serverExtras:chatWords.title")],
  ["kickers", tr("serverExtras:kickers.awayPing")],
  ["people", tr("serverExtras:extrasTabs.joinsVotes")],
  ["schedule", tr("serverExtras:extrasTabs.whenItEmpties")],
  ["downloads", tr("serverExtras:extrasTabs.fastDownloads")],
]);

/** The parts in the list, grouped: the maps, the chat, the people */
const EXTRAS_GROUPS = (): SideNavGroup[] => {
  const label = Object.fromEntries(EXTRAS_TABS());
  const items = (ids: ExtrasTab[]) => ids.map((id) => ({ id, label: label[id] }));
  return [
    { id: "maps", label: tr("serverExtras:extrasGroups.maps"), items: items(["rotation", "schedule", "downloads"]) },
    { id: "chat", label: tr("serverExtras:extrasGroups.chat"), items: items(["chat", "commands"]) },
    { id: "players", label: tr("serverExtras:extrasGroups.players"), items: items(["kickers", "people"]) },
  ];
};

export function ServerExtras({ target }: { target: string }) {
  const toast = useToast();
  const ask = useConfirm();
  // unsaved changes on the open tab (a rotation or the chat messages)
  const dirty = useRef(false);
  const [anyDirty, setAnyDirty] = useState(false);
  const markDirty = useCallback((v: boolean) => {
    dirty.current = v;
    setAnyDirty(v);
  }, []);
  // a server's tab bar asks too
  useDirty("extras", anyDirty);
  const [d, setD] = useState<Data | null>(null);
  const [error, setError] = useState("");
  const [maps, setMaps] = useState<MapInfo[]>([]);
  // bumped when the chat messages start coming from a shared list: load everything again
  const [version, setVersion] = useState(0);
  const [tab, setTabRaw] = useState<ExtrasTab>(() => {
    const asked = takeSub(EXTRAS_TABS().map(([id]) => id));
    if (asked) return asked;
    try {
      const t = localStorage.getItem("ls.extrasTab") as ExtrasTab;
      return EXTRAS_TABS().some(([id]) => id === t) ? t : "rotation";
    } catch {
      return "rotation";
    }
  });
  const setTab = async (t: ExtrasTab) => {
    if (t === tab) return;
    if (dirty.current && !(await ask(tr("serverExtras:serverExtras.leaveWithoutSavingYourChanges"), { ok: tr("serverExtras:serverExtras.leave") }))) return;
    dirty.current = false;
    setTabRaw(t);
    try {
      localStorage.setItem("ls.extrasTab", t);
    } catch {
      /* private window */
    }
  };

  useEffect(() => {
    setD(null);
    setError("");
    getJson<Reply>("/api/extras")
      .then((r) => (failed(r) ? setError(serverText(r)) : setD(r)))
      .catch((e) => !isAbort(e) && setError(tr("serverExtras:serverExtras.couldntReachTheApp")));
  }, [target, version]);
  // (again after maps were copied over or removed for a rotation)
  const [mapsVersion, setMapsVersion] = useState(0);
  const mapsChanged = useCallback(() => setMapsVersion((v) => v + 1), []);
  useEffect(() => {
    getJson<MapInfo[]>(`/api/maps${mapsVersion ? "?refresh=1" : ""}`)
      // the server's own game's maps: a rotation never offers the other game's
      .then((m) => setMaps(Array.isArray(m) ? ownMaps(m) : []))
      .catch(() => setMaps([]));
  }, [target, version, mapsVersion]);

  const queue = useQueuedSave<Settings>();
  /** Sends one change; the reply is the new state. */
  const send = async (path: string, body: unknown, done?: string) => {
    const r = await postJson<Reply>(path, body).catch(() => ({ ok: false as const, error: tr("serverExtras:serverExtras.couldntReachTheApp") }));
    if (failed(r)) {
      toast(serverText({ ...r }), true);
      return false;
    }
    setD(r);
    if (done) toast(done);
    return true;
  };
  /** A change is applied to the settings as they'll be when its turn comes (not as they
   *  were drawn), so two quick changes in the same group both stick. */
  const saveSettings: SaveSettings = (s, done) =>
    d ? queue(d.settings, (cur) => ({ ...cur, ...(typeof s === "function" ? s(cur) : s) }), (full) => send("/api/extras/settings", full, done)) : Promise.resolve(false);

  const head = <SectionHead docs="rotation" title={tr("serverExtras:serverExtras.rotationExtras")} note={tr("serverExtras:serverExtras.mapRotationChatMessagesAway")} />;
  if (error)
    return (
      <div className="stack narrow extras">
        {head}
        <LoadError text={error} onRetry={() => setVersion((v) => v + 1)} />
      </div>
    );
  if (!d)
    return (
      <div className="stack narrow extras">
        {head}
        <Skeleton rows={6} />
      </div>
    );

  return (
    <div className="stack extras">
      {head}
      {!d.plugin && (
        <NeedsSetup text={tr("serverExtras:serverExtras.thisGameIsMissingThe")} after={tr("serverExtras:savedUntilThen")} />
      )}
      {/* its parts down the left, in three groups (inside a server's page: under its Rotation & extras) */}
      <SideNav className="extras-nav" viewClassName="stack narrow" label={tr("serverExtras:serverExtras.rotationAndChatSections")} current={tab} onPick={(id) => void setTab(id as ExtrasTab)} groups={EXTRAS_GROUPS()}>
      {tab === "rotation" && <Rotation key={`rot-${target}`} d={d} maps={maps} send={send} saveSettings={saveSettings} onDirty={markDirty} server={target !== "local" && !isSharedId(target) && ON_THIS_COMPUTER ? target : null} onMapsChanged={mapsChanged} />}
      {tab === "chat" && <Messages key={`ads-${target}-${version}`} d={d} saveSettings={saveSettings} onShared={() => setVersion((v) => v + 1)} onDirty={markDirty} />}
      {tab === "commands" && <ChatWords key={`cw-${target}`} onDirty={markDirty} />}
      {tab === "kickers" && <Kickers d={d} saveSettings={saveSettings} />}
      {tab === "people" && <JoinsVotes d={d} saveSettings={saveSettings} />}
      {tab === "schedule" && <Schedule key={`sched-${target}`} d={d} maps={maps} send={send} saveSettings={saveSettings} />}
      {tab === "downloads" && <FastDownloads key={`dl-${target}`} d={d} saveSettings={saveSettings} />}
      </SideNav>
    </div>
  );
}

/** A change: the fields to set, or a function of the settings returning them (for nested
 *  groups: `(cur) => ({ ping: { ...cur.ping, max: 200 } })`). */
type SaveSettings = (s: Partial<Settings> | ((cur: Settings) => Partial<Settings>), done?: string) => Promise<boolean>;

/** Tells the page whether this tab has unsaved changes, so switching tabs can ask first. */
function useReportDirty(dirty: boolean, onDirty: (v: boolean) => void) {
  useEffect(() => onDirty(dirty), [dirty, onDirty]);
  useEffect(() => () => onDirty(false), [onDirty]);
}

// ---- map rotation -------------------------------------------------------------------

// Modes played on maps made for them: without a list of their own they rotate through those
// automatically (gamemodes.amxx's gm_modes_rotation), not the main rotation
const OWN_MAP_MODES = new Set(["kreedz", "surf", "soccerjam", "basebuilder", "deathrun", "deathrace", "fun", "race", "jailbreak", "zombie", "zp5", "ze", "hns", "hns_chase", "paintball"]);

/** `server`: a server whose maps can come from your game (the computer's window only). */
function Rotation({ d, maps, send, saveSettings, onDirty, server, onMapsChanged }: { d: Data; maps: MapInfo[]; send: (p: string, b: unknown, done?: string) => Promise<boolean>; saveSettings: SaveSettings; onDirty: (v: boolean) => void; server: string | null; onMapsChanged: () => void }) {
  const modeGroups = useModeGroups();
  const qc = useQueryClient();
  const ask = useConfirm();
  const { run, busy } = useActions();
  // opens on the rotation in use: the mode being played when it has its own list, or plays on maps
  // made for it (Zombie Escape's, which also lists the ones the server lacks), else the main one
  const [scope, setScope] = useState(() => (d.current_mode && (d.rotation.modes[d.current_mode] || OWN_MAP_MODES.has(d.current_mode)) && d.modes.some((m) => m.id === d.current_mode) ? d.current_mode : ""));
  const [draft, setDraft] = useState<string[] | null>(null);
  const [query, setQuery] = useState("");
  const dragFrom = useRef<number | null>(null);
  const [dragOver, setDragOver] = useState<number | null>(null);

  const own = scope ? d.rotation.modes[scope] : d.rotation.main;
  const saved = own ?? [];
  const list = draft ?? saved;
  const dirty = draft !== null && draft.join("\n") !== saved.join("\n");
  useReportDirty(dirty, onDirty);
  const modeName = (id: string) => ((m) => (m ? shownMode(m) : id))(d.modes.find((m) => m.id === id));
  const installed = useMemo(() => new Set(maps.map((m) => m.name.toLowerCase())), [maps]);
  // (maps that crash the game while they load: never saved in a rotation)
  const broken = useMemo(() => new Set(maps.filter((m) => m.broken).map((m) => m.name.toLowerCase())), [maps]);
  const inList = new Set(list.map((m) => m.toLowerCase()));
  const q = query.trim().toLowerCase();
  const matches = q
    ? maps
        .filter((m) => !m.broken && !inList.has(m.name.toLowerCase()) && MAP_NAME.test(m.name) && (m.name.toLowerCase().includes(q) || (m.title ?? "").toLowerCase().includes(q)))
        .slice(0, 12)
    : [];

  const edit = (next: string[]) => setDraft(next);
  const move = (from: number, to: number) => {
    if (to < 0 || to >= list.length || from === to) return;
    const next = [...list];
    const [m] = next.splice(from, 1);
    next.splice(to, 0, m);
    edit(next);
  };
  const add = (name: string) => {
    if (inList.has(name.toLowerCase())) return;
    edit([...list, name]);
  };
  const shuffle = () => {
    const next = [...list];
    for (let i = next.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [next[i], next[j]] = [next[j], next[i]];
    }
    edit(next);
  };
  const pickScope = async (s: string) => {
    if (dirty && !(await ask(tr("serverExtras:rotation.leaveWithoutSavingYourChanges"), { ok: tr("serverExtras:rotation.leave") }))) return;
    setScope(s);
    setDraft(null);
    setQuery("");
  };
  const rotKey = (what: string) => xk(`rotation:${scope || "main"}:${what}`);
  const rotBusy = busy(rotKey("save")) || busy(rotKey("drop"));
  const save = () => run(rotKey("save"), async () => {
    if (await send("/api/extras/rotation", { mode: scope, maps: list }, tr("serverExtras:rotation.rotationSavedItCountsFrom"))) {
      setDraft(null);
      // (a server on this computer may be getting the rotation's maps from your game now)
      if (server) void qc.invalidateQueries({ queryKey: ["setupJob"] });
    }
  }, (scope ? tr("serverExtras:rotation.savingMode", { mode: modeName(scope) }) : tr("serverExtras:rotation.saving")));
  const dropOwn = async () => {
    const back = OWN_MAP_MODES.has(scope) ? tr("serverExtras:rotation.theMapsMadeForIt") : tr("serverExtras:rotation.theMainRotation");
    if (!(await ask(tr("serverExtras:rotation.removeSOwnListIt", { mode: modeName(scope), fallback: back }), { ok: tr("serverExtras:rotation.remove"), danger: true }))) return;
    await run(rotKey("drop"), async () => {
      if (await send("/api/extras/rotation", { mode: scope, maps: [] }, tr("serverExtras:rotationBack", { mode: modeName(scope), back }))) setDraft(null);
    }, tr("serverExtras:rotation.removingSOwnRotation", { modeName: modeName(scope) }));
  };
  const missing = list.filter((m) => maps.length > 0 && !installed.has(m.toLowerCase()));
  // the list a mode comes with (configs/gamemodes/maps/<mode>.txt): the one it plays without its own
  const builtInQ = useQuery({
    queryKey: ["modeMaps", server, scope],
    queryFn: () => getJson<string[]>(`/api/modes/${encodeURIComponent(scope)}/maps`).then((l) => (Array.isArray(l) ? l : [])),
    enabled: !!server && !!scope && !own,
    staleTime: 60000,
  });
  // the rotation in use, as saved (a draft isn't on the server yet)
  const inUse = scope ? own ?? builtInQ.data ?? [] : d.rotation.main;

  return (
    <section>
      <SectionHead
        title={tr("serverExtras:rotation.mapRotation")}
        note={
          <>
            {d.settings.rotation_random ? tr("serverExtras:rotation.whenAMapsTimeRuns") : tr("serverExtras:rotation.whenAMapsTimeRuns2")} <Trans t={tr} k="serverExtras:rotation.aMapVoteStillWins" components={{ b: <b /> }} />
          </>
        }
      />
      <div className="panel stack-tight">
        <label className="field rot-scope">
          <span>{tr("serverExtras:rotation.whichRotation")}<Info text={tr("serverExtras:rotation.theMainRotationIsUsed")} /></span>
          <span className="select-with-info">
          <select value={scope} onChange={(e) => pickScope(e.target.value)} aria-label={tr("serverExtras:rotation.whichRotation")}>
            <option value="">{tr("serverExtras:rotation.mainRotationEveryMode", { file: d.rotation.file })}</option>
            {/* (in their groups, as every mode list: modeGroups.ts) */}
            {modeGroups.group(d.modes, (m) => m).map((g) => {
              const opts = g.items.map((m) => (
                <option key={m.id} value={m.id}>
                  {shownMode(m)}
                  {d.rotation.modes[m.id] ? tr("serverExtras:rotation.ownList") : ""}
                  {m.id === d.current_mode ? tr("serverExtras:rotation.playingNow") : ""}
                </option>
              ));
              return g.id ? <optgroup key={g.id} label={g.label}>{opts}</optgroup> : opts;
            })}
          </select>
          <OptionsInfo
            name={tr("serverExtras:rotation.whichRotation")}
            current={scope}
            options={[{ value: "", label: tr("serverExtras:rotation.mainRotationEveryMode", { file: d.rotation.file }) }, ...modeGroups.group(d.modes, (m) => m).flatMap((g) => g.items.map((m) => ({ value: m.id, label: shownMode(m), note: modeDescOf(m.id), group: g.label || undefined })))]}
          />
          </span>
          <small>
            {scope
              ? own
                ? tr("serverExtras:rotation.whileIsOnTheNext", { modeName: modeName(scope) })
                : OWN_MAP_MODES.has(scope)
                  ? tr("serverExtras:rotation.picksMapsThatSuitIt", { modeName: modeName(scope) })
                  : tr("serverExtras:rotation.usesTheMainRotationGive", { modeName: modeName(scope) })
              : tr("serverExtras:rotation.usedByModesPlayedOn")}
          </small>
        </label>

        {scope && !own && draft === null ? (
          <div className="row">
            <button className="btn" onClick={() => setDraft([])}>{tr("serverExtras:rotation.giveItsOwnList", { modeName: modeName(scope) })}</button>
          </div>
        ) : (
          <>
            {!scope && d.rotation.main_error ? (
              <p className="inline-error" role="alert" data-testid="rot-main-error">{tr("serverExtras:rotation.refreshThePageToTry", { error: serverText(d.rotation, "main_error") })}</p>
            ) : list.length === 0 ? (
              <p className="muted rot-empty">{tr("serverExtras:rotation.noMapsYetAddSome")}</p>
            ) : (
              <ol className="rot-list" aria-label={tr("serverExtras:rotation.mapsInTheRotation")}>
                {list.map((m, i) => (
                  <li
                    key={`${i}-${m}`}
                    className={`rot-item${dragOver === i ? " drop" : ""}`}
                    draggable
                    onDragStart={(e) => {
                      dragFrom.current = i;
                      e.dataTransfer.effectAllowed = "move";
                    }}
                    onDragOver={(e) => {
                      e.preventDefault();
                      setDragOver(i);
                    }}
                    onDragLeave={() => setDragOver((o) => (o === i ? null : o))}
                    onDrop={(e) => {
                      e.preventDefault();
                      if (dragFrom.current !== null) move(dragFrom.current, i);
                      dragFrom.current = null;
                      setDragOver(null);
                    }}
                    onDragEnd={() => {
                      dragFrom.current = null;
                      setDragOver(null);
                    }}
                  >
                    <span className="rot-n">{i + 1}</span>
                    <span className="rot-name">
                      {m}
                      {maps.length > 0 && !installed.has(m.toLowerCase()) && <span className="err-text"> {tr("serverExtras:rotation.notInstalled")}</span>}
                      {broken.has(m.toLowerCase()) && <span className="err-text" data-testid="rot-broken"> {tr("serverExtras:rotation.crashesOnLoad")}</span>}
                    </span>
                    <span className="rot-actions">
                      <button className="btn icon" aria-label={tr("serverExtras:labels.moveMapUp", { map: m })} disabled={i === 0} onClick={() => move(i, i - 1)}><Glyph d={UP()} /></button>
                      <button className="btn icon" aria-label={tr("serverExtras:labels.moveMapDown", { map: m })} disabled={i === list.length - 1} onClick={() => move(i, i + 1)}><Glyph d={DOWN()} /></button>
                      <button className="btn icon" aria-label={tr("serverExtras:labels.removeMap", { map: m })} onClick={() => edit(list.filter((_, j) => j !== i))}><Glyph d={CROSS()} /></button>
                    </span>
                  </li>
                ))}
              </ol>
            )}

            <label className="field rot-add">
              <span>{tr("serverExtras:rotation.addAMap")}</span>
              <input className="search" placeholder={tr("serverExtras:rotation.typePartOfAMaps")} value={query} onChange={(e) => setQuery(e.target.value)} spellCheck={false} />
            </label>
            {q && (
              <div className="chips rot-matches">
                {matches.length ? (
                  matches.map((m) => (
                    <button key={m.name} className="chip" onClick={() => add(m.name)} title={m.title || undefined}>
                      {m.name}
                    </button>
                  ))
                ) : (
                  <span className="muted">{tr("serverExtras:rotation.noInstalledMapMatchesOr")}</span>
                )}
              </div>
            )}
            {missing.length > 0 && (
              <div className="row rot-missing">
                <p className="err-text">
                  {tr("serverExtras:rotation.missing", { count: missing.length })}
                </p>
                <button className="btn small" onClick={() => edit(list.filter((m) => installed.has(m.toLowerCase())))}>
                  {tr("serverExtras:rotation.removeMissing", { count: missing.length })}
                </button>
              </div>
            )}

            <div className="row">
              <BusyButton className="btn primary" busy={busy(rotKey("save"))} disabled={rotBusy || !dirty || missing.length > 0 || list.some((m) => broken.has(m.toLowerCase())) || (!scope && (list.length === 0 || !!d.rotation.main_error))} label={tr("serverExtras:rotation.saveRotation")} busyLabel={tr("serverExtras:rotation.saving")} onClick={save} />
              <button className="btn" disabled={list.length < 2} onClick={shuffle}>{tr("serverExtras:rotation.shuffle")}</button>
              {dirty && <button className="btn" onClick={() => setDraft(null)}>{tr("serverExtras:rotation.undoChanges")}</button>}
              {scope && own && <BusyButton className="btn danger push" busy={busy(rotKey("drop"))} disabled={rotBusy} label={OWN_MAP_MODES.has(scope) ? tr("serverExtras:rotation.useTheMapsMadeFor") : tr("serverExtras:rotation.useTheMainRotation")} busyLabel={tr("serverExtras:rotation.removing")} onClick={dropOwn} />}
            </div>
            <p className="muted small-note">
              {d.settings.rotation_random ? tr("serverExtras:rotation.withRandomOrderOnThe") : tr("serverExtras:rotation.dragMapsToReorderThem")} {tr("serverExtras:rotation.mapCount", { count: list.length })}
            </p>
          </>
        )}
        {server && <RotationMaps key={scope || "main"} server={server} maps={inUse} installed={installed} onChanged={onMapsChanged} />}
      </div>
      <div className="settings">
        <Toggle
          label={tr("serverExtras:rotation.randomOrder")}
          note={tr("serverExtras:rotation.theNextMapIsA")}
          on={d.settings.rotation_random}
          set={(v) => saveSettings({ rotation_random: v })}
        />
        <Toggle
          label={tr("serverExtras:rotation.mapVotesUseTheRotation")}
          note={tr("serverExtras:rotation.whenPlayersVoteForThe")}
          on={d.settings.rtv_cycle}
          set={(v) => saveSettings({ rtv_cycle: v })}
        />
      </div>
    </section>
  );
}

// ---- chat messages --------------------------------------------------------------------

function Messages({ d, saveSettings, onShared, onDirty }: { d: Data; saveSettings: SaveSettings; onShared: () => void; onDirty: (v: boolean) => void }) {
  const ads = d.settings.ads;
  const { run, busy } = useActions();
  const pick = (what: string, p: Partial<typeof ads>, label: string) => run(xk(`ads:${what}`), () => saveSettings((cur) => ({ ads: { ...cur.ads, ...p } })), label);
  const [draft, setDraft] = useState<{ prefix: string; messages: Ad[] } | null>(null);
  const [focus, setFocus] = useState(0);
  const cur = draft ?? { prefix: ads.prefix, messages: ads.messages };
  const dirty = draft !== null && JSON.stringify(draft) !== JSON.stringify({ prefix: ads.prefix, messages: ads.messages });
  useReportDirty(dirty, onDirty);
  const set = (p: Partial<typeof cur>) => setDraft({ ...cur, ...p });
  const setMsg = (i: number, p: Partial<Ad>) => set({ messages: cur.messages.map((m, j) => (j === i ? { ...m, ...p } : m)) });
  const move = (from: number, to: number) => {
    if (to < 0 || to >= cur.messages.length) return;
    const next = [...cur.messages];
    const [m] = next.splice(from, 1);
    next.splice(to, 0, m);
    set({ messages: next });
    setFocus(to);
  };
  const addMsg = (text = "") => {
    set({ messages: [...cur.messages, { text, color: "default" }] });
    setFocus(cur.messages.length);
  };
  const insert = (ph: string) => {
    if (!cur.messages.length) return addMsg(ph);
    const i = Math.min(focus, cur.messages.length - 1);
    setMsg(i, { text: `${cur.messages[i].text}${cur.messages[i].text.endsWith(" ") || !cur.messages[i].text ? "" : " "}${ph}`.slice(0, 150) });
  };
  const save = () => run(xk("ads:messages"), async () => {
    const messages = cur.messages.map((m) => ({ ...m, text: m.text.trim() })).filter((m) => m.text);
    if (await saveSettings((now) => ({ ads: { ...now.ads, prefix: cur.prefix, messages } }), tr("serverExtras:messages.messagesSaved"))) setDraft(null);
  }, tr("serverExtras:messages.savingChatMessages"));
  const fill = (t: string) => Object.entries(SAMPLE()).reduce((s, [k, v]) => s.split(k).join(v), t);
  const shown = cur.messages.filter((m) => m.text.trim());

  return (
    <section>
      <SectionHead title={tr("serverExtras:messages.chatMessages")} note={tr("serverExtras:messages.messagesThatShowUpIn")} />
      <ShareList list="messages" onShared={onShared} />
      <div className="settings">
        <Toggle label={tr("serverExtras:messages.showMessages")} note={ads.messages.length ? tr("serverExtras:messages.count", { count: ads.messages.length }) : tr("serverExtras:messages.writeSomeBelowFirst")} on={ads.on} set={(v) => saveSettings((cur) => ({ ads: { ...cur.ads, on: v } }))} />
        <Toggle
          label={tr("serverExtras:messages.mentionLonerStrike")}
          note={tr("serverExtras:messages.every20MinutesWhileOther")}
          on={ads.credit ?? true}
          set={(v) => saveSettings((cur) => ({ ads: { ...cur.ads, credit: v } }))}
        />
        <div className="setting">
          <span className="name"><Trans t={tr} k="serverExtras:messages.howOftenOneMessageEach" components={{ span: <span className="note" /> }} /></span>
          <div className="seg" role="group" aria-label={tr("serverExtras:messages.howOften")}>
            {(MINUTES.includes(ads.minutes) ? MINUTES : [...MINUTES, ads.minutes].sort((a, b) => a - b)).map((m) => (
              <button key={m} type="button" aria-pressed={ads.minutes === m} disabled={busy(xk("ads:minutes"))} onClick={() => pick("minutes", { minutes: m }, tr("serverExtras:messages.savingHowOftenMessagesShow"))}>{tr("serverExtras:messages.min", { minutes: m })}</button>
            ))}
          </div>
        </div>
        <div className="setting">
          <span className="name">{tr("serverExtras:messages.order")}</span>
          <div className="seg" role="group" aria-label={tr("serverExtras:messages.order")}>
            <button type="button" aria-pressed={!ads.random} disabled={busy(xk("ads:random"))} onClick={() => pick("random", { random: false }, tr("serverExtras:messages.savingTheMessageOrder"))}>{tr("serverExtras:messages.inOrder")}</button>
            <button type="button" aria-pressed={ads.random} disabled={busy(xk("ads:random"))} onClick={() => pick("random", { random: true }, tr("serverExtras:messages.savingTheMessageOrder"))}>{tr("serverExtras:messages.random")}</button>
          </div>
        </div>
      </div>

      <div className="panel stack-tight ads-edit">
        <label className="field">
          <span>{tr("serverExtras:messages.prefix")}</span>
          <input className="search" maxLength={24} placeholder={tr("serverExtras:messages.server")} value={cur.prefix} onChange={(e) => set({ prefix: e.target.value })} />
          <small>{tr("serverExtras:messages.shownInGreenBeforeEvery")}</small>
        </label>
        {cur.messages.length === 0 && (
          <div className="stack-tight">
            <p className="muted">{tr("serverExtras:messages.noMessagesYetStartFrom")}</p>
            <div className="chips">
              {EXAMPLES().map((e) => (
                <button key={e} className="chip ad-example" onClick={() => addMsg(e)}>{e}</button>
              ))}
            </div>
          </div>
        )}
        <ol className="ad-list" aria-label={tr("serverExtras:messages.messages")}>
          {cur.messages.map((m, i) => (
            <li key={i} className="ad-item">
              <input
                className="search grow"
                maxLength={150}
                value={m.text}
                placeholder={tr("serverExtras:messages.yourMessage")}
                aria-label={tr("serverExtras:labels.message", { number: i + 1 })}
                onFocus={() => setFocus(i)}
                onChange={(e) => setMsg(i, { text: e.target.value })}
              />
              <div className="ad-tools">
                <select value={m.color} aria-label={tr("serverExtras:messages.colorOfMessage", { number: i + 1 })} onChange={(e) => setMsg(i, { color: e.target.value as Color })}>
                  {COLORS().map((c) => <option key={c.id} value={c.id}>{c.name}</option>)}
                </select>
                <button className="btn icon" aria-label={tr("serverExtras:messages.moveMessageUp", { number: i + 1 })} disabled={i === 0} onClick={() => move(i, i - 1)}><Glyph d={UP()} /></button>
                <button className="btn icon" aria-label={tr("serverExtras:messages.moveMessageDown", { number: i + 1 })} disabled={i === cur.messages.length - 1} onClick={() => move(i, i + 1)}><Glyph d={DOWN()} /></button>
                <button className="btn icon" aria-label={tr("serverExtras:messages.removeMessage", { number: i + 1 })} onClick={() => set({ messages: cur.messages.filter((_, j) => j !== i) })}><Glyph d={CROSS()} /></button>
              </div>
            </li>
          ))}
        </ol>
        <div className="row">
          <button className="btn" disabled={cur.messages.length >= 40} onClick={() => addMsg()}>{tr("serverExtras:messages.addAMessage")}</button>
        </div>
        <div className="field">
          <span>{tr("serverExtras:messages.fillIns")}</span>
          <div className="chips">
            {PLACEHOLDERS().map(([k, label]) => (
              <button key={k} className="chip" title={tr("serverExtras:messages.fillsIn", { field: label })} onClick={() => insert(k)}>{k}</button>
            ))}
          </div>
          <small>{tr(ON_THIS_COMPUTER ? "serverExtras:messages.clickOneToAdd" : "serverExtras:messages.tapOneToAdd")}</small>
        </div>
        {shown.length > 0 && (
          <div className="field">
            <span>{tr("serverExtras:messages.preview")}</span>
            <div className="chat-preview" aria-label={tr("serverExtras:messages.howTheMessagesLookIn")}>
              {shown.map((m, i) => (
                <p key={i}>
                  {cur.prefix.trim() && <span style={{ color: "var(--chat-green)" }}>{cur.prefix.trim()} </span>}
                  <span style={{ color: COLORS().find((c) => c.id === m.color)?.css }}>{fill(m.text)}</span>
                </p>
              ))}
            </div>
            <small>{tr("serverExtras:messages.withExampleDetailsRedAnd")}</small>
          </div>
        )}
        <div className="row">
          <BusyButton className="btn primary" busy={busy(xk("ads:messages"))} disabled={!dirty} label={tr("serverExtras:messages.saveMessages")} busyLabel={tr("serverExtras:messages.saving")} onClick={save} />
          {dirty && <button className="btn" onClick={() => setDraft(null)}>{tr("serverExtras:messages.undoChanges")}</button>}
        </div>
      </div>
    </section>
  );
}

// ---- away and ping kicks ------------------------------------------------------------------

function Kickers({ d, saveSettings }: { d: Data; saveSettings: SaveSettings }) {
  const { afk, ping } = d.settings;
  const host = d.dedicated ? "" : tr("serverExtras:kickers.youTheHostNeverAre");
  return (
    <section>
      <SectionHead title={tr("serverExtras:kickers.awayPing")} note={tr("serverExtras:kickers.keepSlotsFreeForPeople", { host })} />
      <div className="settings">
        <Toggle label={tr("serverExtras:kickers.awayPlayers")} note={tr("serverExtras:kickers.someoneWhoDoesntPressA")} on={afk.on} set={(v) => saveSettings((cur) => ({ afk: { ...cur.afk, on: v } }))} />
        {afk.on && (
          <>
            <Choice label={tr("serverExtras:kickers.moveToSpectatorAfter")} note={tr("serverExtras:kickers.ofDoingNothingWhileAlive")} values={AFK_SPEC} current={afk.spec} show={secs} pick={(v) => saveSettings((cur) => ({ afk: { ...cur.afk, spec: v } }))} />
            <Choice
              label={tr("serverExtras:kickers.thenKickAfter")}
              note={tr("serverExtras:kickers.unlessTheyJoinATeam")}
              values={AFK_KICK}
              current={afk.kick}
              show={(v) => (v ? secs(v) : tr("serverExtras:kickers.never"))}
              pick={(v) => saveSettings((cur) => ({ afk: { ...cur.afk, kick: v } }))}
            />
          </>
        )}
        <Toggle label={tr("serverExtras:kickers.highPing")} note={tr("serverExtras:kickers.someoneWhoseConnectionStaysSlow")} on={ping.on} set={(v) => saveSettings((cur) => ({ ping: { ...cur.ping, on: v } }))} />
        {ping.on && (
          <>
            <Choice label={tr("serverExtras:kickers.pingLimit")} note={tr("serverExtras:kickers.theirAveragePingOverThe")} values={PING_MAX} current={ping.max} show={(v) => tr("common:units.ms", { n: v })} pick={(v) => saveSettings((cur) => ({ ping: { ...cur.ping, max: v } }))} />
            <Choice
              label={tr("serverExtras:kickers.kickAfter")}
              note={tr("serverExtras:kickers.checksInARowOver")}
              values={PING_CHECKS}
              current={ping.checks}
              show={(v) => tr("serverExtras:units.checks", { count: v })}
              pick={(v) => saveSettings((cur) => ({ ping: { ...cur.ping, checks: v } }))}
            />
          </>
        )}
      </div>
    </section>
  );
}

// ---- joins and votes ------------------------------------------------------------------------

function JoinsVotes({ d, saveSettings }: { d: Data; saveSettings: SaveSettings }) {
  const { joins, votes } = d.settings;
  const server = useNav((s) => s.server);
  const host = d.dedicated ? "" : tr("serverExtras:youHostSuffix");
  return (
    <>
      <section>
        <SectionHead title={tr("serverExtras:joinsVotes.joinMessages")} note={tr("serverExtras:joinsVotes.aLineInChatWhen")} />
        <div className="settings">
          <Toggle label={tr("serverExtras:joinsVotes.joinAndLeaveMessages")} note={tr("serverExtras:joinsVotes.notOnMapChangesOnly")} on={joins.on} set={(v) => saveSettings((cur) => ({ joins: { ...cur.joins, on: v } }))} />
          {joins.on && (
            <>
              {d.geoip ? (
                <Toggle
                  label={tr("serverExtras:joinsVotes.showTheCountry")}
                  note={tr("serverExtras:joinsVotes.playersOnYourOwnNetwork")}
                  on={joins.country}
                  set={(v) => saveSettings((cur) => ({ joins: { ...cur.joins, country: v } }))}
                />
              ) : (
                <div className="setting">
                  <span className="name">
                    {tr("serverExtras:joinsVotes.country")}<span className="note">{tr("serverExtras:joinsVotes.thisGameDoesntHaveAmx", { setupPlace: setupPlace(server) })}</span>
                  </span>
                </div>
              )}
              <Toggle label={tr("serverExtras:joinsVotes.leaveOutBots")} note={tr("serverExtras:joinsVotes.botsComeAndGoA")} on={joins.skip_bots} set={(v) => saveSettings((cur) => ({ joins: { ...cur.joins, skip_bots: v } }))} />
            </>
          )}
        </div>
      </section>
      <section>
        <SectionHead
          title={tr("serverExtras:joinsVotes.playerVotes")}
          note={tr("serverExtras:joinsVotes.playersSayVotekickOrVoteban", { host })}
        />
        <div className="settings">
          <Toggle label={tr("serverExtras:joinsVotes.voteKick")} note={tr("serverExtras:joinsVotes.someoneKickedThisWayCan")} on={votes.kick} set={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, kick: v } }))} />
          <Toggle label={tr("serverExtras:joinsVotes.voteBan")} note={tr("serverExtras:joinsVotes.keepsThemOutForA")} on={votes.ban} set={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, ban: v } }))} />
          {(votes.kick || votes.ban) && (
            <>
              <Choice
                label={tr("serverExtras:joinsVotes.yesVotesNeeded")}
                note={tr("serverExtras:joinsVotes.outOfEveryoneWhoCan")}
                values={VOTE_PERCENT}
                current={votes.percent}
                show={(v) => `${v}%`}
                pick={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, percent: v } }))}
              />
              <Choice
                label={tr("serverExtras:joinsVotes.playersNeeded")}
                note={tr("serverExtras:joinsVotes.realPlayersOnTheServer")}
                values={VOTE_MIN}
                current={votes.min_players}
                show={(v) => `${v}`}
                pick={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, min_players: v } }))}
              />
              <Choice
                label={tr("serverExtras:joinsVotes.timeBetweenVotes")}
                note={tr("serverExtras:joinsVotes.afterOneVoteEndsBefore")}
                values={VOTE_COOLDOWN}
                current={votes.cooldown}
                show={(v) => (v ? tr("common:units.min", { n: v }) : tr("serverExtras:joinsVotes.none"))}
                pick={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, cooldown: v } }))}
              />
            </>
          )}
          {votes.ban && (
            <Choice label={tr("serverExtras:joinsVotes.banLength")} note={tr("serverExtras:joinsVotes.bySteamAccountOrBy")} values={BAN_MINUTES} current={votes.ban_minutes} show={mins} pick={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, ban_minutes: v } }))} />
          )}
          {votes.kick && (
            <Toggle
              label={tr("serverExtras:joinsVotes.botsCanBeVoteKicked")}
              note={tr("serverExtras:joinsVotes.handyWhenABotIs")}
              on={votes.kick_bots}
              set={(v) => saveSettings((cur) => ({ votes: { ...cur.votes, kick_bots: v } }))}
            />
          )}
        </div>
      </section>
    </>
  );
}

// ---- schedule ------------------------------------------------------------------------------

function Schedule({ d, maps, send, saveSettings }: { d: Data; maps: MapInfo[]; send: (p: string, b: unknown, done?: string) => Promise<boolean>; saveSettings: SaveSettings }) {
  const modeGroups = useModeGroups();
  const empty = d.settings.empty;
  const { run, busy } = useActions();
  const pickEmpty = (what: "map" | "mode", v: string) => run(xk(`empty:${what}`), () => saveSettings((cur) => ({ empty: { ...cur.empty, [what]: v } })), what === "map" ? tr("serverExtras:schedule.savingTheMapToGo") : tr("serverExtras:schedule.savingTheModeToGo"));
  const names = useMemo(() => maps.filter((m) => !m.broken).map((m) => m.name).filter((n) => MAP_NAME.test(n)).sort((a, b) => a.localeCompare(b)), [maps]);
  const options = empty.map && !names.some((n) => n.toLowerCase() === empty.map.toLowerCase()) ? [empty.map, ...names] : names;
  const firstMap = d.rotation.main.find((m) => names.includes(m)) ?? names[0] ?? "de_dust2";
  const turnOn = (on: boolean) => saveSettings((cur) => ({ empty: { ...cur.empty, on, map: cur.empty.map || firstMap } }));
  const sched = d.schedule;

  return (
    <>
      <section>
        <SectionHead title={tr("serverExtras:schedule.whenTheServerEmpties")} note={tr("serverExtras:schedule.onceTheLastRealPlayer")} />
        <div className="settings">
          <Toggle
            label={tr("serverExtras:schedule.goBackToASet")}
            note={d.dedicated ? tr("serverExtras:schedule.soTheNextPeopleTo") : tr("serverExtras:schedule.yourOwnGameClosesWhen")}
            on={empty.on}
            set={turnOn}
          />
          {empty.on && (
            <>
              <Choice label={tr("serverExtras:schedule.after")} note={tr("serverExtras:schedule.withNobodyPlaying")} values={EMPTY_MINUTES} current={empty.minutes} show={(v) => tr("common:units.min", { n: v })} pick={(v) => saveSettings((cur) => ({ empty: { ...cur.empty, minutes: v } }))} />
              <div className="setting">
                <span className="name">{tr("serverExtras:schedule.map")}</span>
                <select className="sched-select" aria-label={tr("serverExtras:schedule.mapToGoBackTo")} value={empty.map} disabled={busy(xk("empty:map"))} onChange={(e) => pickEmpty("map", e.target.value)}>
                  {options.map((n) => (
                    <option key={n} value={n}>{n}</option>
                  ))}
                </select>
              </div>
              {d.modes.length > 0 && (
                <div className="setting">
                  <span className="name"><Trans t={tr} k="serverExtras:schedule.modeKeepTheModeOr" components={{ span: <span className="note" /> }} /></span>
                  <span className="select-with-info">
                  <select className="sched-select" aria-label={tr("serverExtras:schedule.modeToGoBackTo")} value={empty.mode} disabled={busy(xk("empty:mode"))} onChange={(e) => pickEmpty("mode", e.target.value)}>
                    <option value="">{tr("serverExtras:schedule.keepTheCurrentMode")}</option>
                    {/* (in their groups, as every mode list: modeGroups.ts) */}
                    {modeGroups.group(d.modes, (m) => m).map((g) => {
                      const opts = g.items.map((m) => <option key={m.id} value={m.id}>{shownMode(m)}</option>);
                      return g.id ? <optgroup key={g.id} label={g.label}>{opts}</optgroup> : opts;
                    })}
                  </select>
                  <OptionsInfo
                    name={tr("serverExtras:schedule.modeToGoBackTo")}
                    current={empty.mode}
                    options={[{ value: "", label: tr("serverExtras:schedule.keepTheCurrentMode") }, ...modeGroups.group(d.modes, (m) => m).flatMap((g) => g.items.map((m) => ({ value: m.id, label: shownMode(m), note: modeDescOf(m.id), group: g.label || undefined })))]}
                  />
                  </span>
                </div>
              )}
            </>
          )}
        </div>
      </section>
      {sched && (isSharedId(targetKey()) ? (
        // an Admin on a shared server: the owner's Health tab isn't theirs, so it stays here
        <DailyRestartSection sched={sched} send={send} />
      ) : (
        <p className="muted small-note"><Trans t={tr} k="serverExtras:schedule.theDailyRestartIsOn" components={{ TabLink: <TabLink tab="health">{""}</TabLink> }} /></p>
      ))}
    </>
  );
}

type Send = (p: string, b: unknown, done?: string) => Promise<boolean>;

const RESTART_NOTE = () => (tr("serverExtras:restartNote.longRunningServersStaySmoother"));

/** The daily restart: on or off, and when. `panel`: as one of the Health tab's panels. */
function DailyRestartSection({ sched, send, panel }: { sched: NonNullable<Data["schedule"]>; send: Send; panel?: boolean }) {
  const [time, setTime] = useState<string | null>(null);
  const { run, busy } = useActions();
  const at = time ?? sched.time ?? "05:00";
  // a server on another machine is still restarted from here, on this computer's clock
  const open = useNav((s) => s.server);
  const servers = useServers().data?.servers;
  const remote = !!open && !!servers?.find((x) => x.id === open)?.host;
  const saveRestart = (on: boolean, t = at) =>
    send("/api/extras/schedule", { on, time: t }, on ? tr("serverExtras:dailyRestartSection.theServerRestartsEveryDay", { time: t }) : tr("serverExtras:dailyRestartSection.dailyRestartIsOff")).then((ok) => ok && setTime(null));
  const Box = panel ? "div" : "section";
  return (
    <Box className={panel ? "panel" : undefined}>
      {panel ? (
        <>
          <h3>{tr("serverExtras:dailyRestartSection.dailyRestart")}</h3>
          <p className="muted small-note measure">{RESTART_NOTE()}</p>
        </>
      ) : (
        <SectionHead title={tr("serverExtras:dailyRestartSection.dailyRestart")} note={RESTART_NOTE()} />
      )}
      {remote && (
        <p className={panel ? "extras-warn" : "panel extras-warn"}>
          {tr("serverExtras:dailyRestartSection.runsFromThisComputerLoner")}
        </p>
      )}
      <div className="settings">
        <Toggle label={tr("serverExtras:dailyRestartSection.restartEveryDay")} note={tr("serverExtras:dailyRestartSection.onlyWhileTheServerIs")} on={sched.on} set={(v) => saveRestart(v)} />
        <div className="setting">
          <span className="name"><Trans t={tr} k="serverExtras:dailyRestartSection.atThisComputersTimePick" components={{ span: <span className="note" /> }} /></span>
          <div className="row sched-time">
            <input type="time" className="search" aria-label={tr("serverExtras:dailyRestartSection.restartTime")} value={at} onChange={(e) => setTime(e.target.value)} />
            <BusyButton
              busy={busy(xk("schedule:time"))}
              disabled={time === null || time === sched.time || !/^\d{2}:\d{2}$/.test(at)}
              label={tr("serverExtras:dailyRestartSection.saveTime")}
              busyLabel={tr("serverExtras:messages.saving")}
              onClick={() => run(xk("schedule:time"), () => saveRestart(sched.on, at), tr("serverExtras:dailyRestartSection.savingTheRestartTime"))}
            />
          </div>
        </div>
      </div>
    </Box>
  );
}

/** The daily restart on its own, for a server's Health tab (loads what it needs itself), as
 *  one of its panels. */
export function DailyRestart({ target }: { target: string }) {
  const toast = useToast();
  const [d, setD] = useState<Data | null>(null);
  const [error, setError] = useState("");
  const load = useCallback(() => {
    setError("");
    getJson<Reply>("/api/extras")
      .then((r) => (failed(r) ? setError(serverText(r)) : setD(r)))
      .catch((e) => !isAbort(e) && setError(tr("serverExtras:serverExtras.couldntReachTheApp")));
  }, []);
  useEffect(() => {
    setD(null);
    load();
  }, [target, load]);
  const send: Send = async (path, body, done) => {
    const r = await postJson<Reply>(path, body).catch(() => ({ ok: false as const, error: tr("serverExtras:serverExtras.couldntReachTheApp") }));
    if (failed(r)) {
      toast(serverText({ ...r }), true);
      return false;
    }
    setD(r);
    if (done) toast(done);
    return true;
  };
  if (error)
    return (
      <div className="panel">
        <h3>{tr("serverExtras:dailyRestart.dailyRestart")}</h3>
        <LoadError text={error} onRetry={load} />
      </div>
    );
  if (!d) return <Skeleton rows={2} />;
  return d.schedule ? <DailyRestartSection key={target} sched={d.schedule} send={send} panel /> : null;
}

// ---- fast downloads ------------------------------------------------------------------------

function FastDownloads({ d, saveSettings }: { d: Data; saveSettings: SaveSettings }) {
  const toast = useToast();
  // a Linux server of your own: its Website, downloads & Discord service serves the files itself
  const open = useNav((s) => s.server);
  // the example address ends in the server's own game folder
  const game = useAppInfo().data?.game?.id === "czero" ? "czero" : "cstrike";
  const serverList = useServers().data;
  const remote = !!open && !isSharedId(open) && !!serverList?.servers.find((x) => x.id === open)?.host;
  const [url, setUrl] = useState<string | null>(null);
  const { run, busy } = useActions();
  const value = url ?? d.settings.fastdl;
  const ok = !value.trim() || URL_OK.test(value.trim());
  // set by the server's own service (Website, downloads & Discord), which serves the files itself
  const bySt = /\/fastdl\/?$/.test(d.settings.fastdl);
  const save = () => run(xk("fastdl"), async () => {
    if (await saveSettings({ fastdl: value.trim() }, value.trim() ? tr("serverExtras:fastDownloads.savedItsUsedFromThe") : tr("serverExtras:fastDownloads.fastDownloadsAreOff"))) setUrl(null);
  }, tr("serverExtras:fastDownloads.savingTheFastDownloadAddress"));
  const exportFiles = () => run(xk("export"), async () => {
    type Done = { ok?: boolean; cancelled?: boolean; files?: number; mb?: number; dir?: string; error?: string };
    const r = await postJson<Done>("/api/extras/export").catch((): Done => ({ error: tr("serverExtras:serverExtras.couldntReachTheApp") }));
    if (r.error) return toast(serverText({ ...r }), true);
    if (r.cancelled) return;
    toast(r.files ? tr("serverExtras:fastDownloads.copiedFilesMbUploadThat", { count: r.files, mb: r.mb }) : tr("serverExtras:fastDownloads.theresNoCustomContentTo"));
  }, tr("serverExtras:fastDownloads.copyingFilesForYourWeb"));
  return (
    <section>
      <SectionHead docs="fast-downloads" title={tr("serverExtras:fastDownloads.fastDownloads")} />
      <div className="panel stack-tight">
        <p className="measure">
          <Trans t={tr} k="serverExtras:fastDownloads.playersWhoDontHaveA" components={{ b: <b />, b2: <b />, b3: <b />, b4: <b /> }} />
        </p>
        <label className="field">
          <span>{tr("serverExtras:fastDownloads.webAddressOfThatFolder")}<Info text={tr("serverExtras:fastDownloads.playersDownloadMissingMapsAnd")} /></span>
          <input className="search" type="url" spellCheck={false} placeholder={`https://dl.example.com/${game}`} value={value} onChange={(e) => setUrl(e.target.value)} />
          <small className={ok ? undefined : "err-text"}>{ok ? tr("serverExtras:fastDownloads.leaveItEmptyToTurn") : tr("serverExtras:fastDownloads.startWithHttpOrHttps")}</small>
        </label>
        <div className="row">
          {isSharedId(targetKey()) ? (
            <span className="muted small-note">{tr("serverExtras:fastDownloads.onlyTheServersOwnerChanges")}</span>
          ) : (
            <BusyButton className="btn primary" busy={busy(xk("fastdl"))} disabled={url === null || url.trim() === d.settings.fastdl || !ok} label={tr("serverExtras:fastDownloads.save")} busyLabel={tr("serverExtras:messages.saving")} onClick={save} />
          )}
          {ON_THIS_COMPUTER && !bySt && !isSharedId(targetKey()) && (
            <BusyButton busy={busy(xk("export"))} label={tr("serverExtras:fastDownloads.copyFilesForYourWeb")} busyLabel={tr("serverExtras:fastDownloads.copying")} onClick={exportFiles} />
          )}
        </div>
        {ON_THIS_COMPUTER && !bySt && <p className="muted small-note">{tr("serverExtras:fastDownloads.copiesTheCustomMapsAnd")}</p>}
        {ON_THIS_COMPUTER && open && !isSharedId(open) && <FastdlMirror id={open} current={d.settings.fastdl} save={(u, done) => saveSettings({ fastdl: u }, done)} />}
        {bySt ? (
          <p className="muted small-note">
            <Trans t={tr} k="serverExtras:fastDownloads.setByFastDownloads" components={remote ? { tab: <TabLink tab="webstatus">{""}</TabLink> } : {}} />
          </p>
        ) : remote ? (
          <div className="stack-tight">
            <p className="muted small-note">{tr("serverExtras:fastDownloads.thisServerIsOnA")}</p>
            <div className="row">
              <button className="btn" onClick={() => openTab("webstatus")}>{tr("serverExtras:fastDownloads.setUpFastDownloads")}</button>
            </div>
          </div>
        ) : (
          <p className="muted small-note">{tr("serverExtras:fastDownloads.forAServerOnA")}</p>
        )}
      </div>
    </section>
  );
}

// ---- small pieces ------------------------------------------------------------------------

// Each setting is off while its own change saves; different settings still queue up.
function Toggle({ label, note, on, set }: { label: string; note: ReactNode; on: boolean; set: (v: boolean) => unknown }) {
  const { run, busy } = useActions();
  const k = xk(`setting:${label}`);
  return (
    <div className="setting">
      <span className="name">{label}<span className="note">{note}</span></span>
      <Switch on={on} onChange={(v) => run(k, async () => { await set(v); }, tr("serverExtras:toggle.savingTheSetting"))} label={label} disabled={busy(k)} />
    </div>
  );
}

function Choice({ label, note, values, current, show, pick }: { label: string; note: string; values: number[]; current: number; show: (v: number) => string; pick: (v: number) => unknown }) {
  const { run, busy } = useActions();
  const k = xk(`setting:${label}`);
  // a value set elsewhere still shows as picked
  const all = values.includes(current) ? values : [...values, current].sort((a, b) => (a || Infinity) - (b || Infinity));
  return (
    <div className="setting">
      <span className="name">{label}<span className="note">{note}</span></span>
      <div className="seg" role="group" aria-label={label}>
        {all.map((v) => (
          <button key={v} type="button" aria-pressed={current === v} disabled={busy(k)} onClick={() => run(k, async () => { await pick(v); }, tr("serverExtras:toggle.savingTheSetting"))}>{show(v)}</button>
        ))}
      </div>
    </div>
  );
}
