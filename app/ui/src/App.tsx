import { QueryClientProvider, useQuery } from "@tanstack/react-query";
import { Suspense, useEffect, useRef, useState } from "react";
import { applyCvd, cvdMode } from "./cvd";
import { clock, getJsonAt, isSignedOut, ON_THIS_COMPUTER, postJson, postJsonAt, SETUP_ON_COMPUTER, SIGNED_OUT, withTarget, useActions, useActivity } from "./api";
import { gameTitle } from "./games";
import { Icon } from "./icons";
import { forgetLive, queryClient, reloadAppInfo, useOpenReports, reloadMaps, reloadScan, reloadServers, useAppInfo, useGameState, useMaps, useScan, useServers } from "./queries";
import { confirmLeave, forgetUnsavedEdits, hasUnsavedEdits, isPageEntry, isSection, leaveOpts, useNav, type Section } from "./store";
import { usePlayDrafts } from "./stores/playDraft";
import { useToolPage } from "./stores/toolPage";
import { waitsForRestart, type AppInfo, type GameState, type Online, type ServerInfo } from "./types";
import { applyScale, BusyButton, closeSheetsAbove, ConfirmProvider, lazyPage, LoadError, PageBoundary, savedScale, Sheet, Skeleton, ToastProvider, useConfirm, useToast } from "./ui";
import { FilesUpdate } from "./views/FilesUpdate";
import { Addons } from "./views/Addons";
import { AppSettings, noteUpdateChecked } from "./views/AppSettings";
import { Bots } from "./views/Bots";
import { NoGameHelp } from "./views/NoGameHelp";
import { useVoiceAppLang } from "./views/VoiceChoice";
import { useNotifyWords } from "./views/notify/NotifySettings";
import { Radio, RadioButton } from "./views/Radio";
import { DownloadsButton } from "./views/Downloads";
import { Friends } from "./views/Friends";
import { Maps, NoPicture } from "./views/Maps";
import { Mods } from "./views/Mods";
import { PlayIdle, PlayLive } from "./views/Play";
import { Players } from "./views/Players";
import { QuickBar } from "./views/QuickBar";
import { Sounds } from "./views/Sounds";
import { FUN_NOTE, MatchButtons, RULES_NOTE, SavedSettingsPage, SettingsPage } from "./views/Settings";
import { Welcome } from "./views/Welcome";
import { isYourGamePage, YourGame } from "./views/YourGame";
import { WhatsNew } from "./views/WhatsNew";
import { UnfinishedSetup } from "./views/UnfinishedSetup";
import { anySetUp, Setup } from "./views/Setup";
// 2.0: the sidebar's hubs (hubs.ts), Jump to (⌘K) and the cross-links' Back to
import { HubNav, JumpPalette, useJump, type HubStatus } from "./HubNav";
import { HUBS, hubOf, hubTarget, MEMORY_PAGE, openPage, pageKey, pageOf, useCurrentPage, useHubLast, useOrigin, type PageDef } from "./hubs";
import type { Summary as CareerSummary } from "./views/career/types";
import { careersFromInside } from "./views/career/careerMenu";
import { TrailSwitch } from "./views/TrailSwitch";
import { serverText, tr, Trans, useT, type T } from "./i18n";
import { useLiveAnswer } from "./serverLive";
import { modeName } from "./gameText";
import { askBeforeQuit, QuitGuard } from "./QuitGuard"; // 1.2
import { domKey, keyLabel, OVS, useOverlaySettings } from "./views/overlay/OverlaySettings";
import { DeckKeyboard } from "./views/deck/Deck"; // 2.0: Steam's keyboard for text boxes on a Steam Deck
import { AutoRadarNotes } from "./views/AutoRadar"; // 2.0: "Made a radar for ..." (Settings › Game)

// The bigger pages load the first time they're opened, so the app starts on a smaller bundle
const Servers = lazyPage(() => import("./views/Servers").then((m) => ({ default: m.Servers })));
const ServerPage = lazyPage(() => import("./views/Servers").then((m) => ({ default: m.ServerPage })));
const Community = lazyPage(() => import("./views/Community").then((m) => ({ default: m.Community })));
const ServerExtras = lazyPage(() => import("./views/ServerExtras").then((m) => ({ default: m.ServerExtras })));
const Admins = lazyPage(() => import("./views/Admins").then((m) => ({ default: m.Admins })));
const ServerBrowser = lazyPage(() => import("./views/ServerBrowser").then((m) => ({ default: m.ServerBrowser })));
const GetMore = lazyPage(() => import("./views/GetMore").then((m) => ({ default: m.GetMore })));
const MySkins = lazyPage(() => import("./views/GetMore").then((m) => ({ default: m.MySkins })));
// (three.js comes with it, in its own chunks: never imported from here)
const Tools = lazyPage(() => import("./views/tools/Tools"));
// 2.0.0: Career (run a clan; its nights are real matches)
const Career = lazyPage(() => import("./views/career/Career"));
// 2.0.0: Play > Practice (drills, the lineup library, your sessions)
const Practice = lazyPage(() => import("./views/practice/Practice"));
// 2.0.0: Play > Match reviews (the coach after a Quick play game)
const Reviews = lazyPage(() => import("./views/coach/Reviews"));
// the overlay window's panel (views/overlay)
const LiveOverlay = lazyPage(() => import("./views/overlay/LiveOverlay"));

// The sidebar's pages are in hubs.ts (2.0: six hubs; ⌘1-⌘6 open them).

applyScale(savedScale());
// color vision (Settings › Accessibility): the app's saved mode over this device's copy from last
// time (main.tsx put that on before the first paint), so a change on the phone reaches the computer
void getJsonAt<{ color_vision?: string }>("/api/app/prefs", null)
  .then((p) => p?.color_vision && p.color_vision !== cvdMode() && applyCvd(p.color_vision))
  .catch(() => {});

/** The overlay (overlay.rs): this page in Loner-Strike's own always-on-top window over the game */
export const OVERLAY = new URLSearchParams(location.search).has("overlay");
if (OVERLAY) document.documentElement.classList.add("overlay");

/** The overlay window shows its panel, or the whole app (compact) when asked */
function savedFull() {
  try {
    return localStorage.getItem("ls.overlay.full") === "1";
  } catch {
    return false;
  }
}

/** The overlay window fits what it shows (overlay.rs fit): its height, said again as it changes,
 *  with room for a menu or a sheet while one is open; and its bar's height (pinned over the game,
 *  only the bar takes clicks). The whole app asks for a tall window once, then it's yours to size. */
const FULL_H = 720;
const MENU_H = 480;
function useOverlayFit(full: boolean) {
  const root = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = root.current;
    if (!OVERLAY || !el) return;
    let last = "";
    let sized = false;
    let timer = 0;
    const send = () => {
      timer = 0;
      const bar = Math.ceil(el.querySelector<HTMLElement>(".overlay-bar")?.getBoundingClientRect().height ?? 0);
      const open = !!document.querySelector('[role="menu"], [aria-modal="true"]');
      const fit = full ? (sized ? undefined : FULL_H) : Math.max(Math.ceil(el.getBoundingClientRect().height), open ? MENU_H : 0);
      const now = `${fit ?? ""}:${bar}`;
      if (now === last) return;
      last = now;
      sized = true;
      void postJson("/api/app/overlay", fit === undefined ? { bar } : { fit, bar }).catch(() => {});
    };
    const soon = () => {
      if (!timer) timer = window.setTimeout(send, 120);
    };
    const ro = new ResizeObserver(soon);
    ro.observe(el);
    // (menus and sheets are drawn outside it, over the whole page)
    const mo = new MutationObserver(soon);
    mo.observe(document.body, { childList: true });
    soon();
    return () => {
      ro.disconnect();
      mo.disconnect();
      window.clearTimeout(timer);
    };
  }, [full]);
  return root;
}

export default function App() {
  const [full, setFullState] = useState(savedFull);
  const fitRoot = useOverlayFit(full);
  const setFull = (v: boolean) => {
    try {
      localStorage.setItem("ls.overlay.full", v ? "1" : "");
    } catch {
      /* private window */
    }
    setFullState(v);
  };
  return (
    <QueryClientProvider client={queryClient}>
      <ToastProvider>
        <ConfirmProvider>
          {OVERLAY ? (
            <div className="ovroot" ref={fitRoot}>
              <OverlayBar full={full} setFull={setFull} />
              {full ? (
                <Shell />
              ) : (
                <Suspense fallback={null}>
                  <LiveOverlay />
                </Suspense>
              )}
            </div>
          ) : (
            <Shell />
          )}
          {/* 1.2: unsaved work in a tool is asked about before the app quits */}
          {ON_THIS_COMPUTER && <QuitGuard />}
          {ON_THIS_COMPUTER && <DeckKeyboard />}
          {ON_THIS_COMPUTER && !OVERLAY && <AutoRadarNotes />}
          {/* one radio for the whole app, setup included: what's playing carries on from
              setup into the panel (on this computer; phones control the game, not music) */}
          {ON_THIS_COMPUTER && !OVERLAY && <Radio />}
        </ConfirmProvider>
      </ToastProvider>
    </QueryClientProvider>
  );
}

/** The overlay's pin (overlay.rs GET /api/app/overlay) */
const OVPIN = ["overlayPin"];
/** Back to the game: the overlay hides and the game gets the focus (and the mouse) back (overlay.rs) */
const backToGame = () => void postJson("/api/app/overlay", { on: false }).catch(() => {});
/** Its ×: hidden, pinned or not (the pin stays for the next time it opens) */
const closeOverlay = () => void postJson("/api/app/overlay", { close: true }).catch(() => {});
/** Clickable again (pinned over the game: the focus and the mouse to it) */
const takeOverlay = () => void postJson("/api/app/overlay", { on: true }).catch(() => {});

/** The window has the focus (pinned over the game without it, only its bar takes clicks) */
function useWindowFocus() {
  const [focused, setFocused] = useState(() => document.hasFocus());
  useEffect(() => {
    const on = () => setFocused(true);
    const off = () => setFocused(false);
    window.addEventListener("focus", on);
    window.addEventListener("blur", off);
    return () => {
      window.removeEventListener("focus", on);
      window.removeEventListener("blur", off);
    };
  }, []);
  return focused;
}

const PinIcon = ({ on }: { on: boolean }) => (
  <svg width="14" height="14" viewBox="0 0 24 24" fill={on ? "currentColor" : "none"} stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
    <path d="M9 3h6l-1 6 4 4H6l4-4z" />
    <path d="M12 13v8" />
  </svg>
);
const CloseIcon = () => (
  <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" aria-hidden="true">
    <path d="M5 5l14 14M19 5L5 19" />
  </svg>
);

/** The overlay's own bar: drag it (and its corner sizes it), the panel or the whole app, Back to game.
 *  Its key (F9 unless changed) closes it here too: the game doesn't hear keys while this has the focus.
 *  So does Esc on the panel, unless it closes something open first (a menu, a sheet) or you're typing. */
function OverlayBar({ full, setFull }: { full: boolean; setFull: (v: boolean) => void }) {
  const { t } = useT("nav");
  const o = useOverlaySettings();
  const key = o.ovs?.key_on ? o.ovs.key : null;
  // (the key the game really has: not one the player uses for something else, nor one that opens
  // the in-game menu instead)
  const gameKey = key && !o.ovs?.conflict && !o.ovs?.menu ? key : null;
  const focused = useWindowFocus();
  useEffect(() => {
    const down = (e: KeyboardEvent) => {
      if (e.repeat || e.ctrlKey || e.metaKey || e.altKey) return;
      if (key && e.key === domKey(key)) {
        e.preventDefault();
        return backToGame();
      }
      if (e.key !== "Escape" || full || e.defaultPrevented) return;
      const el = e.target as HTMLElement | null;
      if (el?.closest?.("input, textarea, select, [contenteditable]")) return;
      // (a menu or a sheet open: Esc is theirs. Looked at before their own handlers run, in the
      // capture phase: once they've closed it, the page is already redrawn without it)
      if (document.querySelector('[role="menu"], [aria-modal="true"]')) return;
      e.preventDefault();
      backToGame();
    };
    window.addEventListener("keydown", down, true);
    return () => window.removeEventListener("keydown", down, true);
  }, [key, full]);
  // (true fullscreen: told once, ~1 s after opening when the game minimized; checked while it's untold)
  useEffect(() => {
    if (!o.ovs || o.ovs.told_fullscreen) return;
    const timer = window.setInterval(() => void queryClient.invalidateQueries({ queryKey: OVS }), 2000);
    return () => window.clearInterval(timer);
  }, [o.ovs?.told_fullscreen, !!o.ovs]);
  // the pin (overlay.rs, for this run of the app): back in the game it stays showing over it,
  // clicks and keys going to the game, until the key from the game closes it
  const pin = useQuery({ queryKey: OVPIN, queryFn: ({ signal }) => getJsonAt<{ open: boolean; pinned: boolean }>("/api/app/overlay", null, signal) });
  const pinned = !!pin.data?.pinned;
  const setPin = (on: boolean) =>
    void postJson<{ ok: boolean; open?: boolean; pinned?: boolean }>("/api/app/overlay", { pin: on })
      .then((r) => r.ok && queryClient.setQueryData(OVPIN, { open: !!r.open, pinned: !!r.pinned }))
      .catch(() => {});
  const resize = () => {
    const ipc = (window as unknown as { __TAURI_INTERNALS__?: { invoke: (cmd: string, args: object) => Promise<unknown> } }).__TAURI_INTERNALS__;
    // (the panel's height fits what it shows: only its width is yours; the whole app, both)
    void ipc?.invoke("plugin:window|start_resize_dragging", { label: "overlay", value: full ? "SouthEast" : "East" }).catch(() => {});
  };
  // pinned over the game (it doesn't have the focus): the clicks go through it to the game, its bar
  // alone takes them (overlay.rs bar_hover), and the bar says how to use it and how to close it
  if (pinned && !focused) {
    return (
      <div className="overlay-bar overlay-bar-pinned">
        <button type="button" className="btn overlay-use" onPointerDown={takeOverlay} onClick={takeOverlay}>
          <PinIcon on />
          <span>{gameKey ? t("overlay.useKey", { key: keyLabel(gameKey) }) : t("overlay.use")}</span>
        </button>
        <button type="button" className="btn overlay-x" aria-label={t("overlay.hide")} title={t("overlay.hide")} onClick={closeOverlay}>
          <CloseIcon />
        </button>
      </div>
    );
  }
  return (
    <>
      <div className="overlay-bar" data-tauri-drag-region>
        <span data-tauri-drag-region title={pinned ? t("overlay.pinnedInfo", { key: keyLabel(key ?? "f9") }) : undefined}>{pinned ? t("overlay.pinnedTitle") : t("overlay.title")}</span>
        <TrailSwitch compact />
        <span className="overlay-bar-btns">
          <button type="button" className="btn" title={t("overlay.viewInfo")} onClick={() => setFull(!full)}>
            {full ? t("overlay.panel") : t("overlay.fullApp")}
          </button>
          <button type="button" className={`btn overlay-pin${pinned ? " on" : ""}`} aria-pressed={pinned} aria-label={pinned ? t("overlay.unpin") : t("overlay.pin")} title={pinned ? t("overlay.unpinInfo") : t("overlay.pinInfo", { key: keyLabel(key ?? "f9") })} onClick={() => setPin(!pinned)}>
            <PinIcon on={pinned} />
          </button>
          <button type="button" className="btn overlay-back" title={t("overlay.close")} onClick={backToGame}>
            {t("overlay.back")}
            {key && <kbd>{keyLabel(key)}</kbd>}
          </button>
          <button type="button" className="btn overlay-x" aria-label={t("overlay.hide")} title={t("overlay.hide")} onClick={closeOverlay}>
            <CloseIcon />
          </button>
        </span>
      </div>
      {o.ovs?.fullscreen && !o.ovs.told_fullscreen && (
        <div className="overlay-fullscreen" role="alert">
          <b>{t("overlay.fullscreenTitle")}</b>
          <p>{t("overlay.fullscreenText")}</p>
          <div className="row">
            {/* (already on: the game is set to another size than the screen's, which borderless keeps) */}
            {!o.ovs.borderless && <BusyButton className="btn" busy={o.busy("overlay:set:fs")} label={t("overlay.fullscreenFix")} busyLabel={tr("career:overlay2.saving")} onClick={() => o.save("fs", { borderless: true, told_fullscreen: true })} />}
            <button type="button" className="btn" disabled={o.busy("overlay:set:fs")} onClick={() => o.save("fs", { told_fullscreen: true })}>{t("overlay.fullscreenOk")}</button>
          </div>
        </div>
      )}
      <button type="button" className={`overlay-grip${full ? "" : " wide-only"}`} aria-label={t("overlay.resize")} title={t("overlay.resize")} onMouseDown={resize} />
    </>
  );
}

/** The top bar's button for the overlay (on this computer) */
function OverlayButton() {
  const { t } = useT("nav");
  const toast = useToast();
  // (careerux: Career has no Overlay page of its own now, so this button shows there too)
  const away = false as boolean;
  return (
    <button
      type="button"
      className="qb strip-overlay"
      style={away ? { visibility: "hidden" } : undefined}
      aria-hidden={away || undefined}
      tabIndex={away ? -1 : undefined}
      title={t("overlay.info")}
      onClick={async () => {
        const r: { ok: boolean; open?: boolean; error?: string } = await postJson<{ ok: boolean; open?: boolean; error?: string }>("/api/app/overlay", {}).catch(() => ({ ok: false, error: t("overlay.failed") }));
        if (!r.ok) toast(r.error || t("overlay.failed"), true);
        else if (r.open) toast(t("overlay.opened"));
      }}
    >
      {/* (a narrow window shows only the icon: styles.css, U-091) */}
      <svg className="strip-icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <rect x="2.5" y="4" width="15" height="11" rx="1.5" />
        <rect x="10" y="10" width="11.5" height="9" rx="1.5" fill="var(--panel)" />
      </svg>
      <span className="strip-label">{t("overlay.button")}</span>
    </button>
  );
}

function Shell() {
  // (voice commands on Automatic follow the app's language: voice.rs is told it)
  useVoiceAppLang();
  useNotifyWords();
  const { t } = useT("nav");
  const { state, reconnecting, lost, refresh } = useGameState();
  const { section, server: openServer, moreOpen, setupOpen, setupIntro, setupLater, go, openServer: enterServer, openServerTab, setMoreOpen, setSetupOpen, laterSetup } = useNav();
  const appQ = useAppInfo();
  // the game's own maps for every picker; the Maps page can show the other game's too
  const mapsQ = useMaps();
  const allMaps = useMaps({ other: true }).data ?? [];
  const scanQ = useScan();
  const serversQ = useServers();
  const app = appQ.data ?? null;
  const maps = mapsQ.data ?? [];
  const scan = scanQ.data ?? null;
  const servers = serversQ.data ?? null;
  // Your own game while a server is open: the sidebar's own-game pages and the game
  // switcher show its state, not the server's (the same cache entries as when it's open)
  const localStateQ = useQuery({
    queryKey: ["state", null],
    queryFn: ({ signal }) => getJsonAt<GameState>("/api/state", null, signal),
    refetchInterval: 5000,
    retry: 0,
    enabled: !!openServer,
  });
  const localAppQ = useQuery({ queryKey: ["app", null], queryFn: ({ signal }) => getJsonAt<AppInfo>("/api/app", null, signal), enabled: !!openServer });
  const localState = openServer ? localStateQ.data ?? null : state;
  const localOnline = localState?.online ? (localState as Online) : null;
  const localGameOpen = !!localState && !localState.online && !!localState.game_open;
  const localApp = openServer ? localAppQ.data ?? null : app;
  const toast = useToast();
  const ask = useConfirm();
  const answered = useRef(false);
  // setup copies files on the computer; from a phone it can only be pointed at
  const openSetup = () => (ON_THIS_COMPUTER ? setSetupOpen(true) : toast(SETUP_ON_COMPUTER));
  const { run: once } = useActions();
  /** Goes to a section, asking first when a page has edits that aren't saved. */
  const nav = async (s: Section, focus?: string) => {
    // a dialog is open (the app behind it is inert): shortcuts and the menu wait
    if (document.getElementById("root")?.hasAttribute("inert")) return;
    if (!(await confirmLeave(ask))) return;
    go(s, focus);
  };

  const reloadApp = () => void reloadAppInfo();
  const refreshMaps = () => void reloadMaps();
  const refreshServers = () => void reloadServers();
  const refreshAll = () => {
    reloadAppInfo();
    reloadMaps();
    refresh();
  };

  /** Switches your game: CS 1.6 or Condition Zero, in a given Steam library (hl) or the
   *  one already in use. The one way both the sidebar and Settings do it. */
  const switchGame = (hl: string | null, game: string) =>
    once(`app:game:${hl ?? ""}:${game}`, async () => {
      if (hasUnsavedEdits() && !(await ask(tr("nav:switchGame.unsaved"), { ok: tr("nav:switchGame.ok"), danger: true }))) return;
      // (switching while a game is going: the app then controls the other game, and starting
      // one there would close the game being played)
      if ((!!localOnline || localGameOpen) && !(await ask(tr("nav:switchGame.whileOpen", { game: gameTitle(game) }), { ok: tr("nav:switchGame.ok") }))) return;
      const r = hl
        ? await postJson<{ ok?: boolean; error?: string }>("/api/app/game", { hl, game })
        : await postJson<{ ok?: boolean; error?: string }>("/api/servers/select", { id: `local:${game}` });
      if (r.error) return toast(serverText(r), true);
      // a start sent to the other game isn't this one's, and neither is its live state
      usePlayDrafts.getState().endLaunch("local");
      forgetLive();
      // (lists that belong to one game are dropped, not just refreshed, so the other game's
      // maps or admins never show for a moment while the new ones load)
      for (const k of ["maps", "admins", "reports", "state"]) queryClient.removeQueries({ queryKey: [k] });
      await queryClient.invalidateQueries();
      reloadMaps();
    }, tr("nav:switchGame.busy", { game: gameTitle(game) }));

  const current = openServer ? servers?.servers.find((x) => x.id === openServer) ?? null : null;
  // the open server was deleted (or its folder went away): back to your own game
  useEffect(() => {
    if (openServer && servers && !current) enterServer(null);
  }, [openServer, servers, current, enterServer]);
  // CS 1.6 and Condition Zero on this computer, CS 1.6 first
  const localGames = (["cstrike", "czero"] as const).filter((g) => scan?.installs.some((i) => i.games.some((x) => x.id === g)));
  const myGame = localApp?.game?.id;
  /** Leaves the open server for your own game (its Play page). */
  const backToMyGame = () => nav("play");
  /** The game switcher: switches your game, or with a server open, goes back to your game
   *  first (then switches, if it was the other game). */
  const pickGame = async (g: string) => {
    if (openServer) {
      await backToMyGame();
      // (stayed for unsaved edits, or your game isn't known yet: just back)
      if (useNav.getState().server || !myGame) return;
    }
    if (myGame !== g) switchGame(null, g);
  };

  // P5: loner-strike:// links (the website's Open in Loner-Strike): the app keeps a checked link
  // until the page asks for it, here when the page loads and whenever the app nudges ("ls-open").
  // Only a Community creation's page ("community:mod:<id>"), checked again here; installing
  // stays behind Try it and its confirm. A clicked Career notification hands its page the same
  // way ("career:<id>:<page>[:<night or channel>]").
  useEffect(() => {
    const take = async () => {
      const r = await postJsonAt<{ open?: string | null }>("/api/app/deep-link", {}, null).catch(() => null);
      const to = r?.open;
      if (typeof to === "string" && /^community:(mod|spray):[1-9][0-9]{0,11}$/.test(to)) useNav.getState().go("tools", to);
      // 2.0: a Career notification clicked (careernotify.rs): its page (the night, the message, the offer)
      else if (typeof to === "string" && /^career:([a-z0-9-]{1,40}:[a-z-]{2,20}(:[A-Za-z0-9#_-]{1,40})?)?$/.test(to)) useNav.getState().go("career", to);
      // a co-op clan's notification (career/coop/friend.rs): the clan this app plays in as a friend
      else if (typeof to === "string" && /^coop:cj-[a-z0-9-]{1,37}$/.test(to)) useNav.getState().go("career", to);
    };
    void take();
    window.addEventListener("ls-open", take);
    return () => window.removeEventListener("ls-open", take);
  }, []);

  // the app found something new by itself (an update, at start): /api/app again
  useEffect(() => {
    const changed = () => reloadAppInfo();
    window.addEventListener("ls-app-changed", changed);
    return () => window.removeEventListener("ls-app-changed", changed);
  }, []);

  // the macOS menu bar: "hub:<id>", "section:<id>" or "updates"
  useEffect(() => {
    const onMenu = async (e: Event) => {
      const what = (e as CustomEvent<string>).detail;
      if (what.startsWith("hub:")) {
        const hub = HUBS.find((h) => h.id === what.slice(4));
        if (hub) void openPage(hubTarget(hub.id, { go: true }), ask);
      } else if (what.startsWith("section:")) {
        // (1.1's id for Moderation)
        const id = what.slice(8) === "community" ? "moderation" : what.slice(8);
        // (Bots › Memory: a tab of the Bots page)
        if (id === "memory") void openPage(MEMORY_PAGE.key, ask);
        else if (isSection(id)) void openPage(id === "tools" ? hubTarget("create") : id, ask);
      } else if (what === "updates") {
        await nav("settings", "updates");
        // same key as Settings' Check now button, so it shows there too
        await once("app:update:check", async () => {
          const r = await postJson<{ available?: boolean; version?: string; error?: string }>("/api/app/update/check").catch((): { available?: boolean; version?: string; error?: string } => ({ error: tr("nav:update.checkFailed") }));
          if (r.error) toast(serverText(r), true);
          else {
            noteUpdateChecked();
            toast(r.available ? tr("nav:update.outInstall", { version: r.version }) : tr("nav:update.latest"));
          }
          reloadAppInfo();
        }, tr("nav:update.checking"));
      }
    };
    window.addEventListener("ls-menu", onMenu);
    return () => window.removeEventListener("ls-menu", onMenu);
  });

  // Back (the phone's, the browser's, a swipe): the top sheet closes first, then the
  // server's page, then the page before. Each page and sheet has its own history entry
  // (store.ts, ui.tsx), so this only has to follow the entry Back landed on.
  useEffect(() => {
    // while asking about unsaved edits, the question's own history steps are ignored
    let asking = false;
    const onPop = async (e: PopStateEvent) => {
      if (asking) return;
      // sheets opened after the entry Back landed on close (that's all a Back over a
      // sheet does, and a sheet taking its own entry off again closes nothing else)
      if (closeSheetsAbove((e.state as { sheet?: number } | null)?.sheet ?? 0)) return;
      const to = e.state;
      if (!isPageEntry(to)) return;
      const now = useNav.getState();
      if (to.section === now.section && to.server === now.server) return;
      if (hasUnsavedEdits()) {
        asking = true;
        const leave = await ask(tr("nav:leave.unsaved"), leaveOpts(tr("nav:leave.ok")));
        // let the question's sheet finish taking its entry off before deciding
        await new Promise((r) => setTimeout(r, 50));
        asking = false;
        if (!leave) {
          // stay: this page goes back on top of the history
          history.pushState({ ls: 1, section: now.section, server: now.server }, "");
          return;
        }
        history.replaceState({ ls: 1, section: to.section, server: to.server }, "");
        forgetUnsavedEdits();
      }
      useNav.getState().restore(to.section, to.server);
    };
    window.addEventListener("popstate", onPop);
    return () => window.removeEventListener("popstate", onPop);
  }, [ask]);

  // a phone opened from the QR code: the code isn't left in the address bar (the app keeps
  // the phone signed in with a cookie)
  useEffect(() => {
    if (!/[?&]t=/.test(location.search)) return;
    const params = new URLSearchParams(location.search);
    params.delete("t");
    const rest = params.toString();
    try {
      history.replaceState(history.state, "", `${location.pathname}${rest ? `?${rest}` : ""}${location.hash}`);
    } catch {
      /* leave it */
    }
  }, []);

  // ⌘1-⌘6 open the hubs (each on its last page), ⌘, opens Settings, ⌘K (Ctrl+K) is Jump to
  // (in the map editor its own palette has the pages too: the editor's keys take it there)
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      // (a page used the key already: Game Mode Studio's Ctrl+1-9 bookmarks, R-027)
      if (e.defaultPrevented) return;
      if (!(e.metaKey || e.ctrlKey) || e.altKey) return;
      if (e.key === ",") {
        e.preventDefault();
        nav("settings");
        return;
      }
      if (e.key.toLowerCase() === "k" && !e.shiftKey) {
        if (useJump.getState().open) {
          e.preventDefault();
          useJump.getState().set(false);
          return;
        }
        // (only once the editor's workspace is up: its start card has no palette of its own)
        const editor = useNav.getState().section === "tools" && useToolPage.getState().tool === "editor" && !!document.querySelector(".ed-menubar");
        if (editor || document.getElementById("root")?.hasAttribute("inert")) return;
        e.preventDefault();
        useJump.getState().set(!useJump.getState().open);
        return;
      }
      if (e.shiftKey) return;
      const n = Number(e.key);
      const hub = n >= 1 && n <= 9 ? HUBS[n - 1] : undefined;
      if (hub) {
        e.preventDefault();
        void openPage(hubTarget(hub.id, { go: true }), ask);
      }
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  const online = state?.online ? (state as Online) : null;
  // re-scan maps when the bots finish learning one
  const navKey = online ? `${online.state.map}:${online.state.nav}` : "";
  useEffect(() => {
    if (navKey) reloadMaps();
  }, [navKey]);

  // who's in the open game or server (the phone's Players), and in your own game (the sidebar's)
  const players = online?.players.length ?? 0;
  const useActivityKeys = useActivity().map(([k]) => k);
  const myPlayers = localOnline?.players.length ?? 0;
  // things to look at, shown as a small count on their section
  const reports = useOpenReports().data ?? 0;
  const attention: Partial<Record<Section, { n: number; why: string }>> = {
    servers: {
      n: (servers?.servers ?? []).filter((x) =>
        x.unreachable || x.state === "crashed" || x.state === "failed" || (x.state === "running" && waitsForRestart(x))
        // (updates waiting that aren't going in already)
        || (!x.shared && !x.updating && !x.update_queued && (x.outdated?.length ?? 0) > 0 && x.state !== "setting-up")).length,
      why: "servers",
    },
    mods: { n: localApp?.game?.outdated?.length ?? 0, why: "mods" },
    moderation: { n: reports, why: "community" },
    settings: { n: localApp?.update ? 1 : 0, why: "settings" },
  };
  const pill = (id: Section, cls = "attn") => {
    const a = attention[id];
    return a && a.n > 0 ? <span className={cls} title={t(`attention.${a.why}`, { n: a.n })} aria-label={t(`attention.${a.why}`, { n: a.n })}>{a.n}</span> : null;
  };
  const tabbar = TABBAR;
  // 2.0's hubs: each one's last page (a click on the hub reopens it), and Career's line
  const tool = useToolPage((s) => s.tool);
  const hubLast = useHubLast((s) => s.last);
  useEffect(() => {
    const key = pageKey(section, tool);
    const hub = hubOf(key);
    if (hub) useHubLast.getState().note(hub, section === "servers" && openServer ? `servers@${openServer}` : key);
    // (back where a cross-link came from: its Back to pill has done its job)
    if (useOrigin.getState().from?.key === key) useOrigin.getState().set(null);
  }, [section, tool, openServer]);
  const careersQ = useQuery({
    queryKey: ["careers-side", null],
    queryFn: ({ signal }) => getJsonAt<{ careers?: CareerSummary[] }>("/api/career", null, signal),
    refetchInterval: 60_000,
    retry: 0,
  });

  // until the app has answered once: one splash, not a flash of "No game found" (later,
  // opening a server whose info isn't cached yet keeps the app on screen)
  if (appQ.data || appQ.isError) answered.current = true;
  if (!scanQ.data || !answered.current) {
    if (scanQ.isError) {
      return (
        <div className="splash">
          <LoadError
            title={isSignedOut(scanQ.error) ? t("splash.signedOut") : t("splash.notAnswering")}
            text={isSignedOut(scanQ.error) ? SIGNED_OUT : ON_THIS_COMPUTER ? t("splash.serverDidntStart") : t("splash.cantReachComputer")}
            onRetry={() => queryClient.invalidateQueries()}
          />
        </div>
      );
    }
    return (
      <div className="splash" aria-busy="true">
        <span className="spinner" aria-hidden="true" /> {t("splash.loading")}
      </div>
    );
  }

  // First run (nothing set up yet), or opened from Settings
  if ((setupOpen && ON_THIS_COMPUTER) || (!anySetUp(scan) && !setupLater)) {
    // setup copies files on the computer: a phone can only wait for it
    if (!ON_THIS_COMPUTER) {
      return (
        <div className="splash">
          <div className="waiting">
            <h2>{t("phoneSetup.title")}</h2>
            <p className="muted">{t("phoneSetup.text")}</p>
            <div className="row">
              <button className="btn primary" onClick={() => reloadScan()}>{t("phoneSetup.checkAgain")}</button>
              <button className="btn" onClick={laterSetup}>{t("phoneSetup.useAnyway")}</button>
            </div>
          </div>
        </div>
      );
    }
    const done = () => {
      // a first run lands on Play, ready to start a game; run again from Settings, it
      // goes back there
      const fromSettings = setupOpen;
      setSetupOpen(false);
      reloadScan();
      refreshAll();
      if (!fromSettings) go("play");
    };
    // a game found again (a folder chosen on "No game found", or Look again) becomes the app's
    // game right then when it had none: its info and the rest come with the new scan (B3)
    const rescan = () => void queryClient.refetchQueries({ queryKey: ["scan"] }).then(refreshAll);
    return <Setup scan={scan!} fromSettings={setupOpen && anySetUp(scan) && !setupIntro} onClose={laterSetup} onDone={done} onRescan={rescan} />;
  }
  const isLive = (id: Section) => !!pageOf(id)?.live;
  // Bots, Rules, Fun and Add-ons also work without a game: they change the next game's settings
  const worksSaved = (id: Section) => ["bots", "match", "fun", "addons"].includes(id) && !!localApp?.game?.installed?.includes("core");
  const needsGame = section !== "servers" && isLive(section) && !online && !worksSaved(section);
  // the game is open here but isn't hosting a map (its main menu, or someone else's server)
  const gameOpen = !!state && !state.online && !!state.game_open;
  const gameName = gameTitle(app?.game?.id);
  // the sidebar's pages are your own game's, even with a server open: greyed by whether
  // YOUR game is hosting one, not the server
  const greyed = (p: PageDef) => !!p.live && !localOnline && !worksSaved(p.section);
  const pagePill = (key: string) => {
    const id = key as Section;
    return (
      <>
        {id === "players" && myPlayers > 0 && <span className="count">{myPlayers}</span>}
        {pill(id)}
      </>
    );
  };
  const myGameName = localApp?.game ? gameTitle(localApp.game.id) : null;
  const goPage = (key: string) => void openPage(key, ask);
  const serversNav = (
    <ServersNav
      bare
      servers={servers?.servers ?? []}
      section={section}
      openId={openServer}
      pill={pill("servers")}
      onOverview={() => goPage("servers")}
      onNew={() => void openPage("servers", ask).then((ok) => ok && go("servers", "new"))}
      onAdd={() => void openPage("servers", ask).then((ok) => ok && go("servers", "add"))}
      onOpen={(id) => goPage(`servers@${id}`)}
      yourGame={{ hosting: !!localOnline, pill: pill("moderation"), onOpen: () => goPage("yourgame") }}
    />
  );
  // what the folded hubs say (hubStatus below)
  const status = hubStatus({ t, last: hubLast, localOnline, servers: servers?.servers ?? [], attention, careers: careersQ.data?.careers });

  return (
    <div className="shell">
      {/* keyboard: the first stop skips the sidebar and the bars to the page (r5 V-013: some 26 stops before it) */}
      {/* (a button: WebKit's Tab, the Mac app's, passes over links) */}
      <button type="button" className="skip-link" onClick={focusPage}>{t("skipToPage")}</button>
      <aside className="sidebar">
        <div className="drag-strip" data-tauri-drag-region />
        <div className="brand">Loner-Strike</div>
        {localGames.length > 1 && (
          <div className="game-switch" role="group" aria-label={t("yourGame")}>
            {localGames.map((g) => (
              <button key={g} title={openServer ? (myGame && myGame !== g ? t("gameSwitch.backThenSwitch", { game: gameTitle(g) }) : t("gameSwitch.back")) : g === "cstrike" ? "Counter-Strike 1.6" : "Counter-Strike: Condition Zero"} aria-pressed={myGame === g} disabled={useActivityKeys.some((k) => k.startsWith("app:game:"))} onClick={() => void pickGame(g)}>
                {g === "cstrike" ? "CS 1.6" : "CZ"}
              </button>
            ))}
          </div>
        )}
        <FadingNav>
          <HubNav status={status} servers={serversNav} pagePill={pagePill} greyed={greyed} onGo={goPage} />
        </FadingNav>
        {/* Settings stays in view however short the window is */}
        <div className="nav-pinned">
          <button className="nav-item" aria-current={section === "settings" ? "page" : undefined} title={tr("nav:desc.settings")} onClick={() => goPage("settings")}>
            <Icon name="settings" />
            {t("section.settings")}
            {pill("settings")}
          </button>
        </div>
        <div className="side-foot">
          <div>
            <a href="https://lonerstrike.com" target="_blank" rel="noreferrer">{t("foot.website")}</a>
            <span aria-hidden="true"> · </span>
            <a href="https://lonerstrike.com/docs" target="_blank" rel="noreferrer">{t("foot.docs")}</a>
            {localApp?.version && <><span aria-hidden="true"> · </span>v{localApp.version}</>}
          </div>
          <div className="made-by">
            <Trans t={t} k="foot.madeBy" components={{ link: <a href="https://nanoshrine.com" target="_blank" rel="noreferrer" /> }} />
          </div>
        </div>
      </aside>

      <div className="main">
        <Strip data={online} reconnecting={reconnecting} lost={lost} reason={state && !state.online ? (app && !app.game && !current && state.reason_key === "game.offline" ? t("strip.noGame") : serverText(state, "reason")) : ""} app={app} server={current?.name} srv={current} srvPage={section === "servers"} gameOpen={gameOpen} />
        <Where server={current} game={myGameName} listing={section === "servers" && !current} onBack={() => void backToMyGame()} />
        {online && <QuickBar data={online} maps={maps} refresh={refresh} reloadMaps={refreshMaps} />}
        <main className="content" id="page">
          {/* the app stopped answering: said once, at the top, with a way to try again */}
          {lost && state && !state.online && <LoadError title={state.reason === SIGNED_OUT ? t("splash.signedOut") : t("splash.cantReach")} text={state.reason} onRetry={() => queryClient.invalidateQueries()} />}
          <WhatsNew version={app?.version} />
          <AppUpdateBar app={localApp} barHidden={section === "settings"} />
          {/* a setup the app was closed in the middle of: said once at the top, with Finish setup */}
          {ON_THIS_COMPUTER && !setupOpen && <UnfinishedSetup />}
          {/* (not on the servers list: it's about your servers, which show their own updates; on a
              server's page its own notice has its Loner-Strike parts, this bar only its own mods) */}
          {/* (on the phone, only on Settings and Host: it can only say "Update on the computer", and on
              every page it pushed the page down; r5 V-005) */}
          {!setupOpen && !current?.shared && !(section === "servers" && !openServer) && (ON_THIS_COMPUTER || section === "settings" || section === "servers") && <FilesUpdate key={openServer ?? "local"} app={app} scan={scan} gameOpen={gameOpen || !!online} reloadApp={reloadApp} server={current?.name} serverPage={section === "servers" && !!current} withOthers={!openServer && section !== "servers"} />}
          {state === null ? (
            <Skeleton rows={4} />
          ) : needsGame && !lost ? (
            (() => {
              const waiting = <Waiting label={section === "bots" ? undefined : t(`section.${section}`)} game={gameName} gameOpen={gameOpen} reason={state.online || state.reason_key === "game.offline" ? "" : serverText(state, "reason")} onPlay={() => go("play")} setUp={!app?.game || !!app.game.installed?.includes("core")} openSetup={openSetup} noGame={!!app && !app.game} />;
              // (voice and AI Conversation can be set up before a game is)
              return section === "bots" ? <Bots data={null} refresh={refresh} waiting={waiting} /> : waiting;
            })()
          ) : (
            <PageBoundary key={`${section}:${openServer ?? localApp?.game?.id ?? ""}`}>
            <Suspense fallback={<Skeleton rows={4} />}>
              {section === "play" &&
                (online ? (
                  <PlayLive data={online} maps={maps} refresh={refresh} openMaps={() => go("maps")} />
                ) : (
                  <PlayIdle app={app} reason={state.online || state.reason_key === "game.offline" ? "" : serverText(state, "reason")} gameOpen={gameOpen} maps={maps} openSetup={openSetup} />
                ))}
              {section === "career" && <Career />}
              {section === "practice" && <Practice />}
              {section === "reviews" && <Reviews />}
              {section === "maps" && <Maps current={online?.state.map} live={!!online} maps={allMaps} loading={mapsQ.isLoading} reload={refreshMaps} refresh={refresh} getMore={() => go("more")} />}
              {section === "bots" && (online || !lost) && <Bots data={online} refresh={refresh} />}
              {section === "match" && !online && !lost && <SavedSettingsPage cat={2} />}
              {section === "match" && online && (
                <SettingsPage docs="live-pages" title={t("section.match")} note={RULES_NOTE(online)} data={online} cat={2} refresh={refresh} pickMode>
                  <MatchButtons refresh={refresh} data={online} />
                </SettingsPage>
              )}
              {section === "fun" && (online ? <SettingsPage docs="live-pages" title={t("funTitle")} note={FUN_NOTE(online)} data={online} cat={3} refresh={refresh} pickMode /> : !lost && <SavedSettingsPage cat={3} />)}
              {section === "players" && online && <Players data={online} refresh={refresh} />}
              {section === "addons" && (online || !lost) && <Addons data={online} refresh={refresh} />}
              {section === "friends" && <Friends data={online} refresh={refresh} />}
              {section === "browser" && <ServerBrowser />}
              {section === "servers" &&
                (current ? (
                  <ServerPage
                    key={current.id}
                    server={current}
                    others={(servers?.servers ?? []).filter((o) => o.id !== current.id)}
                    data={online}
                    reason={state.online ? "" : state.reason}
                    app={app}
                    scan={scan}
                    maps={allMaps}
                    refresh={refresh}
                    reloadMaps={refreshMaps}
                    reloadApp={reloadApp}
                    onChanged={refreshServers}
                    onBack={() => enterServer(null)}
                  />
                ) : (
                  <Servers scan={scan} list={servers} loadError={serversQ.isError && !servers} onOpen={enterServer} onChanged={refreshServers} />
                ))}
              {isYourGamePage(section) && (
                <YourGame
                  section={section}
                  online={online}
                  gameName={myGameName}
                  reports={reports}
                  modsOutdated={localApp?.game?.outdated?.length ?? 0}
                  players={online ? <Players data={online} refresh={refresh} /> : null}
                >
                  {section === "admins" && <Admins data={online} installed={app?.game?.installed} />}
                  {section === "welcome" && <Welcome target="local" />}
                  {section === "moderation" && <Community target="local" part="moderation" />}
                  {section === "stats" && <Community target="local" part="stats" />}
                </YourGame>
              )}
              {section === "sounds" && <Sounds target="local" />}
              {section === "extras" && <ServerExtras target="local" />}
              {section === "more" && <GetMore onInstalled={refreshMaps} />}
              {section === "skins" && <MySkins />}
              {section === "tools" && <Tools maps={allMaps} />}
              {section === "mods" && <Mods app={app} scan={scan} running={!!online} onChanged={() => { reloadApp(); reloadScan(); }} openSetup={openSetup} />}
              {section === "settings" && <AppSettings app={app} reloadApp={reloadApp} scan={scan} openSetup={openSetup} switchGame={switchGame} />}
            </Suspense>
            </PageBoundary>
          )}
          {/* the phone's home-screen tip: after the page, not above it (r5 V-005); Got it is remembered */}
          <HomeScreenHint />
        </main>
      </div>

      <JumpPalette />
      {/* phones: the most used sections, the rest under More (the hubs) */}
      <nav className="tabbar" aria-label={t("sections")}>
        {tabbar.map((id) => {
          const n = pageOf(id)!;
          return (
            // with a server open, Players is that server's Players tab (the server stays open)
            <button key={id} aria-current={section === id && !moreOpen ? "page" : undefined} onClick={() => {
              if (id === "players" && openServer) return openServerTab("players");
              // (Career while you're in a career: the careers list, as the sidebar's Career does)
              if (id === "career" && section === "career" && !moreOpen && careersFromInside()) return;
              nav(id);
            }}>
              <Icon name={n.icon} size={22} />
              {/* (hub names where the tab is the hub: Play's first page is Quick play, Host's is the server list) */}
              <span>{id === "play" ? t("hub.play") : id === "servers" ? t("hub.host") : id === "career" ? t("hub.career") : t(`section.${id}`)}</span>
              {id === "players" && players > 0 && <i className="tab-count">{players}</i>}
              {pill(id, "tab-count attn-tab")}
            </button>
          );
        })}
        <button aria-current={moreOpen || !tabbar.includes(section) ? "page" : undefined} aria-expanded={moreOpen} onClick={() => setMoreOpen(!moreOpen)}>
          <Icon name="menu" size={22} />
          <span>{t("more.tab")}</span>
          {/* what needs a look in the sections under More, added up */}
          {(() => {
            const n = (Object.keys(attention) as Section[]).filter((x) => !tabbar.includes(x)).reduce((t, x) => t + (attention[x]?.n ?? 0), 0);
            return n > 0 ? <i className="tab-count attn-tab" aria-label={t("more.toLookAt", { n })}>{n}</i> : null;
          })()}
        </button>
      </nav>
      {moreOpen && (
        <Sheet label={t("more.sheet")} className="more-sheet" bottom keepApp onClose={() => setMoreOpen(false)}>
          {current && <p className="more-mine">{t("more.mine", { server: current.name })}</p>}
          {/* the sidebar's hubs, with Jump to on top */}
          <HubNav sheet status={status} servers={serversNav} pagePill={pagePill} greyed={greyed} onGo={goPage} />
        </Sheet>
      )}
    </div>
  );
}

/** How many servers the sidebar lists before "All servers" */
/** A newer Loner-Strike: one line at the top of every page (Settings has its own Updates
 *  section), with the same install as Settings. Hidden for that version once closed. */
const UPDATE_HIDDEN = "ls.updateHidden";
/** `barHidden`: Settings shows its own Updates section (the app's offer at start still comes here). */
function AppUpdateBar({ app, barHidden }: { app: AppInfo | null; barHidden?: boolean }) {
  const { t } = useT("nav");
  const toast = useToast();
  const { run, busy } = useActions();
  const version = app?.update?.version;
  const [hidden, setHidden] = useState(() => {
    try {
      return localStorage.getItem(UPDATE_HIDDEN);
    } catch {
      return null;
    }
  });
  // the update installed and the app is restarting: the button stays busy until it does
  const [restarting, setRestarting] = useState(false);
  const ask = useConfirm();
  const installRef = useRef<() => void>(() => {});
  // 1.2: the update found when the app started, offered here in the player's language (the
  // app sends it once the page is up; main.rs check_for_update)
  useEffect(() => {
    const offer = (e: Event) => {
      const d = (e as CustomEvent<{ version?: string; current?: string }>).detail ?? {};
      void ask(tr("nav:update.offer", { version: d.version ?? "", current: d.current ?? "" }), { ok: tr("nav:update.install") }).then((yes) => yes && installRef.current());
    };
    window.addEventListener("ls-update-offer", offer);
    return () => window.removeEventListener("ls-update-offer", offer);
  }, [ask]);
  // (the same key and words as Settings' Install, so both show it's going in)
  const install = () => run("app:update:install", async () => {
    // (unsaved work in a tool: Save / Don't save / Cancel first, QuitGuard.tsx)
    if (!(await askBeforeQuit("update"))) return;
    const r = await postJson<{ ok?: boolean; later?: boolean; error?: string }>("/api/app/update/install").catch((): { later?: boolean; error?: string } => ({ error: tr("nav:update.didntInstall") }));
    // (edited while it downloaded, and Cancel at the question before the restart: it waits)
    if (r.later) return;
    if (r.error) toast(serverText(r), true);
    else {
      setRestarting(true);
      toast(tr("nav:update.installedRestarting"));
    }
  }, tr("nav:update.installingVersion", { version: version ?? "" }));
  installRef.current = install;
  // (after the hooks and the install, which the app's offer uses even with the bar hidden)
  if (!ON_THIS_COMPUTER || !version || hidden === version || barHidden) return null;
  const hide = () => {
    try {
      localStorage.setItem(UPDATE_HIDDEN, version);
    } catch {
      /* (not remembered: hidden until the app starts again) */
    }
    setHidden(version);
  };
  return (
    <div className="files-bar app-update-bar" role="status">
      <span>{t("update.out", { version })}</span>
      <span className="files-bar-actions">
        <button type="button" className="btn small" onClick={() => useNav.getState().go("settings", "updates")}>{t("update.details")}</button>
        <BusyButton className="btn small primary" busy={busy("app:update:install") || restarting} label={t("update.install")} busyLabel={restarting ? t("update.restarting") : t("update.installing")} onClick={install} />
        <button type="button" className="files-bar-close" aria-label={t("update.hide")} title={t("update.hide")} onClick={hide}>×</button>
      </span>
    </div>
  );
}

/** The sidebar's sections, fading out at the edge while more of them are below or above (a Mac's
 *  overlay scrollbar shows nothing until you scroll, styles.css .nav[data-more]). */
function FadingNav({ children }: { children: React.ReactNode }) {
  const ref = useRef<HTMLElement>(null);
  useEffect(() => {
    const n = ref.current;
    if (!n) return;
    const check = () => {
      const below = n.scrollHeight - n.scrollTop - n.clientHeight > 4;
      const above = n.scrollTop > 4;
      if (below || above) n.dataset.more = below && above ? "both" : below ? "below" : "above";
      else delete n.dataset.more;
    };
    // (the nav's own size, and each part of it: folding Servers or Tools changes what's below)
    const sizes = new ResizeObserver(check);
    const watchKids = () => {
      sizes.disconnect();
      sizes.observe(n);
      for (const c of n.children) sizes.observe(c);
      check();
    };
    const kids = new MutationObserver(watchKids);
    kids.observe(n, { childList: true });
    watchKids();
    n.addEventListener("scroll", check, { passive: true });
    return () => {
      sizes.disconnect();
      kids.disconnect();
      n.removeEventListener("scroll", check);
    };
  }, []);
  return <nav ref={ref} className="nav" aria-label={tr("nav:sections")}>{children}</nav>;
}

const SIDE_SERVERS = 8;
const SERVERS_FOLD = "ls.serversOpen";

/**
 * Servers in the sidebar: a header that only folds the list (open unless folded; opening a
 * server unfolds it), then Overview (the list page), each server (straight to its page)
 * and New server.
 */
function ServersNav({ servers, section, openId, pill, onOverview, onNew, onAdd, onOpen, bare, yourGame }: { servers: ServerInfo[]; section: Section; openId: string | null; pill: React.ReactNode; onOverview: () => void; onNew: () => void; /** 2.0: Add one you already run (a server on a Linux machine, or a folder here) */ onAdd?: () => void; onOpen: (id: string) => void; /** 2.0: inside the Host hub, no header of its own */ bare?: boolean; /** 2.0: your game, the list's first row (its own page, with the same sections as a server's) */ yourGame?: { hosting: boolean; pill: React.ReactNode; onOpen: () => void } }) {
  const { t } = useT("nav");
  const [folded, setFolded] = useState(() => {
    try {
      return localStorage.getItem(SERVERS_FOLD) === "0";
    } catch {
      return false;
    }
  });
  // opening a server (from its page or the list) unfolds it, so the open one shows
  useEffect(() => {
    if (openId) setFolded(false);
  }, [openId]);
  const open = bare || !folded;
  const toggle = () => {
    setFolded(open);
    try {
      localStorage.setItem(SERVERS_FOLD, open ? "0" : "1");
    } catch {
      // storage off: it just isn't remembered
    }
  };
  const here = section === "servers";
  // yours first, then ones friends shared with you
  const own = servers.filter((s) => !s.shared);
  const shared = servers.filter((s) => s.shared);
  const shown = own.slice(0, SIDE_SERVERS);
  const sharedShown = shared.slice(0, Math.max(0, SIDE_SERVERS - shown.length));
  const dot = (s: ServerInfo) => (s.shared && !s.shared.reachable ? "warn" : s.unreachable ? "warn" : s.state === "running" ? "on" : s.state === "failed" || s.state === "crashed" ? "warn" : "");
  const say = (s: ServerInfo) => t(`serverState.${s.unreachable ? "unreachable" : s.state === "running" ? "running" : s.state === "setting-up" ? "settingUp" : s.state === "failed" ? "failed" : s.state === "crashed" ? "crashed" : "stopped"}`);
  return (
    <>
      {!bare && (
        <button className="nav-item nav-fold" aria-expanded={open} aria-controls="side-servers" onClick={toggle}>
          <Icon name="server" />
          {t("section.servers")}
          {pill}
          <svg className="fold-caret" aria-hidden="true" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round">
            <path d={open ? "M6 9l6 6 6-6" : "M9 6l6 6-6 6"} />
          </svg>
        </button>
      )}
      {open && (
        <div className="side-servers" id={bare ? undefined : "side-servers"}>
          <button className="side-server overview" aria-current={here && !openId ? "page" : undefined} onClick={onOverview}>
            <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.2" strokeLinecap="round" strokeLinejoin="round">
              <rect x="4" y="4" width="7" height="7" />
              <rect x="13" y="4" width="7" height="7" />
              <rect x="4" y="13" width="7" height="7" />
              <rect x="13" y="13" width="7" height="7" />
            </svg>
            <span className="side-server-name">{t("servers.all")}</span>
            {bare && pill}
          </button>
          {yourGame && (
            <button className="side-server your-game-row" aria-current={!openId && isYourGamePage(section) ? "page" : undefined} title={`${t("where.yourGame")} · ${yourGame.hosting ? t("serverState.running") : t("yourGamePage.hostsWhenYouPlay")}`} onClick={yourGame.onOpen}>
              <span className={`side-dot ${yourGame.hosting ? "on" : ""}`} aria-hidden="true" />
              <span className="side-server-name">{t("where.yourGame")}</span>
              {!yourGame.hosting && <span className="side-server-note" aria-hidden="true">{t("yourGamePage.hostsWhenYouPlay")}</span>}
              <span className="sr-only">, {yourGame.hosting ? t("serverState.running") : t("yourGamePage.hostsWhenYouPlay")}</span>
              {yourGame.pill}
            </button>
          )}
          {shown.map((s) => (
            <button key={s.id} className="side-server" aria-current={here && openId === s.id ? "page" : undefined} title={`${s.name} · ${say(s)}`} onClick={() => onOpen(s.id)}>
              <span className={`side-dot ${dot(s)}`} aria-hidden="true" />
              <span className="side-server-name"><bdi>{s.name}</bdi></span>
              <span className="sr-only">, {say(s)}</span>
            </button>
          ))}
          {sharedShown.length > 0 && <div className="side-div">{t("servers.shared")}</div>}
          {sharedShown.map((s) => (
            <button key={s.id} className="side-server" aria-current={here && openId === s.id ? "page" : undefined} title={`${s.name} · ${t("servers.sharedWithYou")} · ${s.shared!.role === "admin" ? t("servers.admin") : t("servers.moderator")} · ${say(s)}`} onClick={() => onOpen(s.id)}>
              <span className={`side-dot ${dot(s)}`} aria-hidden="true" />
              <span className="side-server-name"><bdi>{s.name}</bdi></span>
              <span className={`side-role role-${s.shared!.role}`} aria-hidden="true">{s.shared!.role === "admin" ? "A" : "M"}</span>
              <span className="sr-only">, {t("servers.sharedWithYou")}, {s.shared!.role === "admin" ? t("servers.admin") : t("servers.moderator")}, {say(s)}</span>
            </button>
          ))}
          {servers.length > shown.length + sharedShown.length && (
            <button className="side-server more" onClick={onOverview}>
              <span className="side-server-name">{t("servers.allCount", { n: servers.length })}</span>
            </button>
          )}
          {ON_THIS_COMPUTER && (
            <button className="side-server add" onClick={onNew}>
              <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round">
                <path d="M12 5v14M5 12h14" />
              </svg>
              <span className="side-server-name">{t("servers.new")}</span>
            </button>
          )}
          {ON_THIS_COMPUTER && onAdd && (
            <button className="side-server add-existing" onClick={onAdd} data-testid="side-add-existing">
              <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.4" strokeLinecap="round" strokeLinejoin="round">
                <path d="M4 12h11M11 7l5 5-5 5M20 4v16" />
              </svg>
              <span className="side-server-name">{t("servers.addExisting")}</span>
            </button>
          )}
        </div>
      )}
    </>
  );
}

/** What each folded hub says under its name, and its pill: Career's week and clan (and who waits
 *  in the Locker room), Play's game going, Host's servers running, and the page Create or
 *  Library reopens on. */
function hubStatus({ t, last, localOnline, servers, attention, careers }: { t: T; last: Partial<Record<string, string>>; localOnline: Online | null; servers: ServerInfo[]; attention: Partial<Record<Section, { n: number; why: string }>>; careers?: CareerSummary[] }): HubStatus {
  const lastLabel = (hub: string, first: string) => {
    const k = last[hub]?.split("@")[0];
    return k && k !== first ? pageOf(k)?.label() : undefined;
  };
  const count = (n: number, title: string) => (n > 0 ? <span className="attn" title={title} aria-label={title}>{n}</span> : null);
  // the career you had open (Career keeps it), else the last played
  let picked: string | null = null;
  try {
    picked = localStorage.getItem("ls.career");
  } catch {
    // storage off
  }
  const c = careers?.find((x) => x.id === picked) ?? careers?.[0];
  const waiting = c?.card?.waiting ?? 0;
  const own = servers.filter((s) => !s.shared);
  const running = own.filter((s) => s.state === "running").length;
  const hostAttn = (attention.servers?.n ?? 0) + (attention.moderation?.n ?? 0);
  return {
    career: {
      hint: c && !c.dead ? t("hint.career", { week: c.week, clan: c.clan || c.name }) : tr("career:subtitle"),
      pill: count(waiting, t("hint.lockerRoom", { count: waiting })),
    },
    play: {
      hint: localOnline ? t("hint.playing", { map: localOnline.state.map, people: tr("nav:who.people", { count: localOnline.state.humans }) }) : lastLabel("play", "play"),
      dot: localOnline ? "on" : undefined,
    },
    host: {
      hint: own.length ? t("hint.host", { n: running, count: own.length }) : servers.length ? t("hint.hostShared", { count: servers.length }) : t("hint.hostNone"),
      dot: running > 0 ? "on" : undefined,
      pill: count(hostAttn, t("hint.hostAttention", { count: hostAttn })),
    },
    create: { hint: lastLabel("create", "tools:overview") },
    library: { hint: lastLabel("library", "maps"), pill: count(attention.mods?.n ?? 0, t("attention.mods", { n: attention.mods?.n ?? 0 })) },
  };
}

/** The phone's (and the overlay's) bottom bar: the same four tabs for everyone, named like the
 *  desktop hubs (Play, Career, Host), so a tab never moves; the rest is under More. */
const TABBAR: Section[] = ["play", "career", "players", "servers"];

/** What's in progress anywhere in the app, so it's visible from any page. `phone`: the
 *  slim line along the bottom of the top bar on phones (the bar itself has no room for it
 *  there); only one of the two shows, by screen size. */
function Working({ phone }: { phone?: boolean }) {
  const { t } = useT("nav");
  const acts = useActivity().filter(([, label]) => label);
  if (!acts.length) return null;
  return (
    <span className={phone ? "working working-phone" : "working"} role={phone ? undefined : "status"}>
      <span className="spinner" aria-hidden="true" />
      <span className="working-label">
        {acts[0][1]}
        {acts.length > 1 ? ` ${t("working.more", { n: acts.length - 1 })}` : ""}
      </span>
    </span>
  );
}

/** The top strip's map picture (QA4-CORE F1): the map's name tile underneath, the picture
 *  over it once it has loaded. The radar comes right away (?now=1); while GameBanana is still
 *  asked for a screenshot the app says so (x-thumb-looking) and the strip asks again, with a
 *  new ?v= so nothing old is reused. A map with no picture keeps its name tile. */
export function StripThumb({ map }: { map: string }) {
  const [url, setUrl] = useState<string | null>(null);
  const [v, setV] = useState(0);
  useEffect(() => {
    let gone = false;
    let timer = 0;
    void (async () => {
      try {
        const r = await fetch(withTarget(`/thumb/${encodeURIComponent(map)}.png?now=1&v=${v}`), { credentials: "same-origin", headers: { "X-Panel": "1" } });
        const more = r.headers.get("x-thumb-looking") === "1";
        if (r.ok) {
          const pic = URL.createObjectURL(await r.blob());
          if (gone) URL.revokeObjectURL(pic);
          else setUrl(pic);
        }
        // every 4 s for a minute at most: lookups take a few seconds each
        if (more && !gone && v < 15) timer = window.setTimeout(() => setV(v + 1), 4000);
      } catch {
        /* the name tile stays */
      }
    })();
    return () => {
      gone = true;
      window.clearTimeout(timer);
    };
  }, [map, v]);
  useEffect(() => () => void (url && URL.revokeObjectURL(url)), [url]);
  return (
    <div className="thumb strip-thumb" aria-hidden="true">
      <NoPicture name={map} />
      {url && <img src={url} alt="" />}
    </div>
  );
}

function Strip({ data, reconnecting, lost, reason, app, server, srv, srvPage, gameOpen }: { data: Online | null; reconnecting: boolean; lost: boolean; reason: string; app: AppInfo | null; server?: string; srv?: ServerInfo | null; /** its page is open (it says its own updates) */ srvPage?: boolean; gameOpen: boolean }) {
  const { t } = useT("nav");
  // a server whose process runs but whose console doesn't answer: the same words as its page
  // (serverLive.ts), not "Not running"
  const answer = useLiveAnswer(!!srv && srv.state === "running" && !srv.unreachable, !!data, srv?.id);
  if (!data) {
    return (
      <header className="strip" data-tauri-drag-region>
        <div className="strip-meta idle" data-tauri-drag-region title={(lost ? reason : server || app?.game ? "" : reason) || undefined}>
          {/* the bar under this names the game or server, and the badge on the right says Not
              running / Not hosting: only what neither says goes here */}
          {lost ? reason : server || app?.game ? "" : reason}
          {/* B-W7 (c13 Windows bench): with no game, a way to get it from anywhere (Play's page has the Steam links) */}
          {!lost && !server && app && !app.game && ON_THIS_COMPUTER && !OVERLAY && (
            <button type="button" className="link inline strip-get-game" onClick={() => useNav.getState().go("play")}>{tr("common:noGameHelp.getIt")}</button>
          )}
        </div>
        <div className="strip-actions">
          {ON_THIS_COMPUTER && !OVERLAY && <DownloadsButton />}
          {ON_THIS_COMPUTER && !OVERLAY && <OverlayButton />}
          {ON_THIS_COMPUTER && !OVERLAY && <RadioButton />}
          <Working />
          <span className={`live${lost || answer === "quiet" ? " off-line" : ""}`}>{lost ? t("strip.cantReach") : answer === "quiet" ? t("strip.notAnswering") : answer === "connecting" ? t("strip.connecting") : gameOpen ? t("strip.notHosting") : t("strip.notRunning")}</span>
        </div>
        <Working phone />
      </header>
    );
  }
  const st = data.state;
  const score = (team: string) => data.players.filter((p) => p.team === team).reduce((n, p) => n + p.frags, 0);
  const playingMode = data.modes.find((m) => m.id === st.mode);
  const mode = playingMode ? modeName(playingMode) : st.mode;
  // modes with rounds show rounds won from 0:0 (so it doesn't flip from kills after the first round)
  const byRounds = !NO_ROUNDS.has(st.mode) || (st.rounds_t ?? 0) + (st.rounds_ct ?? 0) > 0;
  const tScore = (byRounds ? st.rounds_t : score("T")) ?? 0;
  const ctScore = (byRounds ? st.rounds_ct : score("CT")) ?? 0;
  // the map and the players open that page, for your game or the open server
  const openPage = (p: "maps" | "players") => (useNav.getState().server ? useNav.getState().openServerTab(p as Section) : useNav.getState().go(p));
  // the line below the map trims on a narrow window: its whole text on hover
  const playersText = t("strip.players", { n: st.humans + st.bots, max: st.maxplayers, count: st.maxplayers });
  const metaTitle = [
    `${mode} · ${playersText}${st.bots > 0 ? ` ${t("strip.bots", { count: st.bots })}` : ""}`,
    st.timelimit > 0 && st.timeleft >= 0 ? t("strip.left", { time: clock(st.timeleft) }) : "",
    st.nextmap && !st.lsc ? t("strip.next", { map: st.nextmap }) : "",
  ].filter(Boolean).join(" · ");
  return (
    <header className="strip" data-tauri-drag-region>
      <div className="strip-map">
        <StripThumb key={st.map} map={st.map} />
        <div>
          <button type="button" className="map-name strip-link" title={t("section.maps")} onClick={() => openPage("maps")}>{st.map}</button>
          {/* (a narrow window drops the mode and the bot count, and a phone says 10/16, so the players and
              the time left still show: r5 V-027, it trimmed to "Classic · …"; the title has it all) */}
          <div className="strip-meta" title={metaTitle}>
            <span className="strip-mode">{mode} · </span>
            <button type="button" className="strip-link strip-players" title={t("section.players")} aria-label={playersText} onClick={() => openPage("players")}>
              <span className="strip-players-long">{playersText}</span>
              <span className="strip-players-short" aria-hidden="true">{t("strip.playersShort", { n: st.humans + st.bots, max: st.maxplayers })}</span>
            </button>
            {st.bots > 0 && <span className="strip-slots"> {t("strip.bots", { count: st.bots })}</span>}
            {st.timelimit > 0 && st.timeleft >= 0 ? ` · ${t("strip.left", { time: clock(st.timeleft) })}` : ""}
            {st.nextmap && !st.lsc ? <span className="strip-next"> · {t("strip.next", { map: st.nextmap })}</span> : null}
            {st.paused ? <span className="strip-pill">{t("strip.paused")}</span> : null}
            {st.recording ? <span className="strip-pill rec">{t("strip.recording")}</span> : null}
          </div>
        </div>
      </div>
      {/* rounds won, or (a mode without rounds, like deathmatch) kills by team */}
      <div className="score" role="group" aria-label={t(byRounds ? "strip.scoreRounds" : "strip.scoreKills", { t: tScore, ct: ctScore })} title={t(byRounds ? "strip.scoreRounds" : "strip.scoreKillsByTeam", { t: tScore, ct: ctScore })}>
        <span className="score-side score-side-t">T</span>
        <span className="score-kind">{byRounds ? t("strip.rounds") : t("strip.kills")}</span>
        <span className="score-side score-side-ct">CT</span>
        <span className="score-n t">{shortCount(tScore)}</span>
        <span className="vs" aria-hidden="true">:</span>
        <span className="score-n ct">{shortCount(ctScore)}</span>
      </div>
      <div className="strip-actions">
        {/* a server: how long it's been up, and its updates (to the Health tab; its own page has
            the notice for updates waiting, so not twice there) */}
        {srv && !srv.shared && srv.updating ? <span className="strip-pill">{t("strip.updating")}</span>
          : srv && !srv.shared && !srvPage && (srv.outdated?.length ?? 0) > 0 ? (
            <button type="button" className="strip-pill strip-pill-btn" title={t("strip.healthTab")} onClick={() => useNav.getState().openServerTab("health" as Section)}>{t("strip.updateWaiting")}</button>
          ) : null}
        {srv && srv.state === "running" && srv.uptime > 0 && <span className="strip-up" title={srvUptime(srv.uptime)}>{srvUptime(srv.uptime)}</span>}
        {ON_THIS_COMPUTER && !OVERLAY && <DownloadsButton />}
        {ON_THIS_COMPUTER && !OVERLAY && <OverlayButton />}
        {ON_THIS_COMPUTER && !OVERLAY && <RadioButton />}
        <Working />
        <span className={`live${reconnecting ? "" : " on"}`}>{reconnecting ? t("strip.reconnecting") : t("strip.live")}</span>
      </div>
      <Working phone />
    </header>
  );
}

/** At most four characters, so a long game's score never widens the top bar: 999, 1.2k, 12k. */
function shortCount(n: number) {
  if (n < 1000) return String(n);
  if (n < 10000) return `${(Math.floor(n / 100) / 10).toString()}k`;
  return n < 1e6 ? `${Math.floor(n / 1000)}k` : "1m+";
}

/** Modes that never end a round (respawn or climb): the top bar counts kills instead. */
const NO_ROUNDS = new Set(["csdm", "csdm_ffa", "gungame", "gungame_team", "gungame_solo", "kreedz"]);

/** "up 2 h 5 min", for a server's top bar. */
function srvUptime(s: number) {
  if (s < 60) return tr("nav:uptime.justStarted");
  if (s < 3600) return tr("nav:uptime.min", { m: Math.floor(s / 60) });
  if (s < 86400) return tr("nav:uptime.hours", { h: Math.floor(s / 3600), m: Math.floor((s % 3600) / 60) });
  return tr("nav:uptime.days", { d: Math.floor(s / 86400), h: Math.floor((s % 86400) / 3600) });
}

/** Library's pages that change your game (each server has the same ones on its page) */
const LIBRARY_GAME_PAGES = ["maps", "mods", "skins", "sounds", "more"] as const;

/** Which game the page controls, under the top bar on every page: your own game, or the
 *  open server with a way back. */
function Where({ server, game, listing, onBack }: { server: ServerInfo | null; game: string | null; listing?: boolean; onBack: () => void }) {
  const { t } = useT("nav");
  const pageNow = useCurrentPage();
  const hub = hubOf(pageNow);
  // Library's content pages change your game too (its maps, mods, skins, sounds, downloads), so
  // they name it like Play's do, and say each server has its own (UX audit B, P5)
  const libraryContent = (LIBRARY_GAME_PAGES as readonly string[]).includes(pageNow);
  const aboutGame = !hub || hub === "play" || hub === "host" || libraryContent;
  const backShown = useBackPillShown();
  if (server) {
    return (
      <div className="where away">
        <Icon name="server" size={16} />
        <span className="where-text" title={`${t("where.server", { name: server.name }).replace(/<\/?b>/g, "")}${server.shared ? ` · ${server.shared.role === "admin" ? t("where.sharedAdmin") : t("where.sharedModerator")}` : ""}`}>
          <Trans t={t} k="where.server" vars={{ name: server.name }} components={{ b: <b /> }} />
          {server.shared && <span className="where-note"> · {server.shared.role === "admin" ? t("where.sharedAdmin") : t("where.sharedModerator")}</span>}
        </span>
        <button className="btn small where-back" onClick={onBack}>{t("where.back")}</button>
      </div>
    );
  }
  // (the servers list is about your servers, not your game)
  if (listing) {
    return (
      <div className="where">
        <Icon name="server" size={16} />
        <span className="where-text" title={t("servers.all")}><b>{t("servers.all")}</b></span>
      </div>
    );
  }
  // "Your game" is for Play and Host pages: Career, Create, Library and Community aren't about it
  // (the bar stays there only for a Back to pill)
  if (!aboutGame) return backShown ? <div className="where"><BackPill /></div> : null;
  return (
    <div className="where">
      <Icon name="play" size={16} />
      <span className="where-text" title={game ? `${t("where.yourGame")} · ${game}` : t("where.yourGame")}>
        {t("where.yourGame")}{game && <> · <b>{game}</b></>}
        {(hub === "play" || libraryContent) && <span className="where-note" data-testid="where-scope"> · {t("where.gameScope")}</span>}
      </span>
      <BackPill />
    </div>
  );
}

/** "‹ Back to Career": a cross-link brought you here (hubs.ts crossGo). */
function useBackPillShown() {
  const from = useOrigin((s) => s.from);
  const section = useNav((s) => s.section);
  // (Play says "You came from Weapon Studio" with Edit in, in its own banner)
  return !!from && !!from.label && !(section === "play" && from.key.startsWith("tools:"));
}

function BackPill() {
  const { t } = useT("nav");
  const from = useOrigin((s) => s.from);
  const ask = useConfirm();
  if (!useBackPillShown() || !from) return null;
  return (
    <button type="button" className="back-pill" onClick={() => void openPage(from.key, ask)}>
      <svg aria-hidden="true" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2.6" strokeLinecap="round" strokeLinejoin="round">
        <path d="M15 6l-6 6 6 6" />
      </svg>
      {t("backTo", { page: from.label })}
    </button>
  );
}

function Waiting({ label, game, gameOpen, reason, onPlay, setUp, openSetup, noGame }: { /** left out: the page has its heading already */ label?: string; game: string; gameOpen: boolean; reason: string; onPlay: () => void; setUp: boolean; openSetup: () => void; /** no CS 1.6 or Condition Zero found: where to get it, not "Start a game" (which would only say the same) */ noGame?: boolean }) {
  const { t } = useT("nav");
  return (
    <div className="waiting">
      {label && <h2>{label}</h2>}
      {noGame ? (
        <NoGameHelp compact />
      ) : setUp ? (
        <>
          <p className="muted">
            {gameOpen
              ? t(ON_THIS_COMPUTER ? "waiting.gameOpenComputer" : "waiting.gameOpenPhone", { game })
              : t("waiting.start")}
          </p>
          {/* (the plain "nothing loaded" reason, game.offline, isn't passed: it only repeats the line above) */}
          {reason && !gameOpen && <p className="muted small-note">{reason}</p>}
          <button className={gameOpen ? "btn" : "btn primary"} onClick={onPlay}>{gameOpen ? t("waiting.goToPlay") : t("waiting.startGame")}</button>
        </>
      ) : (
        <>
          <p className="muted">{t("waiting.notSetUp")}</p>
          {ON_THIS_COMPUTER ? <button className="btn primary" onClick={openSetup}>{t("waiting.setUp")}</button> : <p className="muted">{SETUP_ON_COMPUTER}</p>}
        </>
      )}
    </div>
  );
}

/** Skip to page: the page takes focus for that one jump, and stops taking it once focus moves on. (Not
 *  focusable all the time: WebKit, the Mac and Linux apps' engine, gives a click on a button the
 *  nearest box that takes focus, so <main> took every click's focus: the page scrolled under the
 *  pointer and the side lists' clicks missed, and the map list closed before its switches got the click.) */
function focusPage() {
  const m = document.getElementById("page");
  if (!m) return;
  m.setAttribute("tabindex", "-1");
  m.addEventListener("blur", () => m.removeAttribute("tabindex"), { once: true });
  m.focus();
}

/** The phone layout (styles.css uses the same): narrow, or a phone on its side. */
const PHONE_QUERY = "(max-width: 760px), (pointer: coarse) and (max-height: 500px)";

/** On a phone in the browser: how to put the panel on the home screen, so it opens like an app. */
function HomeScreenHint() {
  const { t } = useT("nav");
  const [gone, setGone] = useState(() => {
    try {
      return localStorage.getItem("ls.homeHint") === "1";
    } catch {
      return false;
    }
  });
  const [narrow, setNarrow] = useState(() => window.matchMedia(PHONE_QUERY).matches);
  useEffect(() => {
    const m = window.matchMedia(PHONE_QUERY);
    const on = () => setNarrow(m.matches);
    m.addEventListener("change", on);
    return () => m.removeEventListener("change", on);
  }, []);
  const standalone = window.matchMedia("(display-mode: standalone)").matches || (navigator as { standalone?: boolean }).standalone === true;
  if (ON_THIS_COMPUTER || standalone || gone || !narrow) return null;
  const ios = /iPhone|iPad|iPod/.test(navigator.userAgent);
  const hide = () => {
    setGone(true);
    try {
      localStorage.setItem("ls.homeHint", "1");
    } catch {
      /* private window */
    }
  };
  return (
    <div className="banner home-hint">
      <div>
        <Trans t={t} k={ios ? "homeHint.ios" : "homeHint.android"} components={{ b: <b /> }} />
      </div>
      <button className="btn" onClick={hide}>{t("homeHint.gotIt")}</button>
    </div>
  );
}
