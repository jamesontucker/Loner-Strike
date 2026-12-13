// "Bring my saved bases" (savedbases.rs): on a hosted server's Base Builder settings, whether the
// bases you saved in Play (/savebase) go to that server too and stay in step with Play.
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJsonAt, postJsonAt, useActions } from "../api";
import { fmtList, useT } from "../i18n";
import { Switch, useToast } from "../ui";

type View = { ok?: boolean; on?: boolean; count?: number; maps?: { map: string; bases: string[] }[]; onServer?: number; error?: string };

export function PlayBases({ server }: { server: string }) {
  const { t } = useT("rules");
  const toast = useToast();
  const qc = useQueryClient();
  const { run, busy } = useActions();
  const key = ["playBases", server];
  const q = useQuery({ queryKey: key, queryFn: ({ signal }) => getJsonAt<View>(`/api/basebuilder/play-bases?server=${encodeURIComponent(server)}`, null, signal) });
  const v = q.data;
  if (!v || v.ok === false) return null;
  const k = `playbases:${server}`;
  const flip = (on: boolean) =>
    run(k, async () => {
      const r = await postJsonAt<View>("/api/basebuilder/play-bases", { server, on }, null).catch((): View => ({ ok: false, error: t("unreachable") }));
      if (r.ok === false) toast(r.error ?? t("unreachable"), true);
      else toast(on ? t("playBases.turnedOn", { count: r.onServer ?? 0 }) : t("playBases.turnedOff"));
      await qc.invalidateQueries({ queryKey: key });
    }, t("playBases.saving"));
  const maps = (v.maps ?? []).map((m) => m.map);
  return (
    <div className="panel settings-list play-bases">
      <div className="row between setting-line toggle">
        <div>
          <b>{t("playBases.title")}</b>
          <p className="muted">{t("playBases.note")}</p>
          <p className="muted">
            {v.count ? t("playBases.have", { count: v.count, maps: fmtList(maps.slice(0, 4)) + (maps.length > 4 ? "…" : "") }) : t("playBases.none")}
            {v.on && v.count ? ` ${t("playBases.onServer", { count: v.onServer ?? 0 })}` : ""}
          </p>
          {busy(k) && (
            <p className="muted play-bases-busy">
              <span className="spinner" aria-hidden="true" />
              {t("playBases.saving")}
            </p>
          )}
        </div>
        <Switch on={!!v.on} label={t("playBases.title")} disabled={busy(k)} onChange={flip} />
      </div>
    </div>
  );
}
