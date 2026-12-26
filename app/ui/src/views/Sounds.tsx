import { useCallback, useEffect, useRef, useState } from "react";
import { SideNav } from "../SideNav";
import { getJson, isSharedId, ON_THIS_COMPUTER, postJson, SETUP_ON_COMPUTER, useActions, useActivity, usePoll, isAbort } from "../api";
import { reloadServers, useGameState, useServers, useSetupJob, waitForSetupJob } from "../queries";
import { restartPending } from "../types";
// (loaded when the tab opens, so Get more stays out of the app's first download)
const MyContent = lazyPage(() => import("./GetMore").then((m) => ({ default: m.MyContent })));
import { useNav } from "../store";
import { Banner, BusyButton, lazyPage, LoadError, SectionHead, Segmented, Skeleton, SteamProgress, Switch, useCommand, useConfirm, useToast } from "../ui";
import { tr, useT, serverList, serverText, stepText, fmtFixed, fmtPercent } from "../i18n";
import { shownAs } from "../gameText";

type Track = { name: string; size: number; on: boolean; kind: "mp3" | "wav"; pack?: string | null; problem?: string | null };
type Pool = { id: "t" | "ct" | "any"; label: string; tracks: Track[]; on: number; over: boolean };
type Music = { installed: boolean; on: boolean; pools: Pool[]; total: number; limit: number; good: number; warn_total: number; max: number; fallback?: number };
type Data = { game: string; hl: string; dedicated: boolean; setup: boolean; music: Music; quake: { installed: boolean; on: boolean }; announcer?: string; error?: string };
type Pack = { id: number; name: string; author: string; kind: "music" | "replace"; about: string; installed: boolean; url: string; note?: string };
type PackJob = { id: string; mod: number; state: string; message: string; got: number; size: number };
type Packs = { packs: Pack[]; jobs: PackJob[]; error?: string };
type Reply = { ok?: boolean; error?: string; how?: string; job?: string; cancelled?: boolean; added?: string[]; notes?: string[] };

const POOL_NOTE = (): Record<string, string> => ({
  t: tr("sounds:music.forT"),
  ct: tr("sounds:music.forCT"),
  any: tr("sounds:music.forBoth"),
});
/** A music pool's heading by its id (the backend's label, sounds.rs POOLS, is English). */
const poolLabel = (p: Pool) => (["t", "ct", "any"].includes(p.id) ? tr(`sounds:pool.${p.id}`) : p.label);
const size = (n: number) => (n >= 1048576 ? tr("common:units.mb", { n: fmtFixed(n / 1048576, 1) }) : tr("common:units.kb", { n: Math.max(1, Math.round(n / 1024)) }));
const failed = (): Reply => ({ error: tr("sounds:unreachable") });
const busyState = (s: string) => !["done", "error"].includes(s);

/** Round-end music, Quake sounds and sound packs, for the player's game or a dedicated server. */
type SoundTab = "music" | "quake" | "packs" | "yours";
/** yours: sounds downloaded from Get more, only in your own game */
const SOUND_TABS = (): [SoundTab, string][] => [["music", tr("sounds:roundEndMusic")], ["quake", tr("sounds:quakeSounds")], ["packs", tr("sounds:soundPacks")], ["yours", tr("sounds:yourSounds")]];

export function Sounds({ target }: { target: string }) {
  const { t: tt } = useT("sounds");
  const toast = useToast();
  const ask = useConfirm();
  const run = useCommand();
  const [d, setD] = useState<Data | null>(null);
  const [tab, setTabRaw] = useState<SoundTab>(() => {
    // opened from Get more's link to what you've downloaded
    if (target === "local" && useNav.getState().focus === "yours") return "yours";
    try {
      const t = localStorage.getItem("ls.soundTab") as SoundTab;
      // sound packs stay with a shared server's owner
      return SOUND_TABS().some(([id]) => id === t) && !(t === "packs" && isSharedId(target)) && !(t === "yours" && target !== "local") ? t : "music";
    } catch {
      return "music";
    }
  });
  const setTab = (t: SoundTab) => {
    setTabRaw(t);
    try {
      localStorage.setItem("ls.soundTab", t);
    } catch {
      /* private window */
    }
  };
  const focus = useNav((s) => s.focus);
  useEffect(() => {
    if (focus !== "yours" || target !== "local") return;
    useNav.getState().clearFocus();
    setTab("yours");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focus]);
  const [packs, setPacks] = useState<Packs | null>(null);
  const [packsFailed, setPacksFailed] = useState(false);
  const go = useNav((s) => s.go);
  // the restart button only works while the game (or server) is running
  const live = !!useGameState().state?.online;
  const [changedHere, setChanged] = useState(false);
  // on a server, the app also keeps what waits for the next map (so it survives a reload)
  const server = useServers(target !== "local").data?.servers.find((x) => x.id === target);
  const serverWaits = restartPending(server).sounds;
  // the map was just restarted here: the app's record catches up on its next answer
  const [restarted, setRestarted] = useState(false);
  useEffect(() => {
    if (!serverWaits) setRestarted(false);
  }, [serverWaits]);
  const changed = changedHere || (serverWaits && !restarted);
  const [playing, setPlaying] = useState<string | null>(null);
  const jobQ = useSetupJob();
  const setupJob = jobQ.data?.state === "running" ? jobQ.data : null;
  const { run: once, busy: isBusy } = useActions();
  const key = (what: string) => `sounds:${target}:${what}`;
  const installing = isBusy(key("install-music"));
  // one track change at a time
  const busy = useActivity().some(([k]) => k.startsWith(key("track:")));
  const audio = useRef<HTMLAudioElement | null>(null);
  const seen = useRef(new Set<string>());

  const load = useCallback(async () => {
    let cancelled = false;
    const [s, p] = await Promise.all([
      getJson<Data>("/api/sounds").catch((e) => {
        cancelled ||= isAbort(e);
        return { error: tt("unreachable") } as Data;
      }),
      getJson<Packs>("/api/sounds/packs").catch(() => null),
    ]);
    // another server was opened meanwhile: this answer isn't for this page any more
    if (cancelled) return;
    setD(s);
    setPacksFailed(!p || !!p.error);
    if (p && !p.error) {
      // finished jobs from before this page opened aren't news
      setPacks((old) => {
        if (!old) p.jobs.forEach((j) => !busyState(j.state) && seen.current.add(j.id));
        return p;
      });
    }
  }, []);

  // a different game or server: start over
  useEffect(() => {
    setD(null);
    setPacks(null);
    setPacksFailed(false);
    setChanged(false);
    setRestarted(false);
    stop();
    load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [target, load]);

  useEffect(() => () => audio.current?.pause(), []);

  // follow pack downloads while any run
  const packBusy = !!packs?.jobs.some((j) => busyState(j.state));
  usePoll(async () => {
    const p = await getJson<Packs>("/api/sounds/packs").catch(() => null);
    if (!p || p.error) return;
    setPacks(p);
    let music = false;
    for (const j of p.jobs) {
      if (!busyState(j.state) && !seen.current.has(j.id)) {
        seen.current.add(j.id);
        toast(j.message ? serverText(j, "message") : j.state === "done" ? tt("installed") : tt("packs.installFailed"), j.state === "error");
        if (j.id.startsWith("roundsound-") && j.state === "done") music = true;
      }
    }
    if (music) {
      setChanged(true);
      load();
    }
  }, 1200, [], packBusy);

  function stop() {
    audio.current?.pause();
    setPlaying(null);
  }

  const fileUrl = (pool: string, t: Track) =>
    `/api/sounds/file?pool=${pool}&name=${encodeURIComponent(t.name)}&off=${t.on ? 0 : 1}${target !== "local" ? `&target=${encodeURIComponent(target)}` : ""}`;

  const play = (pool: string, t: Track) => {
    const key = `${pool}/${t.on ? "" : "off/"}${t.name}`;
    if (playing === key) return stop();
    if (!audio.current) {
      audio.current = new Audio();
      audio.current.onended = () => setPlaying(null);
    }
    const a = audio.current;
    a.onerror = () => {
      setPlaying(null);
      toast(tt("previewFailed"), true);
    };
    a.src = fileUrl(pool, t);
    a.play().then(() => setPlaying(key)).catch(() => setPlaying(null));
  };

  const track = async (body: Record<string, unknown>, label: string, done?: string) => {
    if (busy) return;
    await once(key(`track:${body.pool}/${body.off ? "off/" : ""}${body.name}`), async () => {
      const r = await postJson<Reply>("/api/sounds/track", body).catch(failed);
      if (r.error) return toast(serverText(r), true);
      if (done) toast(done);
      setChanged(true);
      load();
    }, label);
  };

  const remove = async (pool: string, t: Track) => {
    if (!(await ask(t.pack ? tt("removeTrackPackAsk", { name: t.name, pack: t.pack }) : tt("removeTrackAsk", { name: t.name }), { ok: tt("remove"), danger: true }))) return;
    stop();
    track({ action: "remove", pool, name: t.name, off: !t.on }, tr("sounds:removingName", { name: t.name }), tr("sounds:removed"));
  };

  const add = (pool: string) => once(key(`add:${pool}`), async () => {
    const r = await postJson<Reply>("/api/sounds/add", { pool }).catch(failed);
    if (r.cancelled) return;
    if (r.error) return toast(serverText(r), true);
    const n = r.added?.length ?? 0;
    if (n) {
      toast(tt("addedTracks", { count: n }));
      setChanged(true);
    }
    for (const note of serverList(r)) toast(note, true);
    load();
  }, tt("music.addingLong"));

  const setAddon = (id: "roundmusic" | "quakesounds", on: boolean, name: string) => once(key(`addon:${id}`), async () => {
    const r = await postJson<Reply>("/api/sounds/addon", { id, on }).catch(failed);
    if (r.error) return toast(serverText(r), true);
    toast(tt(`${on ? "on" : "off"}${r.how === "live" ? "Restart" : "NextMap"}`, { name }));
    if (r.how === "live") setChanged(true);
    load();
  }, tr(`sounds:turning.${id}.${on ? "on" : "off"}`));

  const setAnnouncer = (which: string) => once(key("announcer"), async () => {
    const r = await postJson<Reply>("/api/sounds/announcer", { which }).catch(failed);
    if (r.error) return toast(serverText(r), true);
    toast(tt("quake.announcerChanged"));
    load();
  }, tt("quake.changingAnnouncer"));

  const installMusic = () => once(key("install-music"), async () => {
    if (!d) return;
    const r = await postJson<Reply>("/api/setup/install", { hl: d.hl, games: [d.game], components: ["addon-roundmusic"] }).catch(failed);
    if (r.error) return toast(serverText(r), true);
    const j = await waitForSetupJob();
    if (!j) toast(tt("music.lostTrack"), true);
    else toast(j.state === "done" ? tt("music.installed") : serverText(j) || tt("music.installStopped"), j.state === "error");
    load();
  }, tt("music.installingLong"));

  const packAction = async (p: Pack, action: "install" | "remove") => {
    if (isBusy(key(`pack:${p.id}`))) return;
    if (action === "remove") {
      const what = p.kind === "music" ? tt("packs.tracksDeleted") : tt("packs.originalsBack");
      if (!(await ask(tt("removePackAsk", { name: p.name, what }), { ok: tt("remove"), danger: true }))) return;
    }
    await once(key(`pack:${p.id}`), () => packStep(p, action), `${action === "remove" ? "Removing" : "Installing"} ${p.name}…`);
  };
  const packStep = async (p: Pack, action: "install" | "remove") => {
    const r = await postJson<Reply>("/api/sounds/pack", { id: p.id, action }).catch(failed);
    if (r.error) return toast(serverText(r), true);
    if (action === "remove") {
      toast(tr("sounds:removedName", { name: p.name }));
      if (p.kind === "music") setChanged(true);
    }
    load();
  };

  if (!d || d.error)
    return (
      <div className="stack sounds">
        <SectionHead title={tt("sounds")} />
        {d?.error ? <LoadError text={serverText(d)} onRetry={() => { setD(null); load(); }} /> : <Skeleton />}
      </div>
    );
  const m = d.music;
  // texts about where the sounds go: <key> for your game, <key>Server for a server
  const w = (k: string) => tt(d.dedicated ? `${k}Server` : k);
  const now = setupJob?.steps.find((s) => s.state === "running");
  const count = m.pools.reduce((n, p) => n + p.on, 0);
  // setting up happens on Mods: a button for your own game, words for a server (its own Mods tab)
  const toMods = !ON_THIS_COMPUTER
    ? <p className="muted">{SETUP_ON_COMPUTER}</p>
    : target === "local"
      ? <div className="row"><button className="btn" onClick={() => go("mods")}>{tt("setUpInMods")}</button></div>
      : null;

  return (
    <div className="stack sounds">
      <SectionHead docs="sounds" title={tt("sounds")} note={w("pageNote")}>
        {/* (your own game: more from GameBanana, like Maps and Skins & models) */}
        {target === "local" && <button className="btn" onClick={() => useNav.getState().go("more", "sounds")}>{tt("getSounds")}</button>}
      </SectionHead>

      {changed && (live ? (
        <Banner action={<BusyButton className="btn primary" busy={isBusy(key("restartmap"))} label={tt("restartMap")} busyLabel={tt("restarting")} onClick={() => once(key("restartmap"), () => run("gm_restartmap").then((ok) => {
          if (!ok) return;
          setChanged(false);
          setRestarted(true);
          if (target !== "local") reloadServers();
        }), tt("restartingMap"))} />}>
          {tt("nextMapNote")}
        </Banner>
      ) : (
        <Banner>{tt("appliesNextStart")}</Banner>
      ))}

      {/* its parts down the left (inside a server's page: under its Sounds) */}
      <SideNav className="sounds-nav" viewClassName="stack" label={tt("sectionsLabel")} current={tab} onPick={(id) => setTab(id as SoundTab)} groups={[{ id: "sounds", items: SOUND_TABS().filter(([t]) => (t !== "packs" || !isSharedId(target)) && (t !== "yours" || target === "local")).map(([id, label]) => ({ id, label })) }]}>

      {/* ---- round-end music ---- */}
      {tab === "music" && (
      <section className="stack-tight">
        <div className="row between sounds-head">
          <div>
            <h3>{tt("roundEndMusic")}</h3>
            <p className="muted measure">{tt("music.intro")}</p>
          </div>
          {m.installed && (
            <label className="sounds-switch">
              <span>{m.on ? tt("switch.on") : tt("switch.off")}</span>
              <Switch on={m.on} label={tt("roundEndMusic")} disabled={isBusy(key("addon:roundmusic"))} onChange={(v) => setAddon("roundmusic", v, tt("roundEndMusic"))} />
            </label>
          )}
        </div>

        {installing && <SteamProgress value={setupJob?.progress ?? 0} title={tt("music.installingLong")} text={now ? stepText(now) : tt("gettingReady")} />}

        {!m.installed && !installing && (
          <div className="panel">
            <h3>{w("musicNotInstalled")}</h3>
            {d.setup ? (
              <>
                <p className="muted measure">{tt("music.freeTracks")}</p>
                {isSharedId(target) ? (
                  <p className="muted">{tt("music.ownerInstalls")}</p>
                ) : ON_THIS_COMPUTER ? (
                  <div className="row"><BusyButton className="btn primary" busy={installing} label={tt("music.install")} busyLabel={tt("installing")} onClick={installMusic} /></div>
                ) : (
                  <p className="muted">{SETUP_ON_COMPUTER}</p>
                )}
              </>
            ) : (
              <>
                <p className="muted measure">{target !== "local" ? tt("setUpFirstServer") : d.dedicated ? tt("setUpFirstThisServer") : tt("setUpFirst")}</p>
                {toMods}
              </>
            )}
          </div>
        )}

        {m.installed && !m.on && <p className="muted">{tt("music.addonOff")}</p>}

        {(m.installed || count > 0) && (
          <>
            <p className={m.total > m.warn_total ? "err-text" : "muted"}>
              {tt("tracksOn", { count, size: size(m.total) })} {m.total > m.warn_total
                ? tt("music.tooBig")
                : tt("friendsDownload", { size: size(m.good) })}
              {m.fallback ? ` ${tt("czAlsoPlays", { count: m.fallback })}` : ""}
            </p>
            {!ON_THIS_COMPUTER && <p className="muted">{tt("music.computerOnly")}</p>}
            <div className="sound-pools">
              {m.pools.map((p) => (
                <div className="panel sound-pool" key={p.id}>
                  <div className="row between">
                    <div>
                      <h3 className={`pool-${p.id}`}>{poolLabel(p)}</h3>
                      <p className="muted small-note">{POOL_NOTE()[p.id]}</p>
                    </div>
                    {ON_THIS_COMPUTER && !isSharedId(target) && <BusyButton busy={isBusy(key(`add:${p.id}`))} label={tt("music.add")} busyLabel={tt("adding")} onClick={() => add(p.id)} />}
                  </div>
                  {p.over && <p className="err-text small-note">{tt("overLimit", { count: p.on, limit: m.limit })}</p>}
                  {p.tracks.length === 0 ? (
                    <p className="muted small-note">{tt("music.noTracks")}</p>
                  ) : (
                    <ul className="track-list">
                      {p.tracks.map((t) => {
                        const key = `${p.id}/${t.on ? "" : "off/"}${t.name}`;
                        return (
                          <li key={key} className={t.on ? "" : "off"}>
                            <button className={`track-play${playing === key ? " on" : ""}`} aria-label={playing === key ? tr("sounds:stopName", { name: t.name }) : tr("sounds:playName", { name: t.name })} onClick={() => play(p.id, t)}>
                              {playing === key ? (
                                <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><rect x="3" y="3" width="10" height="10" fill="currentColor" /></svg>
                              ) : (
                                <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M4 2.5v11l9-5.5z" fill="currentColor" /></svg>
                              )}
                            </button>
                            <div className="track-info">
                              <span className="track-name">{t.name}</span>
                              <small className={t.size > m.good ? "warn" : ""}>
                                {size(t.size)} · {t.kind}{t.pack ? ` · ${t.pack}` : ""}{t.on ? "" : tr("sounds:offSuffix")}
                              </small>
                              {t.problem && <small className="err-text">{serverText(t, "problem")}</small>}
                            </div>
                            <div className="track-actions">
                              <select
                                aria-label={tr("sounds:moveName", { name: t.name })}
                                value=""
                                disabled={busy}
                                onChange={(e) => e.target.value && track({ action: "move", pool: p.id, name: t.name, off: !t.on, to: e.target.value }, tr("sounds:movingName", { name: t.name }), tr("sounds:moved"))}
                              >
                                <option value="">{tt("moveTo")}</option>
                                {m.pools.filter((o) => o.id !== p.id).map((o) => <option key={o.id} value={o.id}>{poolLabel(o)}</option>)}
                              </select>
                              <Switch on={t.on} label={t.on ? tr("sounds:nameOn", { name: t.name }) : tr("sounds:nameOff", { name: t.name })} disabled={busy} onChange={(v) => track({ action: v ? "on" : "off", pool: p.id, name: t.name, off: !t.on }, v ? tr("sounds:turningOn", { name: t.name }) : tr("sounds:turningOff", { name: t.name }))} />
                              {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={isBusy(`sounds:${target}:track:${key}`)} disabled={busy} label={tt("remove")} busyLabel={tt("removing")} onClick={() => remove(p.id, t)} />}
                            </div>
                          </li>
                        );
                      })}
                    </ul>
                  )}
                </div>
              ))}
            </div>
            <p className="muted small-note measure">{tt("formats", { size: size(m.max) })}</p>
          </>
        )}
      </section>
      )}

      {/* ---- quake sounds ---- */}
      {tab === "quake" && (
      <section className="panel">
        <div className="row between sounds-head">
          <div>
            <h3>{tt("quakeSounds")}</h3>
            <p className="muted measure">
              {tt("quakeIntro")}
              {" "}{d.quake.installed ? tt("quakeNextMap") : target === "local" ? tt("quakeSetUp") : tt("quakeSetUpServer")}
            </p>
            {!d.quake.installed && toMods}
          </div>
          {d.quake.installed && (
            <label className="sounds-switch">
              <span>{d.quake.on ? tt("switch.on") : tt("switch.off")}</span>
              <Switch on={d.quake.on} label={tr("sounds:quakeSounds")} disabled={isBusy(key("addon:quakesounds"))} onChange={(v) => setAddon("quakesounds", v, tr("sounds:quakeSounds"))} />
            </label>
          )}
        </div>
        {d.quake.installed && (
          <div className="setting">
            <span className="name">{tr("sounds:announcer")}<span className="note">{tr("sounds:quake.announcerNote")}</span></span>
            <Segmented values="classic alt" labels={[tr("sounds:quake.takesClassic"), tr("sounds:quake.takesAlt")]} current={d.announcer ?? "classic"} label={tr("sounds:announcer")} disabled={isBusy(key("announcer"))} onPick={setAnnouncer} />
          </div>
        )}
      </section>
      )}

      {/* ---- sound packs ---- */}
      {tab === "packs" && (
      <section>
        <SectionHead
          title={tr("sounds:packs.title")}
          note={d.dedicated ? tt("packsNoteServer") : tt("packsNote")}
        />
        {!ON_THIS_COMPUTER && packs?.packs.some((p) => p.installed) && <p className="muted small-note">{tr("sounds:packs.computerOnly")}</p>}
        {!packs && packsFailed ? (
          <LoadError text={tr("sounds:packs.loadFailed")} onRetry={load} />
        ) : !packs ? (
          <Skeleton rows={2} />
        ) : (
          <div className="sound-packs">
            {packs.packs.map((p) => {
              const job = packs.jobs.find((j) => j.mod === p.id && busyState(j.state));
              return (
                <div className="panel sound-pack" key={p.id}>
                  <div className="row">
                    <span className="tag">{p.kind === "music" ? tr("sounds:roundEndMusic") : tr("sounds:packs.replacesGame")}</span>
                    {p.installed && <span className="tag ok">{tr("sounds:installed")}</span>}
                  </div>
                  <h3>{p.name}</h3>
                  <p className="muted small-note">{tr("sounds:byAuthor", { author: p.author })}</p>
                  <p className="pack-about">{shownAs(`sounds:packs.about.${p.id}`, p.about)}</p>
                  {p.note && !p.installed && <p className="err-text small-note">{shownAs("sounds:packs.noQuakeFiles", p.note)}</p>}
                  {p.kind === "music" && !m.installed && !p.installed && <p className="muted small-note">{tr("sounds:needsMusicAddon")}</p>}
                  <div className="row pack-actions">
                    {job ? (
                      <span className="muted">{serverText(job, "message")}{job.size ? ` ${fmtPercent((job.got / job.size) * 100, 0)}` : ""}</span>
                    ) : p.installed ? (
                      ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={isBusy(key(`pack:${p.id}`))} label={tr("sounds:remove")} busyLabel={tr("sounds:removing")} onClick={() => packAction(p, "remove")} />
                    ) : (
                      <BusyButton className="btn primary" busy={isBusy(key(`pack:${p.id}`))} label={tr("sounds:install")} busyLabel={tr("sounds:installing")} onClick={() => packAction(p, "install")} />
                    )}
                    <a className="btn" href={p.url} target="_blank" rel="noreferrer">{tr("sounds:openOnGamebanana")}</a>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
      )}

      {/* ---- sounds downloaded from Get more, which change only what you hear in your own game ---- */}
      {tab === "yours" && target === "local" && (
        <MyContent
          kinds={["sounds"]}
          title={tr("sounds:own.title")}
          note={tr("sounds:own.note")}
          empty={tr("sounds:own.none")}
        />
      )}
      </SideNav>
    </div>
  );
}
