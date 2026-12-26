// Crosshair & config builder: the player's own settings for Counter-Strike 1.6 and Condition
// Zero (crosshair, keys, mouse, connection, HUD), with the crosshair drawn live as the game
// draws it. Saved in userconfig.cfg, which the game runs after its own config.cfg every time it
// starts; the player's own lines there stay as they are, and the old file is kept first.
// Unsaved choices stay: what's read again (the window coming back, the game writing its config)
// starts the page over only when nothing here is unsaved, else a note offers it; leaving asks first.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { Banner, Info, LoadError, Segmented, Sheet, Switch, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { Loading, Row, Rows } from "../common";
import { ActionBar } from "../common/ActionBar";
import { errorText, useBusy } from "../common/api";
import { ACTIONS, ALL_ACTIONS, COLOURS, commandWords, keyFromCode, keyLabel, MOUSE, NET, PRESETS, RESERVED } from "./catalog";
import { CrosshairPreview, CrosshairSwatch, type Motion } from "./Crosshair";
import { cfgStatus, previewCfg, removeCfg, restoreCfg, saveCfg, setVideo, videoStatus, type Bind, type Choice, type GameCfg, type VideoMode } from "./playercfgApi";
import { ResolutionRow, sameMode, startMode } from "./Resolution";
import "./playercfg.css";
import { serverText, tr, Trans, type Vars } from "../../../i18n";
import { useDirty, useSaveOnQuit } from "../../../store";
import { useAppInfo } from "../../../queries";
import { NoGameHelp } from "../../NoGameHelp";
const tx = (k: string, v?: Vars) => tr(k, v, "playercfg");

const toHex = (c: string) =>
  "#" +
  c
    .split(/\s+/)
    .slice(0, 3)
    .map((n) => Math.max(0, Math.min(255, Number(n) || 0)).toString(16).padStart(2, "0"))
    .join("");
const fromHex = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) || 0).join(" ");

/** A number with a slider beside it. */
function NumberField({ value, onChange, min, max, step, label, unit }: { value: string; onChange: (v: string) => void; min: number; max: number; step: number; label: string; unit?: string }) {
  const n = value == null || String(value).trim() === "" ? NaN : Number(value);
  return (
    <span className="pc-num">
      <input type="range" min={min} max={max} step={step} value={Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : min} aria-label={label} onChange={(e) => onChange(e.target.value)} />
      {/* (any number in range, as typed in the game's console: a sensitivity of 1.125 stays 1.125) */}
      <NumBox className="nsl-fill pc-num-box" value={n} min={min} max={max} step={step} snap={0} digits={step < 1 ? 4 : 0} label={tx("number", { label })} onChange={(v) => onChange(String(v))} />
      {unit && <span className="muted">{unit}</span>}
    </span>
  );
}

/** A key button: shows the key, or waits for one to be pressed (keyboard, mouse, wheel). */
function KeyPick({ value, onPick, onClear, label }: { value: string | undefined; onPick: (k: string) => void; onClear: () => void; label: string }) {
  const [waiting, setWaiting] = useState(false);
  const btn = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (!waiting) return;
    const done = (k: string | null) => {
      setWaiting(false);
      if (k) onPick(k);
    };
    const key = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.code === "Escape") return done(null);
      done(keyFromCode(e.code));
    };
    const mouse = (e: MouseEvent) => {
      // the click that started waiting isn't a pick
      if (e.target === btn.current && e.button === 0) return;
      e.preventDefault();
      done(MOUSE[e.button] ?? null);
    };
    const wheel = (e: WheelEvent) => {
      e.preventDefault();
      done(e.deltaY < 0 ? "mwheelup" : "mwheeldown");
    };
    const menu = (e: MouseEvent) => e.preventDefault();
    window.addEventListener("keydown", key, true);
    window.addEventListener("mousedown", mouse, true);
    window.addEventListener("wheel", wheel, { capture: true, passive: false });
    window.addEventListener("contextmenu", menu, true);
    return () => {
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("mousedown", mouse, true);
      window.removeEventListener("wheel", wheel, true);
      window.removeEventListener("contextmenu", menu, true);
    };
  }, [waiting, onPick]);
  return (
    <span className="pc-key">
      <button ref={btn} type="button" className={`btn small pc-key-btn${waiting ? " waiting" : ""}`} aria-label={tx("pressChooseKey", { label, key: value ? keyLabel(value) : tx("noKey") })} onClick={() => setWaiting((w) => !w)}>
        {waiting ? tx("pressKey") : value ? keyLabel(value) : tx("chooseKey")}
      </button>
      {value && !waiting && (
        <button type="button" className="btn small quiet" aria-label={tx("takeKeyOff", { label })} title={tx("takeKeyOffAlt")} onClick={onClear}>
          ×
        </button>
      )}
    </span>
  );
}

type Tab = "crosshair" | "keys" | "mouse" | "network" | "video";
const TABS = (): [Tab, string][] => ([
  ["crosshair", tx("crosshair")],
  ["keys", tx("keys")],
  ["mouse", tx("mouse")],
  ["network", tx("network")],
  ["video", tx("videoHud")],
]);
const TAB_KEY = "ls-tools-playercfg-tab";
const firstTab = (): Tab => {
  try {
    const t = localStorage.getItem(TAB_KEY) as Tab | null;
    return t && TABS().some(([id]) => id === t) ? t : "crosshair";
  } catch {
    return "crosshair";
  }
};

function same(a: Choice, b: Choice) {
  return JSON.stringify(a.settings) === JSON.stringify(b.settings) && JSON.stringify([...a.binds].sort((x, y) => x.action.localeCompare(y.action))) === JSON.stringify([...b.binds].sort((x, y) => x.action.localeCompare(y.action)));
}

function startChoice(g: GameCfg): Choice {
  return { settings: { ...g.current }, binds: g.ours.binds.map((b) => ({ ...b })) };
}

export default function PlayerConfig() {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const status = useQuery({ queryKey: ["tools", "playercfg"], queryFn: ({ signal }) => cfgStatus(signal) });
  // the game's resolution (Video and HUD): its own setting, shared by both games
  const video = useQuery({ queryKey: ["tools", "playercfg", "video"], queryFn: ({ signal }) => videoStatus(signal), retry: 0 });
  const [vid, setVid] = useState<VideoMode | null>(null);
  const [vidStart, setVidStart] = useState<VideoMode | null>(null);
  const games = status.data?.games ?? [];
  const [gameId, setGameId] = useState<string | null>(null);
  // (the game picked here, else the one the app is on: CZ chosen opens CZ's config, cz-pass Z-13)
  const appGame = useAppInfo().data?.game?.id;
  const game = games.find((g) => g.game === gameId) ?? games.find((g) => g.game === appGame) ?? games[0];
  const [choice, setChoice] = useState<Choice | null>(null);
  const [start, setStart] = useState<Choice | null>(null);
  const [motion, setMotion] = useState<Motion>("still");
  const [res, setRes] = useState("1024");
  const [zoom, setZoom] = useState(2);
  const [lines, setLines] = useState<string[] | null>(null);
  const [lineError, setLineError] = useState<string | null>(null);
  const { working, run } = useBusy();
  const [tab, setTab] = useState<Tab>(firstTab);
  const [showLines, setShowLines] = useState(false);
  const pickTab = (t: Tab) => {
    setTab(t);
    try {
      localStorage.setItem(TAB_KEY, t);
    } catch {
      /* remembered only while it can be */
    }
  };
  // arrows, Home and End move between the tabs
  const tabKeys = (e: ReactKeyboardEvent<HTMLButtonElement>) => {
    const i = TABS().findIndex(([id]) => id === tab);
    const to = e.key === "ArrowRight" ? i + 1 : e.key === "ArrowLeft" ? i - 1 : e.key === "Home" ? 0 : e.key === "End" ? TABS().length - 1 : null;
    if (to === null) return;
    e.preventDefault();
    const t = TABS()[(to + TABS().length) % TABS().length][0];
    pickTab(t);
    document.getElementById(`pc-tab-${t}`)?.focus();
  };

  /** the game the page's choices started from */
  const base = useRef<string | null>(null);
  /** the next answer is this page's own save, take out or put back (or Reset to default) */
  const take = useRef(false);
  /** what's on disk changed while there were unsaved choices: shown, not loaded over them */
  const [onDisk, setOnDisk] = useState<Choice | null>(null);
  const begin = (c: Choice, g: string) => {
    base.current = g;
    setChoice(c);
    setStart(c);
    setOnDisk(null);
  };
  // a fresh start when the game changes, or what's on disk changes and nothing here is unsaved
  useEffect(() => {
    if (!game) return;
    const c = startChoice(game);
    const unsaved = !!choice && !!start && !same(choice, start);
    if (take.current || base.current !== game.game || !unsaved) {
      take.current = false;
      begin(c, game.game);
    } else if (start && !same(c, start)) setOnDisk(c);
  }, [game?.game, status.dataUpdatedAt]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    const restored = () => (take.current = true);
    window.addEventListener("ls-files-restored", restored);
    return () => window.removeEventListener("ls-files-restored", restored);
  }, []);
  // no game found: Look again or Choose the game folder (NoGameHelp) reads it again here too
  const app = useAppInfo();
  const noGame = status.isSuccess && games.length === 0;
  useEffect(() => {
    if (noGame && app.dataUpdatedAt) void status.refetch();
  }, [app.dataUpdatedAt]); // eslint-disable-line react-hooks/exhaustive-deps

  // the lines a save would write, a moment after a change
  useEffect(() => {
    if (!game || !choice) return;
    let live = true;
    const t = setTimeout(async () => {
      const r = await previewCfg(game.game, choice);
      if (!live) return;
      setLineError(r.error ? serverText(r) : null);
      setLines(r.error ? null : (r.lines ?? []));
    }, 250);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [game, choice]);

  // (what's read again starts the resolution over only when it isn't changed here)
  useEffect(() => {
    if (!video.data) return;
    const m = startMode(video.data);
    if (!vid || !vidStart || sameMode(vid, vidStart) || !m) {
      setVid(m);
      setVidStart(m);
    }
  }, [video.dataUpdatedAt]); // eslint-disable-line react-hooks/exhaustive-deps
  const cfgDirty = !!choice && !!start && !same(choice, start);
  const vidDirty = !!vid && !!vidStart && !sameMode(vid, vidStart);
  const dirty = cfgDirty || vidDirty;
  useDirty("playercfg", dirty);
  const saveRef = useRef<() => Promise<boolean>>(async () => false);
  useSaveOnQuit("playercfg", () => saveRef.current());

  // shooting in the preview: the crosshair opens, then settles
  useEffect(() => {
    if (motion !== "shoot") return;
    const t = setTimeout(() => setMotion("still"), 900);
    return () => clearTimeout(t);
  }, [motion]);

  if (status.isPending) return <Loading text={tx("readingGamesSettings")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldntReadSettings"))} onRetry={() => status.refetch()} />;
  if (!game || !choice) return <NoGameHelp title={tx("noGameFound")} need={tx("couldntFindCounterStrike")} />;

  const s = choice.settings;
  const set = (k: string, v: string) => setChoice((c) => (c ? { ...c, settings: { ...c.settings, [k]: v } } : c));
  const setMany = (vals: Record<string, string>) => setChoice((c) => (c ? { ...c, settings: { ...c.settings, ...vals } } : c));
  const on = (k: string) => s[k] === "1";
  const toggle = (k: string) => (v: boolean) => set(k, v ? "1" : "0");
  const keyOf = (action: string) => choice.binds.find((b) => b.action === action)?.key;
  const setKey = (action: string, key: string | null) =>
    setChoice((c) => {
      if (!c) return c;
      // one job per key: the key leaves whatever else had it
      const binds: Bind[] = c.binds.filter((b) => b.action !== action && b.key !== key);
      if (key) binds.push({ key, action });
      return { ...c, binds };
    });
  const presetOn = PRESETS().find((p) => Object.entries(p.values).every(([k, v]) => s[k] === v))?.id ?? "";
  const netOn = NET().find((p) => Object.entries(p.values).every(([k, v]) => Number(s[k]) === Number(v)))?.id ?? "";

  const after = (r: { error?: string; message?: string; status?: GameCfg }, fallback: string) => {
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    toast(serverText(r, "message") || fallback);
    take.current = true;
    void qc.invalidateQueries({ queryKey: ["tools", "playercfg"] });
    return true;
  };
  const save = async () =>
    (await run(tx("busy.saving"), async () => {
      if (vidDirty && vid) {
        const r = await setVideo(vid);
        if (r.error) {
          toast(serverText(r), true);
          return false;
        }
        setVidStart(vid);
        qc.setQueryData(["tools", "playercfg", "video"], r);
        if (!cfgDirty) {
          toast(serverText(r, "message") || tx("saved"));
          return true;
        }
      }
      return after(await saveCfg(game.game, choice), tx("saved"));
    })) === true;
  saveRef.current = save;
  const takeOut = async () => {
    if (!(await ask(tx("takeBuildersSettingsOwn", { label: game.label }), { ok: tx("take") }))) return;
    await run(tx("taking"), async () => after(await removeCfg(game.game), tx("taken")));
  };
  const putBack = async () => {
    if (!(await ask(tx("putBackUserconfigCfg", { label: game.label }), { ok: tx("putBack") }))) return;
    await run(tx("puttingBack"), async () => after(await restoreCfg(game.game), tx("putBackAlt")));
  };

  const keyRow = (a: (ReturnType<typeof ALL_ACTIONS>)[number]) => {
    const k = keyOf(a.id);
    const was = k ? game.binds[k] : undefined;
    const reserved = !!k && RESERVED.includes(k);
    const note = reserved ? tx(`reserved.${k}`, { keyLabel: keyLabel(k!) }) : was && !game.ours.binds.some((b) => b.key === k) ? tx("replaces", { keyLabel: keyLabel(k!), commandWords: commandWords(was) }) : a.note;
    return (
      <Row key={a.id} name={a.label} note={<span className={reserved ? "pc-warn" : undefined}>{note}</span>}>
        <KeyPick value={k} label={a.label} onPick={(key) => setKey(a.id, key)} onClear={() => setKey(a.id, null)} />
      </Row>
    );
  };

  const tabBody: Record<Tab, JSX.Element> = {
    crosshair: (
      <Rows bare>
        <Row name={tx("showCrosshair")}>
          <Switch on={on("crosshair")} onChange={toggle("crosshair")} label={tx("showCrosshair")} />
        </Row>
        <Row name={tx("color")}>
          <span className="pc-swatches">
            {COLOURS.map(([name, c]) => (
              <button key={c} type="button" className="pc-swatch" style={{ background: toHex(c) }} aria-pressed={s.cl_crosshair_color === c} aria-label={tx(`swatch.${name}`)} title={tx(`swatch.${name}`)} onClick={() => set("cl_crosshair_color", c)} />
            ))}
            {/* any other color: a "+" box (the picked color shows in it), not another swatch */}
            <label className="pc-custom" title={tx("custom")} data-on={!COLOURS.some(([, c]) => c === s.cl_crosshair_color) || undefined} style={COLOURS.some(([, c]) => c === s.cl_crosshair_color) ? undefined : { background: toHex(s.cl_crosshair_color) }}>
              <span aria-hidden="true">+</span>
              <input type="color" value={toHex(s.cl_crosshair_color)} aria-label={tx("customColor")} onChange={(e) => set("cl_crosshair_color", fromHex(e.target.value))} />
            </label>
          </span>
        </Row>
        <Row name={tx("size")} info={tx("autoPicksScreenSize")}>
          <Segmented label={tx("size")} values="auto small medium large" labels={[tx("sizeAuto"), tx("sizeSmall"), tx("sizeMedium"), tx("sizeLarge")].join("|")} current={s.cl_crosshair_size} onPick={(v) => set("cl_crosshair_size", v)} />
        </Row>
        <Row name={tx("seeThrough")} note={tx("blendsPictureOffSolid")}>
          <Switch on={on("cl_crosshair_translucent")} onChange={toggle("cl_crosshair_translucent")} label={tx("seeThrough")} />
        </Row>
        <Row name={tx("moves")} note={tx("opensWhileRunJump")}>
          <Switch on={on("cl_dynamiccrosshair")} onChange={toggle("cl_dynamiccrosshair")} label={tx("moves")} />
        </Row>
        <Row name={tx("whileWatchingOthers")} note={tx("showsCrosshairSpectate")}>
          <Switch on={on("cl_observercrosshair")} onChange={toggle("cl_observercrosshair")} label={tx("whileWatchingOthers")} />
        </Row>
      </Rows>
    ),
    keys: (
      <>
        <p className="muted pc-hint">{tx("pressKeysButtonKey")}</p>
        {ACTIONS().map((g) => (
          <section key={g.title} className="pc-group">
            <h4>{g.title}</h4>
            <Rows bare>{g.actions.map(keyRow)}</Rows>
          </section>
        ))}
      </>
    ),
    mouse: (
      <Rows bare>
        <Row name={tx("sensitivity")} info={tx("farViewTurnsMove")}>
          <NumberField label={tx("sensitivity")} value={s.sensitivity} min={0.1} max={10} step={0.05} onChange={(v) => set("sensitivity", v)} />
        </Row>
        <Row name={tx("zoomedSensitivity")} info={tx("zoomedSensitivityInfo")}>
          <NumberField label={tx("zoomedSensitivity")} value={s.zoom_sensitivity_ratio} min={0.1} max={3} step={0.05} onChange={(v) => set("zoom_sensitivity_ratio", v)} />
        </Row>
        <Row name={tx("rawMouseInput")} note={tx("readsMouseDirectlyWithout")}>
          <Switch on={on("m_rawinput")} onChange={toggle("m_rawinput")} label={tx("rawMouseInput")} />
        </Row>
        <Row name={tx("smoothMouse")} note={tx("averagesMovementOverTwo")}>
          <Switch on={on("m_filter")} onChange={toggle("m_filter")} label={tx("smoothMouse")} />
        </Row>
      </Rows>
    ),
    network: (
      <>
        <div className="pc-net-cards" role="group" aria-label={tx("connection")}>
          {NET().map((n) => (
            <button key={n.id} type="button" className={`pc-card small${netOn === n.id ? " on" : ""}`} aria-pressed={netOn === n.id} onClick={() => setMany(n.values)}>
              <strong>{n.label}</strong>
              <span className="muted">
                <Trans t={tx} k="rateS" vars={{ rate: n.values.rate, cl_updaterate: n.values.cl_updaterate }} />
              </span>
            </button>
          ))}
        </div>
        <p className="muted pc-hint">{tx("muchGameSendsAsks")}</p>
        <h4>{tx("setting")}</h4>
        <Rows bare>
          <Row name={tx("rate")} note={tx("bytesSecondServerMay")}>
            <NumberField label={tx("rate")} value={s.rate} min={2500} max={100000} step={500} onChange={(v) => set("rate", v)} />
          </Row>
          <Row name={tx("updatesSecond")} note={tx("clUpdaterateOftenServer")}>
            <NumberField label={tx("updatesSecond")} value={s.cl_updaterate} min={10} max={128} step={1} onChange={(v) => set("cl_updaterate", v)} />
          </Row>
          <Row name={tx("commandsSecond")} note={tx("clCmdrateOftenSend")}>
            <NumberField label={tx("commandsSecond")} value={s.cl_cmdrate} min={10} max={128} step={1} onChange={(v) => set("cl_cmdrate", v)} />
          </Row>
          <Row name={tx("smoothing")} info={tx("exInterpFarBehind")}>
            <NumberField label={tx("smoothing")} value={s.ex_interp} min={0} max={0.1} step={0.01} unit="s" onChange={(v) => set("ex_interp", v)} />
          </Row>
        </Rows>
      </>
    ),
    video: (
      <>
        {video.data && !video.data.error && (
          <Rows bare>
            <ResolutionRow v={video.data} pick={vid} onPick={setVid} />
          </Rows>
        )}
        <Rows bare>
          <Row name={tx("frameRateLimit")} info={tx("frameRateLimitInfo")}>
            <NumberField label={tx("frameRateLimit")} value={s.fps_max} min={30} max={1000} step={1} unit="fps" onChange={(v) => set("fps_max", v)} />
          </Row>
          <Row name={tx("showFramesSecond")}>
            <Switch on={on("cl_showfps")} onChange={toggle("cl_showfps")} label={tx("showFramesSecond")} />
          </Row>
          <Row name={tx("netGraph")} info={tx("pingFrameRateLoss")}>
            <Segmented label={tx("netGraph")} values="0 1 2 3" labels={[tx("netGraphOff"), "1", "2", "3"].join("|")} current={s.net_graph} onPick={(v) => set("net_graph", v)} />
          </Row>
          <Row name={tx("fastWeaponSwitch")} note={tx("numberKeysWheelSwitch")}>
            <Switch on={on("hud_fastswitch")} onChange={toggle("hud_fastswitch")} label={tx("fastWeaponSwitch")} />
          </Row>
          <Row name={tx("switchBetterWeaponsPick")}>
            <Switch on={on("_cl_autowepswitch")} onChange={toggle("_cl_autowepswitch")} label={tx("switchBetterWeaponsPick")} />
          </Row>
          <Row name={tx("namesMiddle")} note={tx("showsAimMiddleScreen")}>
            <Switch on={on("hud_centerid")} onChange={toggle("hud_centerid")} label={tx("namesMiddle")} />
          </Row>
          <Row name={tx("gunRightHand")}>
            <Switch on={on("cl_righthand")} onChange={toggle("cl_righthand")} label={tx("gunRightHand")} />
          </Row>
          <Row name={tx("solidRadar")} note={tx("solidRadarInsteadSee")}>
            <Switch on={on("cl_radartype")} onChange={toggle("cl_radartype")} label={tx("solidRadar")} />
          </Row>
          <Row name={tx("sameModelEveryone")} note={tx("onePlayerModelPer")}>
            <Switch on={on("cl_minmodels")} onChange={toggle("cl_minmodels")} label={tx("sameModelEveryone")} />
          </Row>
        </Rows>
        <h4>{tx("soundVoice")}</h4>
        <Rows bare>
          <Row name={tx("gameVolume")}>
            <NumberField label={tx("gameVolume")} value={s.volume} min={0} max={1} step={0.05} onChange={(v) => set("volume", v)} />
          </Row>
          <Row name={tx("voiceChat")} note={tx("hearOtherPlayersMicrophones")}>
            <Switch on={on("voice_enable")} onChange={toggle("voice_enable")} label={tx("voiceChat")} />
          </Row>
          <Row name={tx("voiceVolume")}>
            <NumberField label={tx("voiceVolume")} value={s.voice_scale} min={0} max={2} step={0.05} onChange={(v) => set("voice_scale", v)} />
          </Row>
        </Rows>
      </>
    ),
  };

  return (
    <div className="pc tl-page">
      {status.data?.running && <Banner>{tx("gameOpenReadsSettings")}</Banner>}
      {onDisk && (
        <Banner
          action={
            <span className="row pc-ondisk">
              <button type="button" className="btn" onClick={() => begin(onDisk, game.game)}>
                {tx("onDisk.reload")}
              </button>
              <button type="button" className="btn" onClick={() => {
                setStart(onDisk);
                setOnDisk(null);
              }}>
                {tx("onDisk.keep")}
              </button>
            </span>
          }
        >
          {tx("onDisk.text", { label: game.label })}
        </Banner>
      )}
      {game.overridden.length > 0 && <Banner><Trans t={tx} k="aLineOfYourOwn" vars={{ join: game.overridden.join(", ") }} /></Banner>}

      <div className="pc-layout">
        <aside className="pc-side">
          <section className="panel pc-stage" aria-label={tx("crosshairAlt")}>
            <div className="pc-stage-head">
              <h3>{tx("crosshairAlt")}</h3>
              <Info text={tx("drawnPixelPixelScreen")} />
              {games.length > 1 && (
                <span className="pc-game">
                  <Segmented label={tx("game")} values={games.map((g) => g.game)} labels={games.map((g) => (g.game === "czero" ? "CZ" : tx("cs")))} current={game.game} onPick={(v) => (dirty ? ask(tx("switchGameChangesHavent"), { ok: tx("switch") }).then((ok) => ok && setGameId(v)) : setGameId(v))} />
                </span>
              )}
            </div>
            <div className="pc-canvas-wrap">
              <CrosshairPreview colour={s.cl_crosshair_color} size={s.cl_crosshair_size} translucent={on("cl_crosshair_translucent")} dynamic={on("cl_dynamiccrosshair")} show={on("crosshair")} motion={motion} width={Number(res)} zoom={zoom} />
            </div>
            <div className="pc-stage-bar">
              <Segmented label={tx("youreDoing")} values="still run jump shoot" labels={[tx("motionStanding"), tx("motionRunning"), tx("motionJumping"), tx("motionShooting")].join("|")} current={motion} onPick={(v) => setMotion(v as Motion)} />
              <span className="pc-stage-bar-row">
                {/* named, so the numbers mean something (QA4-T2 UX-L2) */}
                <span className="pc-labelled">
                  <span className="muted">{tx("screen")}</span>
                  <Segmented label={tx("screenSize")} values="800 1024 1920" labels="800|1024|1920" current={res} onPick={setRes} />
                </span>
                <span className="pc-labelled">
                  <span className="muted">{tx("zoom")}</span>
                  <Segmented label={tx("zoom")} values="1 2" labels="1×|2×" current={String(zoom)} onPick={(v) => setZoom(Number(v))} />
                </span>
              </span>
            </div>
          </section>

          <section className="panel pc-presets-panel" aria-label={tx("presets")}>
            <div className="pc-stage-head">
              <h3>{tx("presets")}</h3>
              <Info text={tx("presetSetsCrosshairConnection")} />
            </div>
            <div className="pc-presets">
              {PRESETS().map((p) => (
                <button key={p.id} type="button" className={`pc-card${presetOn === p.id ? " on" : ""}`} aria-pressed={presetOn === p.id} title={p.note} onClick={() => setMany(p.values)}>
                  <CrosshairSwatch colour={p.values.cl_crosshair_color} size={p.values.cl_crosshair_size} translucent={p.values.cl_crosshair_translucent === "1"} show={p.values.crosshair !== "0"} />
                  <strong>{p.label}</strong>
                  <span className="muted">{p.note}</span>
                </button>
              ))}
            </div>
          </section>
        </aside>

        <div className="pc-main">
          <div className="pc-tabs" role="tablist" aria-label={tx("settings")}>
            {TABS().map(([id, label]) => (
              <button key={id} type="button" role="tab" id={`pc-tab-${id}`} aria-selected={tab === id} aria-controls="pc-tabpanel" tabIndex={tab === id ? 0 : -1} className="pc-tab" onClick={() => pickTab(id)} onKeyDown={tabKeys}>
                {label}
              </button>
            ))}
          </div>
          <section className="panel pc-section" role="tabpanel" id="pc-tabpanel" aria-labelledby={`pc-tab-${tab}`}>
            {tabBody[tab]}
          </section>
        </div>
      </div>

      {showLines && (
        <Sheet label={tx("getsSaved")} onClose={() => setShowLines(false)}>
          <h2>{tx("getsSaved")}</h2>
          <p className="muted"><Trans t={tx} k="theLinesLonerStrikePuts" vars={{ label: game.label }} /></p>
          {lines === null ? <Loading text={tx("working")} /> : lines.length === 0 ? <p className="muted">{tx("nothingEverythingGame")}</p> : <pre className="pc-lines">{lines.join("\n")}</pre>}
          <div className="row">
            <span className="push" />
            <button className="btn" onClick={() => setShowLines(false)}>
              {tx("close")}
            </button>
          </div>
        </Sheet>
      )}

      <ActionBar
        dirty={dirty}
        errors={lineError ? 1 : 0}
        working={working}
        where={vidDirty && !cfgDirty ? tx("res.where") : tx("userconfigOf", { game: game.label })}
        info={tx("savedInfo")}
        save={{ onClick: save }}
        undo={() => {
          setChoice(start);
          setVid(vidStart);
        }}
        more={[
          { label: tx("showGetsSaved"), onClick: () => setShowLines(true) },
          { label: tx("putBackPreviousFile"), busyLabel: tx("puttingBack"), onClick: putBack, hidden: !game.canRestore },
          { label: tx("takeLonerStrikesLines"), busyLabel: tx("taking"), onClick: takeOut, hidden: !game.hasBlock, note: tx("ownLinesUserconfigCfg") },
        ]}
        reset={{ tool: "playercfg" }}
      >
        {lineError && <p className="pc-warn" role="alert">{lineError}</p>}
      </ActionBar>
    </div>
  );
}
