import { useEffect, useRef, useState, type ReactNode } from "react";
import { getJson, isAbort, isSharedId, ON_THIS_COMPUTER, postJson, targetKey, useActions, useActivity, useStable } from "../api";
import { openTab } from "./goto";
import { Icon } from "../icons";
import { reloadAppInfo, reloadScan, useSetupJob, waitForSetupJob } from "../queries";
import { useNav } from "../store";
import { usePlayDrafts } from "../stores/playDraft";
import type { AppInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, SteamProgress, useConfirm, useToast } from "../ui";
import type { Scan } from "./Setup";
import { BOT_NOTE, BOT_RATING, BOT_RATING_INFO } from "../games";
import { CommunityModes, OwnModes } from "./tools/community/Hooks";
import { SourceBadge } from "./tools/community/chip";
import { tr, useT, serverText } from "../i18n";


// Part of Loner-Strike's own plugin: always there once the basics are installed
const BUILT_IN = (): { id: string; name: string; kind: "mode" | "addon"; description: string }[] => [
  { id: "classic", name: "Classic", kind: "mode", description: tr("mods:bombDefusalAndHostageRescue") },
  { id: "csdm", name: "Deathmatch", kind: "mode", description: tr("mods:teamsInstantRespawnPickYour") },
  { id: "csdm_ffa", name: tr("mods:freeForAll"), kind: "mode", description: tr("mods:everyoneForThemselvesInstantRespawn") },
  { id: "knife", name: tr("mods:knifeArena"), kind: "mode", description: tr("mods:knivesOnly") },
  { id: "pistols", name: tr("mods:pistolsOnly"), kind: "mode", description: tr("mods:noPrimaries") },
  { id: "deagle", name: tr("mods:deagleOnly"), kind: "mode", description: tr("mods:freeDeagleEverySpawn") },
  { id: "awp", name: tr("mods:awpOnly"), kind: "mode", description: tr("mods:freeAwpEverySpawn") },
  { id: "scoutz", name: tr("mods:scoutzKnivez"), kind: "mode", description: tr("mods:scoutsLowGravityAirControl") },
  { id: "grenadewar", name: tr("mods:grenadeWar"), kind: "mode", description: tr("mods:heGrenadesOnlyANew") },
  { id: "fun", name: "Fun", kind: "mode", description: tr("mods:funMapsPlayedAsBuilt") },
  { id: "race", name: "Racing", kind: "mode", description: tr("mods:kartAndRaceMapsTo") },
  { id: "jailbreak", name: "Jailbreak", kind: "mode", description: tr("mods:prisonersAndGuardsOnJail") },
  { id: "surf", name: "Surf", kind: "mode", description: tr("mods:airControlFreeGunsLong") },
  { id: "br", name: tr("mods:battleRoyale"), kind: "mode", description: tr("mods:everyoneForThemselvesOrSquads") },
  { id: "br_duo", name: tr("mods:battleRoyaleDuos"), kind: "mode", description: tr("mods:battleRoyaleInPairsKnocked") },
  { id: "br_squads", name: tr("mods:battleRoyaleSquads"), kind: "mode", description: tr("mods:battleRoyaleInSquadsOf") },
  { id: "laststand", name: tr("mods:lastStand"), kind: "mode", description: tr("mods:holdTheBaseWithYour") },
  { id: "match", name: tr("mods:match5v5"), kind: "mode", description: tr("mods:scrimsAndPickUpGames") },
  { id: "quakesounds", name: tr("mods:quakeSounds"), kind: "addon", description: tr("mods:killingSpreeAndHeadshotAnnouncers") },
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
  const { run, busy: acting } = useActions();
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
  useEffect(() => {
    if (!lit) return;
    const t = setTimeout(() => setLit(false), 2000);
    return () => clearTimeout(t);
  }, [lit]);

  if (!scan) return <Skeleton />;
  if (!game)
    return (
      <div className="panel">
        <h3>{t("noGameYet")}</h3>
        <p className="muted measure">{t("lonerStrikeCouldnTFind")}</p>
        <div className="row">
          <BusyButton className="btn primary" busy={acting("mods:rescan")} label={t("lookAgain")} busyLabel={t("looking")} onClick={() => run("mods:rescan", async () => { await Promise.all([reloadScan(), reloadAppInfo()]); }, t("lookingForTheGame"))} />
          {ON_THIS_COMPUTER && <button className="btn" onClick={() => go("settings", "game")}>{t("chooseTheGameFolder")}</button>}
        </div>
      </div>
    );
  const installed = new Set(game.installed ?? []);
  const setUp = installed.has("core");
  type Item = { id: string; name: string; kind: "mode" | "addon"; description?: string; builtin: boolean; on: boolean; rating: "great" | "ok" | "weak" | "none" | null };
  const ratingFor = (kind: string, id: string) => (kind === "mode" ? BOT_RATING[id.replace(/^mode-/, "")] ?? "great" : null);
  const all: Item[] = [
    ...BUILT_IN().map((b) => ({ ...b, builtin: true, on: setUp, rating: ratingFor(b.kind, b.id) })),
    ...scan.catalog
      .filter((c) => !c.games || c.games.includes(game.id))
      .map((c) => ({ id: c.id, name: c.name, kind: c.kind, description: c.description, builtin: false, on: installed.has(c.id), rating: ratingFor(c.kind, c.id) })),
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
  const where = game.dedicated ? "this server" : game.id === "cstrike" ? t("counterStrike16") : t("conditionZero");

  const unbuilt = game.unbuilt ?? [];
  const change = async (id: string | null, remove: boolean, name?: string, again = false) => {
    if (busy) return;
    if (remove && !(await ask(id ? t("removeOneAsk", { name: name ?? id }) : t("removeAllAsk", { where }), { ok: t("remove"), danger: true }))) return;
    // again: an installed mod put in once more (its files fresh, its plugins built again)
    const body = { hl: game.hl, games: [game.id], ...(id ? { components: [id] } : remove ? {} : { components: [] }), ...(again ? { repair: true } : {}) };
    const label = id ? t(remove ? "removingOne" : again ? "reinstallingOne" : "installingOne", { name: name ?? id }) : remove ? t("removingAll", { where }) : again ? t("repairingAll", { where }) : t("installingTheBasics");
    await run(`${prefix}${id ?? "core"}:${remove ? "remove" : again ? "repair" : "install"}`, async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>(remove ? "/api/setup/uninstall" : "/api/setup/install", body).catch(() => ({ error: t("couldnTReachTheApp") }));
      if (r.error) return toast(serverText(r), true);
      const j = await waitForSetupJob();
      const what = id ? name ?? id : remove ? t("whatAll", { where }) : t("whatBasics");
      if (!j) toast(t("lostTrackOfItReload"), true);
      else if (j.state === "done" && j.failed_compiles?.length) toast(`${t("doneNotBuilt", { list: j.failed_compiles.join(", ") })}${(j.notes ?? []).filter((n) => n.includes("Couldn't compile") || n.includes("Left out of the mode list")).map((n) => ` ${n}`).join("")}`, true);
      else if (j.state === "done" && !id && again) toast(running || !game.dedicated ? t("repairedRestart") : t("repaired"));
      else if (j.state === "done") toast(t(`${remove ? "doneRemoved" : again ? "doneReinstalled" : "doneInstalled"}${running ? "Next" : ""}`, { what }));
      else toast(j.error || (remove ? t("removeFailed", { what }) : t("installFailed", { what })), true);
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
      <SectionHead docs="mods-page" title={t("mods")} note={t("pageNote", { where })}>
        {ON_THIS_COMPUTER && !game.dedicated && (
          <>
            <button className="btn" onClick={openSetup}>{t("runFullSetup")}</button>
            <Info text={t("setUpAnotherGameOr")} />
          </>
        )}
      </SectionHead>
      {/* installing copies files on the computer: a phone looks, it doesn't change */}
      {!ON_THIS_COMPUTER && <p className="muted">{t("installAndRemoveModsOn")}</p>}
      {/* (a server's Copy mods: under the heading, not above it) */}
      {top}

      {busy && (
        <SteamProgress
          value={job?.progress ?? 0}
          title={busy.endsWith(":remove") ? t("removing") : busy === "core:repair" ? t("repairing") : busy.endsWith(":repair") ? t("reinstalling") : t("installing")}
          text={now ? `${now.label}${now.detail ? ` · ${now.detail}` : ""}` : t("gettingReady")}
        />
      )}
      {running && !game.dedicated && !busy && <div className="banner"><div>{t("theGameIsRunningChanges")}</div></div>}

      {!setUp ? (
        <div className="panel">
          <h3>{t("notOnYet", { where })}</h3>
          <p className="muted measure">{t("theBasicsComeFirstThe")}</p>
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
            <Info text={t("aGameModeChangesHow")} />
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
            return (
              <div key={c.id} className={`mod${on ? " on" : ""}`}>
                <Icon name={c.id.replace(/^(mode|addon)-/, "")} size={22} />
                <span className="mod-name">{c.name}<small>{c.kind === "addon" ? "Add-on" : t("gameMode")}{!c.builtin && on ? " · installed" : ""}</small><span className="mode-src"><SourceBadge s={{ kind: "builtin", label: "Built-in", title: t("comesWithLonerStrike") }} /></span></span>
                {c.description && <span className="mod-desc">{c.description}</span>}
                {/* how bots play it, under the description as on Play's mode cards */}
                {rating && <span className={`bots-note ${rating}`} title={BOT_RATING_INFO}>{BOT_NOTE[rating]}</span>}
                {/* a card's notes on a line of their own (.mod .row > .small-note), then its buttons:
                    the one to use it first, keeping it up next, removing last */}
                <div className="row">
                  {c.builtin ? (
                    <span className="muted small-note">{t("comesWithLonerStrike")}</span>
                  ) : !ON_THIS_COMPUTER ? (
                    on && <span className="muted small-note">{t("installed")}</span>
                  ) : on && unbuilt.includes(c.id) ? (
                    <span className="err-text small-note">{t("didnTBuildSoIt")}</span>
                  ) : null}
                  {switchAt(c)}
                  {own && !running && on && c.kind === "mode" && <button className="btn" onClick={() => playIt(c.id)}>{t("playIt")}</button>}
                  {c.builtin || !ON_THIS_COMPUTER ? null : on ? (
                    <>
                      <BusyButton className={`btn${unbuilt.includes(c.id) ? " primary" : ""}`} busy={busy === `${c.id}:repair`} disabled={!!busy} label={unbuilt.includes(c.id) ? "Try again" : "Reinstall"} busyLabel={unbuilt.includes(c.id) ? "Trying again…" : "Reinstalling…"} onClick={() => change(c.id, false, c.name, true)} />
                      <BusyButton className="btn danger" busy={busy === `${c.id}:remove`} disabled={!!busy} label={t("remove")} busyLabel={t("removing")} onClick={() => change(c.id, true, c.name)} />
                    </>
                  ) : (
                    <BusyButton className="btn primary" busy={busy === `${c.id}:install`} disabled={!!busy} label={t("install")} busyLabel={t("installing")} onClick={() => change(c.id, false, c.name)} />
                  )}
                </div>
              </div>
            );
          })}
          {!items.length && <p className="muted">{t("nothingMatchesThisFilter")}</p>}
        </div>
        </>
      )}

      {setUp && <CommunityModes />}{/* (community) */}
      {setUp && <OwnModes />}{/* (origin: made by me / remixed) */}
      {setUp && <OwnPlugins />}

      {/* the basics put in again where they are (a Steam update, a file check or an antivirus can undo
          them): settings, presets and add-ons stay */}
      {setUp && ON_THIS_COMPUTER && (
        <div ref={repairRef} className={`panel row between lightable${lit ? " settings-lit" : ""}`}>
          <div>
            <b>{t("repairLonerStrike")}</b>
            <p className="muted">{t("repairNote", { where })}</p>
          </div>
          <BusyButton className="btn" busy={busy === "core:repair"} disabled={!!busy} label={t("repair")} busyLabel={t("repairing")} onClick={() => change(null, false, undefined, true)} />
        </div>
      )}

      {/* your own game: one place to remove it all, in Settings; a server keeps its own button here */}
      {setUp && ON_THIS_COMPUTER && (
        <div className="panel row between">
          <div>
            <b>{t("removeLonerStrike")}</b>
            <p className="muted">{t("removeAllNote", { where })}</p>
          </div>
          {game.dedicated ? (
            <BusyButton className="btn danger" busy={busy === "core:remove"} disabled={!!busy} label={t("removeLonerStrike")} busyLabel={t("removing")} onClick={() => change(null, true)} />
          ) : (
            <button className="btn" onClick={() => go("settings", "setup")}>{t("removeItInSettings")}</button>
          )}
        </div>
      )}
    </div>
  );
}

/** AMX Mod X plugins the player adds themselves: a .amxx, or a .sma compiled here. */
function OwnPlugins() {
  const { t } = useT("mods");
  const toast = useToast();
  const ask = useConfirm();
  const [list, setList] = useState<string[] | null>(null);
  const [failed, setFailed] = useState(false);
  const { run, busy } = useActions();
  const key = (what: string) => `mods:${targetKey()}:plugin:${what}`;
  const load = () => {
    setFailed(false);
    getJson<{ plugins: string[] }>("/api/mods/plugins").then((r) => setList(r.plugins ?? [])).catch((e) => !isAbort(e) && setFailed(true));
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
  type R = { ok?: boolean; error?: string; cancelled?: boolean; name?: string; plugins?: string[] };
  const add = () => run(key("add"), async () => {
    const r = await postJson<R>("/api/mods/plugins/add").catch((): R => ({ error: t("couldnTReachTheApp") }));
    if (r.cancelled) return;
    if (r.error) return toast(serverText(r), true);
    setList(r.plugins ?? []);
    toast(t("addedNext", { name: r.name }));
  }, t("addingAPlugin"));
  const remove = async (name: string) => {
    if (!(await ask(t("removeOwnAsk", { name }), { ok: t("remove"), danger: true }))) return;
    await run(key(`remove:${name}`), async () => {
      const r = await postJson<R>("/api/mods/plugins/remove", { name }).catch((): R => ({ error: t("couldnTReachTheApp") }));
      if (r.error) return toast(serverText(r), true);
      setList(r.plugins ?? []);
      toast(`Removed ${name}`);
    }, `Removing ${name}…`);
  };
  return (
    <section>
      <SectionHead docs="own-plugins" title={t("yourOwnPlugins")} note={t("amxModXPluginsYou")}>
        {ON_THIS_COMPUTER && <BusyButton busy={busy(key("add"))} label={t("addAPlugin")} busyLabel={t("adding")} onClick={add} />}
      </SectionHead>
      {list === null && failed ? (
        <LoadError text={t("couldnTLoadYourPlugins")} onRetry={load} />
      ) : list === null ? (
        <Skeleton rows={2} />
      ) : list.length ? (
        <ul className="people">
          {list.map((n) => (
            <li key={n}>
              <div className="person">
                <span className="person-name">{n} <SourceBadge s={mine.has(n.toLowerCase()) ? { kind: "mine", label: t("madeByYou"), title: t("itsSourceIsInThe") } : { kind: "added", label: t("added"), title: t("addedFromAFile") }} /></span>
                <span className="person-sub mono">addons/amxmodx/plugins/{n}.amxx</span>
              </div>
              {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={busy(key(`remove:${n}`))} label={t("remove")} busyLabel={t("removing")} onClick={() => remove(n)} />}
            </li>
          ))}
        </ul>
      ) : (
        <p className="muted">{ON_THIS_COMPUTER ? t("noneYet") : t("noneYetPhone")}</p>
      )}
    </section>
  );
}
