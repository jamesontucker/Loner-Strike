import { useEffect, useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { getJsonAt, postJson, useActions } from "../api";
import { BOT_NOTE, BOT_RATING, BOT_RATING_INFO, gameShort, gameTitle } from "../games";
import { Icon } from "../icons";
import { useSetupJob, waitForSetupJob } from "../queries";
import { useNav } from "../store";
import { BusyButton, Info, SteamProgress, useToast } from "../ui";
import logo from "../assets/logo.svg";
import { openRadio, pinRadio, RadioButton, useRadioOn, useRadioOpen } from "./Radio";
import { fmtList, serverList, serverText, Trans, useT } from "../i18n";
import { LanguagePicker } from "../i18n/LanguagePicker";
import { catalogDesc, catalogName } from "../gameText";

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
export type Job = { id?: string; state: "idle" | "running" | "done" | "error"; kind?: string; steps: Step[]; progress: number; error?: string; failed_compiles?: string[]; notes?: string[]; other_brain?: string[]; to_build?: ToBuild[] };
/** A Game Mode Studio mode a restore brought back that has to be built again (creations.rs). */
export type ToBuild = { id: string; name: string; how: "build" | "studio" | "community" };

const ratingOf = (c: CatalogItem) => {
  if (c.kind !== "mode") return null;
  const mode = c.id.replace(/^mode-/, "");
  return BOT_RATING[mode] ?? "great";
};

export const anySetUp = (scan: Scan | null) => !!scan?.installs.some((i) => i.games.some((g) => g.installed));

type Stage = "welcome" | "games" | "content" | "review" | "install" | "done";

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
  const [games, setGames] = useState<string[]>(() => (["cstrike", "czero"] as const).filter((id) => install?.games.some((g) => g.id === id)));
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
    enabled: stage === "review",
    refetchInterval: 2000,
  });
  const gameOpen = stage === "review" && !!runningQ.data?.running;

  const chosen = preset === "all" ? usable : preset === "basics" ? [] : usable.filter((c) => picked.has(c.id));
  // (setup also brings the fun and popular maps the game doesn't have yet: up to 24, from GameBanana)

  const { run, busy } = useActions();
  const start = () => run("setup:install", async () => {
    const r = await postJson<{ ok?: boolean; job?: string; error?: string }>("/api/setup/install", {
      hl: install.hl,
      games,
      components: chosen.map((c) => c.id),
    }).catch((): { ok?: boolean; job?: string; error?: string } => ({ error: t("startFailed") }));
    if (!r.ok) return toast(serverText(r) || t("startFailed"), true);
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
          {(["games", "content", "review", "install"] as Stage[]).map((s, i) => (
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
              <button className="btn primary big-btn" onClick={() => setStage("games")}>{t("welcome.start")}</button>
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
            <Nav back={fromSettings ? onClose : () => setStage("welcome")} backLabel={fromSettings ? t("nav.cancel") : t("nav.back")} next={() => setStage("content")} canNext={games.length > 0} />
          </section>
        )}

        {stage === "content" && (
          <section className="setup-pane">
            <h2>{t("content.title")}</h2>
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
                      disabled={preset === "all"}
                      onClick={() => setPicked((p) => { const n = new Set(p); if (n.has(c.id)) n.delete(c.id); else n.add(c.id); return n; })}
                    >
                      <Icon name={c.id.replace(/^(mode|addon)-/, "")} size={22} />
                      <span className="pick-name">{catalogName(c)}<small>{c.kind === "addon" ? t("content.addon") : t("content.mode")}</small></span>
                      {c.description && <span className="pick-desc">{catalogDesc(c)}</span>}
                      {ratingOf(c) && <span className={`bots-note ${ratingOf(c)}`} title={BOT_RATING_INFO}>{BOT_NOTE[ratingOf(c)!]}</span>}
                    </button>
                  );
                })}
              </div>
            )}
            <Nav back={() => setStage("games")} next={() => setStage("review")} cancel={cancel} />
          </section>
        )}

        {stage === "review" && (
          <section className="setup-pane">
            <h2>{t("review.title")}</h2>
            <ul className="review">
              <li><b>{t("review.game", { count: games.length })}</b> {games.length > 1 ? t("review.gamesJoin", { first: gameTitle(games[0]), second: gameTitle(games[1]) }) : games.map(gameTitle).join("")}</li>
              <li><b>{t("review.mods")}</b> {t("review.modsText")}</li>
              <li><b>{t("review.ls")}</b> {t("review.lsText")}</li>
              <li><b>{t("review.modes")}</b> {chosen.length ? t("review.modesPlus", { list: fmtList(chosen.map(catalogName)) }) : t("review.modesBasics")}</li>
            </ul>
            <p className="muted">{t("review.how")}</p>
            <p className="estimate">
              {/* (measured: everything took about 7 minutes on a busy Mac, a third of it the maps; they now come 4 at a time) */}
              {preset === "basics" || !chosen.length
                ? t("review.sizeBasics")
                : preset === "all"
                  ? t("review.sizeAll")
                  : t("review.sizePick")}
            </p>
            {gameOpen && (
              <div className="banner">
                <div>{t("review.gameOpen")}</div>
              </div>
            )}
            <Nav back={() => setStage("content")} next={start} nextLabel={t("review.install")} canNext={!gameOpen} busy={busy("setup:install")} busyLabel={t("review.starting")} cancel={cancel} />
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
                  <button className="btn primary" onClick={() => setStage("review")}>{t("install.backToReview")}</button>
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
  return ["welcome", "games", "content", "review", "install", "done"].indexOf(s);
}

function Nav({ back, backLabel, next, canNext = true, nextLabel, busy = false, busyLabel = "", cancel }: { back: () => void; backLabel?: string; next: () => void; canNext?: boolean; nextLabel?: string; busy?: boolean; busyLabel?: string; cancel?: () => void }) {
  const { t } = useT("setup");
  return (
    <div className="setup-nav">
      <div className="row">
        <button className="btn" disabled={busy} onClick={back}>{backLabel ?? t("nav.back")}</button>
        {cancel && <button className="btn" disabled={busy} onClick={cancel}>{t("nav.cancel")}</button>}
      </div>
      <BusyButton className="btn primary" busy={busy} disabled={!canNext} label={nextLabel ?? t("nav.continue")} busyLabel={busyLabel} onClick={next} />
    </div>
  );
}

function NoGame({ nativeMac, onRescan, onClose }: { nativeMac: boolean; onRescan: () => void; onClose: () => void }) {
  const [looking, setLooking] = useState(false);
  const [choosing, setChoosing] = useState(false);
  const { t } = useT("setup");
  const toast = useToast();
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
          <div className="row">
            <BusyButton className="btn primary" busy={looking} label={t("noGame.lookAgain")} busyLabel={t("noGame.looking")} onClick={() => { setLooking(true); onRescan(); setTimeout(() => setLooking(false), 1500); }} />
            {/* (also with the Mac Half-Life: the CrossOver one may be in a bottle Loner-Strike didn't look in: QA4-CORE UX 13) */}
            <BusyButton className="btn" busy={choosing} label={t("noGame.choose")} busyLabel={t("noGame.choosing")} onClick={choose} />
            <button className="btn" onClick={onClose}>{t("noGame.continue")}</button>
          </div>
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
