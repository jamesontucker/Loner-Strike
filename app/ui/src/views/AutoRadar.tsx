// 2.0: auto radar (tools/autoradar.rs). Maps with no overview get one made in the background
// (Settings › Game, on by default). This file: what it's doing now (the setting's busy line) and a
// quiet note when one is made ("Made a radar for ze_dustwood_lb").

import { useQuery } from "@tanstack/react-query";
import { useEffect, useRef } from "react";
import { getJsonAt } from "../api";
import { queryClient } from "../queries";
import { useToast } from "../ui";
import { tr, useT } from "../i18n";

export type AutoRadar = { on: boolean; working: string | null; queued: number; seq: number; made: { seq: number; map: string; at: number }[] };

export const AUTO_RADAR = ["autoRadar"];

/** What auto radar is doing: asked often while it makes one, now and then otherwise. */
export const useAutoRadar = () =>
  useQuery({
    queryKey: AUTO_RADAR,
    queryFn: ({ signal }) => getJsonAt<AutoRadar>("/api/tools/radar-auto", null, signal),
    refetchInterval: (q) => (q.state.data && (q.state.data.working || q.state.data.queued) ? 3000 : 20000),
    retry: false,
  });

/** "Made a radar for X" (or a few, as one note), for radars made after the app's window opened. */
export function madeNote(maps: string[]): string {
  if (maps.length === 1) return tr("overview:autoMadeOne", { map: maps[0] });
  if (maps.length <= 3) return tr("overview:autoMadeFew", { maps: maps.slice(0, -1).join(", "), last: maps[maps.length - 1] });
  return tr("overview:autoMadeMany", { count: maps.length });
}

/** Mounted once (App.tsx): a quiet note for each radar made, and the map lists told to look again. */
export function AutoRadarNotes() {
  const toast = useToast();
  const q = useAutoRadar();
  const seen = useRef<number | null>(null);
  useEffect(() => {
    const d = q.data;
    if (!d) return;
    // (radars made before the window opened aren't news)
    if (seen.current === null) {
      seen.current = d.seq;
      return;
    }
    const fresh = d.made.filter((m) => m.seq > seen.current!);
    seen.current = d.seq;
    if (!fresh.length) return;
    toast(madeNote(fresh.map((m) => m.map)));
    // the map lists show the radar picture now
    queryClient.invalidateQueries({ queryKey: ["maps"] });
    queryClient.invalidateQueries({ queryKey: ["tools-map-facts"] });
    for (const m of fresh) queryClient.invalidateQueries({ queryKey: ["tools", "overview", m.map] });
  }, [q.data]); // eslint-disable-line react-hooks/exhaustive-deps
  return null;
}

/** Under the setting: the map it's making a radar for right now. */
export function AutoRadarNow() {
  const { t } = useT("settings");
  const q = useAutoRadar();
  const w = q.data?.working;
  if (!w || !q.data?.on) return null;
  return (
    <p className="muted small-note row" role="status">
      <span className="spinner" aria-hidden="true" /> {t("game.autoRadarMaking", { map: w })}
    </p>
  );
}
