import { DownloadsSection } from "./Downloads";
import { SideNav } from "../SideNav";
import { lazy, Suspense, useEffect, useRef, useState } from "react";
import { ReleaseNotes } from "./WhatsNew";
import { useQuery } from "@tanstack/react-query";
import { copyText, getJson, getJsonAt, ON_COMPUTER_ONLY, postJson, useActions, useActivity } from "../api";
import type { AppInfo, PhoneInfo } from "../types";
import { ON_THIS_COMPUTER } from "../api";
import { gameTitle } from "../games";
import { queryClient, reloadAppInfo, reloadScan, useServers, waitForSetupJob } from "../queries";
import { useNav, type Section } from "../store";
import { OverlaySettingsSection } from "./overlay/OverlaySettings";
import { applyScale, savedScale, BusyButton, Info, LoadError, SCALES, SectionHead, Sheet, Switch, useConfirm, useToast } from "../ui";
import type { Scan } from "./Setup";
import { BackupSheet, RestoreSheet } from "./Backup";
import { serverListOf, serverText, tr, Trans, useT, VERIFY_NOTE, LEFT_IN_PLACE_NOTE, fmtFixed, gameDraws, isPseudo, LANGUAGES, useLang } from "../i18n";
import { DocsLink } from "./DocsLink";
import { LanguagePicker } from "../i18n/LanguagePicker";
import { askBeforeQuit } from "../QuitGuard"; // 1.2
import { CareerNotifySettings } from "./notify/NotifySettings"; // 2.0: Career's notifications
import { useBotMemory } from "./botmemory/api"; // 2.0: What bots remember (Privacy)
import { MemorySwitch } from "./botmemory/MemorySwitch";
import { jumpKey, MEMORY_PAGE, openPage, SETTINGS_GROUPS, settingsParts, useSettingsSeen } from "../hubs";
import { applyCvd, CVD_MODES, useCvd, type Cvd } from "../cvd"; // 2.0: Settings › Accessibility
import { DeckSetting } from "./deck/Deck"; // 2.0: the Steam Deck's keyboard switch
import { AutoRadarNow } from "./AutoRadar"; // 2.0: radars for maps that have none
// AI agents (MCP): its own chunk, loaded when Settings opens
const AgentSettings = lazy(() => import("./AgentSettings"));
const BackupsDefaults = lazy(() => import("./BackupsDefaults"));

type Prefs = { auto_update: boolean; keep_servers: boolean; game_folders: string[]; notify_joins: boolean; notify_helpers: boolean; auto_backups?: boolean; auto_radar?: boolean; color_vision?: Cvd };
type Storage = { downloads: number; pictures: number; folder: string };
const mb = (n: number) => (n < 1048576 ? tr("common:units.kb", { n: Math.max(0, Math.round(n / 1024)) }) : tr("common:units.mb", { n: fmtFixed(n / 1048576, n < 104857600 ? 1 : 0) }));

// The app's own settings (always this computer's, whichever server is open), cached so
// Settings opens with the last values instead of loading them again each time.
/** Help by symptom: what's wrong, where to fix it (page and its focus) and the docs' anchor. */
const TROUBLE: [string, Section, string | undefined, string][] = [
  ["noBots", "mods", "repair", "no-bots-help"],
  ["friends", "friends", undefined, "friends-cant-join"],
  ["server", "servers", undefined, "server-wont-start"],
];
// (the text sizes in ui.tsx's SCALES, in order)
const SCALE_KEYS = ["small", "normal", "large", "larger"];
/** The Settings view open last: Settings opens on it again (macOS's System Settings does too). */
const VIEW_KEY = "ls.settings.view";
let lastView = (() => {
  try {
    return localStorage.getItem(VIEW_KEY) ?? "";
  } catch {
    return "";
  }
})();
const PREFS = ["appPrefs"];
const PHONE = ["appPhone"];
const STORAGE = ["appStorage"];
const usePrefs = () => useQuery({ queryKey: PREFS, queryFn: ({ signal }) => getJsonAt<Prefs>("/api/app/prefs", null, signal), staleTime: 300000 });
// a phone is connected by definition, and can't change phone access
const usePhone = () => useQuery({ queryKey: PHONE, queryFn: ({ signal }) => getJsonAt<PhoneInfo>("/api/app/phone", null, signal), staleTime: 300000, enabled: ON_THIS_COMPUTER });
type ServersDir = { dir?: string | null; default?: string | null; mac?: boolean };
const SERVERS_DIR = ["serversDir"];
const useServersDir = () => useQuery({ queryKey: SERVERS_DIR, queryFn: ({ signal }) => getJsonAt<ServersDir>("/api/app/servers-folder", null, signal), enabled: ON_THIS_COMPUTER });
const useStorage = () => useQuery({ queryKey: STORAGE, queryFn: ({ signal }) => getJsonAt<Storage>("/api/app/storage", null, signal), staleTime: 60000 });
const setPrefsData = (f: (p: Prefs) => Prefs) => queryClient.setQueryData<Prefs>(PREFS, (p) => (p ? f(p) : p));

/** Whether updates were looked for since the app started (here, from the menu or at start). */
let checkedOnce = false;
export const noteUpdateChecked = () => {
  checkedOnce = true;
};

export function AppSettings({ app, reloadApp, scan, openSetup, switchGame }: { app: AppInfo | null; reloadApp: () => void; scan: Scan | null; openSetup: () => void; switchGame: (hl: string | null, game: string) => Promise<void> }) {
  const { t } = useT("settings");
  const lang = useLang((s) => s.lang);
  const [nuke, setNuke] = useState(false);
  // backing up this game, and restoring a backup onto it (Backup.tsx)
  const [backup, setBackup] = useState<"backup" | "game" | "restore" | null>(null);
  const ownGame = app?.game && !app.game.dedicated ? app.game.id : null;
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  // (one game switch at a time, from here or the sidebar)
  const switching = useActivity().some(([k]) => k.startsWith("app:game:"));
  // the update installed and the app is restarting: the button stays busy until it does
  const [restarting, setRestarting] = useState(false);
  const [checked, setChecked] = useState<string>("");
  // diagnostics on a phone: shown to copy by hand (a copy after waiting for them isn't allowed there)
  const [diag, setDiag] = useState<string | null>(null);

  const prefsQ = usePrefs();
  const phoneQ = usePhone();
  const storageQ = useStorage();
  const prefs = prefsQ.data ?? null;
  const phone = phoneQ.data ?? null;
  const storage = storageQ.data ?? null;
  const setPhone = (p: PhoneInfo) => queryClient.setQueryData(PHONE, p);
  const loadStorage = () => queryClient.invalidateQueries({ queryKey: STORAGE });
  const [scale, setScale] = useState(savedScale);
  const cvd = useCvd();

  // Each part is its own view, picked in the side list (or the select on a narrow window). Opened
  // from a link elsewhere (the update dot, Jump to, "Settings › Overlay", a walkthrough): that view,
  // its panel lit up for a moment.
  const parts = settingsParts();
  const [view, setView] = useState(() => (parts.some((p) => p.id === lastView) ? lastView : parts[0].id));
  const focus = useNav((s) => s.focus);
  const [lit, setLit] = useState<string | null>(null);
  const viewRef = useRef<HTMLDivElement>(null);
  const show = (id: string) => {
    lastView = id;
    try {
      localStorage.setItem(VIEW_KEY, id);
    } catch {
      /* private window: it opens on the first part next time */
    }
    setView(id);
    useSettingsSeen.getState().see(id);
  };
  useEffect(() => {
    if (!focus || !parts.some((p) => p.id === focus)) return;
    useNav.getState().clearFocus();
    show(focus);
    setLit(focus);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focus]);
  useEffect(() => {
    if (!lit) return;
    const t = setTimeout(() => setLit(null), 2000);
    return () => clearTimeout(t);
  }, [lit]);
  const litClass = (k: string) => (lit === k ? "settings-lit" : undefined);

  type R = { ok?: boolean; error?: string; cancelled?: boolean };
  const post = <T extends R>(path: string, body: unknown = {}) => postJson<T>(path, body).catch((): T => ({ error: tr("settings:unreachable") }) as T);
  const setPref = (p: Partial<Prefs>) => run(`app:pref:${Object.keys(p).join(",")}`, async () => {
    const r = await post<Prefs & R>("/api/app/prefs", p);
    if (r.error) return toast(serverText(r), true);
    queryClient.setQueryData(PREFS, r);
  }, t("savingSetting"));
  const resetPhones = async () => {
    if (!(await ask(t("phone.signOutAsk"), { ok: t("phone.signOut"), danger: true }))) return;
    await run("app:phones:reset", async () => {
      const r = await post<PhoneInfo & R>("/api/app/phone/reset");
      if (r.error) return toast(serverText(r), true);
      setPhone(r);
      toast(t("phone.signedOut"));
    }, t("phone.signingOutAll"));
  };
  const clear = async (what: "downloads" | "pictures") => {
    const msg = what === "downloads" ? t("storage.deleteDownloads") : t("storage.deletePictures");
    if (!(await ask(msg, { ok: t("storage.delete"), danger: true }))) return;
    await run(`app:clear:${what}`, async () => {
      const r = await post("/api/app/storage/clear", { what });
      if (r.error) return toast(serverText(r), true);
      toast(t("storage.cleared"));
      loadStorage();
    }, what === "downloads" ? t("storage.clearingDownloads") : t("storage.clearingPictures"));
  };
  const copyDiagnostics = () => run("app:diagnostics", async () => {
    const r = await getJson<{ text: string }>("/api/app/diagnostics").catch(() => null);
    if (!r) return toast(t("help.collectFailed"), true);
    if (!ON_THIS_COMPUTER) return setDiag(r.text);
    if (await copyText(r.text)) toast(t("help.copied"));
    else setDiag(r.text);
  }, t("help.collectingLong"));
  const addFolder = () => run("app:folder:add", async () => {
    const picked = await post<{ dir?: string | null } & R>("/api/servers/pick-folder", { purpose: "game" });
    if (picked.error) return toast(serverText(picked), true);
    if (!picked.dir) return;
    const r = await post<Prefs & R>("/api/app/game-folder", { dir: picked.dir });
    if (r.error) return toast(serverText(r), true);
    setPrefsData((p) => ({ ...p, game_folders: r.game_folders }));
    // (the app with no game takes this one now: B3)
    reloadScan();
    reloadAppInfo();
    toast(t("game.added"));
  }, t("game.choosingFolder"));
  const serversDir = useServersDir();
  const pickServersDir = (reset = false) => run(reset ? "app:servers-dir:reset" : "app:servers-dir", async () => {
    let dir = "";
    if (!reset) {
      const picked = await post<{ dir?: string | null } & R>("/api/servers/pick-folder", { purpose: "servers" });
      if (picked.error) return toast(serverText(picked), true);
      if (!picked.dir) return;
      dir = picked.dir;
    }
    const r = await post<ServersDir & R>("/api/app/servers-folder", { dir });
    if (r.error) return toast(serverText(r), true);
    queryClient.setQueryData(SERVERS_DIR, r);
    toast(reset ? t("serversDir.backToUsual") : t("serversDir.picked"));
  }, reset ? t("serversDir.goingBack") : t("game.choosingFolder"));
  const dirBusy = busy("app:servers-dir") || busy("app:servers-dir:reset");
  const removeFolder = (dir: string) => run(`app:folder:remove:${dir}`, async () => {
    const r = await post<Prefs & R>("/api/app/game-folder/remove", { dir });
    if (r.error) return toast(serverText(r), true);
    setPrefsData((p) => ({ ...p, game_folders: r.game_folders }));
    reloadScan();
    reloadAppInfo();
    toast(t("game.forgotten"));
  }, t("game.forgettingFolder"));
  const openFolder = () => run("app:open-folder", async () => {
    const r = await post("/api/app/open-folder");
    if (r.error) toast(serverText(r), true);
  }, t("storage.openingFolder"));
  const setPhoneOn = (enabled: boolean) => run("app:phone", async () => {
    const r = await postJson<PhoneInfo>("/api/app/phone", { enabled }).catch(() => null);
    if (!r) return toast(t("phone.changeFailed"), true);
    setPhone(r);
    if (r.error) toast(serverText(r as unknown as Record<string, unknown>), true);
  }, enabled ? t("phone.turningOn") : t("phone.turningOff"));

  const check = () => run("app:update:check", async () => {
    const r = await postJson<{ available?: boolean; version?: string; error?: string }>("/api/app/update/check").catch((): { available?: boolean; error?: string } => ({ error: t("updates.checkFailed") }));
    if (r.error) return toast(serverText(r), true);
    noteUpdateChecked();
    setChecked(r.available ? "" : "latest");
    reloadApp();
  }, t("updates.checkingLong"));

  const install = () => run("app:update:install", async () => {
    // (unsaved work in a tool: Save / Don't save / Cancel first, QuitGuard.tsx)
    if (!(await askBeforeQuit("update"))) return;
    const r = await postJson<{ ok?: boolean; later?: boolean; error?: string }>("/api/app/update/install").catch((): { later?: boolean; error?: string } => ({ error: t("updates.notInstalled") }));
    // (edited while it downloaded, and Cancel at the question before the restart: it waits)
    if (r.later) return;
    if (r.error) toast(serverText(r), true);
    else {
      setRestarting(true);
      toast(t("updates.installed"));
    }
  }, app?.update?.version ? t("updates.installingNamed", { version: app.update.version }) : t("updates.installingUpdate"));
  const removeAll = async () => {
    const inst = scan?.installs.find((i) => app?.game && app.game.dir.startsWith(i.hl));
    if (!app?.game || !inst) return;
    const title = gameTitle(app.game.id);
    // each game is set up on its own, so removing is per game too
    const other = inst.games.find((g) => g.id !== app.game!.id && g.installed);
    const question = other ? t("setup.removeAskOther", { game: title, other: gameTitle(other.id) }) : t("setup.removeAsk", { game: title });
    if (!(await ask(question, { ok: t("setup.removeFrom", { game: title }), danger: true }))) return;
    const game = app.game.id;
    await run("app:uninstall", async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/setup/uninstall", { hl: inst.hl, games: [game] }).catch(() => ({ error: t("unreachable") }));
      if (r.error) return toast(serverText(r), true);
      toast(t("setup.removingFrom", { game: title }));
      // runs on even if you leave this page, so the spinner stays until it's done
      const j = await waitForSetupJob();
      if (!j) return toast(t("setup.lostTrack"), true);
      if (j.state === "error") toast(serverText(j) || t("setup.removeFailed"), true);
      else {
        // (the game's own files 1.1.0's nav pack wrote over: Steam's Verify puts them back. Said before the restart)
        const verify = [...serverListOf(j, VERIFY_NOTE), ...serverListOf(j, LEFT_IN_PLACE_NOTE)];
        if (verify.length) await ask(verify.join(" "), { info: true });
        // that was the last game with Loner-Strike: the intro shows again next time, like a first run
        if (!other) {
          try { localStorage.removeItem("ls.setupLater"); } catch { /* private window */ }
        }
        await postJson("/api/app/restart").catch(() => null); // the app going away can drop the reply
      }
    }, t("setup.removingFromBusy", { game: title }));
  };

  const updates = (
    <section id="settings-updates" className={litClass("updates")}>
      <SectionHead docs="updates" title={t("updates.title")} />
      <div className="panel settings-list">
        {/* (the version line isn't a setting: not in Jump to's index) */}
        <div className="row between setting-line" data-no-jump>
          <div>
            <b>Loner-Strike {app?.version}</b>
            {app?.update ? (
              <>
                <p>{t("updates.available", { version: app.update.version })}</p>
                {app.update.notes && (
                  <details className="update-notes">
                    <summary>{t("updates.whatsNew")}</summary>
                    <ReleaseNotes text={app.update.notes} />
                  </details>
                )}
              </>
            ) : (
              // only after a check here or from the menu that worked (the one at start says nothing when it fails)
              <p className="muted">{checked ? t("updates.latest") : checkedOnce || app?.update_checked ? t("updates.upToDateSince") : t("updates.notChecked")}</p>
            )}
          </div>
          {app?.update && !ON_THIS_COMPUTER ? (
            <p className="muted">{t("updates.installOnComputer")}</p>
          ) : app?.update ? (
            <BusyButton className="btn primary" busy={busy("app:update:install") || restarting} label={t("updates.install", { version: app.update.version })} busyLabel={restarting ? t("updates.restarting") : t("updates.installing")} onClick={install} />
          ) : (
            <BusyButton busy={busy("app:update:check")} label={t("updates.checkNow")} busyLabel={t("updates.checking")} onClick={check} />
          )}
        </div>
        <div className="row between setting-line toggle">
          <div>
            <b>{t("updates.auto")}</b>
            <p className="muted">{t("updates.autoNote")}</p>
          </div>
          <Switch on={!!prefs?.auto_update} label={t("updates.autoLabel")} disabled={!prefs || busy("app:pref:auto_update")} onChange={(v) => setPref({ auto_update: v })} />
        </div>
      </div>
    </section>
  );

  // (another part, from a link in this one: that view, lit up)
  const goPart = (part: string) => useNav.getState().go("settings", part);
  // A part new in 2.0 is badged "new" until it's been opened (U-097).
  const seen = useSettingsSeen((s) => s.seen);
  const isNew = (id: string) => !!parts.find((p) => p.id === id)?.fresh && !seen.includes(id);
  const groups = SETTINGS_GROUPS.map((g) => [g, parts.filter((p) => p.group === g)] as const).filter(([, l]) => l.length > 0);
  const on = (id: string) => view === id;
  return (
    <SideNav
      className="app-settings"
      viewClassName="stack"
      viewRef={viewRef}
      wide={false}
      label={t("jump.label")}
      current={view}
      onPick={show}
      groups={groups.map(([g, list]) => ({
        id: g,
        label: t(`jump.groups.${g}`),
        items: list.map((p) => ({
          id: p.id,
          label: p.label(),
          optionLabel: isNew(p.id) ? t("jump.withNew", { part: p.label() }) : undefined,
          badge: (
            <>
              {p.id === "updates" && app?.update && <span className="settings-nav-dot" role="img" aria-label={t("jump.updateWaiting")} />}
              {isNew(p.id) && <span className="chip-new">{t("jump.new")}</span>}
            </>
          ),
        })),
      }))}
    >
        {on("updates") && updates}

        {on("overlay") && (
          <section className={litClass("overlay")} id="settings-overlay">
            <OverlaySettingsSection onPhone={() => goPart("phone")} />
          </section>
        )}

        {on("phone") && (
          <section className={litClass("phone")} id="settings-phone">
            <SectionHead docs="phone" title={t("phone.title")} note={t("phone.note")} />
            {ON_THIS_COMPUTER ? (
              <div className="panel phone">
                <div className="row between setting-line toggle">
                  <div>
                    <b>{t("phone.access")}</b>
                    <p className="muted">{t("phone.accessNote")}</p>
                    <p className="muted" data-phone-own-network>{t("phone.ownNetwork")}</p>
                  </div>
                  <Switch on={!!phone?.enabled} label={t("phone.access")} disabled={!phone || busy("app:phone")} onChange={setPhoneOn} />
                </div>
                {phone?.enabled && phone.qr && (
                  <div className="qr-row">
                    <img className="qr" src={`data:image/svg+xml;charset=utf-8,${encodeURIComponent(phone.qr)}`} alt={t("phone.qrAlt")} />
                    <div>
                      <p>{t("phone.scan")}</p>
                      <p className="muted">{t("phone.orOpen")}</p>
                      <p className="address small">{phone.address}</p>
                      <p className="muted">{t("phone.firstVisit")}</p>
                      {/Win/.test(navigator.platform) && <p className="muted">{t("phone.windowsPrivate")}</p>}
                      {/Mac/.test(navigator.platform) && <p className="muted">{t("phone.macFirewall")}</p>}
                    </div>
                  </div>
                )}
                {phone?.error && <p className="err-text">{serverText(phone as unknown as Record<string, unknown>)}</p>}
                {phoneQ.isError && !phone && <LoadError text={t("phone.loadFailed")} onRetry={() => phoneQ.refetch()} />}
                <div className="row between setting-line">
                  <div>
                    <b>{t("phone.signOutAll")}</b>
                    <p className="muted">{t("phone.signOutAllNote")}</p>
                  </div>
                  <BusyButton className="btn danger" busy={busy("app:phones:reset")} label={t("phone.signOut")} busyLabel={t("phone.signingOut")} onClick={resetPhones} />
                </div>
              </div>
            ) : (
              <div className="panel phone">
                <p><b>{t("phone.connected")}</b></p>
                <p className="muted">{t("phone.connectedNote")}</p>
              </div>
            )}
          </section>
        )}

        {ON_THIS_COMPUTER && on("agents") && <Suspense fallback={null}><AgentSettings lit={lit === "agents"} /></Suspense>}

        {/* Accessibility: text size (this device) and color vision (the app's preference) */}
        {on("accessibility") && (
          <section id="settings-accessibility" className={litClass("accessibility")}>
            <SectionHead title={t("access.title")} />
            <div className="panel settings-list">
              <div className="row between setting-line">
                <div>
                  <b>{t("app.textSize")}</b>
                  <p className="muted">{ON_THIS_COMPUTER ? t("app.thisComputer") : t("app.thisPhone")}</p>
                </div>
                <div className="seg" role="group" aria-label={t("app.textSize")}>
                  {SCALES.map(([label, v], i) => (
                    <button key={label} aria-pressed={scale === v} onClick={() => { applyScale(v); setScale(v); }}>{SCALE_KEYS[i] ? t(`common:scale.${SCALE_KEYS[i]}`) : label}</button>
                  ))}
                </div>
              </div>
              <ColorVision mode={cvd} saving={busy("app:pref:color_vision")} onPick={(m) => {
                const was = cvd;
                applyCvd(m);
                void run("app:pref:color_vision", async () => {
                  const r = await post<Prefs & R>("/api/app/prefs", { color_vision: m });
                  if (r.error) {
                    applyCvd(was);
                    return toast(serverText(r), true);
                  }
                  queryClient.setQueryData(PREFS, r);
                }, t("access.saving"));
              }} />
            </div>
          </section>
        )}

        {on("app") && (
          <section id="settings-app" className={litClass("app")}>
            <SectionHead title={t("app.title")} />
            <div className="panel settings-list">
              {prefsQ.isError && !prefs && <LoadError text={t("app.loadFailed")} onRetry={() => prefsQ.refetch()} />}
              <div className="row between setting-line">
                <div>
                  <b>{t("app.language")}</b> <DocsLink to="language" what={t("app.language")} />
                  <p className="muted">{ON_THIS_COMPUTER ? t("app.thisComputer") : t("app.thisPhone")}</p>
                  {!isPseudo(lang) && !gameDraws(LANGUAGES[lang]) && <p className="muted">{t("app.gameStaysEnglish")}</p>}
                </div>
                <LanguagePicker />
              </div>
              {ON_THIS_COMPUTER && <DeckSetting />}
            </div>
          </section>
        )}

        {on("notifications") && (
          <section className={litClass("notifications")} id="settings-notifications">
            <SectionHead docs="notifications" title={t("notifications.title")} note={t("notifications.note")} />
            <div className="panel settings-list">
              <div className="row between setting-line toggle">
                <div>
                  <b>{t("notifications.joins")}</b>
                  <p className="muted">{t("notifications.joinsNote")}</p>
                </div>
                <Switch on={!!prefs?.notify_joins} label={t("notifications.joinsLabel")} disabled={!prefs || busy("app:pref:notify_joins")} onChange={(v) => setPref({ notify_joins: v })} />
              </div>
            </div>
            {/* Career's (2.0): its own part, so Settings' sections can show it alone */}
            <CareerNotifySettings />
          </section>
        )}

        {/* 2.0: what bots remember about you (on by default, public servers too): the switch, and the page */}
        {on("privacy") && <PrivacySection className={litClass("privacy")} />}

        {on("game") && (
          <>
            <section className={litClass("game")} id="settings-game">
              <SectionHead title={t("game.title")} />
              {/* (this part is the game's folder: the game's own settings live elsewhere, said here; ux-a P2) */}
              <div className="panel settings-elsewhere" data-settings-elsewhere>
                <b>{t("game.elsewhere.title")}</b>
                <ul>
                  {ON_THIS_COMPUTER && <li><Trans t={t} k="game.elsewhere.playercfg" components={{ link: <button type="button" className="link inline" onClick={() => void openPage("tools:playercfg", ask)} /> }} /></li>}
                  <li><Trans t={t} k="game.elsewhere.play" components={{ bots: <button type="button" className="link inline" onClick={() => void openPage("bots", ask)} />, rules: <button type="button" className="link inline" onClick={() => void openPage("match", ask)} />, fun: <button type="button" className="link inline" onClick={() => void openPage("fun", ask)} /> }} /></li>
                  <li>{t("game.elsewhere.server")}</li>
                </ul>
                <p className="muted small-note">{t("game.elsewhere.jump", { key: jumpKey() })}</p>
              </div>
              <div className="panel">
                {app?.game ? (
                  <>
                    <p className="big">{gameTitle(app.game.id)}</p>
                    <p className="muted mono">{app.game.dir}</p>
                  </>
                ) : (
                  <p>{t("game.notFound")}</p>
                )}
                {scan && ON_THIS_COMPUTER && (
                  <div className="row" style={{ marginTop: 12 }}>
                    {scan.installs.flatMap((i) =>
                      i.games
                        .filter((g) => !(app?.game && app.game.id === g.id && app.game.dir.startsWith(i.hl)))
                        .map((g) => (
                          <BusyButton
                            key={i.hl + g.id}
                            busy={busy(`app:game:${i.hl}:${g.id}`)}
                            disabled={switching}
                            label={g.installed ? t("game.switchTo", { game: gameTitle(g.id) }) : t("game.switchToNotSetUp", { game: gameTitle(g.id) })}
                            busyLabel={t("game.switching")}
                            onClick={() => switchGame(i.hl, g.id)}
                          />
                        )),
                    )}
                  </div>
                )}
                {!ON_THIS_COMPUTER && <p className="muted small-note">{t("game.switchOnComputer")}</p>}
                {!!prefs?.game_folders.length && <p className="muted small-note folders-label">{t("game.folders")}</p>}
                {!!prefs?.game_folders.length && (
                  <ul className="folders">
                    {prefs.game_folders.map((d) => (
                      <li key={d}>
                        <span className="mono small">{d}</span>
                        {ON_THIS_COMPUTER && <BusyButton className="btn small" busy={busy(`app:folder:remove:${d}`)} label={t("game.forget")} busyLabel={t("game.forgetting")} onClick={() => removeFolder(d)} />}
                      </li>
                    ))}
                  </ul>
                )}
                {ON_THIS_COMPUTER && (
                  <p className="muted small-note">
                    <Trans t={t} k="game.notFoundAsk" components={{ pick: <BusyButton className="link inline" busy={busy("app:folder:add")} label={t("game.pickFolder")} busyLabel={t("game.choosing")} onClick={addFolder} /> }} />
                    <Info text={t("game.pickInfo")} />
                  </p>
                )}
              </div>
            </section>

            {/* 2.0: maps with no overview get one made in the background (tools/autoradar.rs) */}
            <section id="settings-maps">
              <SectionHead title={t("game.mapsTitle")} />
              <div className="panel settings-list">
                <div className="row between setting-line toggle">
                  <div>
                    <b>{t("game.autoRadar")}</b>
                    <p className="muted">{t("game.autoRadarNote")}</p>
                    {ON_THIS_COMPUTER && <AutoRadarNow />}
                  </div>
                  <Switch on={prefs ? prefs.auto_radar !== false : true} label={t("game.autoRadar")} disabled={!prefs || busy("app:pref:auto_radar")} onChange={(v) => setPref({ auto_radar: v })} />
                </div>
              </div>
            </section>

            {ON_THIS_COMPUTER && serversDir.data && (
              <section>
                <SectionHead title={t("serversDir.title")} note={t("serversDir.note")} />
                <div className="panel stack-tight">
                  <p className="mono small">{serversDir.data.dir || serversDir.data.default || t("serversDir.unknown")}</p>
                  <div className="row">
                    <BusyButton className="btn" busy={busy("app:servers-dir")} disabled={dirBusy} label={t("serversDir.change")} busyLabel={t("game.choosing")} onClick={() => pickServersDir()} />
                    {serversDir.data.dir && <BusyButton className="btn" busy={busy("app:servers-dir:reset")} disabled={dirBusy} label={t("serversDir.usual")} busyLabel={t("serversDir.saving")} onClick={() => pickServersDir(true)} />}
                    <Info text={serversDir.data.mac ? t("serversDir.infoMac") : t("serversDir.info")} />
                  </div>
                </div>
              </section>
            )}
          </>
        )}

        {on("setup") && (
          <section className={litClass("setup")} id="settings-setup">
            <SectionHead docs="what-setup-installs" title={t("setup.title")} note={t("setup.note")} />
            <div className="panel row between">
              <p className="muted">{t("setup.backedUp")}</p>
              {ON_THIS_COMPUTER ? (
                <div className="row">
                  <button className="btn primary" onClick={openSetup}>{t("setup.runFull")}</button>
                  <Info text={t("setup.runFullInfo")} />
                  {/* for working on the intro (music, sounds): only in a development build */}
                  {import.meta.env.DEV && <button className="btn" onClick={() => useNav.getState().setSetupOpen(true, true)}>{t("setup.watchIntro")}</button>}
                  {app?.game && scan && (
                    <BusyButton className="btn danger" busy={busy("app:uninstall")} label={t("setup.removeFrom", { game: gameTitle(app.game.id) })} busyLabel={t("setup.removing")} onClick={removeAll} />
                  )}
                  {scan && <button className="btn danger" onClick={() => setNuke(true)}>{t("setup.removeEverything")}</button>}
                </div>
              ) : (
                <p className="muted">{ON_COMPUTER_ONLY}</p>
              )}
            </div>
          </section>
        )}

        {ON_THIS_COMPUTER && on("downloads") && (
          <section className={litClass("downloads")} id="settings-downloads">
              <DownloadsSection
                kept={
                  <div className="row between setting-line">
                    <div>
                      <b>{tr("downloads:page.kept")}</b> <Size n={storage?.downloads} />
                      <p className="muted">{tr("downloads:page.keptNote")}</p>
                    </div>
                    {ON_THIS_COMPUTER && <BusyButton busy={busy("app:clear:downloads")} disabled={!storage?.downloads} label={t("storage.clear")} busyLabel={t("storage.clearing")} onClick={() => clear("downloads")} />}
                  </div>
                }
              />
          </section>
        )}

        {on("backup") && (
          <>
            <section id="settings-backup" className={litClass("backup")}>
              <SectionHead docs="backups" title={t("backup.title")} note={t("backup.note")} />
              {ON_THIS_COMPUTER ? (
                <div className="panel settings-list">
                  <div className="row between setting-line">
                    <div>
                      <b>{t("backup.toFile")}</b>
                      <p className="muted">{ownGame ? t("backup.passwords") : t("noGameToBackUp")}</p>
                    </div>
                    <div className="row nowrap">
                      <button className="btn primary" onClick={() => setBackup("backup")}>{t("backup.everything")}</button>
                      <button className="btn" disabled={!ownGame} onClick={() => setBackup("game")}>{t("backup.justGame")}</button>
                    </div>
                  </div>
                  <div className="row between setting-line">
                    <div>
                      <b>{t("backup.restore")}</b>
                      <p className="muted">{t("backup.restoreNote")}</p>
                    </div>
                    <button className="btn" onClick={() => setBackup("restore")}>{t("backup.restore")}</button>
                  </div>
                  <DailyBackups on={prefs?.auto_backups !== false} busy={busy("app:pref:auto_backups")} disabled={!prefs} onChange={(v) => setPref({ auto_backups: v })} />
                </div>
              ) : (
                <p className="muted">{ON_COMPUTER_ONLY}</p>
              )}
              {backup === "backup" && <BackupSheet onClose={() => setBackup(null)} />}
              {backup === "game" && ownGame && <BackupSheet only={[`local:${ownGame}`]} onClose={() => setBackup(null)} />}
              {backup === "restore" && <RestoreAll onClose={() => setBackup(null)} onChanged={reloadApp} />}
            </section>

            {ON_THIS_COMPUTER && <Suspense fallback={null}><BackupsDefaults /></Suspense>}
          </>
        )}

        {on("storage") && (
          <section id="settings-storage" className={litClass("storage")}>
            <SectionHead docs="where-files" title={t("storage.title")} />
            <div className="panel settings-list">
              {storageQ.isError && !storage && <LoadError text={t("storage.loadFailed")} onRetry={() => storageQ.refetch()} />}
              <div className="row between setting-line">
                <div>
                  <b>{t("storage.pictures")}</b> <Size n={storage?.pictures} />
                  <p className="muted">{t("storage.picturesNote")}</p>
                </div>
                {ON_THIS_COMPUTER && <BusyButton busy={busy("app:clear:pictures")} disabled={!storage?.pictures} label={t("storage.clear")} busyLabel={t("storage.clearing")} onClick={() => clear("pictures")} />}
              </div>
              {ON_THIS_COMPUTER && (
                <div className="row between setting-line">
                  <div>
                    <b>{t("storage.folder")}</b>
                    {storage ? <p className="muted mono small">{storage.folder}</p> : <span className="size-skeleton wide" aria-hidden="true" />}
                  </div>
                  <BusyButton busy={busy("app:open-folder")} label={navigator.platform.startsWith("Mac") ? t("storage.showFinder") : navigator.platform.startsWith("Win") ? t("storage.showExplorer") : t("storage.showFolder")} busyLabel={t("storage.opening")} onClick={openFolder} />
                </div>
              )}
            </div>
          </section>
        )}

        {on("help") && (
          <section id="settings-help" className={litClass("help")}>
            <SectionHead title={t("help.title")} />
            {/* one list, like Storage's: diagnostics, then troubleshooting by symptom (where to fix it,
                and the docs on it) */}
            <div className="panel settings-list">
              <div className="row between setting-line">
                <div>
                  <b>{t("help.diagnostics")}</b>
                  <p className="muted">{t("help.diagnosticsNote")}</p>
                </div>
                <div className="row">
                  <BusyButton busy={busy("app:diagnostics")} label={t("help.copy")} busyLabel={t("help.collecting")} onClick={copyDiagnostics} />
                  <a className="btn" href="https://lonerstrike.com/docs#something-wrong" target="_blank" rel="noreferrer">{t("help.docs")}</a>
                  <a className="btn" href="https://github.com/jamesontucker/Loner-Strike/issues" target="_blank" rel="noreferrer">{t("help.report")}</a>
                </div>
              </div>
              {TROUBLE.map(([what, section, focus, doc]) => (
                <div key={doc} className="row between setting-line">
                  <b>{t(`trouble.${what}`)}</b>
                  <div className="row">
                    <button className="btn" onClick={() => useNav.getState().go(section, focus)}>{t(`trouble.${what}Fix`)}</button>
                    <a className="btn" href={`https://lonerstrike.com/docs#${doc}`} target="_blank" rel="noreferrer">{t("help.docs")}</a>
                  </div>
                </div>
              ))}
            </div>
          </section>
        )}


        {nuke && scan && <RemoveEverything scan={scan} onClose={() => setNuke(false)} />}

        {diag !== null && (
          <Sheet label={t("help.diagTitle")} onClose={() => setDiag(null)}>
            <div className="sheet-body">
              <h2>{t("help.diagTitle")}</h2>
              <p className="muted">{t("help.diagNote")}</p>
              <textarea className="invite code" readOnly value={diag} aria-label={t("help.diagTitle")} />
              <div className="row">
                <button className="btn primary" onClick={async () => {
                  const ok = await copyText(diag);
                  toast(ok ? t("help.copied") : t("help.copyFailed"), !ok);
                }}>{t("help.copy")}</button>
                <button className="btn" onClick={() => setDiag(null)}>{t("help.close")}</button>
              </div>
            </div>
          </Sheet>
        )}

        {on("about") && (
          <section id="settings-about" className={litClass("about")}>
            <SectionHead title={t("about.title")} />
            <p className="muted">
              <Trans
                t={t}
                k="about.text"
                components={{
                  site: <a href="https://lonerstrike.com" target="_blank" rel="noreferrer" />,
                  discord: <a href="https://discord.gg/K9eBHVVwZE" target="_blank" rel="noreferrer" />,
                  github: <a href="https://github.com/jamesontucker/Loner-Strike" target="_blank" rel="noreferrer" />,
                  maker: <a href="https://nanoshrine.com" target="_blank" rel="noreferrer" />,
                  terms: <a href="https://lonerstrike.com/terms" target="_blank" rel="noreferrer" />,
                  privacy: <a href="https://lonerstrike.com/privacy" target="_blank" rel="noreferrer" />,
                }}
              />
            </p>
          </section>
        )}
    </SideNav>
  );
}

/** A size, or a grey bar while it loads. */
function Size({ n }: { n?: number }) {
  return n === undefined ? <span className="size-skeleton" aria-label={tr("common:loading")} /> : <span className="muted">{mb(n)}</span>;
}

/** Remove everything: Loner-Strike out of every game, the servers on this computer deleted,
 *  and the app's own data gone, then the app quits. Servers on other machines keep running. */
function RemoveEverything({ scan, onClose }: { scan: Scan; onClose: () => void }) {
  const { t } = useT("settings");
  const toast = useToast();
  const { run, busy } = useActions();
  const serversQ = useServers();
  const [sure, setSure] = useState(false);
  const [step, setStep] = useState("");
  // what couldn't be deleted: listed to delete by hand, and the app stays open until Quit
  const [left, setLeft] = useState<string[] | null>(null);
  // everything of Loner-Strike's is gone, and what may be the player's was left in place (named)
  const [keptNote, setKeptNote] = useState<string | null>(null);
  const games = scan.installs.flatMap((i) => i.games.filter((g) => g.installed).map((g) => ({ hl: i.hl, id: g.id })));
  const servers = serversQ.data?.servers ?? [];
  // (servers friends share with you are theirs: nothing of them is here)
  const here = servers.filter((s) => !s.host && !s.shared);
  const away = servers.filter((s) => s.host && !s.shared);
  const list = (names: string[]) => names.join(", ");
  const working = busy("app:remove-everything");

  const go = () => run("app:remove-everything", async () => {
    const verify: string[] = [];
    // each game the normal way first: original files back, Loner-Strike's out
    for (const g of games) {
      setStep(t("nuke.removingFrom", { game: gameTitle(g.id) }));
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/setup/uninstall", { hl: g.hl, games: [g.id] }).catch(() => ({ error: t("unreachable") }));
      if (r.error) {
        setStep("");
        return toast(serverText(r), true);
      }
      const j = await waitForSetupJob();
      if (!j || j.state === "error") setStep("");
      if (!j || j.state === "error") return toast(serverText(j) || t("nuke.removeFailed", { game: gameTitle(g.id) }), true);
      verify.push(...serverListOf(j, VERIFY_NOTE), ...serverListOf(j, LEFT_IN_PLACE_NOTE));
    }
    setStep(t("nuke.deleting"));
    type Done = { ok?: boolean; error?: string; failed?: string[]; left_in_place?: string | null };
    const r: Done = await postJson<Done>("/api/app/remove-everything").catch((): Done => ({ error: t("unreachable") }));
    if (r.error) {
      setStep("");
      return toast(serverText(r), true);
    }
    try { localStorage.clear(); sessionStorage.clear(); } catch { /* private window */ }
    const failed = r.failed ?? [];
    // (what may be the player's stays in the game, named: the app waits for Quit so it can be read)
    const kept = r.left_in_place ? serverText(r, "left_in_place") : "";
    if (failed.length) {
      setStep(kept);
      setLeft(failed);
    } else if (kept) {
      setStep("");
      setKeptNote([...new Set([t("nuke.doneKept"), ...verify, kept])].join(" "));
    } else setStep([t("nuke.done"), ...verify].join(" "));
  }, t("nuke.removing"));
  const quit = () => run("app:quit", async () => {
    await postJson("/api/app/remove-everything/quit").catch(() => null); // the app going away can drop the reply
  }, t("nuke.quitting"));
  const mac = navigator.platform.startsWith("Mac");

  return (
    <Sheet label={t("nuke.title")} onClose={() => !working && !left && onClose()}>
      <div className="sheet-body">
        <h2>{t("nuke.title")}</h2>
        {keptNote && !left ? (
          <>
            <p role="status" data-testid="nuke-kept">{keptNote}</p>
            <p className="muted">{mac ? t("nuke.thenTrash") : navigator.platform.startsWith("Win") ? t("nuke.thenWindows") : t("nuke.thenLinux")}</p>
            <div className="row">
              <BusyButton className="btn primary" busy={busy("app:quit")} label={t("nuke.quit")} busyLabel={t("nuke.quitting")} onClick={quit} />
            </div>
          </>
        ) : left ? (
          <>
              {step && <p className="muted">{step}</p>}
              <p>{t("nuke.left")}</p>
              <ul className="plain-list mono small">
                {left.map((f) => <li key={f}>{f}</li>)}
              </ul>
              <p className="muted">{mac ? t("nuke.thenTrash") : navigator.platform.startsWith("Win") ? t("nuke.thenWindows") : t("nuke.thenLinux")}</p>
              <div className="row">
                <BusyButton className="btn primary" busy={busy("app:quit")} label={t("nuke.quit")} busyLabel={t("nuke.quitting")} onClick={quit} />
              </div>
          </>
        ) : (
          <>
              <p>{t("nuke.intro")}</p>
              <ul className="plain-list">
                {games.length > 0 && <li>{t("nuke.games", { games: list(games.map((g) => gameTitle(g.id))) })}</li>}
                {here.length > 0 && <li>{t("nuke.servers", { servers: list(here.map((s) => s.name)) })}</li>}
                <li>{t("nuke.data")}</li>
              </ul>
              <p className="muted">{mac ? t("nuke.afterMac") : navigator.platform.startsWith("Win") ? t("nuke.afterWindows") : t("nuke.thenLinux")}</p>
              {away.length > 0 && (
                <p className="muted">{t("nuke.away", { servers: list(away.map((s) => s.name)) })}</p>
              )}
              <label className="check-row">
                <input type="checkbox" checked={sure} disabled={working} onChange={(e) => setSure(e.target.checked)} />
                <span>{t("nuke.sure")}</span>
              </label>
              {step && <p className="muted" role="status">{step}</p>}
              <div className="row">
                <BusyButton className="btn danger" busy={working} disabled={!sure} label={t("nuke.title")} busyLabel={t("setup.removing")} onClick={go} />
                <button className="btn" disabled={working} onClick={onClose}>{t("nuke.cancel")}</button>
              </div>
          </>
        )}
      </div>
    </Sheet>
  );
}

/** Restore, opened from Settings: anything in the file, to wherever fits (a game's backup
 *  into the game, a server's as a new server), and the app preferences. */
function RestoreAll({ onClose, onChanged }: { onClose: () => void; onChanged: () => void }) {
  const servers = useServers().data?.servers ?? [];
  return <RestoreSheet servers={servers} onClose={onClose} onChanged={onChanged} />;
}

type AutoBackups = { on: boolean; dir: string; servers: { id: string; name: string; newest: { at: number; bytes: number } | null; count: number }[] };

/** Daily backups of servers on Linux machines: on or off, where they go, and each one's newest. */
function DailyBackups({ on, busy, disabled, onChange }: { on: boolean; busy: boolean; disabled: boolean; onChange: (v: boolean) => void }) {
  const { t } = useT("settings");
  const [info, setInfo] = useState<AutoBackups | null>(null);
  useEffect(() => {
    getJson<AutoBackups>("/api/backup/auto").then(setInfo).catch(() => setInfo(null));
  }, [on]);
  const ago = (secs: number) => {
    const h = Math.max(0, Math.round((Date.now() / 1000 - secs) / 3600));
    return h < 1 ? t("backup.lessThanHour") : h < 48 ? t("backup.hoursAgo", { count: h }) : t("backup.daysAgo", { count: Math.round(h / 24) });
  };
  return (
    <div className="setting-line daily-backups">
      <div className="row between toggle">
        <div>
          <b>{t("backup.daily")}</b>
          <p className="muted">{t("backup.dailyNote")}</p>
        </div>
        <Switch on={on} label={t("backup.daily")} disabled={disabled || busy} onChange={onChange} />
      </div>
      {info && info.servers.length > 0 && (
        <ul className="plain-list muted small-note">
          {info.servers.map((s) => (
            <li key={s.id}>{s.name}: {s.newest ? t("backup.lastBackedUp", { ago: ago(s.newest.at), count: s.count }) : on ? t("backup.firstWithinHour") : t("backup.noDaily")}</li>
          ))}
        </ul>
      )}
      {info && info.servers.length === 0 && <p className="muted small-note">{t("backup.noServers")}</p>}
      {info && <p className="muted small-note"><Trans t={t} k="backup.where" vars={{ dir: info.dir }} components={{ code: <code className="mono" /> }} /></p>}
    </div>
  );
}

/** Privacy: what bots remember about you (botmemory.rs): the switch for your game, and the page with
 *  every bot's memories and the clears */
function PrivacySection({ className }: { className?: string }) {
  const q = useBotMemory();
  const v = q.data;
  return (
    <section className={className} id="settings-privacy">
      <SectionHead docs="bots-remember" title={tr("botmemory:privacy.title")} />
      <div className="panel settings-list">
        <div className="row between setting-line">
          <div>
            <b>{tr("botmemory:privacy.memory")}</b>
            <p className="muted">{tr("botmemory:privacy.memoryNote")}</p>
          </div>
          <button type="button" className="btn" onClick={() => void openPage(MEMORY_PAGE.key, null)}>{tr("botmemory:privacy.open")}</button>
        </div>
        {v && v.ok !== false && <MemorySwitch on={v.on} game={v.game} />}
      </div>
    </section>
  );
}

/** Settings › Accessibility › Color vision: the four modes, each with who it's for, and a
 *  preview of what changes (won and lost, careful, the teams) in the mode picked. */
function ColorVision({ mode, saving, onPick }: { mode: Cvd; saving: boolean; onPick: (m: Cvd) => void }) {
  const { t } = useT("settings");
  const name: Record<Cvd, [string, string]> = {
    normal: [t("access.cvOff"), t("access.cvOffNote")],
    deuteranopia: [t("access.cvDeut"), t("access.cvDeutNote")],
    protanopia: [t("access.cvProt"), t("access.cvProtNote")],
    tritanopia: [t("access.cvTrit"), t("access.cvTritNote")],
  };
  return (
    <div className="setting-line color-vision">
      <div className="row between">
        <div>
          <b id="cv-label">{t("access.colorVision")}</b>
          <p className="muted">{t("access.colorVisionNote")}</p>
        </div>
        {saving && <span className="muted small-note row" role="status"><span className="spinner" aria-hidden="true" /> {t("access.saving")}</span>}
      </div>
      <div className="cv-choices" role="radiogroup" aria-labelledby="cv-label">
        {CVD_MODES.map((m) => (
          <button key={m} type="button" role="radio" aria-checked={mode === m} className={`btn cv-choice${mode === m ? " on" : ""}`} disabled={saving} onClick={() => mode !== m && onPick(m)}>
            <b>{name[m][0]}</b>
            <small>{name[m][1]}</small>
          </button>
        ))}
      </div>
      <div className="cv-preview" aria-label={t("access.preview")}>
        <span className="muted">{t("access.preview")}</span>
        <span className="cv-sample"><i className="cv-r won">1</i><i className="cv-r lost">2</i> {t("access.wonLost")}</span>
        <span className="cv-sample"><span className="side-dot on" aria-hidden="true" /> {t("access.running")}</span>
        <span className="cv-sample"><span className="side-dot warn" aria-hidden="true" /> {t("access.trouble")}</span>
        <span className="cv-sample" style={{ color: "var(--ok)" }}>{t("access.good")}</span>
        <span className="cv-sample" style={{ color: "var(--weak)" }}>{t("access.bad")}</span>
        <span className="cv-sample" style={{ color: "var(--t)" }}>{t("access.terrorists")}</span>
        <span className="cv-sample" style={{ color: "var(--ct)" }}>{t("access.cts")}</span>
      </div>
    </div>
  );
}
