// Video and HUD › Resolution (gamevideo.rs): the size and display mode Counter-Strike and Condition
// Zero start in, written where the game itself keeps them (the same setting as the game's Options ›
// Video). Saved with the page's Save; while the game is open it applies at the next start. Short
// lines under it say how it goes with Settings › Overlay's borderless window, Steam launch options
// that override it, and black bars on a widescreen monitor.

import { Segmented, useConfirm } from "../../../ui";
import { tr, Trans, type Vars } from "../../../i18n";
import { openSettingsAt } from "../../overlay/OverlaySettings";
import { Row } from "../common";
import type { VideoMode, VideoStatus } from "./playercfgApi";
const tx = (k: string, v?: Vars) => tr(k, v, "playercfg");

const RATIOS: [string, number][] = [["4:3", 4 / 3], ["5:4", 5 / 4], ["16:10", 16 / 10], ["16:9", 16 / 9], ["21:9", 64 / 27]];
/** "4:3", "16:9"… or "" for a size that isn't one of them (1366 × 768 counts as 16:9) */
export const aspect = (w: number, h: number) => RATIOS.find(([, r]) => Math.abs(w / h - r) < 0.02)?.[0] ?? "";
const wide = (w: number, h: number) => w / h > 1.4;
export const sizeText = (w: number, h: number) => `${w} × ${h}`;
export const sameMode = (a: VideoMode | null, b: VideoMode | null) => !!a && !!b && a.w === b.w && a.h === b.h && a.windowed === b.windowed;

/** What the page starts from: the game's own setting, a pick waiting for the next start, else the screen */
export function startMode(v: VideoStatus): VideoMode | null {
  if (v.pending) return v.pending;
  if (v.current) return { w: v.current.w, h: v.current.h, windowed: !!v.current.windowed };
  if (v.screen) return { w: v.screen[0], h: v.screen[1], windowed: false };
  return null;
}

export function ResolutionRow({ v, pick, onPick }: { v: VideoStatus; pick: VideoMode | null; onPick: (m: VideoMode) => void }) {
  const ask = useConfirm();
  const screen = v.screen;
  const isScreen = (w: number, h: number) => !!screen && screen[0] === w && screen[1] === h;
  const label = (w: number, h: number) => {
    const a = aspect(w, h);
    const s = a ? `${sizeText(w, h)}  (${a})` : sizeText(w, h);
    return isScreen(w, h) ? tx("res.yourScreen", { size: s }) : s;
  };
  const groups: [string, [number, number][]][] = [
    [tx("res.groupStandard"), v.sizes.filter(([w, h]) => !wide(w, h))],
    [tx("res.groupWide"), v.sizes.filter(([w, h]) => wide(w, h))],
  ];
  const cur = v.current;
  const now = cur ? tx("res.now", { size: sizeText(cur.w, cur.h), mode: cur.windowed === null ? "" : cur.windowed ? tx("res.windowed") : tx("res.fullscreen") }).replace(/, $/, "") : tx("res.notSet");
  const settingsLink = { link: <button type="button" className="link inline" onClick={() => openSettingsAt("overlay", ask)} /> };
  const atScreen = !!pick && isScreen(pick.w, pick.h);
  // (what Play does with the size picked here)
  const overlayLine = !v.borderless ? "res.borderlessOff" : atScreen || (!pick && v.borderless_used) ? "res.borderlessUsed" : pick?.windowed ? "res.borderlessNotUsedWindowed" : "res.borderlessNotUsed";
  const bars = !!pick && !!screen && Math.abs(pick.w / pick.h - screen[0] / screen[1]) > 0.02 && !pick.windowed;
  const readOnly = !v.can_set;
  return (
    <>
      <Row className="pc-res-row" name={tx("res.title")} info={tx("res.info")} note={<span data-testid="res-now">{now}</span>}>
        <span className="pc-res">
          <select
            className="pc-res-size"
            aria-label={tx("res.sizeLabel")}
            disabled={readOnly || !pick}
            value={pick ? `${pick.w}x${pick.h}` : ""}
            onChange={(e) => {
              const [w, h] = e.target.value.split("x").map(Number);
              if (w && h) onPick({ w, h, windowed: pick?.windowed ?? false });
            }}
          >
            {groups
              .filter(([, list]) => list.length > 0)
              .map(([name, list]) => (
                <optgroup key={name} label={name}>
                  {list.map(([w, h]) => (
                    <option key={`${w}x${h}`} value={`${w}x${h}`}>
                      {label(w, h)}
                    </option>
                  ))}
                </optgroup>
              ))}
          </select>
          {pick && !readOnly && (
            <Segmented label={tx("res.modeLabel")} values="full window" labels={[tx("res.fullscreen"), tx("res.windowed")].join("|")} current={pick.windowed ? "window" : "full"} onPick={(m) => onPick({ ...pick, windowed: m === "window" })} />
          )}
        </span>
      </Row>
      <div className="pc-res-notes" data-testid="res-notes">
        {v.steam.map((s) => (
          <p key={s.game} className="pc-warn" role="note">
            {tx("res.steam", { game: s.game, switches: s.switches })}
          </p>
        ))}
        {readOnly && <p className="muted">{tx("res.mac")}</p>}
        {v.running && !readOnly && <p className="muted">{tx("res.running")}</p>}
        {v.pending && !v.running && !readOnly && <p className="muted">{tx("res.pending", { size: sizeText(v.pending.w, v.pending.h) })}</p>}
        {v.store === "app" && <p className="muted">{tx("res.appStore")}</p>}
        {!readOnly && v.steam.length === 0 && (
          <p className="muted">
            <Trans t={tx} k={overlayLine} components={settingsLink} />
          </p>
        )}
        {bars && <p className="muted">{tx("res.blackBars")}</p>}
      </div>
    </>
  );
}
