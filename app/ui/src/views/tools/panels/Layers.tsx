import { useTools, type HeatMode, type KnowMode, type Layers as LayerSet, type NavColour } from "../../../stores/tools";
import { Info, Switch } from "../../../ui";
import type { Overlays } from "../MapViewer";
import { LookChoice } from "../viewer/LookChoice";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "panels");

const ROWS = (): [keyof LayerSet, string, string][] => ([
  ["textures", "Textures", tx("theMapSOwnPictures")],
  ["lighting", "Lighting", tx("theLightAndShadowBaked")],
  ["entities", tx("spawnsItems"), tx("spawnPointsTOrangeCt")],
  ["moving", tx("doorsBreakables"), tx("doorsBreakableGlassAndBoxes")],
  ["triggers", tx("triggersZones"), tx("invisibleAreasBuyZonesBomb")],
]);

const KNOW = (): [KnowMode, string][] => ([
  ["off", "Nothing"],
  ["cover", "Cover"],
  ["sight", tx("whatTheySee")],
  ["bangs", "Wallbangs"],
  ["corners", "Corners"],
  ["angles", tx("anglesTheyWatch")],
]);
const KNOW_HELP = (): Record<KnowMode, string> => ({
  off: "",
  cover: tx("greenAreasAreShelteredRed"),
  sight: tx("areasTintedByHowMuch"),
  bangs: tx("wallsBotsLearnedToShoot"),
  corners: tx("cornersBotsPeekAroundWith"),
  angles: "Pick an area for the angles bots watch from it; brighter = more important.",
});

export function Layers({ overlays }: { overlays: Overlays }) {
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
          <Info text="The map of walkable areas bots use to get around. Areas no other area leads to (islands) show in red; one-way links in orange." />
        </span>
        <Switch on={layers.nav} label={tx("botsNav")} onChange={(v) => setLayer("nav", v)} />
      </div>
      {layers.nav && (
        <div className="tools-sub">
          {overlays.navLoading && <p className="small-note muted"><span className="spinner" aria-hidden="true" />{tx("readingTheNav")}</p>}
          {overlays.navError && <p className="small-note tools-warn">{overlays.navError}</p>}
          {nav?.warning && <p className="small-note tools-warn">{nav.warning}</p>}
          {nav?.matchesMap === false && <p className="small-note tools-warn">{tx("thisNavWasMadeFor")}</p>}
          {nav && (
            <>
              <p className="small-note muted">
                {nav.areas.length} areas{nav.islands > 1 ? `, ${nav.islands - 1} cut off from the rest` : ""}{nav.oneWay.length ? `, ${nav.oneWay.length} one-way links` : ""}{nav.ladders.length ? `, ${nav.ladders.length} ladders` : ""}.
              </p>
              <label className="tools-field">
                <span>{tx("colorBy")}</span>
                <select value={navColour} onChange={(e) => setNavColour(e.target.value as NavColour)}>
                  <option value="island">{tx("connectedOrCutOff")}</option>
                  <option value="place" disabled={!nav.places.length}><Trans t={tx} k="placeNames" vars={{ v1: nav.places.length ? "" : " (none)" }} /></option>
                  <option value="moves">{tx("crouchAndJumpSpots")}</option>
                </select>
              </label>
              <label className="tools-field">
                <span>{tx("whatBotsLearned")}</span>
                <select value={know} onChange={(e) => setKnow(e.target.value as KnowMode)}>
                  {KNOW().map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                </select>
              </label>
              {know !== "off" && (
                <>
                  {overlays.knowLoading && <p className="small-note muted"><span className="spinner" aria-hidden="true" />{tx("readingWhatBotsLearned")}</p>}
                  {overlays.knowError && <p className="small-note tools-warn">{overlays.knowError}</p>}
                  {overlays.know?.warning && <p className="small-note tools-warn">{overlays.know.warning}</p>}
                  {overlays.know && !overlays.know.warning && overlays.know.count !== nav.areas.length && <p className="small-note tools-warn">{tx("knowledgeWasBuiltForA")}</p>}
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
          <span>{tx("heatMap")}<Info text={tx("wherePlayersSpentTheirTime")} /></span>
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
