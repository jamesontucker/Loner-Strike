// The radar (overview) maker: a top-down picture of a map in the format CS 1.6 and Condition
// Zero use for the spectator overview, drawn from the map itself. Pick a map, choose a look,
// install. The game shows it to spectators (overview mode and the small map in the corner)
// and to anyone watching an HLTV demo; the round radar players see while alive is a plain
// circle and doesn't use it.
//
// Layout: the picture large on the left (new, side by side with the installed one, or the
// installed one alone; scroll zooms, drag moves), the steps on the right (look, what's drawn,
// install), Install in the bar at the top.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useToolArg } from "../../../stores/tools";
import { useReportAddress } from "../common/address";
import { Banner, Info, LoadError, Segmented, Switch, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { getJson, isAbort } from "../../../api";
import { deadEnd, errorText, post } from "../common/api";
import { useNav } from "../../../store";
import { Loading } from "../common";
import { MapBrowser, rememberMap } from "../common/MapBrowser";
import { ActionBar } from "../common/ActionBar";
import type { ToolProps } from "../registry";
import { currentUrl, DEFAULT_CHOICE, installOverview, overviewInfo, previewUrl, restoreOverview, type Choice, type Format, type MarkKind, type OverviewInfo, type Style } from "./overviewApi";
import { FIT, PanZoom, zoomBy, type View } from "./PanZoom";
import "./overview.css";
import { fmtNumber, serverList, serverText, tr, Trans, type Vars } from "../../../i18n";
import { ClipText } from "../common/ClipText";
const tx = (k: string, v?: Vars) => tr(k, v, "overview");

export default function OverviewMaker({ maps }: ToolProps) {
  const arg = useToolArg();
  const [map, setMap] = useState<string | null>(arg);
  useReportAddress("radar", map ? `radar:${map}` : null);
  useEffect(() => {
    if (arg) setMap(arg);
  }, [arg]);
  useEffect(() => {
    if (map) rememberMap("radar", map);
  }, [map]);
  if (!map)
    return (
      <MapBrowser
        tool="radar"
        maps={maps}
        onPick={setMap}
        title={tx("pickMapMakeOverview")}
        note={<>{tx("topDownPictureSpectators")} <Info text={WHO} /></>}
        action={(m) => (m.thumb === "radar" ? tx("remakeOverview") : tx("makeOverview"))}
        badges={(m) => (m.thumb === "radar" ? [{ text: tx("overview"), tone: "ok" }] : [])}
      />
    );
  return <Maker key={map} map={map} onBack={() => setMap(null)} />;
}

const WHO = (
  <>
    <Trans t={tx} k="whoSeesItSpectatorsOverview" components={{ strong: <strong /> }} />
  </>
);

const MARKS = (): [MarkKind, string][] => ([
  ["bomb", tx("bombSites")],
  ["rescue", tx("hostageRescue")],
  ["vip", tx("vipEscape")],
  ["buy", tx("buyZones")],
  ["spawns", tx("spawns")],
  ["hostages", tx("hostages")],
]);

const STYLES = (): [Style, string, string][] => ([
  ["game", tx("game"), tx("likeGameMapsOwn")],
  ["clean", tx("clean"), tx("cleanColorsHeightMaps")],
  ["simple", tx("simple"), tx("simpleColorsHeight")],
]);

type Show = "ours" | "split" | "installed";

/** A picture from the app as an object URL, redrawn a moment after `key` stops changing. */
function usePicture(key: string | null, load: (signal: AbortSignal) => Promise<string>, wait = 180) {
  const [url, setUrl] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [drawing, setDrawing] = useState(true);
  useEffect(() => {
    if (key === null) return;
    const ctl = new AbortController();
    setDrawing(true);
    const t = setTimeout(async () => {
      try {
        const u = await load(ctl.signal);
        setUrl((old) => {
          if (old) URL.revokeObjectURL(old);
          return u;
        });
        setError(null);
      } catch (e) {
        if (isAbort(e)) return;
        setError(errorText(e, tx("couldntDrawMap")));
      }
      setDrawing(false);
    }, wait);
    return () => {
      clearTimeout(t);
      ctl.abort();
    };
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => () => setUrl((old) => (old && URL.revokeObjectURL(old), null)), []);
  return { url, error, drawing };
}

function Picture({ pic, alt, view, onView, tag }: { pic: ReturnType<typeof usePicture>; alt: string; view: View; onView: (v: View) => void; tag?: string }) {
  return (
    <div className="ov-pane" aria-busy={pic.drawing && !pic.url}>
      {pic.url && !pic.error && (
        <PanZoom view={view} onView={onView} label={alt}>
          <img src={pic.url} width={1024} height={768} alt="" draggable={false} />
        </PanZoom>
      )}
      {pic.error && <p className="ov-msg">{pic.error}</p>}
      {!pic.url && !pic.error && <Loading className="ov-msg" text={tx("drawing")} />}
      {tag && <span className="ov-tag">{tag}</span>}
      {pic.drawing && pic.url && <span className="spinner ov-busy" aria-label={tx("drawingAlt")} />}
    </div>
  );
}

function Maker({ map, onBack }: { map: string; onBack: () => void }) {
  const toast = useToast();
  const seeInGame = async () => {
    const state = await getJson<{ game_open?: boolean }>("/api/state").catch(() => ({ game_open: false }));
    let restart = false;
    if (state.game_open) {
      if (!(await confirm(tx("seeInGameRestart", { map }), { ok: tx("seeInGameRestartOk", { map }) }))) return;
      restart = true;
    }
    const r: { ok?: boolean; error?: string } = await post<{ ok?: boolean; error?: string }>("/api/app/launch", { map, restart }).catch(() => ({ error: tx("seeInGameFailed") }));
    if (r.error || !r.ok) toast(serverText(r) || tx("seeInGameFailed"), true);
    else toast(tx("seeInGameStarting", { map }));
  };
  const confirm = useConfirm();
  const qc = useQueryClient();
  const info = useQuery({ queryKey: ["tools", "overview", map], queryFn: ({ signal }) => overviewInfo(map, signal), retry: false });
  const [choice, setChoice] = useState<Choice>(DEFAULT_CHOICE);
  const [format, setFormat] = useState<Format>("bmp");
  const [res, setRes] = useState(true);
  const [show, setShow] = useState<Show>("ours");
  const [view, setView] = useState<View>(FIT);
  const [busy, setBusy] = useState<"install" | "restore" | null>(null);
  const [done, setDone] = useState<string | null>(null);
  const [n, setN] = useState(0);
  const set = (c: Partial<Choice>) => {
    setChoice((old) => ({ ...old, ...c }));
    setDone(null);
  };

  // without a nav, roofs can only be left out by height
  const i: OverviewInfo | undefined = info.data;
  useEffect(() => {
    if (i && !i.hasNav && choice.roofs === "nav") set({ roofs: "cut" });
  }, [i?.hasNav]); // eslint-disable-line react-hooks/exhaustive-deps

  const hasCurrent = !!i?.current?.imageFound;
  const ours = usePicture(i ? JSON.stringify(choice) : null, (s) => previewUrl(map, choice, s));
  const installed = usePicture(hasCurrent && show !== "ours" ? `installed${n}` : null, (s) => currentUrl(map, s), 0);
  // the three looks, drawn once with the map's first choices (after the big picture)
  const thumbs = {
    game: usePicture(i && ours.url ? `game-${choice.background}` : null, (s) => previewUrl(map, { ...DEFAULT_CHOICE, roofs: choice.roofs, background: choice.background, style: "game" }, s), 300),
    clean: usePicture(i && ours.url ? `clean-${choice.background}` : null, (s) => previewUrl(map, { ...DEFAULT_CHOICE, roofs: choice.roofs, background: choice.background, style: "clean" }, s), 900),
    simple: usePicture(i && ours.url ? `simple-${choice.background}` : null, (s) => previewUrl(map, { ...DEFAULT_CHOICE, roofs: choice.roofs, background: choice.background, style: "simple" }, s), 1500),
  };

  // keys: 1/2/3 new, side by side, installed; + - 0 zoom
  useEffect(() => {
    const on = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement;
      if (e.metaKey || e.ctrlKey || e.altKey || ["INPUT", "SELECT", "TEXTAREA"].includes(t.tagName) || document.querySelector(".sheet-backdrop")) return;
      if (e.key === "1") setShow("ours");
      else if (e.key === "2" && hasCurrent) setShow("split");
      else if (e.key === "3" && hasCurrent) setShow("installed");
      else if (e.key === "+" || e.key === "=") setView((v) => zoomCentre(v, 1.4));
      else if (e.key === "-") setView((v) => zoomCentre(v, 1 / 1.4));
      else if (e.key === "0") setView(FIT);
    };
    window.addEventListener("keydown", on);
    return () => window.removeEventListener("keydown", on);
  }, [hasCurrent]);

  const title = (
    <>
      <span className="map-title">{map}</span>
      {i && <span className={`tag ${hasCurrent ? "" : "ov-none"}`}>{!i.current ? tx("noOverviewYet") : i.current.auto ? tx("madeAutomatically") : i.current.ours ? tx("overviewMade") : hasCurrent ? tx("overview") : tx("overviewFileMissing")}</span>}
      <button className="btn small" onClick={onBack}>{tx("otherMap")}</button>
    </>
  );

  if (info.isPending)
    return (
      <div className="tools-page">
        <div className="tools-bar">{title}</div>
        <div className="tools-stage ov-empty"><Loading text={tx("reading", { map })} /></div>
      </div>
    );
  if (info.isError || !i)
    return (
      <div className="tools-page">
        <div className="tools-bar">{title}</div>
        <LoadError
          title={tx("couldntRead", { map })}
          text={errorText(info.error, tx("couldntReadMap"))}
          action={deadEnd(info.error) ? { label: tx("checkMapDoctor"), run: () => useNav.getState().go("tools", `doctor:${map}`) } : undefined}
          onRetry={deadEnd(info.error) ? undefined : () => info.refetch()}
        />
      </div>
    );

  const install = async () => {
    setBusy("install");
    const r = await installOverview(map, choice, format, res && !i.stock);
    setBusy(null);
    if (r.error || !r.ok) return toast(serverText(r) || tx("couldntInstallOverview"), true);
    // (its sentences, each in the current language)
    const lines = serverList(r, "lines");
    setDone((lines.length ? lines.join(" ") : serverText(r, "message")) || tx("installedDone"));
    setN((x) => x + 1);
    qc.invalidateQueries({ queryKey: ["tools", "overview", map] });
  };

  const restore = async () => {
    if (!(await confirm(tx("putBackOverviewBefore", { map }), { ok: tx("putBack") }))) return;
    setBusy("restore");
    const r = await restoreOverview(map);
    setBusy(null);
    if (r.error || !r.ok) return toast(serverText(r) || tx("couldntPutOldOverview"), true);
    toast(serverText(r, "message") || tx("putOldOverviewBack"));
    setDone(null);
    setN((x) => x + 1);
    setShow("installed");
    qc.invalidateQueries({ queryKey: ["tools", "overview", map] });
  };

  const present = MARKS().filter(([k]) => (i.marks[k] ?? 0) > 0);
  const cut = choice.cut ?? i.heights.cut;
  const mode: Show = hasCurrent ? show : "ours";

  return (
    <div className="tools-page ov-page">
      <div className="tools-bar">
        {title}
        <span className="push" />
        {hasCurrent && <Segmented label={tx("show")} values="ours split installed" labels={[tx("showNew"), tx("showSplit"), tx("showInstalled")].join("|")} current={mode} onPick={(v) => setShow(v as Show)} />}
      </div>
      {i.inUse && <Banner><Trans t={tx} k="theGameHasLoadedIt" vars={{ map }} /></Banner>}

      <div className="tools-viewer">
        <div className="tools-stage">
          <div className={`tools-canvas ov-stage ov-${mode}`} style={{ background: choice.background === "green" ? "#0c120c" : "#0b0d0b" }}>
            <div className="ov-panes">
            {mode !== "installed" && <Picture pic={ours} alt={tx("newOverview", { map })} view={view} onView={setView} tag={mode === "split" ? tx("new") : undefined} />}
            {mode !== "ours" && <Picture pic={installed} alt={tx("overviewNow", { map })} view={view} onView={setView} tag={mode === "split" ? tx("installedNow") : undefined} />}
            </div>
            <div className="ov-zoom" role="group" aria-label={tx("zoom")}>
              <button className="btn small" aria-label={tx("zoomAlt")} title={tx("zoomNote")} onClick={() => setView((v) => zoomCentre(v, 1.4))}>+</button>
              <button className="btn small" aria-label={tx("zoomOut")} title={tx("zoomOutAlt")} disabled={view.s <= 1} onClick={() => setView((v) => zoomCentre(v, 1 / 1.4))}>−</button>
              <button className="btn small" title={tx("fit0DoubleClick")} disabled={view.s === 1} onClick={() => setView(FIT)}>{tx("fit")}</button>
            </div>
          </div>
          <div className="tools-status">
            <span className="mono">1024×768</span>
            <ClipText className="tools-hover">{mode === "installed" ? i.current?.file : writes(choice.orient, i.frame)}{view.s > 1 ? ` · ${Math.round(view.s * 100)}%` : ""}</ClipText>
            <span className="tools-hint">{tx("scrollZoomDragMove")}</span>
          </div>
        </div>

        <aside className="tools-side">
          <section className="tools-panel">
            <h3 className="ov-step"><span>1</span> {tx("look")} <Info text={WHO} /></h3>
            <div className="ov-styles" role="group" aria-label={tx("style")}>
              {STYLES().map(([s, label, help]) => (
                <button key={s} className="ov-style" aria-pressed={choice.style === s} title={help} onClick={() => set({ style: s })}>
                  <span className="ov-thumb">{thumbs[s].url ? <img src={thumbs[s].url!} alt="" /> : <span className="spinner" aria-hidden="true" />}</span>
                  <span className="ov-style-name">{label}</span>
                </button>
              ))}
            </div>
            <div className="tools-field">
              <span>{tx("aroundMap")} <Info text={tx("gamesOwnOverviewsBright")} /></span>
              <div className="ov-swatches" role="group" aria-label={tx("aroundMap")}>
                <button className={`ov-swatch green`} aria-pressed={choice.background === "green"} title={tx("greenLikeGames")} aria-label={tx("greenLikeGames")} onClick={() => set({ background: "green" })} />
                <button className={`ov-swatch black`} aria-pressed={choice.background === "black"} title={tx("black")} aria-label={tx("black")} onClick={() => set({ background: "black" })} />
              </div>
            </div>
          </section>

          <section className="tools-panel">
            <h3 className="ov-step"><Trans t={tx} k="n2WhatSDrawn" components={{ span: <span /> }} /></h3>
            {present.length > 0 && (
              <div className="chips" role="group" aria-label={tx("marks")}>
                {present.map(([k, label]) => (
                  <button key={k} className="chip" aria-pressed={choice.marks.includes(k)} onClick={() => set({ marks: choice.marks.includes(k) ? choice.marks.filter((x) => x !== k) : [...choice.marks, k] })}>
                    {label}
                  </button>
                ))}
              </div>
            )}
            <div className="tools-field">
              <span>{tx("roofs")} <Info text={tx("roofSeenAboveHides")} /></span>
              <Segmented label={tx("leaveRoofs")} values={i.hasNav ? "nav cut" : "cut"} labels={i.hasNav ? [tx("byNav"), tx("height")] : [tx("height")]} current={choice.roofs} onPick={(v) => set({ roofs: v as Choice["roofs"] })} />
            </div>
            {choice.roofs === "cut" && (
              <label className="ov-height">
                <input type="range" aria-label={tx("heightAboveNothingDrawn")} min={Math.floor(i.heights.low)} max={Math.ceil(i.heights.high + 512)} step={8} value={cut} onChange={(e) => set({ cut: Number(e.target.value) })} />
                <NumBox className="ov-num" value={Math.round(cut)} min={Math.floor(i.heights.low)} max={Math.ceil(i.heights.high + 512)} step={8} label={tx("heightAboveNothingDrawn")} onChange={(n) => set({ cut: n })} />
              </label>
            )}
            <div className="tools-field">
              <span>{tx("outlineWalls")}</span>
              <Switch on={choice.outline} onChange={(v) => set({ outline: v })} label={tx("outlineWalls")} />
            </div>
            <div className="tools-field">
              <span>{tx("turn")} <Info text={tx("autoTurnsPictureMap")} /></span>
              <Segmented label={tx("turn")} values="auto north turned" labels={[tx("turnAuto"), tx("turnNorth"), tx("turnSideways")].join("|")} current={choice.orient} onPick={(v) => set({ orient: v as Choice["orient"] })} />
            </div>
          </section>

          <section className="tools-panel">
            <h3 className="ov-step"><Trans t={tx} k="n3Install" components={{ span: <span /> }} /></h3>
            <div className="tools-field">
              <span>{tx("file")} <Info text={tx("n256ColorsBmpGames")} /></span>
              <Segmented label={tx("file")} values="bmp tga" labels=".bmp|.tga" current={format} onPick={(v) => setFormat(v as Format)} />
            </div>
            {!i.stock && (
              <div className="tools-field">
                <span>{tx("sendPlayersAlt")} <Info text={tx("addsResPlayersJoining", { map })} /></span>
                <Switch on={res} onChange={setRes} label={tx("sendPlayers")} />
              </div>
            )}
            {done ? (
              <div className="ov-done" role="status">
                <strong>{tx("installed")}</strong>
                <span>{done}</span>
                <span className="small-note muted"><Trans t={tx} k="spectateOnAndPressThe" vars={{ map }} /></span>
                <div className="row">
                  {/* 2.0 (P8): see it where it's used. The app can start the map, not put you in spectator mode. */}
                  <button className="btn small primary" title={tx("seeInGameTitle", { map })} onClick={() => void seeInGame()}>{tx("seeInGame")}</button>
                  <button className="btn small" onClick={() => setShow("split")}>{tx("compareOldOne")}</button>
                </div>
              </div>
            ) : (
              i.current && (i.current.auto ? <p className="small-note muted">{tx("madeAutomaticallyNote", { map })}</p> : !i.current.ours && <p className="small-note muted">{tx("oldFilesKeptBak")}</p>)
            )}
            {i.backups && !done && <p className="small-note muted">{tx("putOldOverviewBackAlt")}</p>}
          </section>
        </aside>
      </div>
      <ActionBar
        dirty={!done}
        working={busy === "install" ? tx("installing") : busy === "restore" ? tx("puttingBack") : null}
        status={busy ? undefined : done ? <span className="tl-ab-state saved">{tx("installedAlt")}</span> : <span className="tl-ab-state">{i.current ? tx("notInstalledGameStill") : tx("notInstalledYet")}</span>}
        where={tx("writesFiles", { game: i.game, map, format })}
        info={tx("gameReadsOverviewMap")}
        save={{ label: i.current ? tx("installReplacingOldOne") : tx("installOverview"), busyLabel: tx("installing"), onClick: install, disabled: busy !== null || !!ours.error }}
        more={i.backups ? [{ label: tx("putOldOneBack"), busyLabel: tx("puttingBack"), onClick: restore }] : []}
      />
    </div>
  );
}

/** zoom about the middle of the picture's box (the keys and buttons) */
function zoomCentre(v: View, f: number): View {
  const el = document.querySelector(".ov-pz");
  const r = el?.getBoundingClientRect();
  return zoomBy(v, f, r ? r.width / 2 : 0, r ? r.height / 2 : 0);
}

/** The status line's words for the orientation (and zoom) Install will write: Auto says what it
 *  picked; a zoom is only known for the way Auto would turn it. */
function writes(orient: string, frame: { zoom: number; rotated: boolean }): string {
  const auto = orient === "auto";
  const rotated = auto ? frame.rotated : orient === "north";
  const way = rotated ? tx("wayNorth") : tx("waySideways");
  const what = auto ? tx("wayAuto", { way }) : way;
  return rotated === frame.rotated ? tx("writesZoom", { what, zoom: fmtNumber(frame.zoom, { minimumFractionDigits: 2, maximumFractionDigits: 2 }) }) : tx("writes", { what });
}
