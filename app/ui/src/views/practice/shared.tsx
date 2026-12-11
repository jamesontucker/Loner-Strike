// Practice page pieces the panes share: the map picker, starting a drill (with its spinner and
// toast), a session's numbers as tiles.

import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { fmtDate, serverText, tr, useT } from "../../i18n";
import { useToast } from "../../ui";
import { startDrill, type Kind, type StartOpts, type Summary } from "./practiceApi";

export const ANY = "*";

/** The page's queries (one key, so a change reloads them all) */
export const PQ = ["practice"] as const;

export const kindLabel = (k: Kind | string) => tr(`practice:kind.${k}`);
export const sourceLabel = (s: string, builtin = false) => (s ? tr(`practice:source.${s === "comm" ? "community" : s}`) : builtin ? tr("practice:source.builtin") : tr("practice:source.mine"));
export const when = (unix: number) => fmtDate(unix * 1000, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });

export function MapSelect({ maps, value, onChange, label }: { maps: string[]; value: string; onChange: (m: string) => void; label?: string }) {
  const { t } = useT("practice");
  return (
    <label className="field prac-field">
      <span>{label ?? t("map")}</span>
      <select value={value} onChange={(e) => onChange(e.target.value)} aria-label={label ?? t("map")}>
        {!maps.includes(value) && <option value={value}>{value || t("pickMap")}</option>}
        {maps.map((m) => (
          <option key={m} value={m}>
            {m}
          </option>
        ))}
      </select>
    </label>
  );
}

/** Start (or switch to) a drill: which button is busy, and the call with its toast */
export function useStart() {
  const { t } = useT("practice");
  const toast = useToast();
  const qc = useQueryClient();
  const [busy, setBusy] = useState<string | null>(null);
  const run = async (key: string, drill: string, o: StartOpts) => {
    setBusy(key);
    const r = await startDrill(drill, o).catch(() => ({ error: t("failed") }) as { error: string; live?: boolean; map?: string });
    setBusy(null);
    if (r.error) toast(serverText(r), true);
    else toast(r.live ? t("switched") : t("started", { map: r.map ?? o.map ?? "" }));
    void qc.invalidateQueries({ queryKey: PQ });
  };
  return { busy, run };
}

const secs = (ms: number | null | undefined) => (ms == null ? "–" : `${(ms / 1000).toFixed(2)} s`);

/** A session's telling numbers for its kind: [value, label] */
export function statsFor(s: Summary): [string, string][] {
  const L = (k: string) => tr(`practice:review.stat.${k}`);
  switch (s.kind) {
    case "grenades":
      return [
        [String(s.throws), L("throws")],
        [s.throws ? `${Math.round((s.landed * 100) / s.throws)}%` : "–", L("landed")],
      ];
    case "prefire":
      return [
        [s.best_run_ms == null ? "–" : `${(s.best_run_ms / 1000).toFixed(1)} s`, L("bestRun")],
        [secs(s.react_ms), L("react")],
        [`${s.hs_pct}%`, L("hs")],
      ];
    case "retake":
    case "execute":
      return [
        [`${s.won}-${s.lost}`, L("rounds")],
        [String(s.kills), L("kills")],
      ];
    default:
      return [
        [String(s.kills), L("kills")],
        [`${s.hs_pct}%`, L("hs")],
        [`${s.hit_pct}%`, L("hits")],
        [`${s.stopped_pct}%`, L("stopped")],
        ...(s.react_ms != null ? ([[secs(s.react_ms), L("react")]] as [string, string][]) : []),
      ];
  }
}

export function StatTiles({ s }: { s: Summary }) {
  return (
    <div className="prac-stat">
      {statsFor(s).map(([v, l]) => (
        <div key={l}>
          <b>{v}</b>
          <span>{l}</span>
        </div>
      ))}
    </div>
  );
}
