// Shared pieces of the people group's pages (Living world, Gear, Transfers, #pickup, Real life,
// Trophy cabinet, Make a player): the page header, and one of our Locker room questions shown on
// its page (pcBroke, lifeAway, poachOffer, pickupFind), answered through the same route as the
// Locker room (POST /api/career/:id/answer).
import type { ReactNode } from "react";
import { postJson, useActions } from "../../../api";
import { hasText, useT } from "../../../i18n";
import { useToast } from "../../../ui";
import { gk } from "../parts";
import { failed, type Career as CareerData, type View } from "../types";
import "./people.css";

/** Texts of this group (career.json "morePeople") */
export const P = (k: string) => `morePeople.${k}`;

export function Hdr({ title, sub, children }: { title: string; sub?: ReactNode; children?: ReactNode }) {
  return (
    <header className="mp-hdr">
      <div>
        <h1>{title}</h1>
        {sub && <p className="mp-dim">{sub}</p>}
      </div>
      {children && <div className="mp-row">{children}</div>}
    </header>
  );
}

/** A week number that keeps counting across seasons (events.rs abs_week) */
export const absWeek = (c: CareerData, week = c.week) => ((c.year - 2000) * 2 + (c.season.toLowerCase() === "fall" ? 1 : 0)) * 40 + week;
/** The week of this season an absolute week falls in (null: another season) */
export const seasonWeek = (c: CareerData, abs: number) => {
  const w = abs - absWeek(c, 0);
  return w >= 1 && w <= 40 ? w : null;
};

export const playerName = (c: CareerData, id: string) => (id === "you" ? c.clan.name : c.players.find((p) => p.id === id)?.name ?? id);

/** An open question of ours (not answered yet), with its index in career.events */
export function openQuestion(c: CareerData, id: string) {
  const i = c.events.findIndex((e) => e.id === id && e.answer === null);
  return i < 0 ? null : { i, e: c.events[i] };
}

/** One of our questions on its page: what they said, and the choices (each with what it does) */
export function Question({ view, setView, id, hints, place, lead = [] }: { view: View; setView: (v: View) => void; id: string; hints: string[]; place?: string; lead?: string[] }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const q = openQuestion(c, id);
  if (!q) return null;
  const args = { ...(q.e.args as Record<string, string>) };
  const name = playerName(c, q.e.who);
  const key = `career:answer:${c.id}`;
  const sending = busy(key);
  const says: string[] = [...lead];
  for (let k = 0; k < 6 && hasText(`more.events.${id}.say.${k}`, "career"); k++) says.push(t(gk(`more.events.${id}.say.${k}`, args.g), args));
  const n = view.more?.open.find((o) => o.id === id)?.choices ?? hints.length;
  const answer = (choice: number) =>
    run(key, async () => {
      const r = await postJson<View | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/answer`, { event: q.i, choice }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
    }, t("locker.sending"));
  return (
    <div className="mp-event" data-question={id} aria-busy={sending || undefined}>
      <div className="eh">
        <span><b>{name}</b> · {t(P("pm"))}</span>
        <span>{place ?? t(P("lockerRoom"))}</span>
      </div>
      <div className="eb">
        {says.map((s, k) => (
          <div key={k}><span className="nn">&lt;{name}&gt;</span> {s}</div>
        ))}
      </div>
      <div className="ec">
        {Array.from({ length: n }, (_, k) => (
          <button key={k} type="button" disabled={sending} onClick={() => answer(k)}>
            <kbd>{sending ? <span className="spinner" aria-hidden="true" /> : k + 1}</kbd>
            {sending ? t("locker.sending") : t(gk(`more.events.${id}.choices.${k}.label`, args.g), args)}
            {hints[k] && <small>{hints[k]}</small>}
          </button>
        ))}
      </div>
      <p className="ed">{t(P("questionNote"))}</p>
    </div>
  );
}

/** A little "Saving…" next to a switch while it saves */
export function Busy({ on, label }: { on: boolean; label: string }) {
  return on ? (
    <span className="mp-busy" role="status">
      <span className="spinner" aria-hidden="true" />
      {label}
    </span>
  ) : null;
}
