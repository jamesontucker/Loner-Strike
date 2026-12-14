// The coach's switch for Play games (playcoach.rs), in Quick play's form and on Match reviews, and
// the quiet line over a game the coach is recording. Small on purpose: Quick play loads it.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJson, postJson, targetKey, useActions } from "../../api";
import { useT } from "../../i18n";
import { useNav } from "../../store";
import { Info, useToast } from "../../ui";
import "./switch.css";

type Brief = { id: string; at: number; map: string; score: [number, number]; rounds: number; minutes: number; bots: number; team: number; you: { k: number; d: number } | null; replay: boolean; note: { kind: string; key: string; args: Record<string, unknown> } | null };
export type { Brief };
export type CoachOverview = { on: boolean; keep: number; cap_mb: number; modes: string[]; recording: boolean; disk_mb: number; reviews: Brief[] };

export const failed = (v: unknown): v is { ok: false; error: string } => !!v && typeof v === "object" && (v as { ok?: boolean }).ok === false;

export function useCoach() {
  return useQuery({ queryKey: ["coach"], queryFn: () => getJson<CoachOverview>("/api/coach"), enabled: targetKey() === "local", refetchInterval: 30000 });
}

/** The coach's switch, as Quick play shows it: Off / On, and what it does in one line */
export function CoachSwitch({ mode, here }: { mode?: string; /** on Match reviews itself: no link to it */ here?: boolean }) {
  const { t } = useT("coach");
  const q = useCoach();
  const qc = useQueryClient();
  const toast = useToast();
  const { run, busy } = useActions();
  const v = q.data;
  if (!v || !Array.isArray(v.modes)) return null;
  const fits = !mode || v.modes.includes(mode);
  const key = "coach:switch";
  const set = (on: boolean) =>
    run(key, async () => {
      const r = await postJson<CoachOverview | { ok: false; error: string }>("/api/coach/settings", { on }).catch(() => ({ ok: false as const, error: t("common:errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      qc.setQueryData(["coach"], r);
    }, t("switch.saving"));
  return (
    <div className="field coach-switch">
      <span id="coach-switch">{t("switch.name")}<Info text={t("switch.info")} /></span>
      <div className="coach-switch-row">
        <div className="seg" role="group" aria-labelledby="coach-switch">
          {([false, true] as const).map((on) => (
            <button key={String(on)} type="button" aria-pressed={v.on === on} disabled={busy(key)} onClick={() => on !== v.on && set(on)}>{t(on ? "switch.on" : "switch.off")}</button>
          ))}
        </div>
        {busy(key) && (
          <span className="muted" role="status">
            <span className="spinner" aria-hidden="true" /> {t("switch.saving")}
          </span>
        )}
      </div>
      <small className="same-as">
        {fits ? t("switch.line") : t("switch.classicOnly")}{" "}
        {v.reviews.length > 0 && !here && <button type="button" className="link inline" onClick={() => useNav.getState().go("reviews")}>{t("switch.reviews")}</button>}
      </small>
    </div>
  );
}

/** Over a game: the coach is recording it (a quiet line) */
export function CoachRecordingNote() {
  const { t } = useT("coach");
  const q = useCoach();
  if (!q.data?.recording) return null;
  return <p className="muted coach-live" role="status"><span className="coach-dot" aria-hidden="true" /> {t("switch.recording")}</p>;
}

