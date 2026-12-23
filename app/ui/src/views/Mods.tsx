import { useEffect, useRef, useState, type ReactNode } from "react";
import { scrollToPart } from "../SideNav";
import { getJson, isAbort, isSharedId, ON_THIS_COMPUTER, postJson, targetKey, useActions, useActivity, useStable } from "../api";
import { openTab } from "./goto";
import { Icon } from "../icons";
import { useSetupJob, waitForSetupJob } from "../queries";
import { useNav } from "../store";
import { usePlayDrafts } from "../stores/playDraft";
import type { AppInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, SteamProgress, useConfirm, useToast } from "../ui";
import type { Job, Scan } from "./Setup";
import { BOT_NOTE, BOT_RATING, BOT_RATING_INFO } from "../games";
import { CommunityModes, OwnModes } from "./tools/community/Hooks";
import { SourceBadge } from "./tools/community/chip";
import { PluginPack, type OwnPack, type PackSummary } from "./PluginPack";
import { tr, useT, serverText, serverList, serverListOf, stepText, VERIFY_NOTE, LEFT_IN_PLACE_NOTE } from "../i18n";
import { addonName, catalogDesc, catalogName, modeName } from "../gameText";
import { NoGameHelp } from "./NoGameHelp";
import { ForeignBots } from "./ForeignBots";

/** Setup's notes about plugins that didn't build, picked by key (a note setup made for one
 *  game comes as setup.noteForGame, with the note's own key in its args), translated. */
const BUILD_NOTES = new Set(["setup.core.compilerCrashed", "setup.core.compilerCrashedCrossover", "setup.core.couldntCompile", "setup.core.couldntCompileCrossoverIsntInstalled", "setup.core.couldntCompileTheCompilerDidnt", "setup.leftOutOfModeList"]);
function buildNotes(j: Job): string[] {
  const r = j as Job & { notes_keys?: (string | null)[]; notes_args?: (Record<string, unknown> | null)[] };
  const keyOf = (i: number) => (r.notes_keys?.[i] === "setup.noteForGame" ? r.notes_args?.[i]?.note_key : r.notes_keys?.[i]);
  return serverList(j, "notes").filter((_, i) => BUILD_NOTES.has(String(keyOf(i))));
}


// Part of Loner-Strike's own plugin: always there once the basics are installed
const BUILT_IN = (): { id: string; name: string; kind: "mode" | "addon"; description: string }[] => [
  { id: "classic", name: modeName({ id: "classic", name: "Classic" }), kind: "mode", description: tr("mods:desc.classic") },
  { id: "csdm", name: modeName({ id: "csdm", name: "Deathmatch" }), kind: "mode", description: tr("mods:desc.deathmatch") },
  { id: "csdm_ffa", name: modeName({ id: "csdm_ffa", name: "Free for all" }), kind: "mode", description: tr("mods:desc.ffa") },
  { id: "knife", name: modeName({ id: "knife", name: "Knife Arena" }), kind: "mode", description: tr("mods:knivesOnly") },
  { id: "pistols", name: modeName({ id: "pistols", name: "Pistols Only" }), kind: "mode", description: tr("mods:noPrimaries") },
  { id: "deagle", name: modeName({ id: "deagle", name: "Deagle Only" }), kind: "mode", description: tr("mods:desc.deagle") },
  { id: "awp", name: modeName({ id: "awp", name: "AWP Only" }), kind: "mode", description: tr("mods:desc.awp") },
  { id: "scoutz", name: modeName({ id: "scoutz", name: "Scoutz & Knivez" }), kind: "mode", description: tr("mods:desc.scoutzknivez") },
  { id: "grenadewar", name: modeName({ id: "grenadewar", name: "Grenade War" }), kind: "mode", description: tr("mods:desc.grenade") },
  { id: "fun", name: modeName({ id: "fun", name: "Fun" }), kind: "mode", description: tr("mods:desc.fun") },
  { id: "race", name: modeName({ id: "race", name: "Racing" }), kind: "mode", description: tr("mods:desc.race") },
  { id: "jailbreak", name: modeName({ id: "jailbreak", name: "Jailbreak" }), kind: "mode", description: tr("mods:desc.jail") },
  { id: "surf", name: modeName({ id: "surf", name: "Surf" }), kind: "mode", description: tr("mods:desc.surf") },
  { id: "br", name: modeName({ id: "br", name: "Battle Royale" }), kind: "mode", description: tr("mods:desc.br") },
  { id: "br_duo", name: modeName({ id: "br_duo", name: "Battle Royale: Duos" }), kind: "mode", description: tr("mods:desc.brDuos") },
  { id: "br_squads", name: modeName({ id: "br_squads", name: "Battle Royale: Squads" }), kind: "mode", description: tr("mods:desc.brSquads") },
  { id: "laststand", name: modeName({ id: "laststand", name: "Last Stand" }), kind: "mode", description: tr("mods:desc.laststand") },
  { id: "match", name: modeName({ id: "match", name: "Match (5v5)" }), kind: "mode", description: tr("mods:desc.match") },
  { id: "practice", name: modeName({ id: "practice", name: "Practice" }), kind: "mode", description: tr("mods:desc.practice") },
  { id: "quakesounds", name: addonName({ id: "quakesounds", name: "Quake sounds" }), kind: "addon", description: tr("mods:desc.quake") },
];
const SORTS = (): [string, string][] => [["name", tr("mods:aToZ")], ["installed", tr("mods:installedFirst")], ["kind", tr("mods:modesFirst")], ["bots", tr("mods:bestWithBots")]];
const FILTERS = (): [string, string][] => [["all", tr("mods:all")], ["mode", tr("mods:gameModes")], ["addon", tr("mods:addons")], ["installed", tr("mods:installed")]];
const RANK = { great: 0, ok: 1, weak: 2, none: 3 } as const;
/** Add-ons switched on and off from Sounds rather than Add-ons (one switch each). */
const ON_SOUNDS = ["quakesounds", "roundmusic"];
const stored = (k: string, d: string) => {
  try {
    return localStorage.getItem(k) || d;
  } catch {
    return d;
  }
};
const store = (k: string, v: string) => {
  try {
    localStorage.setItem(k, v);
  } catch {
    /* private window */
  }
};

/** Install or remove game modes and add-ons one at a time, on the game or server being managed. */
export function Mods({ app, scan, running, onChanged: onChangedProp, openSetup, top }: { app: AppInfo | null; scan: Scan | null; running: boolean; onChanged: () => void; openSetup: () => void; top?: ReactNode }) {
  const { t } = useT("mods");
  const onChanged = useStable(onChangedProp);
  const ask = useConfirm();
  const toast = useToast();
  const go = useNav((s) => s.go);
  // the setup job while one runs (the action itself waits for the end)
  const jobQ = useSetupJob();
  const job = jobQ.data?.state === "running" ? jobQ.data : null;
  const { run } = useActions();
  // the mod being installed or removed here ("core" for the basics), kept app-wide so it
  // still shows after leaving the page and coming back
  const prefix = `mods:${targetKey()}:change:`;
  const busy = useActivity().find(([k]) => k.startsWith(prefix))?.[0].slice(prefix.length) ?? null;
  const [sort, setSortRaw] = useState(() => stored("ls.modsSort", "name"));
  const [filter, setFilterRaw] = useState(() => stored("ls.modsFilter", "all"));
  const setSort = (v: string) => (setSortRaw(v), store("ls.modsSort", v));
  const setFilter = (v: string) => (setFilterRaw(v), store("ls.modsFilter", v));
  const game = app?.game;
  // opened from Settings' help or Play's hint: the Repair panel comes into view, lit up for a moment
  const focus = useNav((s) => s.focus);
  const repairRef = useRef<HTMLDivElement>(null);
  const [lit, setLit] = useState(false);
  useEffect(() => {
    if (focus !== "repair" || !scan) return;
    useNav.getState().clearFocus();
    repairRef.current?.scrollIntoView({ block: "center", behavior: "smooth" });
    setLit(true);
  }, [focus, scan]);
  // (asked for from Get maps & more: Your own plugins comes into view once it's there)
  useEffect(() => {
    if (!ownPluginsWanted) return;
    ownPluginsWanted = false;
    scrollToPart("#own-plugins");
  }, []);
  useEffect(() => {
    if (!lit) return;
    const t = setTimeout(() => setLit(false), 2000);
    return () => clearTimeout(t);
  }, [lit]);

  if (!scan) return <Skeleton />;
  if (!game)
    return (
      <NoGameHelp title={t("noGame.title")} />
    );
  const installed = new Set(game.installed ?? []);
  const setUp = installed.has("core");
  /** part: the catalog mod that installs it, when that's another one's (Zombie Escape comes with Zombie Plague Advanced) */
  type Item = { id: string; name: string; kind: "mode" | "addon"; description?: string; builtin: boolean; on: boolean; rating: "great" | "ok" | "weak" | "none" | null; part?: string };
  const ratingFor = (kind: string, id: string) => (kind === "mode" ? BOT_RATING[id.replace(/^mode-/, "")] ?? "great" : null);
  const all: Item[] = [
    ...BUILT_IN().map((b) => ({ ...b, builtin: true, on: setUp, rating: ratingFor(b.kind, b.id) })),
    ...scan.catalog
      .filter((c) => !c.games || c.games.includes(game.id))
      .map((c) => ({ id: c.id, name: catalogName(c), kind: c.kind, description: catalogDesc(c), builtin: false, on: installed.has(c.id), rating: ratingFor(c.kind, c.id) })),
    // modes another mod brings, as cards of their own
    ...scan.catalog
      .filter((c) => (!c.games || c.games.includes(game.id)) && c.id === "mode-zp5")
      .map((c) => ({ id: "mode-ze", name: modeName({ id: "ze", name: "Zombie Escape" }), kind: "mode" as const, description: tr("mods:desc.ze"), builtin: false, on: installed.has(c.id), rating: ratingFor("mode", "ze"), part: c.id })),
  ];
  const items = all
    .filter((i) => filter === "all" || (filter === "installed" ? i.on : i.kind === filter))
    .sort((a, b) => {
      const byName = a.name.localeCompare(b.name);
      if (sort === "installed") return Number(b.on) - Number(a.on) || byName;
      if (sort === "kind") return (a.kind === b.kind ? 0 : a.kind === "mode" ? -1 : 1) || byName;
      if (sort === "bots") return (a.rating ? RANK[a.rating] : 9) - (b.rating ? RANK[b.rating] : 9) || byName;
      return byName;
    });
  // texts about the whole install: <key> names the game ({{game}}), <key>Server says "this server"
  const gameName = game.id === "cstrike" ? t("counterStrike16") : t("conditionZero");
  const w = (k: string) => t(game.dedicated ? `${k}Server` : k, { game: gameName });

  const unbuilt = game.unbuilt ?? [];
  const change = async (id: string | null, remove: boolean, name?: string, again = false) => {
    if (busy) return;
    if (remove && !(await ask(id ? t("removeOneAsk", { name: name ?? id }) : w("removeAllAsk"), { ok: t("remove"), danger: true }))) return;
    // again: an installed mod put in once more (its files fresh, its plugins built again)
    const body = { hl: game.hl, games: [game.id], ...(id ? { components: [id] } : remove ? {} : { components: [] }), ...(again ? { repair: true } : {}) };
    const label = id ? t(remove ? "removingOne" : again ? "reinstallingOne" : "installingOne", { name: name ?? id }) : remove ? w("removingAll") : again ? w("repairingAll") : t("installingTheBasics");
    await run(`${prefix}${id ?? "core"}:${remove ? "remove" : again ? "repair" : "install"}`, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>(remove ? "/api/setup/uninstall" : "/api/setup/install", body).catch(() => ({ error: t("unreachable") }));
      if (r.error) return toast(serverText(r), true);
      const j = await waitForSetupJob();
      const what = name ?? id ?? "";
      // the whole install or the basics: sentences of their own (no piece passed as {{what}})
      const whole = id ? "" : remove ? "All" : "Basics";
      const server = whole === "All" && game.dedicated ? "Server" : "";
      if (!j) toast(t("lostTrack"), true);
      else if (j.state === "done" && j.failed_compiles?.length) toast([t("doneNotBuilt", { list: j.failed_compiles.join(", ") }), ...buildNotes(j)].join(" "), true);
      else if (j.state === "done" && !id && again) toast(running || !game.dedicated ? t("repairedRestart") : t("repaired"));
      else if (j.state === "done") toast([t(`${remove ? "doneRemoved" : again ? "doneReinstalled" : "doneInstalled"}${whole}${server}${running ? "Next" : ""}`, { what, game: gameName }), ...(remove ? [...serverListOf(j, VERIFY_NOTE), ...serverListOf(j, LEFT_IN_PLACE_NOTE)] : [])].join(" "));
      else toast(serverText(j) || t(`${remove ? "removeFailed" : "installFailed"}${whole}${server}`, { what, game: gameName }), true);
      onChanged();
    }, label);
  };

  const now = job?.steps.find((s) => s.state === "running");
  // where an installed add-on is switched on and off: Add-ons (or Sounds), your game's or the server's
  const own = !isSharedId(targetKey());
  /** An installed mode goes into Play's Start a game form (its bot choices stay), and Play opens. */
  const playIt = (id: string) => {
    const { drafts, set } = usePlayDrafts.getState();
    const changed = Object.fromEntries(Object.entries(drafts[game.id]?.changed ?? {}).filter(([k]) => k === "bot_difficulty" || k === "gm_botstyle"));
    set(game.id, { mode: id.replace(/^mode-/, ""), changed });
    go("play");
  };
  const switchAt = (c: { id: string; kind: string; on: boolean }) => {
    if (!own || !c.on || c.kind !== "addon") return null;
    const sounds = ON_SOUNDS.includes(c.id.replace(/^addon-/, ""));
    return (
      <>
        <span className="muted small-note">{sounds ? t("toggleInSounds") : t("toggleInAddons")}</span>
        <button className="btn" onClick={() => openTab(sounds ? "sounds" : "addons")}>{sounds ? t("openSounds") : t("openAddOns")}</button>
      </>
    );
  };
  return (
    <div className="stack">
      <SectionHead docs="mods-page" title={t("mods")} note={w("pageNote")}>
        {ON_THIS_COMPUTER && !game.dedicated && (
          <>
            <button className="btn" onClick={openSetup}>{t("runFullSetup")}</button>
            <Info text={t("fullSetupInfo")} />
          </>
        )}
      </SectionHead>
      {/* installing copies files on the computer: a phone looks, it doesn't change */}
      {!ON_THIS_COMPUTER && <p className="muted">{t("phoneOnly")}</p>}
      {/* (a server's Copy mods: under the heading, not above it) */}
      {top}

      {busy && (
        <SteamProgress
          value={job?.progress ?? 0}
          title={busy.endsWith(":remove") ? t("removing") : busy === "core:repair" ? t("repairing") : busy.endsWith(":repair") ? t("reinstalling") : t("installing")}
          text={now ? stepText(now) : t("gettingReady")}
        />
      )}
      {running && !game.dedicated && !busy && <div className="banner"><div>{t("gameRunning")}</div></div>}

      {!setUp ? (
        <div className="panel">
          <h3>{w("notOnYet")}</h3>
          <p className="muted measure">{t("basicsFirst")}</p>
          {ON_THIS_COMPUTER && (
            <div className="row">
              <BusyButton className="btn primary" busy={busy === "core:install"} disabled={!!busy} label={t("installTheBasics")} busyLabel={t("installing")} onClick={() => change(null, false)} />
            </div>
          )}
        </div>
      ) : (
        <>
        <div className="toolbar mods-toolbar">
          <div className="chips" role="group" aria-label={t("show")}>
            {FILTERS().map(([id, label]) => <button key={id} className="chip" aria-pressed={filter === id} onClick={() => setFilter(id)}>{label}</button>)}
            <Info text={t("modeInfo")} />
            {sort === "bots" && <Info text={BOT_RATING_INFO} />}
          </div>
          <label className="sort">
            <span>{t("sort")}</span>
            <select value={sort} onChange={(e) => setSort(e.target.value)}>
              {SORTS().map(([id, label]) => <option key={id} value={id}>{label}</option>)}
            </select>
          </label>
        </div>
        <div className="mod-list">
          {items.map((c) => {
            const { on, rating } = c;
            const pid = c.part ?? c.id;
            return (
              <div key={c.id} className={`mod${on ? " on" : ""}`}>
                <Icon name={c.id.replace(/^(mode|addon)-/, "")} size={22} />
                <span className="mod-name">{c.name}<small>{c.kind === "addon" ? t("addon") : t("gameMode")}{!c.builtin && on ? t("installedSuffix") : ""}</small><span className="mode-src"><SourceBadge s={{ kind: "builtin", label: t("builtInLabel"), title: t("builtIn") }} /></span></span>
                {c.description && <span className="mod-desc">{c.description}</span>}
                {/* how bots play it, under the description as on Play's mode cards */}
                {rating && <span className={`bots-note ${rating}`} title={BOT_RATING_INFO}>{BOT_NOTE[rating]}</span>}
                {/* a card's notes on a line of their own (.mod .row > .small-note), then its buttons:
                    the one to use it first, keeping it up next, removing last */}
                <div className="row">
                  {c.builtin ? (
                    <span className="muted small-note">{t("builtIn")}</span>
                  ) : !ON_THIS_COMPUTER ? (
                    on && <span className="muted small-note">{t("installed")}</span>
                  ) : on && unbuilt.includes(pid) ? (
                    <span className="err-text small-note">{t("notBuilt")}</span>
                  ) : null}
                  {switchAt(c)}
                  {own && !running && on && c.kind === "mode" && <button className="btn" onClick={() => playIt(c.id)}>{t("playIt")}</button>}
                  {c.builtin || !ON_THIS_COMPUTER ? null : on ? (
                    <>
                      <BusyButton className={`btn${unbuilt.includes(pid) ? " primary" : ""}`} busy={busy === `${pid}:repair`} disabled={!!busy} label={unbuilt.includes(pid) ? t("tryAgain") : t("reinstall")} busyLabel={unbuilt.includes(pid) ? t("tryingAgain") : t("reinstalling")} onClick={() => change(pid, false, c.name, true)} />
                      <BusyButton className="btn danger" busy={busy === `${pid}:remove`} disabled={!!busy} label={t("remove")} busyLabel={t("removing")} onClick={() => change(pid, true, c.name)} />
                    </>
                  ) : (
                    <BusyButton className="btn primary" busy={busy === `${pid}:install`} disabled={!!busy} label={t("install")} busyLabel={t("installing")} onClick={() => change(pid, false, c.name)} />
                  )}
                </div>
              </div>
            );
          })}
          {!items.length && <p className="muted">{t("noMatch")}</p>}
        </div>
        </>
      )}

      {setUp && <CommunityModes />}{/* (community) */}
      {setUp && <OwnModes />}{/* (origin: made by me / remixed) */}
      {setUp && <OwnPlugins />}

      {/* the basics put in again where they are (a Steam update, a file check or an antivirus can undo
          them): settings, presets and add-ons stay */}
      {setUp && ON_THIS_COMPUTER && <ForeignBots app={app} />}
      {setUp && ON_THIS_COMPUTER && (
        <div ref={repairRef} className={`panel row between lightable${lit ? " settings-lit" : ""}`}>
          <div>
            <b>{t("repairAll")}</b>
            <p className="muted">{w("repairNote")}</p>
          </div>
          <BusyButton className="btn" busy={busy === "core:repair"} disabled={!!busy} label={t("repair")} busyLabel={t("repairing")} onClick={() => change(null, false, undefined, true)} />
        </div>
      )}

      {/* your own game: one place to remove it all, in Settings; a server keeps its own button here */}
      {setUp && ON_THIS_COMPUTER && (
        <div className="panel row between">
          <div>
            <b>{t("removeAll")}</b>
            <p className="muted">{w("removeAllNote")}</p>
          </div>
          {game.dedicated ? (
            <BusyButton className="btn danger" busy={busy === "core:remove"} disabled={!!busy} label={t("removeAll")} busyLabel={t("removing")} onClick={() => change(null, true)} />
          ) : (
            <button className="btn" onClick={() => go("settings", "setup")}>{t("removeInSettings")}</button>
          )}
        </div>
      )}
    </div>
  );
}

/** AMX Mod X plugins the player adds themselves: a .amxx, a .sma compiled here, or a whole
 *  download (its plugins and what comes with them). */
// Get maps & more's plugins line (UX audit B, P8): the next Mods page opens on Your own plugins
let ownPluginsWanted = false;
/** Opens Mods (your game's, or the open server's) at Your own plugins. */
export function showOwnPlugins(server: boolean) {
  ownPluginsWanted = true;
  if (server) useNav.getState().openServerTab("mods");
  else useNav.getState().go("mods");
}

function OwnPlugins() {
  const { t } = useT("mods");
  const toast = useToast();
  const ask = useConfirm();
  const [list, setList] = useState<string[] | null>(null);
  const [packs, setPacks] = useState<OwnPack[]>([]);
  const [pick, setPick] = useState<PackSummary | null>(null);
  const [failed, setFailed] = useState(false);
  const { run, busy } = useActions();
  const key = (what: string) => `mods:${targetKey()}:plugin:${what}`;
  type Lists = { plugins?: string[]; packs?: OwnPack[] };
  const show = (r: Lists) => {
    setList(r.plugins ?? []);
    setPacks(r.packs ?? []);
  };
  const load = () => {
    setFailed(false);
    getJson<Lists>("/api/mods/plugins").then(show).catch((e) => !isAbort(e) && setFailed(true));
  };
  useEffect(load, []);
  // made in the Plugin Studio (a source of that name in My plugins) or added from a file
  const [mine, setMine] = useState<Set<string>>(new Set());
  useEffect(() => {
    if (!ON_THIS_COMPUTER) return;
    getJson<{ folders?: { id: string; files: { name: string }[] }[] }>("/api/tools/plugins")
      .then((o) => setMine(new Set((o.folders?.find((f) => f.id === "mine")?.files ?? []).map((f) => f.name.replace(/\.sma$/i, "").toLowerCase()))))
      .catch(() => {});
  }, []);
  type R = Lists & { ok?: boolean; error?: string; cancelled?: boolean; name?: string; pack?: PackSummary; kept?: string[] };
  const add = (folder: boolean) => run(key(folder ? "folder" : "add"), async () => {
    const r = await postJson<R>("/api/mods/plugins/pick", { folder }).catch((): R => ({ error: t("unreachable") }));
    if (r.cancelled) return;
    if (r.error) return toast(serverText(r), true);
    // a whole download: what's in it first
    if (r.pack) return setPick(r.pack);
    show(r);
    toast(t("addedNext", { name: r.name }));
  }, t("own.addingLong"));
  const remove = async (name: string, pack?: OwnPack) => {
    if (!(await ask(t(pack ? "own.removePackAsk" : "removeOwnAsk", { name }), { ok: t("remove"), danger: true }))) return;
    await run(key(`remove:${pack?.id ?? name}`), async () => {
      const r = await postJson<R>("/api/mods/plugins/remove", pack ? { pack: pack.id } : { name }).catch((): R => ({ error: t("unreachable") }));
      if (r.error) return toast(serverText(r), true);
      show(r);
      toast(r.kept?.length ? t("own.removedKept", { name, count: r.kept.length }) : tr("mods:removedName", { name }));
    }, tr("mods:removingName", { name }));
  };
  const inPack = new Set(packs.flatMap((p) => p.plugins.map((n) => n.toLowerCase())));
  const adding = busy(key("add")) || busy(key("folder"));
  return (
    <section id="own-plugins">
      <SectionHead docs="own-plugins" title={t("own.title")} note={t("own.note")}>
        {ON_THIS_COMPUTER && <BusyButton busy={busy(key("add"))} disabled={adding} label={t("own.add")} busyLabel={t("adding")} onClick={() => add(false)} />}
        {ON_THIS_COMPUTER && <BusyButton busy={busy(key("folder"))} disabled={adding} label={t("own.addFolder")} busyLabel={t("adding")} onClick={() => add(true)} />}
      </SectionHead>
      {list === null && failed ? (
        <LoadError text={t("own.loadFailed")} onRetry={load} />
      ) : list === null ? (
        <Skeleton rows={2} />
      ) : list.length || packs.length ? (
        <ul className="people">
          {packs.map((p) => (
            <li key={p.id}>
              <div className="person">
                <span className="person-name">{p.name} <SourceBadge s={{ kind: "added", label: t("own.packTag"), title: t("own.packTagNote") }} /></span>
                <span className="person-sub">{t("own.packFiles", { count: p.files, plugins: p.plugins.map((n) => `${n}.amxx`).join(tr("common:listSep")) })}</span>
              </div>
              {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={busy(key(`remove:${p.id}`))} label={t("remove")} busyLabel={t("removing")} onClick={() => remove(p.name, p)} />}
            </li>
          ))}
          {list.filter((n) => !inPack.has(n.toLowerCase())).map((n) => (
            <li key={n}>
              <div className="person">
                <span className="person-name">{n} <SourceBadge s={mine.has(n.toLowerCase()) ? { kind: "mine", label: t("own.madeByYou"), title: t("own.studioSource") } : { kind: "added", label: t("added"), title: t("own.fromFile") }} /></span>
                <span className="person-sub mono">addons/amxmodx/plugins/{n}.amxx</span>
              </div>
              {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={busy(key(`remove:${n}`))} label={t("remove")} busyLabel={t("removing")} onClick={() => remove(n)} />}
            </li>
          ))}
        </ul>
      ) : (
        <p className="muted">{ON_THIS_COMPUTER ? t("noneYet") : t("noneYetPhone")}</p>
      )}
      {pick && <PluginPack key={pick.token} pack={pick} busyKey={key("install")} onDone={show} onClose={() => setPick(null)} />}
    </section>
  );
}
