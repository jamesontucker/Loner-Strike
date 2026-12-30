import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { fitsMode, MODE_PREFIX, STOCK_NAME } from "../modeMaps";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJson, getJsonAt, ON_THIS_COMPUTER, postJson, SETUP_ON_COMPUTER, targetKey, useActions, useActivity } from "../api";
import { BOT_NOTE, BOT_RATING, BOT_RATING_INFO, BOT_STYLE_GROUP, BOT_STYLE_NOTE, BOT_STYLES, gameTitle } from "../games";
import { Icon } from "../icons";
import { reloadAppInfo, useAppInfo, useTarget } from "../queries";
import { useNav } from "../store";
import { usePlayDraft, usePlayDrafts, useRecentModes } from "../stores/playDraft";
import type { AppInfo, MapInfo, Mode, Online } from "../types";
import { PlayCrossBanners } from "../crossLinks";
import { afterSheetBack, Banner, BusyButton, focusLeft, Info, SectionHead, Sheet, Switch, useCommand, useConfirm, useToast } from "../ui";
import { BotTalkStatus, openBots } from "./BotTalk";
import { COLLATOR, MapCard } from "./Maps";
import { CommunityLink, modeSource, SourceBadge, SourceFilter, useCommunity, useOrigins, type SourceKind } from "./tools/community/chip";
import { DocsLink } from "./DocsLink";
import { MatchMode } from "./MatchMode";
import { ModeSettings } from "./ModeSettings";
import { serverText, gameLanguage, tr, Trans, useT } from "../i18n";
import { CareerHint, ContinueCareer } from "./career/ContinueCareer";
import { FriendsRow, LastGamePanel, UnfriendNote } from "./botfriends/PlayFriends";
import { DeckControls } from "./deck/Deck"; // 2.0: the Steam Deck's buttons for the game
import { CoachRecordingNote, CoachSwitch } from "./coach/CoachSwitch";
import { PlayServerName } from "./PlayServerName";
import { useBotFriends } from "./botfriends/api";
import { modeDesc, modeName, presetDesc, presetName } from "../gameText";
import { NoGameHelp } from "./NoGameHelp";
import { ForeignBots } from "./ForeignBots";
import { groupLabel, MODE_GROUP_IDS, useModeGroups, useMoveMode } from "../modeGroups";
import { Menu } from "../menu";
import { ModeMapsMissing } from "./MapCopy";
import { keyLabel, openSettingsAt, useOverlaySettings } from "./overlay/OverlaySettings";

/** What starting the game answers; `note` is a quiet line to show (e.g. the fixed Ham Sandwich put back). */
type LaunchReply = { ok?: boolean; error?: string; note?: string | null };

/** A start that hasn't brought the game up after this long can be sent again (CrossOver
 *  can take a minute to open the game). */
const LAUNCH_CEILING_MS = 90000;
/** The game open but not hosting this long: Play offers the repair (the plugin may not be loading). */
const STUCK_MS = 20000;

/** The game modes as cards, each saying how well bots play it: the same before a game (to
 *  pick the one to start in) and in one (to switch). Pick a mode's sheets also get a search
 *  box (name and description) and the modes played lately first (`recent`, newest first). */
function ModeCards({ modes, current, busy, onPick, live, search, recent }: { modes: { id: string; name: string; desc?: string }[]; current?: string; busy?: string | null; onPick: (id: string) => void; live?: boolean; search?: boolean; recent?: string[] }) {
  const { t } = useT("play");
  const community = useCommunity(); // (community chip)
  const origins = useOrigins(); // (origin: your own and remixed Studio modes)
  // where each came from (Built-in, Made by you, Community), with a filter on a long list
  const [only, setOnly] = useState<SourceKind | "all">("all");
  const [q, setQ] = useState("");
  // the search box takes the keys when the sheet opens (an effect, not autoFocus: the Sheet's own
  // first-field focus runs after autoFocus and, in React's dev double mount, wins)
  const find = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!TOUCH) find.current?.focus();
  }, []);
  const listed = [...modes].sort((a, b) => modeName(a).localeCompare(modeName(b))).map((m) => ({ m, src: modeSource(m.id, community, origins) }));
  // (in their groups: Classic first, More modes last; ux-a-modes-120)
  const groups = useModeGroups();
  const move = useMoveMode();
  const long = listed.length > 6;
  const query = search && long ? q.trim().toLocaleLowerCase() : "";
  const matches = (m: { id: string; name: string; desc?: string }) => !query || modeName(m).toLocaleLowerCase().includes(query) || (!!m.desc && modeDesc(m).toLocaleLowerCase().includes(query));
  const shown = listed.filter((x) => (only === "all" || x.src.kind === only || x.m.id === current) && matches(x.m));
  // (the last few played that are still here, while not searching or showing only some; in a
  // game, not the one playing now: its card says so in the list)
  const lately = query || only !== "all" ? [] : (recent ?? []).filter((id) => !(live && id === current)).map((id) => listed.find((x) => x.m.id === id)).filter((x) => !!x).slice(0, RECENT_SHOWN);
  const card = ({ m, src }: (typeof listed)[number]) => {
    const rating = BOT_RATING[m.id] ?? "great";
    const at = groups.groupOf(m.id);
    return (
      <div key={m.id} className="mode-wrap">
      <button className="mode" aria-pressed={current === m.id} disabled={!!busy} aria-busy={busy === m.id} onClick={() => onPick(m.id)}>
        <span className="mode-icon">
          <Icon name={m.id} size={26} />
        </span>
        {live && current === m.id && <span className="tag mode-now">{t("modes.playingNow")}</span>}
        <span className="mode-name">{busy === m.id && <span className="spinner" aria-hidden="true" />}{modeName(m)}</span>
        {m.desc && <span className="mode-desc"><bdi>{modeDesc(m)}</bdi></span>}
        {/* (a mode that isn't built in says whose it is, in whatever group it's in) */}
        {src.kind !== "builtin" && <span className="mode-src"><SourceBadge s={{ ...src, label: t(`common:modeGroups.${src.kind === "mine" ? "yours" : src.kind}`) }} /></span>}
        <span className={`bots-note ${rating}`} title={BOT_RATING_INFO}>{BOT_NOTE[rating]}</span>
      </button>
      {/* Move to…: where this computer lists it (the app's settings: the overlay and the phone too) */}
      {groups.ready && (
        <Menu
          className="mode-move"
          caret={false}
          ariaLabel={t("common:modeGroups.moveLabel", { mode: modeName(m) })}
          label={<span aria-hidden="true">⋯</span>}
          groups={[
            { title: t("common:modeGroups.moveTo"), items: MODE_GROUP_IDS.map((g) => ({ label: groupLabel(g), pressed: at.group === g, on: () => void (g !== at.group && move(m, g === at.own ? null : g)) })) },
            { items: at.moved ? [{ label: t("common:modeGroups.putBack"), on: () => void move(m, null) }] : [], note: t("common:modeGroups.onlyHere") },
          ]}
        />
      )}
      </div>
    );
  };
  const filter = long && <SourceFilter label={t("modes.show")} kinds={listed.map((x) => x.src.kind)} value={only} onChange={setOnly} />;
  return (
    <>
    {search && long ? (
      <div className="modes-find">
        {/* (Enter picks the first one found) */}
        <input ref={find} className="search" type="search" placeholder={t("modes.search")} aria-label={t("modes.search")} value={q} onChange={(e) => setQ(e.target.value)} onKeyDown={(e) => { if (e.key === "Enter" && query && shown[0] && !busy) { e.preventDefault(); onPick(shown[0].m.id); } }} />
        {filter}
      </div>
    ) : filter}
    {lately.length > 0 && (
      <section className="modes-lately" aria-labelledby="modes-lately">
        <h3 id="modes-lately" className="modes-head">{t("modes.recent")}</h3>
        <div className="modes">{lately.map(card)}</div>
      </section>
    )}
    {query && shown.length === 0 && <p className="muted" role="status">{t("modes.noMatch", { q: q.trim() })}</p>}
    {/* the modes in their groups (a search keeps them, without the empty ones); until the app has
        said where each goes, one list A to Z */}
    {groups.ready ? (
      groups.group(shown, (x) => x.m).map((g) => (
        <section key={g.id} className="modes-group" aria-label={g.label} data-group={g.id}>
          <h3 className="modes-head">{g.label}</h3>
          <div className="modes">{g.items.map(card)}</div>
        </section>
      ))
    ) : (
      <>
        {lately.length > 0 && <h3 className="modes-head">{t("modes.all")}</h3>}
        <div className="modes">{shown.map(card)}</div>
      </>
    )}
    </>
  );
}
/** How many modes Recently played shows. */
const RECENT_SHOWN = 3;

/** Your own game's modes played lately, newest first: the ones the app saw it playing
 *  (stores/playDraft), then your last game with bots if it isn't among them (written by the
 *  game before the app kept a list). Nothing for a server. */
function useLately(game: string, own: boolean): string[] {
  const kept = useRecentModes(game);
  const last = useBotFriends(own && !!game).data?.last?.mode;
  if (!own || !game) return [];
  return last && !kept.includes(last) ? [...kept, last] : kept;
}

/** "Each mode remembers its own settings..." with the bot rating's ? kept on the last word */
function ModesNote() {
  const { t } = useT("play");
  return <Trans t={t} k="modes.note" components={{ nowrap: <NowrapInfo /> }} />;
}
const NowrapInfo = ({ children }: { children?: React.ReactNode }) => <span className="nowrap">{children}<Info text={BOT_RATING_INFO} /></span>;
const getMoreModes = (before?: () => void) => (
  <button className="link" onClick={() => { before?.(); useNav.getState().go("mods"); }}>{tr("play:modes.getMore")}</button>
);

/** Pick a mode's top right: Get more modes, Docs, and Close (a long list's Cancel is far down) */
function SheetActions({ close }: { close: () => void }) {
  return (
    <>
      {getMoreModes(close)}
      <DocsLink to="modes" what={tr("play:modes.pick")} small={false} />
      <button type="button" className="btn" onClick={close}>{tr("common:close")}</button>
    </>
  );
}

/** The quiet line under Play: how voice and AI Conversation are set, the pages with the rest, and
 *  what else the page has (your own game only). */
/** While your game runs: which key opens the overlay in it (the UX audit's P6), or why none does,
 *  with the way to Settings › Overlay. Only on the computer the game runs on. */
function OverlayKeyLine() {
  const { t } = useT("play");
  const o = useOverlaySettings();
  const ask = useConfirm();
  const v = o.ovs;
  if (!ON_THIS_COMPUTER || !v || typeof v.key !== "string") return null;
  const key = keyLabel(v.key);
  const k = !v.key_on ? "live.keyOff" : v.conflict ? "live.keyTaken" : v.menu ? "live.keyMenu" : "live.keyOverlay";
  return (
    <p className="small-note overlay-key-line" data-overlay-key>
      <Trans t={t} k={k} vars={{ key, cmd: v.conflict ?? "" }} components={{ link: <button type="button" className="link inline" onClick={() => openSettingsAt("overlay", ask, { key: "play", label: tr("nav:page.quickPlay") })} /> }} />
    </p>
  );
}

function PlayLinks({ children }: { children?: React.ReactNode }) {
  const { t } = useT("play");
  const go = useNav.getState().go;
  return (
    <BotTalkStatus quiet>
      <span>
        <Trans t={t} k="start.more" components={{
          bots: <button type="button" className="link inline" onClick={() => openBots("bots")} />,
          rules: <button type="button" className="link inline" onClick={() => go("match")} />,
          addons: <button type="button" className="link inline" onClick={() => go("addons")} />,
        }} />
      </span>
      {children}
    </BotTalkStatus>
  );
}

export function PlayIdle({ app, reason, gameOpen, maps, openSetup }: { app: AppInfo | null; reason: string; gameOpen: boolean; maps: MapInfo[]; openSetup: () => void }) {
  const { t } = useT("play");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const tk = targetKey();
  // (2.0: what you made, picked here, says where to edit it: PlayCrossBanners)
  const madeHere = useOrigins();
  const key = (what: string) => `play:${tk}:${what}`;
  // after a start is sent, the button keeps saying Starting… until the game comes up
  // (stores/playDraft ends it), the request fails, or LAUNCH_CEILING_MS passes
  const launchedAt = usePlayDrafts((s) => s.launching[tk]);
  const { startLaunch, endLaunch } = usePlayDrafts.getState();
  const [, tick] = useState(0);
  const overdue = launchedAt !== undefined && Date.now() - launchedAt >= LAUNCH_CEILING_MS;
  useEffect(() => {
    if (launchedAt === undefined || overdue) return;
    const timer = setTimeout(() => tick((n) => n + 1), launchedAt + LAUNCH_CEILING_MS - Date.now() + 50);
    return () => clearTimeout(timer);
  }, [launchedAt, overdue]);
  const starting = busy(key("launch")) || (launchedAt !== undefined && !overdue);
  // open but not hosting for a while: Loner-Strike may not be loading in it
  const [stuck, setStuck] = useState(false);
  useEffect(() => {
    setStuck(false);
    // (only after the app started it: open at its menu or on someone else's server is fine)
    if (!gameOpen || launchedAt === undefined) return;
    const timer = setTimeout(() => setStuck(true), STUCK_MS);
    return () => clearTimeout(timer);
  }, [gameOpen, launchedAt]);
  const [pickingMode, setPickingMode] = useState(false);
  const [showRules, setShowRules] = useState(false);
  const game = gameTitle(app?.game?.id);
  const gameId = app?.game?.id ?? "";
  // the form, kept per game across pages and restarts
  const [draft, setDraft] = usePlayDraft(gameId);
  const changed = draft.changed;
  const lately = useLately(gameId, tk === "local");
  const optsQ = useQuery({
    queryKey: ["startOptions", gameId],
    queryFn: () => getJson<StartOptions>("/api/app/start-options"),
    enabled: !!gameId,
  });
  const opts = optsQ.data && Array.isArray(optsQ.data.modes) ? optsQ.data : null;
  const launchMenu = () => run(key("open"), async () => {
    const r = await postJson<LaunchReply>("/api/app/launch", { menu: true, lang: gameLanguage() }).catch((): LaunchReply => ({ error: tr("common:errors.unreachable") }));
    if (r.error) toast(serverText(r), true);
    else {
      toast(tr("play:launch.opening", { game }));
      if (r.note) toast(serverText(r, "note"));
    }
  }, tr("play:launch.opening", { game }));
  // an open game ignores a new launch, so starting means closing it first (asked here; a
  // phone can't close it, and the app answers it with what to do)
  const restart = gameOpen;
  const closeHere = restart && ON_THIS_COMPUTER;
  const launch = async (map?: string, bots?: number) => {
    if (starting) return;
    if (closeHere && !(await ask(map ? tr("play:launch.closeAskMap", { game, map }) : tr("play:launch.closeAsk", { game }), { ok: tr("play:launch.restartAndStart") }))) return;
    // never chosen before: start with the defaults shown, so they're saved like a choice
    const fresh = Object.fromEntries(Object.entries(DEFAULTS).filter(([k]) => !changed[k] && mode?.settings[k] == null));
    const start = mode ? { mode: mode.id, settings: { ...fresh, ...changed } } : {};
    return run(key("launch"), async () => {
      const r = await postJson<LaunchReply>("/api/app/launch", { ...(map ? { map } : {}), ...(bots !== undefined ? { bots } : {}), ...start, ...(restart ? { restart: true } : {}), lang: gameLanguage() }).catch((): LaunchReply => ({ error: tr("common:errors.unreachable") }));
      if (r.error) {
        endLaunch(tk);
        toast(serverText(r), true);
      } else {
        toast(tr("play:launch.starting", { game }));
        // (quiet: the app put the fixed Ham Sandwich back before starting, hamguard.rs)
        if (r.note) toast(serverText(r, "note"));
        startLaunch(tk);
      }
    }, tr(`play:launch.${closeHere ? "restarting" : "starting"}${map ? "On" : ""}`, { game, map }));
  };
  const bots = app?.bots ?? null;
  const modes = opts ? [...opts.modes].sort((a, b) => modeName(a).localeCompare(modeName(b))) : [];
  const mode = modes.find((m) => m.id === (draft.mode ?? opts?.mode)) ?? modes.find((m) => m.id === "classic") ?? modes[0];
  const value = (cvar: string) => changed[cvar] ?? mode?.settings[cvar] ?? DEFAULTS[cvar] ?? null;
  // saved for the next game straight away too, so the Bots and Rules pages show the same
  // (not while the game's open: then it's kept here and goes in when the game starts)
  const qc = useQueryClient();
  const keep = (path: string, body: unknown) => {
    if (gameOpen) return;
    void postJson<{ error?: string }>(path, body)
      .then((r) => {
        if (r.error) return;
        void qc.invalidateQueries({ queryKey: ["savedSettings"] });
        if (path.endsWith("/bots")) reloadAppInfo();
      })
      .catch(() => {});
  };
  const change = (cvar: string, v: string) => {
    setDraft({ changed: { ...changed, [cvar]: v } });
    if (mode) keep("/api/app/saved-settings", { mode: mode.id, cvar, value: v });
  };
  const setBots = (n: number) => {
    setDraft({ bots: n });
    keep("/api/app/saved-settings/bots", { bots: n, ...(mode ? { mode: mode.id } : {}) });
  };
  const pickMode = (id: string) =>
    // time limit and friendly fire belong to the mode: show the new mode's own (bot settings stay)
    setDraft({ mode: id, changed: Object.fromEntries(Object.entries(changed).filter(([k]) => k === "bot_difficulty" || k === "gm_botstyle")) });
  if (app?.game && !app.game.installed?.includes("core")) {
    return (
      <div className="idle">
        <div className="idle-hero">
          <h1>{t("notSetUp.title")}</h1>
          <p>{t("notSetUp.text", { game })}</p>
          {ON_THIS_COMPUTER ? (
            <button className="btn launch" onClick={openSetup}>
              <Icon name="play" size={22} />
              {t("notSetUp.setUp")}
            </button>
          ) : (
            <p className="muted">{SETUP_ON_COMPUTER}</p>
          )}
          <div className="last">
            {starting ? (
              <button className="link inline" disabled aria-busy>{t("notSetUp.starting", { game })}</button>
            ) : (
              <Trans t={t} k={overdue ? "notSetUp.stillNotOpen" : "notSetUp.startWithout"} vars={{ game }} components={{ start: <button className="link inline" onClick={() => launch()} /> }} />
            )}
          </div>
        </div>
      </div>
    );
  }
  const recent = maps.filter((m) => m.recent >= 0).sort((a, b) => a.recent - b.recent).slice(0, 10);
  const favs = maps.filter((m) => m.fav && !m.hidden).sort((a, b) => COLLATOR.compare(a.name, b.name));
  const stock = app?.game?.id === "czero" ? "de_dust2_cz" : "de_dust2";
  // a picked map that's gone since (deleted, or hidden) falls back like no pick
  const pick = draft.map && (!maps.length || maps.some((m) => m.name === draft.map && !m.hidden)) ? draft.map : "";
  const map = pick || app?.lastmap || recent[0]?.name || favs[0]?.name || (maps.some((m) => m.name === stock) ? stock : maps[0]?.name) || stock;
  const botCount = draft.bots ?? bots ?? 9;
  // does the map suit the mode by its name (only for modes that play on maps named for them)?
  const zmOn = readMapPrefs(mode?.id).zm !== false;
  const mapInfo = maps.find((m) => m.name === map);
  const suits = !mode || !MODE_PREFIX[mode.id] || fitsMode(mode.id, mapInfo ?? ({ name: map } as MapInfo), zmOn);
  const suggest = suits || !mode ? null : ([...recent, ...favs, ...maps].find((m) => !m.hidden && fitsMode(mode.id, m, zmOn))?.name ?? null);
  // Jump straight in: in a mode that plays on its own maps, only those (the same test as the hint
  // above and the map list's "Maps for {mode}"): recent first, then favorites, then the rest by name
  const ownMaps = !!mode && !!MODE_PREFIX[mode.id];
  const jumpMaps = !ownMaps
    ? (recent.length > 0 ? recent : favs).slice(0, 6)
    : [...new Map([...recent, ...favs, ...[...maps].sort((a, b) => COLLATOR.compare(a.name, b.name))].filter((m) => !m.hidden && fitsMode(mode.id, m, zmOn)).map((m) => [m.name, m] as const)).values()].slice(0, 6);
  // what needs a mode shows greyed while the modes load, so the form doesn't jump
  const withMode = !!mode || optsQ.isLoading;
  const noBots = !mode || botCount === 0;
  const time = value("mp_timelimit");
  const timeSays = time === null ? t("rules.asMode") : time === "0" ? t("rules.noLimit") : t("field.minutes", { n: time });
  // changed here from what the mode has saved: the Rules line stands out
  const rulesChanged = ["mp_timelimit", "mp_friendlyfire"].some((c) => changed[c] !== undefined && changed[c] !== (mode?.settings[c] ?? (c === "mp_friendlyfire" ? "0" : null)));

  if (!app?.game) {
    return (
      <div className="idle">
        {/* (with where to get it: B-W7 on the c13 Windows bench, the Steam links were only on the first screen) */}
        <NoGameHelp level={1} className="idle-hero no-game-help" title={t("noGame.title")} need={reason || undefined} />
      </div>
    );
  }

  return (
    <div className="idle">
      <div className="start">
        <div className="section-title">
          <h1>{t("start.title")}</h1>
          <div className="section-actions"><DocsLink to="playing" what="playing" small={false} /></div>
        </div>
        {targetKey() === "local" && <ContinueCareer />}
        {targetKey() === "local" && <CareerHint />}
        {targetKey() === "local" && (
          <PlayCrossBanners
            ownMode={mode && ["mine", "remix"].includes(madeHere?.modes[mode.id]?.kind ?? "") ? { id: mode.id, name: modeName(mode) } : null}
            ownMap={madeHere?.maps[map.toLowerCase()]?.kind === "mine" ? map : null}
          />
        )}
        {/* (a phone can't restart the game: what to do there) */}
        {gameOpen && !ON_THIS_COMPUTER && <p className="muted">{t("start.openOnComputer", { game })}</p>}
        {stuck && ON_THIS_COMPUTER && (
          <Banner action={<button className="btn" onClick={() => useNav.getState().go("mods", "repair")}>{t("start.openMods")}</button>}>
            {t("start.stuck")}
          </Banner>
        )}
        {targetKey() === "local" && ON_THIS_COMPUTER && <ForeignBots app={app} />}
        {targetKey() === "local" && <UnfriendNote />}
        <div className="start-box start-grid">
          {modes.length > 0 && mode ? (
            <div className="field">
              <span id="start-mode">{t("field.mode")}</span>
              <button type="button" className="map-picker-button" aria-haspopup="dialog" aria-labelledby="start-mode start-mode-name" onClick={() => setPickingMode(true)}>
                <span id="start-mode-name">{modeName(mode)}</span>
                <span className="caret" aria-hidden="true">▾</span>
              </button>
            </div>
          ) : optsQ.isFetching ? (
            <div className="field">
              <span>{t("field.mode")}</span>
              <div className="mode-load-error loading" aria-live="polite"><span className="spinner" aria-hidden="true" /> {t("field.loadingModes")}</div>
            </div>
          ) : (
            // the modes didn't load (or came back unreadable): said where the Mode picker goes, with Retry
            !opts && (
              <div className="field">
                <span>{t("field.mode")}<Info text={t("field.modeFailedInfo")} /></span>
                <div className="mode-load-error" role="alert">
                  <span>{t("field.modesFailed")}</span>
                  <span aria-hidden="true">·</span>
                  <button type="button" className="link inline" onClick={() => void optsQ.refetch()}>{t("field.retry")}</button>
                </div>
              </div>
            )
          )}
          {pickingMode && (
            <Sheet label={t("modes.pick")} onClose={() => setPickingMode(false)} className="sheet wide switch-mode">
              <div className="sheet-body">
                <SectionHead title={t("modes.pick")} note={<ModesNote />}><SheetActions close={() => setPickingMode(false)} /></SectionHead>
                <ModeCards search recent={lately} modes={modes} current={mode?.id} onPick={(id) => { pickMode(id); setPickingMode(false); }} />
                {targetKey() === "local" && <p className="small-note"><CommunityLink kind="mode" label={t("modes.community")} link before={() => setPickingMode(false)} /></p>}{/* (community) */}
                <div className="row">
                  <button className="btn" onClick={() => setPickingMode(false)}>{tr("common:actions.cancel")}</button>
                </div>
              </div>
            </Sheet>
          )}
          <div className="field">
            <span id="start-map">{t("field.map")}</span>
            <MapPicker value={map} maps={maps} mode={mode?.id} modeName={mode ? modeName(mode) : undefined} recent={recent} favs={favs} onPick={(m) => setDraft({ map: m })} labelledBy="start-map" />
            {/* (a mode that plays on its own maps, Zombie Escape's ze_ or Surf's surf_, picked with a map
                that isn't one: said, with one of its maps a click away) */}
            {mode && !suits && (
              <small className="same-as map-hint" role="status">
                {suggest ? (
                  <Trans t={t} k="maps.notForModeTry" vars={{ map, mode: modeName(mode), other: suggest }} components={{ pick: <button type="button" className="link inline" onClick={() => setDraft({ map: suggest })} /> }} />
                ) : (
                  <Trans t={t} k="maps.notForModeGet" vars={{ map, mode: modeName(mode) }} components={{ link: <button type="button" className="link inline" onClick={() => useNav.getState().go("more", "maps")} /> }} />
                )}
              </small>
            )}
          </div>
          <div className="field">
            <span>{t("field.bots")}</span>
            <div className="seg" role="group" aria-label={t("field.bots")}>
              {[...new Set([0, 5, 9, 15, botCount])].sort((a, b) => a - b).map((n) => <button key={n} aria-pressed={botCount === n} onClick={() => setBots(n)}>{n === 0 ? t("field.noBots") : n}</button>)}
            </div>
            {/* (the same count as Bots, its one home: saved in the same place) */}
            {targetKey() === "local" && (
              <small className="same-as">
                <Trans t={t} k="field.botsSame" components={{ bots: <button type="button" className="link inline" onClick={() => openBots("bots")} /> }} />
              </small>
            )}
          </div>
          {/* (with no bots, or the modes still loading, these keep their places, greyed) */}
          {withMode && (
            <div className="field">
              <span>{t("field.difficulty")}<Info text={t("field.difficultyInfo")} /></span>
              <div className="seg" role="group" aria-label={t("field.difficulty")}>
                {["easy", "normal", "hard", "expert"].map((l, i) => <button key={l} aria-pressed={value("bot_difficulty") === String(i)} disabled={noBots} onClick={() => change("bot_difficulty", String(i))}>{t(`field.level.${l}`)}</button>)}
              </div>
            </div>
          )}
          {withMode && (
            <div className="field">
              <span id="start-style">{t("field.style")}</span>
              <BotStylePicker value={value("gm_botstyle") ?? DEFAULTS.gm_botstyle} disabled={noBots} onPick={(v) => change("gm_botstyle", v)} labelledBy="start-style" />
            </div>
          )}
          {withMode && (
            <button type="button" className={`start-rules${rulesChanged ? " changed" : ""}`} aria-expanded={showRules && !!mode} aria-controls="start-rules" disabled={!mode} onClick={() => setShowRules((o) => !o)}>
              <span className="start-rules-mark" aria-hidden="true">▸</span>
              <span>{mode ? t("rules.line", { time: timeSays, fire: value("mp_friendlyfire") === "1" ? t("rules.fireOn") : t("rules.fireOff") }) : tr("nav:section.match")}</span>
            </button>
          )}
          {mode && showRules && (
            <div className="start-rules-fields" id="start-rules">
              <label className="field">
                <span>{t("field.timeLimit")}</span>
              <select value={value("mp_timelimit") ?? ""} onChange={(e) => change("mp_timelimit", e.target.value)}>
                {value("mp_timelimit") === null && <option value="">{t("field.asMode")}</option>}
                {TIME_LIMITS.map((v) => <option key={v} value={v}>{v === "0" ? t("field.none") : t("field.minutes", { n: v })}</option>)}
                {value("mp_timelimit") !== null && !TIME_LIMITS.some((v) => v === value("mp_timelimit")) && <option value={value("mp_timelimit")!}>{t("field.minutes", { n: value("mp_timelimit") })}</option>}
              </select>
              </label>
              <div className="field">
                <span>{t("field.friendlyFire")}</span>
              <div className="seg" role="group" aria-label={t("field.friendlyFire")}>
                {[["0", t("field.off")], ["1", t("field.on")]].map(([v, l]) => <button key={v} aria-pressed={(value("mp_friendlyfire") ?? "0") === v} onClick={() => change("mp_friendlyfire", v)}>{l}</button>)}
              </div>
              </div>
            </div>
          )}
          {mode && <ModeSettings mode={mode.id} />}
          {targetKey() === "local" && botCount > 0 && <FriendsRow bots={botCount} />}
          {/* (the coach for Play games: Classic is recorded and reviewed when it's on; playcoach.rs) */}
          {targetKey() === "local" && <CoachSwitch mode={mode?.id} />}
          {/* (the game's name in the scoreboard and friends' server list: the Friends tab's one name) */}
          {targetKey() === "local" && <PlayServerName />}
        </div>
        <BusyButton
          className="btn launch"
          busy={starting}
          label={<><Icon name="play" size={22} />{overdue ? t("launch.startAgain") : closeHere ? t("launch.restartAndPlay") : mode ? t("launch.playMode", { mode: modeName(mode), map }) : t("launch.play", { map })}</>}
          busyLabel={closeHere ? t("launch.restartingShort") : t("launch.startingShort")}
          onClick={() => launch(map, botCount)}
        />
        <PlayLinks>
          <button type="button" className="link inline" disabled={busy(key("open"))} aria-busy={busy(key("open"))} onClick={() => launchMenu()}>{busy(key("open")) ? tr("play:launch.opening", { game }) : t("start.openMainMenu")}</button>
        </PlayLinks>
        {targetKey() === "local" && <DeckControls />}
      </div>
      {(ownMaps ? maps.length > 0 : recent.length > 0 || favs.length > 0) && (
        <section className="jump">
          <div className="section-title">
            <h2>{t("jump.title")}</h2>
            <span className="muted small-note">{t("jump.note")}</span>
          </div>
          {jumpMaps.length > 0 ? (
            <div className="maps">
              {jumpMaps.map((m) => (
                <MapCard key={m.name} map={m} onClick={() => launch(m.name, botCount)} />
              ))}
            </div>
          ) : (
            <p className="muted jump-none">
              <Trans t={t} k="jump.noneForMode" vars={{ mode: modeName(mode!) }} components={{ link: <button type="button" className="link inline" onClick={() => useNav.getState().go("more", "maps")} /> }} />
            </p>
          )}
        </section>
      )}
      {/* (after Jump straight in: starting a game comes first, so it stays in view) */}
      {targetKey() === "local" && <LastGamePanel />}
    </div>
  );
}

export function PlayLive({ data, maps, refresh, openMaps }: { data: Online; maps: MapInfo[]; refresh: () => void; openMaps: () => void }) {
  const { t } = useT("play");
  const ask = useConfirm();
  const run = useCommand(refresh);
  const st = data.state;
  const recent = maps.filter((m) => m.recent >= 0 && m.name.toLowerCase() !== st.map.toLowerCase()).sort((a, b) => a.recent - b.recent).slice(0, 6);
  const [switching, setSwitching] = useState<Mode | null>(null);
  // your own game: the mode being played, the others a click away (a server's Modes tab lists them)
  const own = targetKey() === "local";
  const qc = useQueryClient();
  const [picking, setPicking] = useState(false);
  const lately = useLately(useAppInfo().data?.game?.id ?? "", own);
  const now = data.modes.find((m) => m.id === st.mode);
  const { run: once } = useActions();
  const tk = targetKey();
  const active = useActivity();
  // a mode switch or preset in progress (only one at a time), and a map change (same key as the Maps page)
  const modeBusy = active.find(([k]) => k.startsWith(`play:${tk}:mode:`))?.[0].slice(`play:${tk}:mode:`.length) ?? null;
  const goingTo = data.modes.find((m) => m.id === modeBusy);
  const presetBusy = active.find(([k]) => k.startsWith(`play:${tk}:preset:`))?.[0].slice(`play:${tk}:preset:`.length) ?? null;
  // (a map change in progress, here or on the Maps page: what the top bar says while it runs)
  const mapBusy = active.find(([k]) => k === `maps:${tk}:change`)?.[1] ?? null;
  const changeMap = (map: string) => once(`maps:${tk}:change`, () => run("gm_map", [map]), tr("play:live.changingMap", { map }));
  const switchMode = (m: Mode, map: string | null) => {
    if (modeBusy) return;
    // (a server on this computer then gets the mode's rotation maps it lacks from your game: the
    // copy's job shows under the modes)
    once(`play:${tk}:mode:${m.id}`, () => run("gm_mode", map ? [m.id, map] : [m.id]).then(() => { if (!own) void qc.invalidateQueries({ queryKey: ["setupJob"] }); }), map ? tr("play:live.switchingOn", { mode: modeName(m), map }) : tr("play:live.switching", { mode: modeName(m) }));
  };

  return (
    <div className="stack">
      {own && (
        <section>
          <PlayLinks />
          <OverlayKeyLine />
          <SectionHead docs="game-modes" title={t("live.gameMode")} />
          <CoachRecordingNote />
          <div className="panel row between now-mode">
            <div className="now-mode-what">
              <span className="mode-icon"><Icon name={st.mode} size={26} /></span>
              <div>
                <b>{now ? modeName(now) : st.mode}</b>
                {now?.desc && <p className="muted"><bdi>{modeDesc(now)}</bdi></p>}
              </div>
            </div>
            <div className="row now-mode-actions">
              {/* (the mode's own map search: a map picked there plays in this mode) */}
              {now && <BusyButton className="btn" busy={mapBusy !== null} disabled={!!modeBusy} label={t("live.switchMap")} busyLabel={mapBusy || t("live.switchMap")} onClick={() => { if (now) setSwitching(now); }} />}
              <BusyButton className="btn" busy={!!modeBusy} label={t("live.switchMode")} busyLabel={tr("play:live.switching", { mode: goingTo ? modeName(goingTo) : "" })} onClick={() => setPicking(true)} />
            </div>
          </div>
        </section>
      )}
      {picking && (
        <Sheet label={t("modes.pick")} onClose={() => setPicking(false)} className="sheet wide switch-mode">
          <div className="sheet-body">
            <SectionHead title={t("modes.pick")} note={<>{t("live.reloads")} <ModesNote /></>}><SheetActions close={() => setPicking(false)} /></SectionHead>
            <ModeCards live search recent={lately} modes={data.modes} current={st.mode} busy={modeBusy} onPick={(id) => { const m = data.modes.find((x) => x.id === id); setPicking(false); if (m) void afterSheetBack().then(() => setSwitching(m)); }} />
            <p className="small-note"><CommunityLink kind="mode" label={t("modes.community")} link before={() => setPicking(false)} /></p>{/* (community) */}
            <div className="row">
              <button className="btn" onClick={() => setPicking(false)}>{tr("common:actions.cancel")}</button>
            </div>
          </div>
        </Sheet>
      )}
      {st.mode === "match" && <MatchMode target={targetKey()} />}
      {st.mode && <ModeSettings mode={st.mode} live />}
      {switching && <SwitchMode mode={switching} current={st.mode} map={st.map} maps={maps} onClose={() => setSwitching(null)} onGo={(map) => {
        setSwitching(null);
        // a map picked in the mode's own list plays in that mode: one not named for it (an old
        // zm_ escape map in Zombie Escape, one from Show all maps) goes explicitly, so the
        // server's map presets don't switch the mode
        const m = map && maps.find((x) => x.name.toLowerCase() === map.toLowerCase());
        if (switching.id === st.mode) { if (map) (m && !fitsMode(st.mode, m, false) && MODE_PREFIX[st.mode] ? switchMode(switching, map) : changeMap(map)); } else switchMode(switching, map);
      }} />}
      {data.presets.length > 0 && (
        <section>
          <SectionHead title={t("live.presets")} note={t("live.presetsNote")} />
          <div className="presets">
            {data.presets.map((p) => (
              <button
                key={p.id}
                className="preset"
                aria-pressed={st.preset === p.id}
                disabled={!!presetBusy}
                aria-busy={presetBusy === p.id}
                onClick={async () => (await ask(t("live.presetAsk", { name: presetName(p) }), { ok: t("live.playIt") })) && once(`play:${tk}:preset:${p.id}`, () => run("gm_preset", [p.id]), t("live.loadingPreset", { name: presetName(p) }))}
              >
                <span className="preset-name">{presetBusy === p.id && <span className="spinner" aria-hidden="true" />}{presetName(p)}</span>
                <span className="preset-desc">{presetDesc(p)}</span>
              </button>
            ))}
          </div>
        </section>
      )}
      {!own && (
        <section>
          <SectionHead docs="game-modes" title={t("live.gameMode")} note={<>{t("live.reloads")} <ModesNote /></>}>{getMoreModes()}</SectionHead>
          {/* the mode playing: its maps this server doesn't have, and the copy running for them, over the cards */}
          {ON_THIS_COMPUTER && <ModeMapsMissing server={tk} mode={st.mode} modeName={now ? modeName(now) : st.mode} serverMaps={maps} />}
          <ModeCards live modes={data.modes} current={st.mode} busy={modeBusy} onPick={(id) => { const m = data.modes.find((x) => x.id === id); if (m) setSwitching(m); }} />

        </section>
      )}
      {recent.length > 0 && (
        <section>
          <SectionHead title={t("maps.recent")}>
            <button className="link" onClick={openMaps}>{t("maps.all")}</button>
          </SectionHead>
          <div className="maps">
            {recent.map((m) => (
              <MapCard key={m.name} map={m} onClick={async () => (await ask(t("live.changeMapAsk", { map: m.name }), { ok: t("live.changeMap") })) && changeMap(m.name)} />
            ))}
          </div>
        </section>
      )}
    </div>
  );
}

type StartOptions = { modes: { id: string; name: string; desc?: string; settings: Record<string, string | null> }[]; mode: string };
// What the screen shows (and starts the game with) when nothing's been chosen yet
const DEFAULTS: Record<string, string> = { bot_difficulty: "2", gm_botstyle: "1" };
const TIME_LIMITS = ["0", "10", "20", "30", "45", "60"];

/** A touch screen: the search box doesn't take focus by itself (that opens the keyboard over the list). */
const TOUCH = window.matchMedia("(pointer: coarse)").matches;

/** A map list you can type into: recent and favorites first, then the mode's maps. */
function MapPicker({ value, maps, mode, modeName, recent, favs, onPick, labelledBy }: { value: string; maps: MapInfo[]; mode?: string; modeName?: string; recent: MapInfo[]; favs: MapInfo[]; onPick: (m: string) => void; labelledBy: string }) {
  const { t } = useT("play");
  const [open, setOpen] = useState(false);
  const [q, setQ] = useState("");
  const [active, setActive] = useState(0);
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: Event) => !box.current?.contains(e.target as Node) && setOpen(false);
    document.addEventListener("pointerdown", away);
    return () => document.removeEventListener("pointerdown", away);
  }, [open]);
  // sorted once per map list, not on every render (this re-renders with the game's state)
  const have = useMemo(() => maps.filter((m) => !m.hidden).sort((a, b) => COLLATOR.compare(a.name, b.name)), [maps]);
  const query = q.trim().toLowerCase();
  const prefs = useMapPrefs(mode);
  const hasPrefixes = !!(mode && MODE_PREFIX[mode]);
  const forMode = useMemo(() => (hasPrefixes ? have.filter((m) => fitsMode(mode, m, prefs.zm)) : []), [have, mode, hasPrefixes, prefs.zm]);
  const others = useMemo(() => (forMode.length ? have.filter((m) => !fitsMode(mode, m, prefs.zm)) : have), [have, mode, forMode, prefs.zm]);
  // (sort is stable, so matches at the same place stay in name order)
  const found = useMemo(() => (query ? have.filter((m) => m.name.toLowerCase().includes(query)).sort((a, b) => a.name.toLowerCase().indexOf(query) - b.name.toLowerCase().indexOf(query)) : []), [have, query]);
  const groups: [string, MapInfo[]][] = query
    ? [["", found]]
    : [
        [t("maps.recent"), recent],
        [t("maps.favorites"), favs],
        [modeName ? t("maps.forMode", { mode: modeName }) : t("maps.forThisMode"), forMode],
        // every other map: always for a mode that doesn't pick maps by name (or has none of its own yet)
        forMode.length ? [prefs.all ? t("maps.otherMaps") : "", prefs.all ? others : []] : [t("maps.all"), have],
      ];
  const shown = groups.map(([label, list]) => [label, list.slice(0, query ? 80 : 200)] as [string, MapInfo[]]).filter(([, l]) => l.length);
  const flat = shown.flatMap(([, l]) => l);
  const choose = (name: string) => {
    onPick(name);
    setOpen(false);
    setQ("");
    button.current?.focus();
  };
  const key = (e: React.KeyboardEvent) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      setActive((a) => Math.max(0, Math.min(flat.length - 1, a + (e.key === "ArrowDown" ? 1 : -1))));
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (flat[active]) choose(flat[active].name);
    } else if (e.key === "Escape") {
      setOpen(false);
      button.current?.focus();
    }
  };
  useEffect(() => {
    box.current?.querySelector(".map-picker-list .active")?.scrollIntoView({ block: "nearest" });
  }, [active]);
  let n = -1;
  const optId = (i: number) => `map-opt-${labelledBy}-${i}`;
  return (
    <div className="map-picker" ref={box} onBlur={(e) => {
      // Tab out of it closes it (a click outside is the pointerdown above)
      if (open && focusLeft(box.current, e.relatedTarget)) setOpen(false);
    }}>
      <button ref={button} type="button" className="map-picker-button" aria-haspopup="listbox" aria-expanded={open} aria-labelledby={labelledBy} onClick={() => { setOpen((o) => !o); setActive(Math.max(0, flat.findIndex((m) => m.name === value))); }}>
        <span>{value}</span>
        <span className="caret" aria-hidden="true">▾</span>
      </button>
      {open && (
        <div className="map-picker-pop">
          <input className="search" type="search" autoFocus={!TOUCH} placeholder={t("maps.search")} value={q} onChange={(e) => { setQ(e.target.value); setActive(0); }} onKeyDown={key} aria-label={t("maps.search")} role="combobox" aria-expanded="true" aria-controls={`${labelledBy}-list`} aria-autocomplete="list" aria-activedescendant={flat[active] ? optId(active) : undefined} />
          <MapListOptions mode={mode} prefs={prefs} canHide={forMode.length > 0} />
          <div className="map-picker-list" id={`${labelledBy}-list`} role="listbox" aria-label={t("maps.label")}>
            {flat.length === 0 && <p className="muted small-note"><Trans t={t} k="maps.noMatchGetMore" components={{ link: <button type="button" className="link inline" onClick={() => useNav.getState().go("more", "maps")} /> }} /></p>}
            {shown.map(([label, list]) => (
              <div key={label || "results"}>
                {label && <div className="map-picker-group">{label}</div>}
                {list.map((m) => {
                  n++;
                  const i = n;
                  return (
                    <button key={label + m.name} id={optId(i)} type="button" role="option" tabIndex={-1} aria-selected={m.name === value} className={i === active ? "active" : ""} onMouseEnter={() => setActive(i)} onClick={() => choose(m.name)}>
                      {m.name}
                      {m.fav && <span className="muted" aria-label={t("maps.favorite")}> ★</span>}
                      {mode === "ze" && m.zmEscape && <span className="map-tag">{t("maps.zmEscapeTag")}</span>}
                    </button>
                  );
                })}
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

/** The part of the window the page shows: inside its scrolling box, less what stays on screen
 *  over it (the phone's top strip and tab bar). */
function pageBand(el: HTMLElement) {
  let top = 0;
  let bottom = window.innerHeight;
  for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) {
    const y = getComputedStyle(p).overflowY;
    if (y === "auto" || y === "scroll") {
      const r = p.getBoundingClientRect();
      top = Math.max(top, r.top);
      bottom = Math.min(bottom, r.bottom);
      break;
    }
  }
  for (const sel of [".strip", ".tabbar"]) {
    const bar = document.querySelector(sel);
    if (!bar) continue;
    const cs = getComputedStyle(bar);
    if (cs.display === "none" || (cs.position !== "sticky" && cs.position !== "fixed")) continue;
    const r = bar.getBoundingClientRect();
    if (r.bottom <= window.innerHeight / 2) top = Math.max(top, r.bottom);
    else bottom = Math.min(bottom, r.top);
  }
  return { top, bottom };
}
/** Room kept between the Bot style panel and the edge of the page. */
const POP_MARGIN = 8;

/** Bot style: a button like Mode and Map that opens a panel under it, as wide as the form, with
 *  every style grouped by how good its players are, each with its line. A pick closes it. Keys:
 *  arrows (or Home/End) to move, Enter or Space to pick, Esc to close. The panel floats over the
 *  page, so nothing under the field moves; it fits the room below the field (or above, when
 *  there's clearly more there) and scrolls inside, with the picked style in view. */
function BotStylePicker({ value, disabled, onPick, labelledBy }: { value: string; disabled: boolean; onPick: (v: string) => void; labelledBy: string }) {
  const { t } = useT("play");
  const [open, setOpen] = useState(false);
  const [active, setActive] = useState(0);
  // where the panel goes: lined up with the form (the field is one of its two columns), as tall
  // as the room it opens into
  const [place, setPlace] = useState<{ left: number; width: number; up: boolean; max: number } | null>(null);
  const box = useRef<HTMLDivElement>(null);
  const button = useRef<HTMLButtonElement>(null);
  const pop = useRef<HTMLDivElement>(null);
  const list = useRef<HTMLDivElement>(null);
  const groups = ([1, 2, 3, 4] as const).map((n) => [n, BOT_STYLES.filter(([v]) => (BOT_STYLE_GROUP[v] ?? 2) === n)] as const).filter(([, l]) => l.length);
  const flat = groups.flatMap(([, l]) => l.map(([v]) => v));
  const name = BOT_STYLES.find(([v]) => v === value)?.[1] ?? value;
  const optId = (v: string) => `${labelledBy}-opt-${v}`;
  const revealed = useRef(false);
  const fit = () => {
    const me = box.current;
    const b = button.current?.getBoundingClientRect();
    const form = me?.closest(".start-grid") ?? me?.parentElement;
    if (!me || !b || !form) return;
    const f = form.getBoundingClientRect();
    const band = pageBand(me);
    const below = band.bottom - b.bottom - 4 - POP_MARGIN;
    const above = b.top - band.top - 4 - POP_MARGIN;
    // (never past the window's right edge on a narrow window)
    const width = Math.max(0, Math.min(f.width, window.innerWidth - POP_MARGIN - f.left));
    // how tall all of it is at that width; it opens upward only with clearly more room there
    if (pop.current) pop.current.style.width = `${width}px`;
    const need = pop.current?.scrollHeight ?? Infinity;
    const up = need > below && above > below + 80;
    setPlace({ left: f.left - me.getBoundingClientRect().left, width, up, max: Math.max(120, Math.floor(up ? above : below)) });
  };
  /** Scroll the panel so a style shows (in the middle, on opening), clear of a group name stuck
   *  over the rows on a narrow window. */
  const reveal = (v: string | undefined, middle = false) => {
    const p = pop.current;
    const o = v ? document.getElementById(optId(v)) : null;
    if (!p || !o) return;
    const pr = p.getBoundingClientRect();
    const or = o.getBoundingClientRect();
    const head = o.closest(".style-group")?.querySelector(".style-group-name")?.getBoundingClientRect();
    const cover = head && head.right > or.left + 1 ? head.height : 0;
    // (a few pixels to spare, so a row isn't left a fraction of a pixel short)
    const top = pr.top + p.clientTop + cover + 3;
    const bottom = pr.top + p.clientTop + p.clientHeight - 3;
    if (middle) p.scrollTop += or.top + or.height / 2 - (top + bottom) / 2;
    else if (or.top < top) p.scrollTop -= top - or.top;
    else if (or.bottom > bottom) p.scrollTop += or.bottom - bottom;
  };
  const show = () => {
    setPlace(null);
    revealed.current = false;
    setActive(Math.max(0, flat.indexOf(value)));
    setOpen(true);
  };
  const close = (focus: boolean) => {
    setOpen(false);
    if (focus) button.current?.focus();
  };
  const choose = (v: string) => {
    onPick(v);
    close(true);
  };
  // opened: measured before it's painted (hidden till then), then it takes the keys with the
  // picked style shown
  useLayoutEffect(() => {
    if (open && !place) fit();
    else if (open && place && !revealed.current) {
      revealed.current = true;
      list.current?.focus({ preventScroll: true });
      reveal(value, true);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, place]);
  useEffect(() => {
    if (!open) return;
    const away = (e: Event) => !box.current?.contains(e.target as Node) && setOpen(false);
    // the page scrolling or the window resizing changes the room it has
    const refit = (e: Event) => !(e.target instanceof Node && pop.current?.contains(e.target)) && fit();
    document.addEventListener("pointerdown", away);
    window.addEventListener("resize", refit);
    window.addEventListener("scroll", refit, true);
    return () => {
      document.removeEventListener("pointerdown", away);
      window.removeEventListener("resize", refit);
      window.removeEventListener("scroll", refit, true);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);
  // (no bots: nothing to pick)
  useEffect(() => {
    if (disabled) setOpen(false);
  }, [disabled]);
  const key = (e: React.KeyboardEvent) => {
    const to = (i: number) => {
      const n = Math.max(0, Math.min(flat.length - 1, i));
      setActive(n);
      reveal(flat[n]);
    };
    if (e.key === "ArrowDown") to(active + 1);
    else if (e.key === "ArrowUp") to(active - 1);
    else if (e.key === "Home") to(0);
    else if (e.key === "End") to(flat.length - 1);
    else if (e.key === "Enter" || e.key === " ") {
      if (flat[active]) choose(flat[active]);
    } else if (e.key === "Escape") {
      e.stopPropagation();
      close(true);
    } else return;
    e.preventDefault();
  };
  // the mouse marks the one under it only when it moves (the page scrolling the panel under a
  // still mouse would otherwise move the keys' place)
  const hover = (v: string) => (e: React.PointerEvent) => (e.movementX || e.movementY) && setActive(flat.indexOf(v));
  return (
    <div className="style-picker" ref={box} onBlur={(e) => {
      // Tab out of it closes it (a click outside is the pointerdown above)
      if (open && focusLeft(box.current, e.relatedTarget)) setOpen(false);
    }}>
      <button
        ref={button}
        type="button"
        className="map-picker-button style-picker-button"
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-labelledby={`${labelledBy} ${labelledBy}-value`}
        disabled={disabled}
        onClick={() => (open ? close(false) : show())}
        onKeyDown={(e) => {
          if (!open && (e.key === "ArrowDown" || e.key === "ArrowUp")) {
            e.preventDefault();
            show();
          }
        }}
      >
        <span className="style-picker-value"><span id={`${labelledBy}-value`}>{name}</span></span>
        <span className="caret" aria-hidden="true">▾</span>
      </button>
      {open && (
        <div ref={pop} className={`style-pop${place?.up ? " up" : ""}`} style={place ? { left: place.left, width: place.width || undefined, maxHeight: place.max } : { visibility: "hidden" }}>
          <div ref={list} className="style-list" role="listbox" tabIndex={-1} aria-labelledby={labelledBy} aria-activedescendant={flat[active] ? optId(flat[active]) : undefined} onKeyDown={key}>
            {groups.map(([n, styles]) => (
              <div key={n} className="style-group" role="group" aria-labelledby={`${labelledBy}-group-${n}`}>
                <div className="style-group-name" id={`${labelledBy}-group-${n}`}>{t(`field.styleGroup.${n}`)}</div>
                <div className="style-opts">
                  {styles.map(([v, label]) => (
                    <div key={v} id={optId(v)} role="option" aria-selected={v === value} className={`style-opt${flat[active] === v ? " active" : ""}`} onPointerMove={hover(v)} onClick={() => choose(v)}>
                      <span className="style-opt-name">{label}</span>
                      {BOT_STYLE_NOTE[v] && <span className="style-opt-note">{BOT_STYLE_NOTE[v]}</span>}
                    </div>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}

// Per mode: show every map (off by default) and, in Zombie Escape, the old zm_ escape maps
// (on by default). Kept in this browser only.
const MAP_PREFS = "ls.mapPrefs";
type MapPrefs = { all: boolean; zm: boolean; set: (k: "all" | "zm", v: boolean) => void };
function readMapPrefs(mode?: string): { all?: boolean; zm?: boolean } {
  try {
    const v = JSON.parse(localStorage.getItem(MAP_PREFS) || "{}")?.[mode ?? ""];
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
}
function useMapPrefs(mode?: string): MapPrefs {
  const [p, setP] = useState(() => readMapPrefs(mode));
  const [was, setWas] = useState(mode);
  if (was !== mode) {
    setWas(mode);
    setP(readMapPrefs(mode));
  }
  const set = (k: "all" | "zm", v: boolean) => {
    const next = { ...p, [k]: v };
    setP(next);
    try {
      const all = JSON.parse(localStorage.getItem(MAP_PREFS) || "{}") || {};
      localStorage.setItem(MAP_PREFS, JSON.stringify({ ...all, [mode ?? ""]: next }));
    } catch {
      /* private window: just for now */
    }
  };
  return { all: p.all === true, zm: p.zm !== false, set };
}

/** The map list's switches: every map, and Zombie Escape's old zm_ escape maps. */
function MapListOptions({ mode, prefs, canHide }: { mode?: string; prefs: MapPrefs; canHide: boolean }) {
  const { t } = useT("play");
  if (!canHide && mode !== "ze") return null;
  return (
    <div className="map-list-opts">
      {canHide && (
        <label className="map-opt">
          <Switch on={prefs.all} onChange={(v) => prefs.set("all", v)} label={t("maps.showAll")} />
          <span>{t("maps.showAll")}</span>
        </label>
      )}
      {mode === "ze" && (
        <label className="map-opt">
          <Switch on={prefs.zm} onChange={(v) => prefs.set("zm", v)} label={t("maps.includeZm")} />
          <span>{t("maps.includeZm")}</span>
        </label>
      )}
    </div>
  );
}

/** Switching mode, with the map to play it on: the mode's own maps first, or the current one. */
function SwitchMode({ mode, current, map, maps, onClose, onGo }: { mode: Mode; current: string; map: string; maps: MapInfo[]; onClose: () => void; onGo: (map: string | null) => void }) {
  const { t } = useT("play");
  const target = useTarget();
  const listedQ = useQuery({
    queryKey: ["modeMaps", target, mode.id],
    queryFn: async ({ signal }) => {
      const l = await getJsonAt<string[]>(`/api/modes/${encodeURIComponent(mode.id)}/maps`, target, signal);
      return Array.isArray(l) ? l : [];
    },
    staleTime: 60000,
  });
  // a list that didn't load falls back to maps whose names fit the mode
  const listed = listedQ.data ?? (listedQ.isError ? [] : null);
  // null: not chosen yet; "": keep the current map
  const [pick, setPick] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const have = maps.filter((m) => !m.hidden);
  const byName = new Map(have.map((m) => [m.name.toLowerCase(), m]));
  const prefixes = MODE_PREFIX[mode.id] ?? [];
  const prefs = useMapPrefs(mode.id);
  const own = listed?.length ? listed.map((n) => byName.get(n.toLowerCase())).filter((m): m is MapInfo => !!m) : null;
  // (a mode's own list, and Zombie Escape's old zm_ escape maps too)
  const suggested = own
    ? [...own, ...have.filter((m) => mode.id === "ze" && prefs.zm && m.zmEscape && !own.includes(m))]
    : have.filter((m) => fitsMode(mode.id, m, prefs.zm));
  const query = q.trim().toLowerCase();
  // which maps: the mode's own (when it has any), every map, favorites or recently played;
  // the search narrows whichever is picked
  // (with none of the mode's own, "all" shows every map; Show all maps adds the rest below the mode's)
  const [show, setShow] = useState<"mode" | "all" | "fav" | "recent" | null>(null);
  const filters: ["mode" | "all" | "fav" | "recent", string][] = [
    suggested.length ? ["mode", t("maps.forMode", { mode: modeName(mode) })] : ["all", tr("common:all")],
    ["fav", t("maps.favorites")],
    ["recent", t("maps.recentShort")],
  ];
  const which = show && filters.some(([id]) => id === show) ? show : listed === null ? "mode" : filters[0][0];
  const pool =
    which === "mode" ? suggested
    : which === "fav" ? have.filter((m) => m.fav)
    : which === "recent" ? have.filter((m) => m.recent >= 0).sort((a, b) => a.recent - b.recent)
    : have;
  const matches = (l: MapInfo[]) => (query ? l.filter((m) => m.name.toLowerCase().includes(query) || (m.title ?? "").toLowerCase().includes(query)) : l);
  const shown = matches(pool).slice(0, 60);
  const others = which === "mode" && prefs.all ? matches(have.filter((m) => !suggested.includes(m))).slice(0, 200) : [];
  const tag = (m: MapInfo) => (mode.id === "ze" && m.zmEscape ? t("maps.zmEscapeTag") : undefined);
  const goTo = (s: "maps" | "more") => {
    onClose();
    // (Get more opens on maps)
    useNav.getState().go(s, s === "more" ? "maps" : undefined);
  };
  const emptyNote =
    which === "fav" ? <Trans t={t} k="switch.noFavorites" components={{ link: <button type="button" className="link inline" onClick={() => goTo("maps")} /> }} />
    : which === "recent" ? t("switch.noRecent")
    : <Trans t={t} k="switch.noMaps" components={{ link: <button type="button" className="link inline" onClick={() => goTo("more")} /> }} />;
  const fits = !listed?.length && (!prefixes.length || prefixes.some((p) => map.toLowerCase().startsWith(p)) || (mode.id === "ze" && prefs.zm && !!byName.get(map.toLowerCase())?.zmEscape));
  // a map built for one particular mode (a SoccerJam pitch, a zombie or climb map): its goals,
  // traps or course are part of the map and stay whatever mode is loaded
  // (a mode's list naming stock maps it also plays on, Battle Royale's and Last Stand's de_dust2,
  // doesn't make those maps built for it)
  const madeForOther = Object.entries(MODE_PREFIX).some(
    ([id, ps]) => id !== mode.id && !["classic", "war3", "shero", "pistols", "deagle", "awp", "scoutz", "knife", "grenadewar"].includes(id) && ps.some((p) => !STOCK_NAME.test(p) && map.toLowerCase().startsWith(p)),
  );
  const same = mode.id === current;
  const chosen = pick === "" ? null : pick ?? (same || fits ? null : suggested[0]?.name ?? null);
  return (
    <Sheet label={t("switch.label", { mode: modeName(mode) })} onClose={onClose} className="sheet wide switch-mode">
        <div className="sheet-body">
          <div className="row between">
            <h2>{modeName(mode)}</h2>
            <span className="muted">{modeDesc(mode)}</span>
          </div>
          <p className="muted">{same ? t("switch.same") : t("switch.pick")}</p>
          <div className="toolbar">
            {!same && (
              <button className="chip" aria-pressed={chosen === null} onClick={() => setPick("")}>
                {t(fits ? "switch.keep" : madeForOther ? "switch.keepOtherMode" : "switch.keepMayNotSuit", { map })}
              </button>
            )}
            <input className="search grow" type="search" placeholder={t("maps.search")} aria-label={t("maps.search")} value={q} onChange={(e) => setQ(e.target.value)} />
          </div>
          <div className="chips" role="tablist" aria-label={t("switch.whichMaps")}>
            {filters.map(([id, label]) => (
              <button key={id} role="tab" className="chip" aria-selected={which === id} onClick={() => setShow(id)}>
                {label}
              </button>
            ))}
          </div>
          {listed === null && which === "mode" && <p className="muted small-note"><span className="spinner" aria-hidden="true" />{t("switch.finding")}</p>}
          {listed !== null && !suggested.length && which === "all" && !query && <p className="muted small-note">{t("switch.noneForMode")}</p>}
          {(which === "mode" || which === "all") && <MapListOptions mode={mode.id} prefs={prefs} canHide={which === "mode"} />}
          {shown.length === 0 && others.length === 0 && listed !== null && <p className="muted small-note">{query ? t("switch.noMatch", { q: q.trim() }) : emptyNote}</p>}
          <div className="switch-maps">
            {shown.length > 0 && (
              <div className="maps grid">
                {shown.map((m) => (
                  <MapCard key={m.name} map={m} tag={tag(m)} selected={chosen === m.name} onClick={() => setPick(m.name)} />
                ))}
              </div>
            )}
            {others.length > 0 && (
              <>
                <h3 className="maps-group">{t("maps.otherMaps")}</h3>
                <div className="maps grid other-maps">
                  {others.map((m) => (
                    <MapCard key={m.name} map={m} selected={chosen === m.name} onClick={() => setPick(m.name)} />
                  ))}
                </div>
              </>
            )}
          </div>
          {/* a server: the mode's maps it doesn't have, and what switching does about them (UX audit B, P6) */}
          {!same && target && ON_THIS_COMPUTER && <ModeMapsMissing before server={target} mode={mode.id} modeName={modeName(mode)} serverMaps={maps} onGetMaps={() => { onClose(); useNav.getState().openServerTab("maps"); }} />}
          <div className="row">
            <button className="btn primary" disabled={same && !chosen} onClick={() => onGo(chosen)}>
              {same ? (chosen ? t("switch.changeTo", { map: chosen }) : t("switch.changeToAny")) : t("launch.playMode", { mode: modeName(mode), map: chosen ?? map })}
            </button>
            <button className="btn" onClick={onClose}>{tr("common:actions.cancel")}</button>
          </div>
        </div>
    </Sheet>
  );
}
