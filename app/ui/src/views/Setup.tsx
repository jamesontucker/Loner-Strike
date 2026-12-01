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

// ---- what the setup API returns -------------------------------------------------
export type SetupGame = { id: "cstrike" | "czero"; name: string; installed: boolean; components: string[]; foreign: boolean; unbuilt?: string[] };
export type SetupInstall = { hl: string; kind: string; bottle: string | null; games: SetupGame[] };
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
export type Job = { id?: string; state: "idle" | "running" | "done" | "error"; kind?: string; steps: Step[]; progress: number; error?: string; failed_compiles?: string[]; notes?: string[]; other_brain?: string[] };

const ratingOf = (c: CatalogItem) => {
  if (c.kind !== "mode") return null;
  const mode = c.id.replace(/^mode-/, "");
  return BOT_RATING[mode] ?? "great";
};
const BASICS = "Classic, Deathmatch, Free for all, knife/pistol/deagle/AWP/scout/grenade modes, Fun, Racing, Jailbreak, Surf, Match (5v5), Last Stand and Battle Royale";

export const anySetUp = (scan: Scan | null) => !!scan?.installs.some((i) => i.games.some((g) => g.installed));

type Stage = "welcome" | "games" | "content" | "review" | "install" | "done";

const IS_MAC = typeof navigator !== "undefined" && /Mac/.test(navigator.platform);

/** onClose: back to the app without setting up; onDone: setup finished. */
/** First-run setup, or (fromSettings) setup run again from Settings: then it starts at
 *  the game choice and its way out is Cancel. */
export function Setup({ scan, fromSettings, onClose, onDone, onRescan }: { scan: Scan; fromSettings?: boolean; onClose: () => void; onDone: () => void; onRescan: () => void }) {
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
  // setup also brings the fun and popular maps the game doesn't have yet (up to 24, from GameBanana)
  const mapsNote = ", plus the popular maps you don't have yet";

  const { run, busy } = useActions();
  const start = () => run("setup:install", async () => {
    const r = await postJson<{ ok?: boolean; job?: string; error?: string }>("/api/setup/install", {
      hl: install.hl,
      games,
      components: chosen.map((c) => c.id),
    }).catch((): { ok?: boolean; job?: string; error?: string } => ({ error: "Setup couldn't start." }));
    if (!r.ok) return toast(r.error || "Setup couldn't start.", true);
    setLost(false);
    // the new job, not the last one's end, before the progress shows
    await jobQ.refetch();
    setStage("install");
  }, "Starting setup…");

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
  }, "Opening Loner-Strike…");

  if (!scan.installs.length) return <NoGame nativeMac={scan.native_mac} onRescan={onRescan} onClose={onClose} />;

  return (
    <div className="setup">
      <div className="setup-card">
        {/* the radio: setup takes a while, so the install points it out */}
        <div className={`setup-radio${showTip ? " tip-on" : ""}`}>
          <RadioButton />
          {showTip && (
            <div className="radio-tip" role="note">
              <p>This takes a few minutes. Try the radio: classic stations from drum and bass and trance to game music and 2000s hits.</p>
              <div className="row">
                <button type="button" className="btn small primary" onClick={openRadio}>Listen</button>
                <button type="button" className="btn small" onClick={() => setRadioTip(false)}>No thanks</button>
              </div>
            </div>
          )}
        </div>
        <ol className="setup-steps" aria-label="Setup steps">
          {(["games", "content", "review", "install"] as Stage[]).map((s, i) => (
            <li key={s} className={stage === s ? "now" : order(stage) > order(s) ? "done" : ""}>
              <span>{i + 1}</span>
              {{ games: "Game", content: "What to install", review: "Review", install: "Install" }[s as "games"]}
            </li>
          ))}
        </ol>

        {stage === "welcome" && (
          <section className="setup-pane welcome">
            <img src={logo} alt="" width={112} height={112} />
            <h1>Loner-Strike</h1>
            <p className="tagline">Play Counter-Strike like it's 2004,<br />alone or with the friends you don't have.</p>
            <p>Setup adds bots that play like people, 22 classic community modes, Last Stand and Battle Royale. This app also makes maps and game modes. Everything it changes is backed up and can be removed again.</p>
            <p className="muted">Close Counter-Strike before you start.</p>
            <div className="row">
              <button className="btn primary big-btn" onClick={() => setStage("games")}>Set it up</button>
              <button className="btn" onClick={onClose}>{intro ? "Close" : "Set up later"}</button>
            </div>
            <p className="muted later">Later, you can add or remove any of it under Mods.</p>
            {/* (terms: shown where people start using the app, so setting it up is agreeing) */}
            <p className="muted later">By using Loner-Strike you agree to the <a href="https://lonerstrike.com/terms" target="_blank" rel="noreferrer">Terms</a> and <a href="https://lonerstrike.com/privacy" target="_blank" rel="noreferrer">Privacy policy</a>.</p>
            <p className="made-by setup-by">by <a href="https://nanoshrine.com" target="_blank" rel="noreferrer">nanoshrine</a><span aria-hidden="true"> · </span><a href="https://lonerstrike.com/docs" target="_blank" rel="noreferrer">Docs</a></p>
          </section>
        )}

        {stage === "games" && (
          <section className="setup-pane">
            <h2>Which game?</h2>
            {scan.installs.length > 1 && (
              <label className="field">
                <span>Steam install<Info text="Loner-Strike found more than one Steam on this computer; on a Mac each CrossOver bottle with Steam counts. Pick the one your Counter-Strike is in." /></span>
                <select value={installIdx} onChange={(e) => { const n = +e.target.value; setInstallIdx(n); setGames((["cstrike", "czero"] as const).filter((id) => scan.installs[n].games.some((g) => g.id === id))); }}>
                  {scan.installs.map((i, n) => <option key={i.hl} value={n}>{i.kind === "crossover" ? `CrossOver bottle "${i.bottle}"` : "Steam"}: {i.hl}</option>)}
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
                      {!g ? "Not installed in this Steam" : g.installed ? "Set up already; picking it updates it" : g.foreign ? "Has other mods installed; Loner-Strike works alongside them" : "Ready to set up"}
                    </span>
                    <span className="check" aria-hidden="true">{on ? "✓" : ""}</span>
                  </button>
                );
              })}
            </div>
            <p className="muted">Both use the same bots. Condition Zero adds more bot voices and its own versions of the maps.</p>
            {IS_MAC && <p className="muted">On a Mac, Counter-Strike runs through CrossOver (Windows Steam in a CrossOver bottle), which is where Loner-Strike found your games. With Parallels instead, use the Windows version of Loner-Strike inside Windows.</p>}
            <Nav back={fromSettings ? onClose : () => setStage("welcome")} backLabel={fromSettings ? "Cancel" : "Back"} next={() => setStage("content")} canNext={games.length > 0} />
          </section>
        )}

        {stage === "content" && (
          <section className="setup-pane">
            <h2>What to install</h2>
            <div className="seg presets-seg" role="group" aria-label="How much">
              <button aria-pressed={preset === "all"} onClick={() => setPreset("all")}>Everything ({usable.length})</button>
              <button aria-pressed={preset === "basics"} onClick={() => setPreset("basics")}>Only the basics</button>
              <button aria-pressed={preset === "pick"} onClick={() => setPreset("pick")}>Let me pick</button>
            </div>
            <p className="muted">The basics are always included: {BASICS}. You can add or remove anything later under Mods.</p>
            {preset === "pick" && (
              <div className="row pick-count">
                <span aria-live="polite">
                  <b>{chosen.length}</b> of {usable.length} selected
                </span>
                <button className="link" onClick={() => setPicked(new Set(usable.map((c) => c.id)))} disabled={chosen.length === usable.length}>Select all</button>
                <button className="link" onClick={() => setPicked(new Set())} disabled={!chosen.length}>Clear</button>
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
                      <span className="pick-name">{c.name}<small>{c.kind === "addon" ? "Add-on" : "Game mode"}</small></span>
                      {c.description && <span className="pick-desc">{c.description}</span>}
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
            <h2>Ready to install</h2>
            <ul className="review">
              <li><b>Game{games.length > 1 ? "s" : ""}:</b> {games.map(gameTitle).join(" and ")}</li>
              <li><b>Mods:</b> Metamod-P, AMX Mod X and ReGameDLL (the pieces that let mods run)</li>
              <li><b>Loner-Strike:</b> bot styles, regular bots (the same names keep coming back, like on a real server), the Game Mode Menu (F3 in the game) and this app</li>
              <li><b>Modes and add-ons:</b> the basics{chosen.length ? ` plus ${chosen.map((c) => c.name).join(", ")}` : ""}</li>
            </ul>
            <p className="muted">It downloads from the original projects (GameBanana for maps), compiles the plugins, and backs up every file it replaces.</p>
            <p className="estimate">
              {/* (measured: everything took about 7 minutes on a busy Mac, a third of it the maps; they now come 4 at a time) */}
              {preset === "basics" || !chosen.length
                ? `About 15 MB${mapsNote}. Usually 2 to 4 minutes.`
                : preset === "all"
                  ? `About 100 MB${mapsNote}. Usually 4 to 8 minutes.`
                  : `Between 15 and 100 MB${mapsNote}, depending on what you picked. Usually 2 to 8 minutes.`}
            </p>
            {gameOpen && (
              <div className="banner">
                <div>Counter-Strike is open. Close it to continue: setup can't change the game's files while it's running.</div>
              </div>
            )}
            <Nav back={() => setStage("content")} next={start} nextLabel="Install" canNext={!gameOpen} busy={busy("setup:install")} busyLabel="Starting…" cancel={cancel} />
          </section>
        )}

        {stage === "install" && (
          <section className="setup-pane">
            {lost && job?.state !== "error" && (
              <>
                <h2>Lost contact with setup</h2>
                <p className="err-text">Loner-Strike stopped answering, so there's no telling how far setup got.</p>
                <p className="muted">Try again to check on it. If the app restarted, run setup again: whatever finished is kept.</p>
                <div className="row">
                  <button className="btn primary" onClick={() => { setLost(false); jobQ.refetch(); }}>Try again</button>
                  <button className="btn" onClick={onClose}>Close</button>
                </div>
              </>
            )}
            {!(lost && job?.state !== "error") && <>
            <h2>{job?.state === "error" ? "Setup stopped" : "Installing"}</h2>
            {job?.state !== "error" && <p className="muted">Keep Loner-Strike open and Counter-Strike closed until this finishes.</p>}
            <SteamProgress
              value={job?.progress ?? 0}
              title={job?.state === "error" ? "Setup stopped" : "Installing Loner-Strike…"}
              text={(() => { const now = job?.steps.find((x) => x.state === "running"); return now ? `${now.label}${now.detail ? ` · ${now.detail}` : ""}` : "Getting ready…"; })()}
              error={job?.state === "error"}
              foot="This may take a few minutes. Just like it used to."
            />
            <ul className="job-steps">
              {(job?.steps ?? []).map((s) => (
                <li key={`${s.game}-${s.id}`} className={s.state}>
                  <span className="dot-state" aria-hidden="true">{s.state === "done" ? "✓" : s.state === "error" ? "!" : s.state === "running" ? "•" : ""}</span>
                  <span>
                    {s.label}
                    {s.game && games.length > 1 ? <small> · {gameShort(s.game)}</small> : null}
                  </span>
                </li>
              ))}
            </ul>
            {job?.state === "error" && (
              <>
                <p className="err-text">{job.error}</p>
                <p className="muted">Nothing that finished is lost. Go back to review and install again to carry on. Still failing? <a href="https://lonerstrike.com/docs#setup-help" target="_blank" rel="noreferrer">The docs</a> cover the usual causes.</p>
                <div className="row">
                  <button className="btn primary" onClick={() => setStage("review")}>Back to review</button>
                  <button className="btn" onClick={onClose}>Close</button>
                </div>
              </>
            )}
            </>}
          </section>
        )}

        {stage === "done" && (
          <section className="setup-pane welcome">
            <div className="done-mark" aria-hidden="true"><img src={logo} alt="" /></div>
            <h1>You're set</h1>
            <p>Start the game and Loner-Strike connects by itself.</p>
            <ul className="done-tips">
              <li><span className="kbd">F3</span><span>In the game: modes, maps, bots and settings. <b>F4</b> is the quick menu.</span></li>
              <li><span className="kbd">Maps</span><span>Most maps come ready for the bots. A new one takes them a few minutes to learn.</span></li>
              <li><span className="kbd">Make</span><span>Build maps and game modes, or host a server, under Tools and Servers.</span></li>
              <li><span className="kbd">Phone</span><span>Run everything from here, or from your phone (see Use on your phone in Settings).</span></li>
              {new Set([...games, ...(install?.games.filter((g) => g.installed).map((g) => g.id) ?? [])]).size > 1 && (
                <li><span className="kbd">Games</span><span>Two games: switch between them with the CS 1.6 and CZ buttons at the top.</span></li>
              )}
            </ul>
            {!!job?.failed_compiles?.length && <p className="err-text">These didn't build, so they won't load: {job.failed_compiles.join(", ")}. Run full setup again from Settings to retry. If it keeps failing, use Copy diagnostics under Settings, Help.</p>}
            {install && job?.other_brain?.map((g) => <OtherBrain key={g} hl={install.hl} game={g} />)}
            {job?.notes?.filter((n) => !(job.other_brain?.length && n.includes("Kept the ReGameDLL"))).map((n) => <p key={n} className="muted">{n}</p>)}
            <BusyButton className="btn primary big-btn" busy={busy("setup:finish")} label="Start playing" busyLabel="Opening…" onClick={finish} />
            <p className="muted done-links">
              Find people to play with on <a href="https://discord.gg/K9eBHVVwZE" target="_blank" rel="noreferrer">our Discord</a>, and what's new at <a href="https://lonerstrike.com" target="_blank" rel="noreferrer">lonerstrike.com</a>.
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
  const { run, busy } = useActions();
  const toast = useToast();
  const [done, setDone] = useState("");
  const use = () =>
    run(`brain:${game}`, async () => {
      type Reply = { ok?: boolean; message?: string; error?: string };
      const r = await postJson<Reply>("/api/setup/use-our-brain", { hl, game }).catch((): Reply => ({ ok: false, error: "Couldn't reach the app." }));
      if (!r.ok) return toast(r.error ?? "Couldn't replace it.", true);
      setDone(r.message ?? "Done.");
    }, "Replacing the server code…");
  if (done) return <p className="other-brain ok" role="status">{done}</p>;
  return (
    <div className="other-brain" role="group" aria-label={`${gameTitle(game)}: server code`}>
      <p>
        <b>{gameTitle(game)}: the bots won't have Loner-Strike's brain.</b> This game already had another ReGameDLL (the server code), so setup kept it. Bots play the old
        way until it's replaced with Loner-Strike's. The one there now is backed up first.
      </p>
      <BusyButton className="btn primary" busy={busy(`brain:${game}`)} label="Use Loner-Strike's" busyLabel="Replacing…" onClick={use} />
    </div>
  );
}

function order(s: Stage) {
  return ["welcome", "games", "content", "review", "install", "done"].indexOf(s);
}

function Nav({ back, backLabel = "Back", next, canNext = true, nextLabel = "Continue", busy = false, busyLabel = "", cancel }: { back: () => void; backLabel?: string; next: () => void; canNext?: boolean; nextLabel?: string; busy?: boolean; busyLabel?: string; cancel?: () => void }) {
  return (
    <div className="setup-nav">
      <div className="row">
        <button className="btn" disabled={busy} onClick={back}>{backLabel}</button>
        {cancel && <button className="btn" disabled={busy} onClick={cancel}>Cancel</button>}
      </div>
      <BusyButton className="btn primary" busy={busy} disabled={!canNext} label={nextLabel} busyLabel={busyLabel} onClick={next} />
    </div>
  );
}

function NoGame({ nativeMac, onRescan, onClose }: { nativeMac: boolean; onRescan: () => void; onClose: () => void }) {
  const [looking, setLooking] = useState(false);
  const [choosing, setChoosing] = useState(false);
  const toast = useToast();
  // a game somewhere Loner-Strike doesn't look (another Steam library, another bottle):
  // the player points at its Half-Life folder, and it's looked for again
  const choose = async () => {
    setChoosing(true);
    try {
      type Picked = { dir?: string | null; error?: string };
      const picked: Picked = await postJson<Picked>("/api/servers/pick-folder", { purpose: "game" }).catch((): Picked => ({ error: "Couldn't open the folder picker." }));
      if (picked.error) return toast(picked.error, true);
      if (!picked.dir) return;
      const r = await postJson<{ error?: string }>("/api/app/game-folder", { dir: picked.dir }).catch(() => ({ error: "Couldn't reach the app." }));
      if (r.error) return toast(r.error, true);
      toast("Found it. Looking again…");
      onRescan();
    } finally {
      setChoosing(false);
    }
  };
  return (
    <div className="setup">
      <div className="setup-card">
        <section className="setup-pane welcome">
          <img src={logo} alt="" width={96} height={96} />
          <h1>No game found</h1>
          {nativeMac ? (
            <p>You have the Mac version of Half-Life, which mods can't run on. Install the Windows version of Steam in CrossOver, install Counter-Strike 1.6 or Condition Zero there, then click Look again (<a href="https://lonerstrike.com/docs#mac" target="_blank" rel="noreferrer">how</a>). With Parallels, use the Windows version of Loner-Strike inside Windows.</p>
          ) : (
            <p>Loner-Strike needs Counter-Strike 1.6 or Condition Zero from Steam{navigator.platform.startsWith("Mac") ? ", installed through Steam in CrossOver (or, with Parallels, use the Windows version of Loner-Strike inside Windows)" : ""}. Install one, then click Look again{navigator.platform.startsWith("Mac") ? <> (<a href="https://lonerstrike.com/docs#mac" target="_blank" rel="noreferrer">how</a>)</> : null}.</p>
          )}
          <div className="row">
            <BusyButton className="btn primary" busy={looking} label="Look again" busyLabel="Looking…" onClick={() => { setLooking(true); onRescan(); setTimeout(() => setLooking(false), 1500); }} />
            {/* (also with the Mac Half-Life: the CrossOver one may be in a bottle Loner-Strike didn't look in: QA4-CORE UX 13) */}
            <BusyButton className="btn" busy={choosing} label="Choose the game folder" busyLabel="Choosing…" onClick={choose} />
            <button className="btn" onClick={onClose}>Continue anyway</button>
          </div>
          <p className="muted small-note">
            {nativeMac
              ? "Already have it in CrossOver, in a bottle or folder Loner-Strike didn't find? Choose that Half-Life folder: the one with cstrike or czero in it."
              : "Installed somewhere unusual, like another Steam library or drive? Choose the Half-Life folder: the one with cstrike or czero in it."}
          </p>
        </section>
      </div>
    </div>
  );
}

