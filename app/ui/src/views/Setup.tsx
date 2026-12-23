import { useEffect, useMemo, useRef, useState } from "react";
import { AiSpecs } from "./AiSpecs";
import { useQuery } from "@tanstack/react-query";
import { getJsonAt, postJson, useActions } from "../api";
import { BOT_NOTE, BOT_RATING, BOT_RATING_INFO, gameShort, gameTitle } from "../games";
import { Icon } from "../icons";
import { queryClient, useSetupJob, waitForSetupJob } from "../queries";
import { useNav } from "../store";
import { BusyButton, Info, Sheet, SteamProgress, useToast } from "../ui";
import { FitTag, machineParts, useFeatures, type Features } from "./Downloads";
import { size as fmtSize } from "./SmarterChat";
import logo from "../assets/logo.svg";
import { openRadio, pinRadio, RadioButton, useRadioOn, useRadioOpen } from "./Radio";
import { placeText, serverList, serverText, tr, Trans, useT } from "../i18n";
import { LanguagePicker } from "../i18n/LanguagePicker";
import { catalogDesc, catalogName } from "../gameText";

const trSetup = (k: string, v?: Record<string, string | number>) => tr(`setup:${k}`, v);

// ---- what the setup API returns -------------------------------------------------
export type SetupGame = { id: "cstrike" | "czero"; name: string; installed: boolean; components: string[]; foreign: boolean; unbuilt?: string[] };
export type SetupInstall = { hl: string; kind: string; bottle: string | null; games: SetupGame[]; steam?: boolean; build?: number | null };
export type CatalogItem = {
  id: string;
  name: string;
  kind: "mode" | "addon";
  description?: string;
  games?: string[];
  bots?: "great" | "ok" | "weak" | "none";
};
export type Scan = { installs: SetupInstall[]; catalog: CatalogItem[]; native_mac: boolean };
/** Bytes moving in a step (an upload to a server's machine), when the app reports them.
 *  `rate` is bytes a second, `left` seconds to go; both optional. */
export type Transfer = { sent: number; total: number; rate?: number; left?: number };
export type Step = { id: string; label: string; state: "pending" | "running" | "done" | "error"; detail?: string; game?: string; transfer?: Transfer; upload?: Transfer };
export type Job = { id?: string; state: "idle" | "running" | "done" | "error"; kind?: string; server?: string; steps: Step[]; progress: number; error?: string; failed_compiles?: string[]; notes?: string[]; other_brain?: string[]; to_build?: ToBuild[] };
/** A Game Mode Studio mode a restore brought back that has to be built again (creations.rs). */
export type ToBuild = { id: string; name: string; how: "build" | "studio" | "community" };

const ratingOf = (c: CatalogItem) => {
  if (c.kind !== "mode") return null;
  const mode = c.id.replace(/^mode-/, "");
  return BOT_RATING[mode] ?? "great";
};

export const anySetUp = (scan: Scan | null) => !!scan?.installs.some((i) => i.games.some((g) => g.installed));

type Stage = "welcome" | "games" | "content" | "install" | "done";

/** The AI features picked in the chooser (features.rs GetReq). */
type Picks = { ai: string | null; speech: string | null; voices: boolean; live: boolean };
/** What the chooser's "Recommended for this computer" picks: each feature in the size for this computer. */
export function recommendedPicks(f: Features): Picks {
  const tiers = f.ai.choice?.tiers ?? [];
  return {
    ai: f.ai.supported && tiers.length ? (tiers.find((t) => t.recommended) ?? tiers[0]).tier : null,
    speech: f.speech.supported ? (f.speech.choice.sizes.find((x) => x.recommended) ?? f.speech.choice.sizes[0])?.size ?? null : null,
    voices: true,
    live: f.voices.built && f.voices.live.fit === "rec",
  };
}
const JUST_PLAY: Picks = { ai: null, speech: null, voices: true, live: false };
const GIB = 1073741824;
/** About how big every game mode and add-on is together (MB) */
const MODES_MB = 85;

/** The games an install has, CS 1.6 first */
const gamesOf = (i?: SetupInstall): string[] => (["cstrike", "czero"] as const).filter((id) => i?.games.some((g) => g.id === id));

const IS_MAC = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);

/** onClose: back to the app without setting up; onDone: setup finished. */
/** First-run setup, or (fromSettings) setup run again from Settings: then it starts at
 *  the game choice and its way out is Cancel. */
export function Setup({ scan, fromSettings, onClose, onDone, onRescan }: { scan: Scan; fromSettings?: boolean; onClose: () => void; onDone: () => void; onRescan: () => void }) {
  const { t } = useT("setup");
  const toast = useToast();
  // opened with Watch the intro: the way out closes it, it isn't "later"
  const intro = useNav((n) => n.setupIntro);
  // from Settings, each step before the install can be left
  const cancel = fromSettings ? onClose : undefined;
  // a setup already running (started before a reload, or from Mods): straight to its progress
  const jobQ = useSetupJob();
  const [stage, setStage] = useState<Stage>(() => (jobQ.data?.state === "running" ? "install" : fromSettings ? "games" : "welcome"));
  // the game step only when there's a choice of Steam installs; otherwise the chooser says what it found
  const skipGames = !fromSettings && scan.installs.length === 1;
  useEffect(() => {
    if (jobQ.data?.state === "running" && stage !== "install") setStage("install");
    // only the first answer counts: later ones are this setup's own job
  }, [jobQ.isFetched]);
  // the radio stays open while setup's buttons are clicked
  useEffect(() => {
    pinRadio(true);
    return () => pinRadio(false);
  }, []);
  // while it installs: a pointer to the radio, unless it's open, already playing, or waved off
  const radioOpen = useRadioOpen();
  const radioOn = useRadioOn();
  const [radioTip, setRadioTip] = useState(true);
  const showTip = stage === "install" && radioTip && !radioOpen && !radioOn;
  const [installIdx, setInstallIdx] = useState(0);
  const install = scan.installs[installIdx];
  // every game this Steam has, CS 1.6 first
  const [games, setGames] = useState<string[]>(() => gamesOf(install));
  // the install can come after setup opened: "No game found", then Choose the game folder or Look
  // again (the same setup, now with a scan that has it). The pick made with none is empty, so it's
  // made again from what was found, as at the start: every game there (r62 Windows bench: "Found"
  // with no name, and Install said "Pick a game to set up."). A pick that's still all there stays.
  const installGames = gamesOf(install).join(",");
  useEffect(() => {
    setGames((cur) => {
      const there = gamesOf(install);
      const kept = cur.filter((g) => there.includes(g));
      return kept.length === cur.length && kept.length ? cur : kept.length ? kept : there;
    });
  }, [install?.hl, installGames]);
  const [preset, setPreset] = useState<"all" | "basics" | "pick">("all");
  const usable = useMemo(() => scan.catalog.filter((c) => !c.games || c.games.some((g) => games.includes(g))), [scan.catalog, games]);
  // "Let me pick" starts empty: "Everything" is there for all of it
  const [picked, setPicked] = useState<Set<string>>(() => new Set());
  const job = stage === "install" || stage === "done" ? jobQ.data ?? null : null;
  // the app stopped answering while setup ran: say so instead of a bar that never moves
  const [lost, setLost] = useState(false);
  // setup can't change the game's files while it runs: checked on the review step
  const runningQ = useQuery({
    queryKey: ["setupGameOpen"],
    queryFn: ({ signal }) => getJsonAt<{ running: boolean }>("/api/setup/running", null, signal),
    enabled: stage === "content",
    refetchInterval: 2000,
  });
  const gameOpen = stage === "content" && !!runningQ.data?.running;

  const chosen = preset === "all" ? usable : preset === "basics" ? [] : usable.filter((c) => picked.has(c.id));
  // the chooser: how much ("Just play", "Recommended for this computer", or picked one by one), the
  // mode picker's sheet, and the AI features (sizes and how well each runs here, from features.rs)
  const [how, setHow] = useState<"play" | "rec" | "pick">("rec");
  const [modesOpen, setModesOpen] = useState(false);
  // (the modes picked when the sheet opened: Done makes it "Pick" only when they changed, U-098)
  const modesAtOpen = useRef("");
  const chosenKey = () => chosen.map((c) => c.id).sort().join(",");
  const openModes = () => {
    modesAtOpen.current = chosenKey();
    setModesOpen(true);
  };
  const closeModes = () => {
    setModesOpen(false);
    if (chosenKey() !== modesAtOpen.current) setHow("pick");
  };
  const featQ = useFeatures(install?.hl);
  const feat = featQ.data;
  const [picks, setPicks] = useState<Picks | null>(null);
  const [autoOn, setAutoOn] = useState<boolean | null>(null);
  // (filled once the computer's facts are in: what's recommended for it)
  useEffect(() => {
    // (run again from Settings: nothing new picked, bot voices as they are; the first time, what's recommended)
    if (feat && !picks) {
      if (fromSettings) {
        setPicks({ ...JUST_PLAY, voices: feat.voices.on });
        setHow("pick");
      } else setPicks(recommendedPicks(feat));
    }
    if (feat && autoOn === null) setAutoOn(feat.auto_on);
  }, [feat]);
  const choose = (h: "play" | "rec") => {
    setHow(h);
    setPreset("all");
    if (feat) setPicks(h === "rec" ? recommendedPicks(feat) : JUST_PLAY);
  };
  const pick = (p: Partial<Picks>) => {
    setHow("pick");
    setPicks((cur) => ({ ...(cur ?? JUST_PLAY), ...p }));
  };
  // (U-090: the bot voice pack isn't an AI model: its own "Bot voices" line beside the game's, so
  // Just play's "No AI models" stays true; its bytes still count for the space check)
  const dlList = feat && picks ? aiDownloads(feat, picks) : [];
  const dlBytes = dlList.reduce((n, d) => n + d.bytes, 0);
  const aiList = dlList.filter((d) => !d.pack);
  const aiBytes = aiList.reduce((n, d) => n + d.bytes, 0);
  const packBytes = dlBytes - aiBytes;
  // (no answer from /api/features yet, or a failed one: no space line and no space check, the
  // game's own setup still goes ahead)
  const modelsAt = feat?.space?.models;
  const modelsFree = modelsAt?.free ?? null;
  const short = dlBytes > 0 && modelsFree != null && modelsFree < dlBytes + GIB;
  // (setup also brings the fun and popular maps the game doesn't have yet: up to 24, from GameBanana)

  const { run, busy } = useActions();
  const start = () => run("setup:install", async () => {
    // (nothing picked: the game step, which says what's there, not a toast with nowhere to go)
    if (!games.length) return setStage("games");
    const r = await postJson<{ ok?: boolean; job?: string; error?: string }>("/api/setup/install", {
      hl: install.hl,
      games,
      components: chosen.map((c) => c.id),
    }).catch((): { ok?: boolean; job?: string; error?: string } => ({ error: t("startFailed") }));
    if (!r.ok) return toast(serverText(r) || t("startFailed"), true);
    // the AI features picked: they download while the game is set up, and after (the download icon)
    if (feat && picks) {
      type Got = { error?: string };
      if (autoOn !== null && autoOn !== feat.auto_on) await postJson("/api/features/prefs", { auto_on: autoOn }).catch(() => null);
      const body = { ...(picks.ai ? { ai: picks.ai } : {}), ...(picks.speech ? { speech: picks.speech } : {}), voices: picks.voices, ...(picks.live ? { live: true } : {}) };
      const got = await postJson<Got>("/api/features/get", body).catch((): Got => ({ error: t("startFailed") }));
      if (got.error) toast(t("choose.aiFailed", { reason: serverText(got) }), true);
    }
    setLost(false);
    // the new job, not the last one's end, before the progress shows
    await jobQ.refetch();
    setStage("install");
  }, t("starting"));

  // follow the job to its end; the progress itself comes from useSetupJob
  useEffect(() => {
    if (stage !== "install" || lost) return;
    let gone = false;
    waitForSetupJob().then((j) => {
      if (gone) return;
      if (!j) setLost(true);
      else if (j.state === "done") setStage("done");
    });
    return () => {
      gone = true;
    };
  }, [stage, lost]);

  const finish = () => run("setup:finish", async () => {
    await postJson("/api/app/game", { hl: install.hl, game: games[0] }).catch(() => null);
    onDone();
  }, t("opening"));

  if (!scan.installs.length) return <NoGame nativeMac={scan.native_mac} onRescan={onRescan} onClose={onClose} />;

  return (
    <div className="setup">
      <div className="setup-card">
        {/* the radio: setup takes a while, so the install points it out */}
        <div className={`setup-radio${showTip ? " tip-on" : ""}`}>
          <RadioButton />
          {showTip && (
            <div className="radio-tip" role="note">
              <p>{t("radioTip")}</p>
              <div className="row">
                <button type="button" className="btn small primary" onClick={openRadio}>{t("listen")}</button>
                <button type="button" className="btn small" onClick={() => setRadioTip(false)}>{t("noThanks")}</button>
              </div>
            </div>
          )}
        </div>
        <ol className="setup-steps" aria-label={t("stepsLabel")}>
          {(["games", "content", "install"] as Stage[]).map((s, i) => (
            <li key={s} className={stage === s ? "now" : order(stage) > order(s) ? "done" : ""}>
              <span>{i + 1}</span>
              {t(`steps.${s}`)}
            </li>
          ))}
        </ol>

        {stage === "welcome" && (
          <section className="setup-pane welcome">
            {/* the first thing to pick: everything after it is in that language */}
            <SetupLanguage />
            <img src={logo} alt="" width={112} height={112} />
            <h1 className="brand-name">Loner-Strike</h1>
            <p className="tagline"><Trans t={t} k="welcome.tagline" /></p>
            <p>{t("welcome.intro")}</p>
            <p className="muted">{t("welcome.closeGame")}</p>
            <div className="row">
              <button className="btn primary big-btn" onClick={() => setStage(skipGames ? "content" : "games")}>{t("welcome.start")}</button>
              <button className="btn" onClick={onClose}>{intro ? t("welcome.close") : t("welcome.later")}</button>
            </div>
            <p className="muted later">{t("welcome.laterNote")}</p>
            {/* (terms: shown where people start using the app, so setting it up is agreeing) */}
            <p className="muted later"><Trans t={t} k="welcome.terms" components={{ terms: <a href="https://lonerstrike.com/terms" target="_blank" rel="noreferrer" />, privacy: <a href="https://lonerstrike.com/privacy" target="_blank" rel="noreferrer" /> }} /></p>
            <p className="made-by setup-by"><Trans t={t} k="welcome.by" components={{ maker: <a href="https://nanoshrine.com" target="_blank" rel="noreferrer" /> }} /><span aria-hidden="true"> · </span><a href="https://lonerstrike.com/docs" target="_blank" rel="noreferrer">{t("welcome.docs")}</a></p>
          </section>
        )}

        {stage === "games" && (
          <section className="setup-pane">
            <h2>{t("games.title")}</h2>
            {scan.installs.length > 1 && (
              <label className="field">
                <span>{t("games.steam")}<Info text={t("games.steamInfo")} /></span>
                <select value={installIdx} onChange={(e) => { const n = +e.target.value; setInstallIdx(n); setGames((["cstrike", "czero"] as const).filter((id) => scan.installs[n].games.some((g) => g.id === id))); }}>
                  {scan.installs.map((i, n) => <option key={i.hl} value={n}>{i.kind === "crossover" ? t("games.bottle", { bottle: i.bottle, path: i.hl }) : i.steam === false ? i.hl : t("games.plainSteam", { path: i.hl })}</option>)}
                </select>
              </label>
            )}
            <div className="game-cards">
              {(["cstrike", "czero"] as const).map((id) => {
                const g = install.games.find((x) => x.id === id);
                const on = games.includes(id);
                return (
                  <button
                    key={id}
                    className="game-card"
                    aria-pressed={on}
                    disabled={!g}
                    onClick={() => setGames((cur) => (on ? cur.filter((x) => x !== id) : [...cur, id].sort((a) => (a === "cstrike" ? -1 : 1))))}
                  >
                    <span className="game-title">{gameTitle(id)}</span>
                    {/* which folder: it matters once a chosen folder sits beside Steam's (QA4-CORE UX 9) */}
                    {g && scan.installs.length > 1 && <span className="game-folder mono" title={`${install.hl}/${id}`}>{`${install.hl}/${id}`}</span>}
                    <span className="muted">
                      {!g ? t("games.notInstalled") : g.installed ? t("games.alreadySetUp") : g.foreign ? t("games.foreign") : t("games.ready")}
                    </span>
                    <span className="check" aria-hidden="true">{on ? "✓" : ""}</span>
                  </button>
                );
              })}
            </div>
            <p className="muted">{t("games.same")}</p>
            {IS_MAC && <p className="muted">{t("games.mac")}</p>}
            <Nav back={fromSettings ? onClose : () => setStage("welcome")} backLabel={fromSettings ? t("nav.cancel") : t("nav.back")} next={() => setStage("content")} canNext={games.length > 0} skip={fromSettings ? undefined : onClose} />
          </section>
        )}

        {stage === "content" && (
          <section className="setup-pane chooser">
            <h2>{t("choose.title")}</h2>
            <div className="found">
              {install?.kind === "crossover" || install?.steam === false
                ? t("choose.foundOther", { games: games.length > 1 ? t("review.gamesJoin", { first: gameTitle(games[0]), second: gameTitle(games[1]) }) : games.map(gameTitle).join("") })
                : t("choose.found", { games: games.length > 1 ? t("review.gamesJoin", { first: gameTitle(games[0]), second: gameTitle(games[1]) }) : games.map(gameTitle).join("") })}
              <button type="button" className="link small" onClick={() => setStage("games")}>{t("choose.change")}</button>
            </div>
            <div className="row chooser-how">
              <div className="seg" role="group" aria-label={t("choose.howMuch")}>
                <button type="button" aria-pressed={how === "play"} onClick={() => choose("play")}>{t("choose.play")}</button>
                <button type="button" aria-pressed={how === "rec"} onClick={() => choose("rec")}>{t("choose.rec")}</button>
                <button type="button" aria-pressed={how === "pick"} onClick={() => setHow("pick")}>{t("choose.pick")}</button>
              </div>
              {how !== "pick" && <span className="muted small">{how === "rec" ? t("choose.recNote") : t("choose.playNote")}</span>}
            </div>
            <div className="chooser-grid">
              <div className="chooser-main">
                {feat && <p className="chooser-hw"><Trans t={t} k="choose.machineGpu" vars={machineParts(feat.machine)} components={{ b: <b /> }} /></p>}

                <h3 className="group-h">{t("choose.always")}</h3>
                <div className="ch-card on locked">
                  <input type="checkbox" checked disabled aria-label={t("choose.basics")} />
                  <span className="ch-name">{t("choose.basics")}</span>
                  <span className="ch-size">{t("choose.basicsSize")}</span>
                  <span className="ch-desc">{t("choose.basicsText", { basics: t("basics") })}</span>
                </div>

                <h3 className="group-h">{t("choose.modes")}</h3>
                <div className={`ch-card ch-plain${chosen.length ? " on" : ""}`}>
                  <span className="ch-name">{preset === "all" ? `${t("choose.modesAll")} (${usable.length})` : preset === "basics" ? t("choose.modesBasics") : t("choose.modesPicked", { count: chosen.length, total: usable.length })}</span>
                  <span className="ch-desc">{t("choose.modesText")}</span>
                  <span className="ch-meta"><button type="button" className="link small" onClick={openModes}>{t("choose.pickModes")}</button></span>
                </div>

                {feat && picks && (feat.ai.supported || feat.speech.supported || feat.voices.built) && (
                  <>
                    <h3 className="group-h">{t("choose.ai")}<span>{autoOn === false ? t("choose.aiNoteOff") : t("choose.aiNote")}</span></h3>
                    <AiCards feat={feat} picks={picks} onPick={pick} />
                  </>
                )}
              </div>

              <aside className="panel chooser-sum" aria-label={t("choose.summary")}>
                <h3>{t("choose.summary")}</h3>
                <ul className="sum-list">
                  <li><span>{t("choose.sumBasics")}</span><span>{t("choose.basicsSize")}</span></li>
                  {/* (about 85 MB for all of them; a picked few, their share of it) */}
                  {chosen.length > 0 && <li><span>{t("choose.sumModes", { count: chosen.length })}</span><span>~{tr("common:units.mb", { n: Math.max(1, Math.round((MODES_MB * chosen.length) / Math.max(1, usable.length))) })}</span></li>}
                  {packBytes > 0 && <li className="sum-voices"><span>{t("choose.sumPack")}</span><span>{fmtSize(packBytes)}</span></li>}
                  {aiList.map((d) => <li key={d.what}><span>{d.what}</span><span>{fmtSize(d.bytes)}</span></li>)}
                </ul>
                <div className="sum-total"><span>{t("choose.total")}</span><span>{aiBytes > 0 ? fmtSize(aiBytes) : t("choose.nothingAi")}</span></div>
                {feat && modelsAt && modelsFree != null && (
                  <div className="sum-disk">
                    <span><Trans t={t} k="choose.free" vars={{ free: fmtSize(modelsFree), place: placeText(modelsAt.place) }} components={{ b: <b /> }} /></span>
                    <progress max={modelsFree} value={Math.min(dlBytes, modelsFree)} className={short ? "short" : ""} aria-label={t("choose.summary")} />
                    {feat.space.game && feat.space.game.free != null && feat.space.game.place !== modelsAt.place && <span className="muted small">{t("choose.freeGame", { free: fmtSize(feat.space.game.free), place: placeText(feat.space.game.place) })}</span>}
                    <span className="muted small">{t("choose.spare")}</span>
                  </div>
                )}
                {short && feat && picks && (
                  <div className="warnbox" role="alert">
                    <Trans t={t} k="choose.short" vars={{ need: fmtSize(dlBytes + GIB), free: fmtSize(modelsFree ?? 0), place: placeText(modelsAt?.place ?? "") }} components={{ b: <b /> }} />{" "}
                    <button type="button" className="link small" onClick={() => { setHow("pick"); setPicks(fitTo(feat, picks, (modelsFree ?? 0) - GIB)); }}>{t("choose.fit")}</button>
                  </div>
                )}
                {feat && (
                  <label className="ch-check">
                    <input type="checkbox" checked={autoOn ?? feat.auto_on} onChange={(e) => setAutoOn(e.target.checked)} /> {t("choose.autoOn")}
                  </label>
                )}
                <p className="muted small">{t(aiBytes > 0 ? "choose.time" : packBytes > 0 ? "choose.timeVoices" : "choose.timeGame")}</p>
              </aside>
            </div>
            {gameOpen && (
              <div className="banner">
                <div>{t("review.gameOpen")}</div>
              </div>
            )}
            <Nav
              back={() => setStage(skipGames ? "welcome" : "games")}
              next={start}
              nextLabel={t("review.install")}
              canNext={!gameOpen && !short}
              busy={busy("setup:install")}
              busyLabel={t("review.starting")}
              cancel={cancel}
              skip={fromSettings ? undefined : onClose}
            />
            {modesOpen && (
              <Sheet label={t("choose.modes")} onClose={closeModes} className="sheet wide modes-sheet">
                <div className="sheet-body">
                  <h2>{t("choose.modes")}</h2>
                  <div className="seg presets-seg" role="group" aria-label={t("content.howMuch")}>
                    <button aria-pressed={preset === "all"} onClick={() => setPreset("all")}>{t("content.everything", { count: usable.length })}</button>
                    <button aria-pressed={preset === "basics"} onClick={() => setPreset("basics")}>{t("content.basicsOnly")}</button>
                    <button aria-pressed={preset === "pick"} onClick={() => setPreset("pick")}>{t("content.pick")}</button>
                  </div>
                  <p className="muted">{t("content.basicsNote", { basics: t("basics") })}</p>
                  {preset === "pick" && (
                    <div className="row pick-count">
                      <span aria-live="polite">
                        <Trans t={t} k="content.selected" vars={{ count: chosen.length, total: usable.length }} components={{ b: <b /> }} />
                      </span>
                      <button className="link" onClick={() => setPicked(new Set(usable.map((c) => c.id)))} disabled={chosen.length === usable.length}>{t("content.selectAll")}</button>
                      <button className="link" onClick={() => setPicked(new Set())} disabled={!chosen.length}>{t("content.clear")}</button>
                    </div>
                  )}
                  {preset !== "basics" && (
                    <div className="pick-grid">
                      {usable.map((c) => {
                        const on = preset === "all" || picked.has(c.id);
                        return (
                          <button
                            key={c.id}
                            className="pick"
                            aria-pressed={on}
                            onClick={() => {
                              // in Everything, a click on a mode is "everything but this one": Let me pick, with it off
                              if (preset === "all") {
                                setPreset("pick");
                                setPicked(new Set(usable.filter((x) => x.id !== c.id).map((x) => x.id)));
                              } else setPicked((p) => { const n = new Set(p); if (n.has(c.id)) n.delete(c.id); else n.add(c.id); return n; });
                            }}
                          >
                            <Icon name={c.id.replace(/^(mode|addon)-/, "")} size={22} />
                            <span className="pick-name">{catalogName(c)}<small>{c.kind === "addon" ? t("content.addon") : t("content.mode")}</small></span>
                            {c.description && <span className="pick-desc">{catalogDesc(c)}</span>}
                            {ratingOf(c) && <span className={`bots-note ${ratingOf(c)}`} title={BOT_RATING_INFO}>{BOT_NOTE[ratingOf(c)!]}</span>}
                            <span className="check" aria-hidden="true">{on ? "✓" : ""}</span>
                          </button>
                        );
                      })}
                    </div>
                  )}
                  <div className="row end">
                    <button type="button" className="btn primary" onClick={closeModes}>{t("choose.modesDone")}</button>
                  </div>
                </div>
              </Sheet>
            )}
          </section>
        )}

        {stage === "install" && (
          <section className="setup-pane">
            {lost && job?.state !== "error" && (
              <>
                <h2>{t("install.lost")}</h2>
                <p className="err-text">{t("install.lostText")}</p>
                <p className="muted">{t("install.lostHelp")}</p>
                <div className="row">
                  <button className="btn primary" onClick={() => { setLost(false); jobQ.refetch(); }}>{t("install.tryAgain")}</button>
                  <button className="btn" onClick={onClose}>{t("install.close")}</button>
                </div>
              </>
            )}
            {!(lost && job?.state !== "error") && <>
            <h2>{job?.state === "error" ? t("install.stopped") : t("install.installing")}</h2>
            {job?.state !== "error" && <p className="muted">{t("install.keepOpen")}</p>}
            <SteamProgress
              value={job?.progress ?? 0}
              title={job?.state === "error" ? t("install.stopped") : t("install.progressTitle")}
              text={(() => { const now = job?.steps.find((x) => x.state === "running"); if (!now) return t("install.gettingReady"); const label = serverText(now, "label"); const detail = serverText(now, "detail"); return detail ? `${label} · ${detail}` : label; })()}
              error={job?.state === "error"}
              foot={t("install.foot")}
            />
            <ul className="job-steps">
              {(job?.steps ?? []).map((s) => (
                <li key={`${s.game}-${s.id}`} className={s.state}>
                  <span className="dot-state" aria-hidden="true">{s.state === "done" ? "✓" : s.state === "error" ? "!" : s.state === "running" ? "•" : ""}</span>
                  <span>
                    {serverText(s, "label")}
                    {s.game && games.length > 1 ? <small> · {gameShort(s.game)}</small> : null}
                  </span>
                </li>
              ))}
            </ul>
            {job?.state === "error" && (
              <>
                <p className="err-text">{serverText(job)}</p>
                <p className="muted"><Trans t={t} k="install.errorHelp" components={{ docs: <a href="https://lonerstrike.com/docs#setup-help" target="_blank" rel="noreferrer" /> }} /></p>
                <div className="row">
                  <button className="btn primary" onClick={() => setStage("content")}>{t("install.backToReview")}</button>
                  <button className="btn" onClick={onClose}>{t("install.close")}</button>
                </div>
              </>
            )}
            </>}
          </section>
        )}

        {stage === "done" && (
          <section className="setup-pane welcome">
            <div className="done-mark" aria-hidden="true"><img src={logo} alt="" /></div>
            <h1>{t("done.title")}</h1>
            <p>{t("done.text")}</p>
            <ul className="done-tips">
              <li><span className="kbd">F3</span><span><Trans t={t} k="done.f3" components={{ b: <b /> }} /></span></li>
              <li><span className="kbd">{t("done.mapsKey")}</span><span>{t("done.maps")}</span></li>
              <li><span className="kbd">{t("done.makeKey")}</span><span>{t("done.make")}</span></li>
              <li><span className="kbd">{t("done.phoneKey")}</span><span>{t("done.phone")}</span></li>
              {aiBytes > 0 && <li><span className="kbd">{t("done.ai")}</span><span>{t("done.aiText")}</span></li>}
              {aiBytes === 0 && packBytes > 0 && <li><span className="kbd">{t("done.voicesKey")}</span><span>{t("done.voicesText")}</span></li>}
              {new Set([...games, ...(install?.games.filter((g) => g.installed).map((g) => g.id) ?? [])]).size > 1 && (
                <li><span className="kbd">{t("done.gamesKey")}</span><span>{t("done.games")}</span></li>
              )}
            </ul>
            {!!job?.failed_compiles?.length && <p className="err-text">{t("done.failedCompiles", { list: job.failed_compiles.join(", ") })}</p>}
            {install && job?.other_brain?.map((g) => <OtherBrain key={g} hl={install.hl} game={g} />)}
            {job?.notes?.map((n, i) => ({ n, text: serverList(job, "notes")[i] })).filter(({ n }) => !(job.other_brain?.length && n.includes("Kept the ReGameDLL"))).map(({ n, text }) => <p key={n} className="muted">{text}</p>)}
            <BusyButton className="btn primary big-btn" busy={busy("setup:finish")} label={t("done.start")} busyLabel={t("done.opening")} onClick={finish} />
            <p className="muted done-links">
              <Trans t={t} k="done.links" components={{ discord: <a href="https://discord.gg/K9eBHVVwZE" target="_blank" rel="noreferrer" />, site: <a href="https://lonerstrike.com" target="_blank" rel="noreferrer" /> }} />
            </p>
          </section>
        )}
      </div>
    </div>
  );
}

/** QA4-CORE F4: the game kept a ReGameDLL that isn't Loner-Strike's, so its bots don't have
 *  Loner-Strike's brain. Said plainly, with a way to switch (the old one is backed up). */
export function OtherBrain({ hl, game }: { hl: string; game: string }) {
  const { t } = useT("setup");
  const { run, busy } = useActions();
  const toast = useToast();
  const [done, setDone] = useState("");
  const use = () =>
    run(`brain:${game}`, async () => {
      type Reply = { ok?: boolean; message?: string; error?: string };
      const r = await postJson<Reply>("/api/setup/use-our-brain", { hl, game }).catch((): Reply => ({ ok: false, error: t("brain.unreachable") }));
      if (!r.ok) return toast(r.error ? serverText(r) : t("brain.failed"), true);
      setDone(r.message ? serverText(r, "message") : t("brain.done"));
    }, t("brain.replacing"));
  if (done) return <p className="other-brain ok" role="status">{done}</p>;
  return (
    <div className="other-brain" role="group" aria-label={t("brain.label", { game: gameTitle(game) })}>
      <p>
        <b>{t("brain.title", { game: gameTitle(game) })}</b> {t("brain.text")}
      </p>
      <BusyButton className="btn primary" busy={busy(`brain:${game}`)} label={t("brain.use")} busyLabel={t("brain.busy")} onClick={use} />
    </div>
  );
}

function order(s: Stage) {
  return ["welcome", "games", "content", "install", "done"].indexOf(s);
}

function Nav({ back, backLabel, next, canNext = true, nextLabel, busy = false, busyLabel = "", cancel, skip }: { back: () => void; backLabel?: string; next: () => void; canNext?: boolean; nextLabel?: string; busy?: boolean; busyLabel?: string; cancel?: () => void; /** first run: "Skip for now", one click to the app (nothing installed) */ skip?: () => void }) {
  const { t } = useT("setup");
  return (
    <div className="setup-nav">
      <div className="row">
        <button className="btn" disabled={busy} onClick={back}>{backLabel ?? t("nav.back")}</button>
        {cancel && <button className="btn" disabled={busy} onClick={cancel}>{t("nav.cancel")}</button>}
        {skip && <button className="btn" disabled={busy} onClick={skip}>{t("choose.skip")}</button>}
      </div>
      <BusyButton className="btn primary" busy={busy} disabled={!canNext} label={nextLabel ?? t("nav.continue")} busyLabel={busyLabel} onClick={next} />
    </div>
  );
}

function NoGame({ nativeMac, onRescan, onClose }: { nativeMac: boolean; onRescan: () => void; onClose: () => void }) {
  const [looking, setLooking] = useState(false);
  const [choosing, setChoosing] = useState(false);
  // Look again found nothing (U-099): said, and the folder button is next
  const [still, setStill] = useState(false);
  const chooseRef = useRef<HTMLSpanElement>(null);
  const { t } = useT("setup");
  const toast = useToast();
  // look again: a game found turns this screen into setup's (onRescan brings the rest); none, and it says so
  const lookAgain = async () => {
    setLooking(true);
    setStill(false);
    try {
      await queryClient.refetchQueries({ queryKey: ["scan"] });
      if (queryClient.getQueryData<Scan>(["scan"])?.installs.length) return onRescan();
      setStill(true);
      chooseRef.current?.querySelector("button")?.focus();
    } finally {
      setLooking(false);
    }
  };
  // a game somewhere Loner-Strike doesn't look (another Steam library, another bottle):
  // the player points at its Half-Life folder, and it's looked for again
  const choose = async () => {
    setChoosing(true);
    try {
      type Picked = { dir?: string | null; error?: string };
      const picked: Picked = await postJson<Picked>("/api/servers/pick-folder", { purpose: "game" }).catch((): Picked => ({ error: t("noGame.pickerFailed") }));
      if (picked.error) return toast(serverText(picked), true);
      if (!picked.dir) return;
      const r = await postJson<{ error?: string }>("/api/app/game-folder", { dir: picked.dir }).catch(() => ({ error: t("noGame.unreachable") }));
      if (r.error) return toast(serverText(r), true);
      toast(t("noGame.found"));
      onRescan();
    } finally {
      setChoosing(false);
    }
  };
  return (
    <div className="setup">
      <div className="setup-card">
        <section className="setup-pane welcome">
          <SetupLanguage />
          <img src={logo} alt="" width={96} height={96} />
          <h1>{t("noGame.title")}</h1>
          <p>
            <Trans
              t={t}
              k={nativeMac ? "noGame.nativeMac" : navigator.platform.startsWith("Mac") ? "noGame.needsMac" : "noGame.needs"}
              components={{ how: <a href="https://lonerstrike.com/docs#mac" target="_blank" rel="noreferrer" /> }}
            />
          </p>
          {/* where to get the game (B10 on the c12 Linux build: the screen didn't say) */}
          {!nativeMac && (
            <p className="no-game-store">
              <Trans
                t={t}
                k="noGame.store"
                components={{ cs: <a href="https://store.steampowered.com/app/10/" target="_blank" rel="noreferrer" />, cz: <a href="https://store.steampowered.com/app/80/" target="_blank" rel="noreferrer" /> }}
              />
            </p>
          )}
          <div className="row">
            <BusyButton className="btn primary" busy={looking} label={t("noGame.lookAgain")} busyLabel={t("noGame.looking")} onClick={() => void lookAgain()} />
            {/* (also with the Mac Half-Life: the CrossOver one may be in a bottle Loner-Strike didn't look in: QA4-CORE UX 13) */}
            <span ref={chooseRef} style={{ display: "contents" }}><BusyButton className="btn" busy={choosing} label={t("noGame.choose")} busyLabel={t("noGame.choosing")} onClick={choose} /></span>
            <button className="btn" onClick={onClose}>{t("noGame.continue")}</button>
          </div>
          {still && <p className="warnbox no-game-still" role="status">{tr("common:noGameHelp.stillNone")}</p>}
          <p className="muted small-note">
            {nativeMac
              ? t("noGame.hintMac")
              : t("noGame.hint")}
          </p>
        </section>
      </div>
    </div>
  );
}

/** The language, on setup's first screen: picked before anything else, and the screen
 *  changes to it right away. */
function SetupLanguage() {
  const { t } = useT("setup");
  return (
    <div className="setup-lang">
      <span aria-hidden="true">{t("language")}</span>
      <LanguagePicker />
    </div>
  );
}

/** One download the picks bring: what, its size, and whether it's the bot voice pack (not an AI model). */
type Dl = { what: string; bytes: number; pack?: boolean };
/** What the picks download that isn't here yet, the order model once. */
function aiDownloads(f: Features, p: Picks): Dl[] {
  const out: Dl[] = [];
  const add = (what: string, bytes: number, pack?: boolean) => out.push({ what, bytes, ...(pack ? { pack } : {}) });
  const tr2 = (k: string, v?: Record<string, string | number>) => trSetup(k, v);
  const tier = f.ai.choice?.tiers.find((x) => x.tier === p.ai);
  if (p.ai && tier && !tier.downloaded) add(tr2("choose.sumAi", { tier: tr2(`choose.tier.${tier.tier}`) }), tier.size);
  const sp = f.speech.choice.sizes.find((x) => x.size === p.speech);
  if (p.speech && sp && !sp.downloaded) add(tr2("choose.sumSpeech", { size: tr2(`choose.tier.${sp.size}`) }), sp.bytes);
  const ord = f.orders.sizes.find((x) => x.size === f.orders.current);
  if ((p.ai || p.speech) && ord && !f.orders.downloaded) add(tr2("choose.sumOrders", { size: tr2(`choose.tier.${ord.size}`) }), ord.bytes);
  if (p.voices && f.voices.pack.offered && !f.voices.pack.here && f.voices.pack.bytes > 0) add(tr2("choose.sumPack"), f.voices.pack.bytes, true);
  if (p.live && !f.voices.live.downloaded) add(tr2("choose.sumLive"), f.voices.live.bytes);
  return out;
}

/** The picks made to fit `budget` bytes: the biggest let go first (live lines, then Full to Light,
 *  then AI Conversation, Talk to the bots, the voice pack). */
function fitTo(f: Features, p: Picks, budget: number): Picks {
  let n = { ...p };
  const total = () => aiDownloads(f, n).reduce((a, d) => a + d.bytes, 0);
  const steps: ((x: Picks) => Picks)[] = [(x) => ({ ...x, live: false }), (x) => (x.ai === "full" ? { ...x, ai: "light" } : x), (x) => ({ ...x, ai: null }), (x) => ({ ...x, speech: null }), (x) => ({ ...x, voices: false })];
  for (const s of steps) {
    if (total() <= budget) break;
    n = s(n);
  }
  return n;
}

/** The AI features' cards: each a tick, its sizes with how well each runs here, and what it does. */
function AiCards({ feat, picks, onPick }: { feat: Features; picks: Picks; onPick: (p: Partial<Picks>) => void }) {
  const { t } = useT("setup");
  const tiers = feat.ai.choice?.tiers ?? [];
  const sizes = feat.speech.choice.sizes;
  const ord = feat.orders.sizes.find((x) => x.size === feat.orders.current);
  const live = feat.voices.live;
  const fit = (rec: boolean, slow: boolean) => <FitTag fit={rec ? "rec" : slow ? "slow" : "ok"} />;
  const done = (here: boolean) => (here ? <span className="tag ok">{t("choose.downloaded")}</span> : null);
  const ai = tiers.find((x) => x.tier === picks.ai) ?? tiers.find((x) => x.recommended) ?? tiers[0];
  const sp = sizes.find((x) => x.size === picks.speech) ?? sizes.find((x) => x.recommended) ?? sizes[0];
  return (
    <div className="ch-cards">
      {feat.ai.supported && ai && (
        <div className={`ch-card${picks.ai ? " on" : ""}`}>
          <input type="checkbox" checked={!!picks.ai} aria-label={t("choose.conv")} onChange={(e) => onPick({ ai: e.target.checked ? ai.tier : null })} />
          <span className="ch-name">{t("choose.conv")}</span>
          <span className="ch-size">{fmtSize(ai.size)}</span>
          <span className="ch-desc">{t("choose.convText")}</span>
          {ord && !feat.orders.downloaded && <span className="ch-meta muted">{t("choose.withOrders", { size: fmtSize(ord.bytes), name: t(`choose.tier.${ord.size}`) })}</span>}
          <div className="ch-tiers" role="radiogroup" aria-label={t("choose.conv")}>
            {tiers.map((x) => (
              <label key={x.tier} className={`ch-tier${picks.ai === x.tier ? " on" : ""}`}>
                <input type="radio" name="ch-ai" value={x.tier} checked={picks.ai === x.tier} onChange={() => onPick({ ai: x.tier })} />
                <b>{t(`choose.tier.${x.tier}`)}</b> <span className="muted">{fmtSize(x.size)}</span> {done(x.downloaded) ?? fit(x.recommended, x.slow)}
              </label>
            ))}
          </div>
          <AiSpecs k={ai.tier === "full" ? "ai_full" : "ai_light"} bare />
        </div>
      )}
      {feat.speech.supported && sp && (
        <div className={`ch-card${picks.speech ? " on" : ""}`}>
          <input type="checkbox" checked={!!picks.speech} aria-label={t("choose.talk")} onChange={(e) => onPick({ speech: e.target.checked ? sp.size : null })} />
          <span className="ch-name">{t("choose.talk")}</span>
          <span className="ch-size">{fmtSize(sp.bytes)}</span>
          <span className="ch-desc">{t("choose.talkText")}</span>
          <span className="ch-meta muted">{t("choose.talkOn")}</span>
          <div className="ch-tiers" role="radiogroup" aria-label={t("choose.talk")}>
            {sizes.map((x) => (
              <label key={x.size} className={`ch-tier${picks.speech === x.size ? " on" : ""}`}>
                <input type="radio" name="ch-speech" value={x.size} checked={picks.speech === x.size} onChange={() => onPick({ speech: x.size })} />
                <b>{t(`choose.tier.${x.size}`)}</b> <span className="muted">{fmtSize(x.bytes)}</span> {done(x.downloaded) ?? fit(x.recommended, x.slow)}
              </label>
            ))}
          </div>
          <AiSpecs k={sp.size === "small" ? "speech_small" : "speech_base"} bare />
        </div>
      )}
      <div className={`ch-card${picks.voices ? " on" : ""}`}>
        <input type="checkbox" checked={picks.voices} aria-label={t("choose.voices")} onChange={(e) => onPick(e.target.checked ? { voices: true } : { voices: false, live: false })} />
        <span className="ch-name">{t("choose.voices")}</span>
        <span className="ch-size">{feat.voices.pack.bytes > 0 ? fmtSize(feat.voices.pack.bytes) : ""}</span>
        <span className="ch-desc">{t("choose.voicesText")}</span>
        {feat.voices.pack.here && <span className="ch-meta">{done(true)}</span>}
        {feat.voices.built && (
          <div className="ch-sub">
            <input type="checkbox" checked={picks.live} disabled={!picks.voices} aria-label={t("choose.live")} onChange={(e) => onPick({ live: e.target.checked })} />
            <span className="ch-name">{t("choose.live")}</span>
            <span className="ch-size">{fmtSize(live.bytes)}</span>
            <span className="ch-desc">{t("choose.liveText")}</span>
            <span className="ch-meta">{done(live.downloaded) ?? <FitTag fit={live.fit} />} <span className="muted">{tr(`downloads:fitWhy.${live.fit_why}`)}</span></span>
            <AiSpecs k="voices_live" bare />
          </div>
        )}
      </div>
    </div>
  );
}
