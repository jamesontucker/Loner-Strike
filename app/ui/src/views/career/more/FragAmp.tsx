// FRAGAMP, the "Clan radio" block on your site (mockup v6 02): a Winamp-style player for your own
// MP3 (sitePlayer.ts). Autoplay only when the career asks for it (the option, a file, the app not
// muted: view.more.site.music.autoplay), never during a night or while the game runs, quiet with a
// short fade-in; it stops when the site page closes. In the customizer's live preview (`preview`)
// it shows the draft's file, title and lo-fi tag but never loads or plays: Try it plays there.
import { useEffect, useRef, useState } from "react";
import { useT } from "../../../i18n";
import { useGameState } from "../../../queries";
import type { View } from "../types";
import { siteFileUrl } from "./api";
import { useSitePlayer } from "./sitePlayer";
import type { SiteCustom } from "./types-site";

/** a night is on or the game runs: no site music */
export function useGameBusy(view: View) {
  const { state } = useGameState();
  return !!view.live || !!view.game?.running || !!state?.online || !!(state && "game_open" in state && state.game_open);
}

const mmss = (s: number) => `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;

export default function FragAmp({ view, cu, preview }: { view: View; cu: SiteCustom; preview?: boolean }) {
  const { t } = useT("career");
  const site = view.more!.site;
  const muted = site.music.muted;
  const busyGame = useGameBusy(view);
  const file = cu.music.file;
  const url = file && !preview ? siteFileUrl(view.career.id, file) : null;
  const [vol, setVol] = useState(cu.music.volume);
  // (lo-fi and mono are set in the customizer: the site shows no settings)
  const lofi = cu.music.lofi ?? true;
  const mono = cu.music.mono ?? true;
  useEffect(() => setVol(cu.music.volume), [cu.music.volume]);
  const pl = useSitePlayer(url && !muted ? url : null, vol, lofi, mono);
  const stop = pl.stop;
  // autoplay once per visit, when allowed, quiet and fading in
  const tried = useRef(false);
  useEffect(() => {
    if (tried.current || preview || !pl.player || !site.music.autoplay || muted || busyGame) return;
    tried.current = true;
    pl.play(true);
  }, [pl.player, site.music.autoplay, muted, busyGame, pl.play, preview]);
  // a night starts or the game opens: the music stops
  useEffect(() => {
    if (busyGame) stop();
  }, [busyGame, stop]);
  const can = !!url && !muted && !busyGame;
  const title = cu.music.title || file || "";
  const scroll = `${title} *** ${lofi ? t("moreSite.amp.lofiTag") : t("moreSite.amp.cleanTag")} *** `;
  // (the site's own status line, in the 2004 voice; how it works is explained in the customizer)
  const note = !file ? t("moreSite.amp.noFile") : muted ? t("moreSite.amp.muted") : busyGame ? t("moreSite.amp.gameOn") : pl.state === "error" ? t("moreSite.amp.cantPlay") : pl.state === "blocked" ? t("moreSite.amp.blocked") : t("moreSite.amp.note", { tag: view.career.clan.tag });
  return (
    <div className="ms-amp" data-state={pl.state} data-graph={pl.graph || undefined} data-autoplay={(preview ? cu.music.autoplay && !!file && !muted : site.music.autoplay) ? "1" : undefined}>
      <div className="ttl">
        <span>FRAGAMP</span>
        <span aria-hidden="true">_ □ ×</span>
      </div>
      <div className="lcd" aria-live="off">
        <b>{mmss(pl.time)}</b>
        <span className="win">
          <span className="scr">{file ? scroll + scroll : t("moreSite.amp.empty")}</span>
        </span>
      </div>
      <div className="ctl">
        <button type="button" title={t("moreSite.amp.restart")} aria-label={t("moreSite.amp.restart")} disabled={!can} onClick={pl.restart}>|◀</button>
        <button type="button" title={t("moreSite.amp.play")} aria-label={t("moreSite.amp.play")} aria-pressed={pl.state === "playing"} disabled={!can} onClick={() => pl.play(false)}>▶</button>
        <button type="button" title={t("moreSite.amp.pause")} aria-label={t("moreSite.amp.pause")} aria-pressed={pl.state === "paused"} disabled={!can} onClick={pl.pause}>❚❚</button>
        <button type="button" title={t("moreSite.amp.stop")} aria-label={t("moreSite.amp.stop")} disabled={!can} onClick={pl.stop}>■</button>
        <input className="vol" type="range" min={0} max={100} value={vol} aria-label={t("moreSite.amp.volume")} disabled={!url || muted} onChange={(e) => setVol(Number(e.target.value))} />
      </div>
      <small>{note}</small>
    </div>
  );
}
