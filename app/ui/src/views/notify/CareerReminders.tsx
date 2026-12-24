// The phone page's Career reminders: the same moments the computer's notifications carry
// (careernotify.rs's recent list) and the next match night, each a tap away from its page.
// Shown on the phone (on the computer the notifications themselves do this job).

import { fmtDate, serverText, useT, type T } from "../../i18n";
import { useNav } from "../../store";
import { useNotify, type NextNight } from "./NotifySettings";
import "./notify.css";

/** Opens a moment's page (the Career page reads it: Career.tsx) */
export const openMoment = (open: string) => useNav.getState().go("career", open);

const when = (at: number) => fmtDate(at * 1000, { weekday: "short", hour: "numeric", minute: "2-digit" });

function nightLine(n: NextNight, t: T) {
  const vars = { vs: n.vs, map: n.map, clan: n.clan, kind: t(`reminders.kinds.${n.kind === "scrim" ? "scrim" : n.kind === "cup" ? "cup" : "match"}`) };
  return n.at ? t("reminders.nextAt", { ...vars, when: when(n.at) }) : t("reminders.next", vars);
}

export default function CareerReminders({ career }: { /** only this career's (the Week tab) */ career?: string }) {
  const { t } = useT("settings");
  // (a phone page left open: new ones come in by themselves)
  const info = useNotify(60000).data;
  if (!info) return null;
  const next = (info.next ?? []).filter((n) => !career || n.career === career).slice(0, career ? 1 : 2);
  const recent = (info.recent ?? []).filter((m) => !career || m.career === career).slice(0, 5);
  if (!next.length && !recent.length) return null;
  return (
    <section className="panel career-reminders" aria-label={t("reminders.title")}>
      <h3>{t("reminders.title")}</h3>
      {next.map((n) => (
        <button key={`${n.career}:${n.night}`} type="button" className="reminder next" onClick={() => openMoment(n.open)}>
          <span className="reminder-tag">{t("reminders.upNext")}</span>
          <span className="reminder-body">{nightLine(n, t)}</span>
        </button>
      ))}
      {recent.length > 0 && (
        <ul className="reminder-list">
          {recent.map((m) => (
            <li key={m.id}>
              <button type="button" className="reminder" onClick={() => openMoment(m.open)}>
                <span className="reminder-body">{serverText(m, "body")}</span>
                <span className="reminder-when muted">{fmtDate(m.at * 1000, new Date(m.at * 1000).toDateString() === new Date().toDateString() ? { hour: "numeric", minute: "2-digit" } : { weekday: "short", hour: "numeric", minute: "2-digit" })}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
