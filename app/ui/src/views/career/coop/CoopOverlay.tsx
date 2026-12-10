// Co-op Career in a friend's overlay window (and the phone): tonight's score from the host's app over
// the co-op link, the ready check to answer, and Join. No host-only controls (pause, swap, plan forcing).
import { useEffect, useState } from "react";
import { getJson, postJson, useActions } from "../../../api";
import { useT } from "../../../i18n";
import { BusyButton, useToast } from "../../../ui";
import type { Joined, JoinedView } from "./types";
import "./coop.css";

/** The clans this app plays in as a friend, with their views (every few seconds while shown) */
function useJoinedViews(every = 5000) {
  const [views, setViews] = useState<JoinedView[]>([]);
  useEffect(() => {
    let stop = false;
    const look = async () => {
      const r = await getJson<{ joined: Joined[] }>("/api/coop/joined").catch(() => null);
      const out: JoinedView[] = [];
      for (const j of r?.joined ?? []) {
        const v = await getJson<JoinedView>(`/api/coop/joined/${encodeURIComponent(j.id)}`).catch(() => null);
        if (v && "joined" in v) out.push(v);
      }
      if (!stop) setViews(out);
    };
    void look();
    const h = window.setInterval(look, every);
    return () => {
      stop = true;
      window.clearInterval(h);
    };
  }, [every]);
  return views;
}

export function CoopOverlay() {
  const { t } = useT("coop");
  const views = useJoinedViews();
  const { run, busy } = useActions();
  const toast = useToast();
  const shown = views.filter((x) => x.view && ((x.view.server?.up && x.view.server.in) || (x.view.ready && x.view.next?.in_five && !x.view.ready.mine)));
  if (!shown.length) return null;
  return (
    <div className="coop-ov" data-coop-overlay>
      {shown.map(({ joined: j, view: v }) => {
        const live = v!.server?.live;
        return (
          <section key={j.id} className="coop-ready-banner on">
            <div>
              <b>{j.clan} · {t("ov.vs", { vs: v!.next?.vs ?? "" })}</b>
              <p className="rooms-small">{live ? t("ov.score", { round: live.round + 1, max: live.maxrounds, us: live.score[0], them: live.score[1] }) : v!.server?.up ? t("ready.serverUp", { vs: v!.next?.vs ?? "" }) : t("ready.title", { vs: v!.next?.vs ?? "", map: v!.next?.map ?? "" })}</p>
            </div>
            {!v!.server?.up && v!.ready && (
              <span className="rooms-row">
                {(["ready", "cant"] as const).map((a) => (
                  <BusyButton key={a} busy={busy(`coopov:${j.id}:${a}`)} label={t(`ready.${a}`)} busyLabel={t("saving")} onClick={() => run(`coopov:${j.id}:${a}`, async () => {
                    const r = await postJson<{ error?: string }>(`/api/coop/joined/${encodeURIComponent(j.id)}/act`, { do: "ready", night: v!.ready!.night, answer: a }).catch(() => ({ error: t("unreachable") }));
                    if (r.error) toast(r.error, true);
                  }, t("saving"))} />
                ))}
              </span>
            )}
          </section>
        );
      })}
    </div>
  );
}
