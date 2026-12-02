// Crosshair & config builder: the player's own settings for Counter-Strike 1.6 and Condition
// Zero (crosshair, keys, mouse, connection, HUD), with the crosshair drawn live as the game
// draws it. Saved in userconfig.cfg, which the game runs after its own config.cfg every time it
// starts; the player's own lines there stay as they are, and the old file is kept first.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useRef, useState, type KeyboardEvent as ReactKeyboardEvent } from "react";
import { Banner, Info, LoadError, Segmented, Sheet, Switch, useConfirm, useToast } from "../../../ui";
import { Empty, Loading, Row, Rows } from "../common";
import { ActionBar } from "../common/ActionBar";
import { errorText, useBusy } from "../common/api";
import { ACTIONS, ALL_ACTIONS, COLOURS, commandWords, keyFromCode, keyLabel, MOUSE, NET, PRESETS, RESERVED } from "./catalog";
import { CrosshairPreview, CrosshairSwatch, type Motion } from "./Crosshair";
import { cfgStatus, previewCfg, removeCfg, restoreCfg, saveCfg, type Bind, type Choice, type GameCfg } from "./playercfgApi";
import "./playercfg.css";
import { tr, Trans, type Vars } from "../../../i18n";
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
  const n = Number(value);
  return (
    <span className="pc-num">
      <input type="range" min={min} max={max} step={step} value={Number.isFinite(n) ? Math.min(max, Math.max(min, n)) : min} aria-label={label} onChange={(e) => onChange(e.target.value)} />
      <input type="number" className="search pc-num-box" min={min} max={max} step={step} value={value} aria-label={tx("number", { label })} onChange={(e) => onChange(e.target.value)} />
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
      <button ref={btn} type="button" className={`btn small pc-key-btn${waiting ? " waiting" : ""}`} aria-label={tx("pressToChooseAKey", { label, v2: value ? keyLabel(value) : tx("noKey") })} onClick={() => setWaiting((w) => !w)}>
        {waiting ? tx("pressAKey") : value ? keyLabel(value) : tx("chooseAKey")}
      </button>
      {value && !waiting && (
        <button type="button" className="btn small ghost" aria-label={tx("takeTheKeyOff", { label })} title={tx("takeThisKeyOff")} onClick={onClear}>
          ×
        </button>
      )}
    </span>
  );
}

type Tab = "crosshair" | "keys" | "mouse" | "network" | "video";
const TABS = (): [Tab, string][] => ([
  ["crosshair", "Crosshair"],
  ["keys", "Keys"],
  ["mouse", "Mouse"],
  ["network", "Network"],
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
  const games = status.data?.games ?? [];
  const [gameId, setGameId] = useState<string | null>(null);
  const game = games.find((g) => g.game === gameId) ?? games[0];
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

  // a fresh start whenever the game (or what's on disk) changes
  useEffect(() => {
    if (!game) return;
    const c = startChoice(game);
    setChoice(c);
    setStart(c);
  }, [game?.game, status.dataUpdatedAt]); // eslint-disable-line react-hooks/exhaustive-deps

  // the lines a save would write, a moment after a change
  useEffect(() => {
    if (!game || !choice) return;
    let live = true;
    const t = setTimeout(async () => {
      const r = await previewCfg(game.game, choice);
      if (!live) return;
      setLineError(r.error ?? null);
      setLines(r.error ? null : (r.lines ?? []));
    }, 250);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [game, choice]);

  const dirty = !!choice && !!start && !same(choice, start);

  // shooting in the preview: the crosshair opens, then settles
  useEffect(() => {
    if (motion !== "shoot") return;
    const t = setTimeout(() => setMotion("still"), 900);
    return () => clearTimeout(t);
  }, [motion]);

  if (status.isPending) return <Loading text={tx("readingYourGameSSettings")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldnTReadYourSettings"))} onRetry={() => status.refetch()} />;
  if (!game || !choice)
    return <Empty title={tx("noGameFound")} text={tx("couldnTFindCounterStrike")} />;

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
  const presetOn = PRESETS.find((p) => Object.entries(p.values).every(([k, v]) => s[k] === v))?.id ?? "";
  const netOn = NET.find((p) => Object.entries(p.values).every(([k, v]) => Number(s[k]) === Number(v)))?.id ?? "";

  const after = (r: { error?: string; message?: string; status?: GameCfg }, fallback: string) => {
    if (r.error) return toast(r.error, true);
    toast(r.message || fallback);
    qc.invalidateQueries({ queryKey: ["tools", "playercfg"] });
  };
  const save = () => run("Saving…", async () => after(await saveCfg(game.game, choice), "Saved."));
  const takeOut = async () => {
    if (!(await ask(`Take the builder's settings out of ${game.label}? Your own lines in userconfig.cfg stay, and a copy of the file is kept first.`, { ok: tx("takeOut") }))) return;
    await run("Taking out…", async () => after(await removeCfg(game.game), tx("takenOut")));
  };
  const putBack = async () => {
    if (!(await ask(`Put back the userconfig.cfg you had before the last save in ${game.label}?`, { ok: tx("putBack") }))) return;
    await run("Putting back…", async () => after(await restoreCfg(game.game), tx("putBack2")));
  };

  const keyRow = (a: (typeof ALL_ACTIONS)[number]) => {
    const k = keyOf(a.id);
    const was = k ? game.binds[k] : undefined;
    const reserved = k ? RESERVED[k] : undefined;
    const note = reserved ? tx("opensPickAnotherKey", { keyLabel: keyLabel(k!), reserved }) : was && !game.ours.binds.some((b) => b.key === k) ? tx("replaces", { keyLabel: keyLabel(k!), commandWords: commandWords(was) }) : a.note;
    return (
      <Row key={a.id} name={a.label} note={<span className={reserved ? "pc-warn" : undefined}>{note}</span>}>
        <KeyPick value={k} label={a.label} onPick={(key) => setKey(a.id, key)} onClear={() => setKey(a.id, null)} />
      </Row>
    );
  };

  const tabBody: Record<Tab, JSX.Element> = {
    crosshair: (
      <Rows bare>
        <Row name={tx("showTheCrosshair")}>
          <Switch on={on("crosshair")} onChange={toggle("crosshair")} label={tx("showTheCrosshair")} />
        </Row>
        <Row name={tx("color")}>
          <span className="pc-swatches">
            {COLOURS.map(([name, c]) => (
              <button key={c} type="button" className="pc-swatch" style={{ background: toHex(c) }} aria-pressed={s.cl_crosshair_color === c} aria-label={name} title={name} onClick={() => set("cl_crosshair_color", c)} />
            ))}
            {/* any other color: a "+" box (the picked color shows in it), not another swatch */}
            <label className="pc-custom" title={tx("custom")} data-on={!COLOURS.some(([, c]) => c === s.cl_crosshair_color) || undefined} style={COLOURS.some(([, c]) => c === s.cl_crosshair_color) ? undefined : { background: toHex(s.cl_crosshair_color) }}>
              <span aria-hidden="true">+</span>
              <input type="color" value={toHex(s.cl_crosshair_color)} aria-label={tx("customColor")} onChange={(e) => set("cl_crosshair_color", fromHex(e.target.value))} />
            </label>
          </span>
        </Row>
        <Row name={tx("size")} info={tx("autoPicksByYourScreen")}>
          <Segmented label={tx("size")} values="auto small medium large" labels="Auto|Small|Medium|Large" current={s.cl_crosshair_size} onPick={(v) => set("cl_crosshair_size", v)} />
        </Row>
        <Row name="See-through" note={tx("blendsIntoThePictureOff")}>
          <Switch on={on("cl_crosshair_translucent")} onChange={toggle("cl_crosshair_translucent")} label="See-through" />
        </Row>
        <Row name={tx("movesWhenYouDo")} note={tx("opensUpWhileYouRun")}>
          <Switch on={on("cl_dynamiccrosshair")} onChange={toggle("cl_dynamiccrosshair")} label={tx("movesWhenYouDo")} />
        </Row>
        <Row name={tx("whileWatchingOthers")} note={tx("showsACrosshairWhenYou")}>
          <Switch on={on("cl_observercrosshair")} onChange={toggle("cl_observercrosshair")} label={tx("whileWatchingOthers")} />
        </Row>
      </Rows>
    ),
    keys: (
      <>
        <p className="muted pc-hint">{tx("pressAKeySButton")}</p>
        {ACTIONS.map((g) => (
          <section key={g.title} className="pc-group">
            <h4>{g.title}</h4>
            <Rows bare>{g.actions.map(keyRow)}</Rows>
          </section>
        ))}
      </>
    ),
    mouse: (
      <Rows bare>
        <Row name={tx("sensitivity")} info={tx("howFarTheViewTurns")}>
          <NumberField label={tx("sensitivity")} value={s.sensitivity} min={0.1} max={10} step={0.05} onChange={(v) => set("sensitivity", v)} />
        </Row>
        <Row name={tx("zoomedSensitivity")} info="With a scope, the turn is this much of your usual sensitivity scaled to the zoom. 1 keeps it the same feel; the game's own is 1.2.">
          <NumberField label={tx("zoomedSensitivity")} value={s.zoom_sensitivity_ratio} min={0.1} max={3} step={0.05} onChange={(v) => set("zoom_sensitivity_ratio", v)} />
        </Row>
        <Row name={tx("rawMouseInput")} note={tx("readsTheMouseDirectlyWithout")}>
          <Switch on={on("m_rawinput")} onChange={toggle("m_rawinput")} label={tx("rawMouseInput")} />
        </Row>
        <Row name={tx("smoothTheMouse")} note="Averages movement over two frames. Feels floaty; most leave it off">
          <Switch on={on("m_filter")} onChange={toggle("m_filter")} label={tx("smoothTheMouse")} />
        </Row>
      </Rows>
    ),
    network: (
      <>
        <div className="pc-net-cards" role="group" aria-label={tx("yourConnection")}>
          {NET.map((n) => (
            <button key={n.id} type="button" className={`pc-card small${netOn === n.id ? " on" : ""}`} aria-pressed={netOn === n.id} onClick={() => setMany(n.values)}>
              <strong>{n.label}</strong>
              <span className="muted">
                <Trans t={tx} k="rateS" vars={{ rate: n.values.rate, cl_updaterate: n.values.cl_updaterate }} />
              </span>
            </button>
          ))}
        </div>
        <p className="muted pc-hint">How much the game sends and asks for each second. On your own game or a LAN it hardly matters; on internet servers, faster settings feel sharper if your connection keeps up.</p>
        <h4>{tx("eachSetting")}</h4>
        <Rows bare>
          <Row name={tx("rate")} note={tx("bytesASecondTheServer")}>
            <NumberField label={tx("rate")} value={s.rate} min={2500} max={100000} step={500} onChange={(v) => set("rate", v)} />
          </Row>
          <Row name={tx("updatesASecond")} note={tx("clUpdaterateHowOftenThe")}>
            <NumberField label={tx("updatesASecond")} value={s.cl_updaterate} min={10} max={128} step={1} onChange={(v) => set("cl_updaterate", v)} />
          </Row>
          <Row name={tx("commandsASecond")} note={tx("clCmdrateHowOftenYou")}>
            <NumberField label={tx("commandsASecond")} value={s.cl_cmdrate} min={10} max={128} step={1} onChange={(v) => set("cl_cmdrate", v)} />
          </Row>
          <Row name={tx("smoothing")} info={tx("exInterpHowFarBehind")}>
            <NumberField label={tx("smoothing")} value={s.ex_interp} min={0} max={0.1} step={0.01} unit="s" onChange={(v) => set("ex_interp", v)} />
          </Row>
        </Rows>
      </>
    ),
    video: (
      <>
        <Rows bare>
          <Row name={tx("frameRateLimit")} info="The most frames a second the game draws (fps_max). 100 is the classic; 101 lets the game hold 100.">
            <NumberField label={tx("frameRateLimit")} value={s.fps_max} min={30} max={1000} step={1} unit="fps" onChange={(v) => set("fps_max", v)} />
          </Row>
          <Row name={tx("showFramesASecond")}>
            <Switch on={on("cl_showfps")} onChange={toggle("cl_showfps")} label={tx("showFramesASecond")} />
          </Row>
          <Row name={tx("netGraph")} info={tx("pingFrameRateAndLoss")}>
            <Segmented label={tx("netGraph")} values="0 1 2 3" labels="Off|1|2|3" current={s.net_graph} onPick={(v) => set("net_graph", v)} />
          </Row>
          <Row name={tx("fastWeaponSwitch")} note={tx("numberKeysAndTheWheel")}>
            <Switch on={on("hud_fastswitch")} onChange={toggle("hud_fastswitch")} label={tx("fastWeaponSwitch")} />
          </Row>
          <Row name={tx("switchToBetterWeaponsYou")}>
            <Switch on={on("_cl_autowepswitch")} onChange={toggle("_cl_autowepswitch")} label={tx("switchToBetterWeaponsYou")} />
          </Row>
          <Row name={tx("namesInTheMiddle")} note={tx("showsWhoYouAimAt")}>
            <Switch on={on("hud_centerid")} onChange={toggle("hud_centerid")} label={tx("namesInTheMiddle")} />
          </Row>
          <Row name={tx("gunInTheRightHand")}>
            <Switch on={on("cl_righthand")} onChange={toggle("cl_righthand")} label={tx("gunInTheRightHand")} />
          </Row>
          <Row name={tx("solidRadar")} note={tx("aSolidRadarInsteadOf")}>
            <Switch on={on("cl_radartype")} onChange={toggle("cl_radartype")} label={tx("solidRadar")} />
          </Row>
          <Row name={tx("sameModelForEveryone")} note={tx("onePlayerModelPerTeam")}>
            <Switch on={on("cl_minmodels")} onChange={toggle("cl_minmodels")} label={tx("sameModelForEveryone")} />
          </Row>
        </Rows>
        <h4>{tx("soundAndVoice")}</h4>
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
      {status.data?.running && <Banner>The game is open. It reads these settings when it starts, so restart it after saving (or type exec userconfig.cfg in its console).</Banner>}
      {game.overridden.length > 0 && <Banner><Trans t={tx} k="aLineOfYourOwn" vars={{ join: game.overridden.join(", ") }} /></Banner>}

      <div className="pc-layout">
        <aside className="pc-side">
          <section className="panel pc-stage" aria-label={tx("yourCrosshair")}>
            <div className="pc-stage-head">
              <h3>{tx("yourCrosshair")}</h3>
              <Info text={tx("drawnPixelForPixelAt")} />
              {games.length > 1 && (
                <span className="pc-game">
                  <Segmented label={tx("game")} values={games.map((g) => g.game)} labels={games.map((g) => (g.game === "czero" ? "CZ" : tx("cs16")))} current={game.game} onPick={(v) => (dirty ? ask(tx("switchGameChangesYouHaven"), { ok: "Switch" }).then((ok) => ok && setGameId(v)) : setGameId(v))} />
                </span>
              )}
            </div>
            <div className="pc-canvas-wrap">
              <CrosshairPreview colour={s.cl_crosshair_color} size={s.cl_crosshair_size} translucent={on("cl_crosshair_translucent")} dynamic={on("cl_dynamiccrosshair")} show={on("crosshair")} motion={motion} width={Number(res)} zoom={zoom} />
            </div>
            <div className="pc-stage-bar">
              <Segmented label={tx("whatYouReDoing")} values="still run jump shoot" labels="Standing|Running|Jumping|Shooting" current={motion} onPick={(v) => setMotion(v as Motion)} />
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
              <Info text={tx("aPresetSetsTheCrosshair")} />
            </div>
            <div className="pc-presets">
              {PRESETS.map((p) => (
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
        <Sheet label={tx("whatGetsSaved")} onClose={() => setShowLines(false)}>
          <h2>{tx("whatGetsSaved")}</h2>
          <p className="muted"><Trans t={tx} k="theLinesLonerStrikePuts" vars={{ label: game.label }} /></p>
          {lines === null ? <Loading text={tx("workingItOut")} /> : lines.length === 0 ? <p className="muted">{tx("nothingEverythingIsAsThe")}</p> : <pre className="pc-lines">{lines.join("\n")}</pre>}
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
        where={`${game.label}'s userconfig.cfg`}
        info="Saved in the game's userconfig.cfg, which it runs every time it starts, after its own config.cfg. Only settings that differ from the game's go in, so the rest still follow the game's Options. Your own lines in that file stay, and a copy of the old file is kept first."
        save={{ onClick: save }}
        undo={() => setChoice(start)}
        more={[
          { label: tx("showWhatGetsSaved"), onClick: () => setShowLines(true) },
          { label: tx("putBackThePreviousFile"), busyLabel: tx("puttingBack"), onClick: putBack, hidden: !game.canRestore },
          { label: tx("takeOutLonerStrikeS"), busyLabel: tx("takingOut"), onClick: takeOut, hidden: !game.hasBlock, note: "Your own lines in userconfig.cfg stay" },
        ]}
        reset={{ tool: "playercfg" }}
      >
        {lineError && <p className="pc-warn" role="alert">{lineError}</p>}
      </ActionBar>
    </div>
  );
}
