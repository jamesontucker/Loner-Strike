import { useTools, type HeatMode, type KnowMode, type Layers as LayerSet, type NavColour } from "../../../stores/tools";
import { Info, Switch } from "../../../ui";
import type { Overlays } from "../MapViewer";
import { LookChoice } from "../viewer/LookChoice";
import { tr, Trans, type Vars } from "../../../i18n";
import { cvdKey, cvdWords, useCvd } from "../../../cvd";
const tx = (k: string, v?: Vars) => tr(k, v, "panels");

const ROWS = (): [keyof LayerSet, string, string][] => ([
  ["textures", tx("textures"), tx("mapsOwnPicturesSurface")],
  ["lighting", tx("lighting"), tx("lightShadowBakedMap")],
  ["entities", tx("spawnsItems"), tx(cvdKey("spawnPointsTOrange"), cvdWords())],
  ["moving", tx("doorsBreakables"), tx("doorsBreakableGlassBoxes")],
  ["triggers", tx("triggersZones"), tx("invisibleAreasBuyZones")],
]);

const KNOW = (): [KnowMode, string][] => ([
  ["off", tx("nothing")],
  ["cover", tx("cover")],
  ["sight", tx("see")],
  ["bangs", tx("wallbangs")],
  ["corners", tx("corners")],
  ["angles", tx("anglesWatch")],
]);
const KNOW_HELP = (): Record<KnowMode, string> => ({
  off: "",
  cover: tx(cvdKey("greenAreasShelteredRed"), cvdWords()),
  sight: tx("areasTintedMuchSee"),
  bangs: tx("wallsBotsLearnedShoot"),
  corners: tx("cornersBotsPeekAround"),
  angles: tx("pickAreaAnglesBots"),
});

export function Layers({ overlays }: { overlays: Overlays }) {
  // (the legends name the color vision mode's colors: redrawn when it changes)
  useCvd();
  const layers = useTools((s) => s.layers);
  const setLayer = useTools((s) => s.setLayer);
  const navColour = useTools((s) => s.navColour);
  const know = useTools((s) => s.know);
  const heat = useTools((s) => s.heat);
  const { setNavColour, setKnow, setHeat } = useTools.getState();
  const nav = overlays.nav;
  return (
    <section className="tools-panel" aria-label={tx("layers")}>
      <h3>{tx("show")}</h3>
      {ROWS().map(([k, label, info]) => (
        <div className="setting" key={k}>
          <span className="name">
            {label}
            <Info text={info} />
          </span>
          <Switch on={layers[k]} label={label} onChange={(v) => setLayer(k, v)} />
        </div>
      )).flatMap((row, i) => (ROWS()[i][0] === "lighting" && layers.lighting ? [row, <LookChoice key="look" />] : [row]))}
      <div className="setting">
        <span className="name">
          {tx("botsNav")}
          <Info text={tx(cvdKey("mapWalkableAreasBots"), cvdWords())} />
        </span>
        <Switch on={layers.nav} label={tx("botsNav")} onChange={(v) => setLayer("nav", v)} />
      </div>
      {layers.nav && (
        <div className="tools-sub">
          {overlays.navLoading && <p className="small-note muted"><span className="spinner" aria-hidden="true" />{tx("readingNav")}</p>}
          {overlays.navError && <p className="small-note tools-warn">{overlays.navError}</p>}
          {nav?.warning && <p className="small-note tools-warn">{nav.warning}</p>}
          {nav?.matchesMap === false && <p className="small-note tools-warn">{tx("navMadeAnotherVersion")}</p>}
          {nav && (
            <>
              <p className="small-note muted">
                {tx("areaCount", { count: nav.areas.length })}{nav.islands > 1 ? tx("cutOffRest", { count: nav.islands - 1 }) : ""}{nav.oneWay.length ? tx("oneWayLinks", { count: nav.oneWay.length }) : ""}{nav.ladders.length ? tx("laddersAlt", { count: nav.ladders.length }) : ""}.
              </p>
              <label className="tools-field">
                <span>{tx("color")}</span>
                <select value={navColour} onChange={(e) => setNavColour(e.target.value as NavColour)}>
                  <option value="island">{tx("connectedCutOff")}</option>
                  <option value="place" disabled={!nav.places.length}>{nav.places.length ? tx("placeNames") : tx("placeNamesNone")}</option>
                  <option value="moves">{tx("crouchJumpSpots")}</option>
                </select>
              </label>
              <label className="tools-field">
                <span title={tx("knowledgeHow")}>{tx("botsLearned")}</span>
                <select value={know} onChange={(e) => setKnow(e.target.value as KnowMode)}>
                  {KNOW().map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                </select>
              </label>
              {know !== "off" && (
                <>
                  {overlays.knowLoading && <p className="small-note muted"><span className="spinner" aria-hidden="true" />{tx("readingBotsLearned")}</p>}
                  {overlays.knowError && <p className="small-note tools-warn">{overlays.knowError}</p>}
                  {overlays.know?.warning && <p className="small-note tools-warn">{overlays.know.warning}</p>}
                  {overlays.know && !overlays.know.warning && overlays.know.count !== nav.areas.length && <p className="small-note tools-warn">{tx("knowledgeBuiltDifferentNav")}</p>}
                  {overlays.know && !overlays.know.done && <p className="small-note muted"><Trans t={tx} k="stillLearningStage" vars={{ stageName: overlays.know.stageName }} /></p>}
                  <p className="small-note muted">{KNOW_HELP()[know]}</p>
                </>
              )}
            </>
          )}
        </div>
      )}
      {overlays.replay && (
        <label className="tools-field">
          <span>{tx("heatMap")}<Info text={tx("playersSpentTimeDied")} /></span>
          <select value={heat} onChange={(e) => setHeat(e.target.value as HeatMode)} disabled={!overlays.replay.heat}>
            <option value="off">{tx("off")}</option>
            <option value="time">{tx("timeSpent")}</option>
            <option value="deaths">{tx("deaths")}</option>
            <option value="stuck">{tx("stuck")}</option>
          </select>
        </label>
      )}
    </section>
  );
}
