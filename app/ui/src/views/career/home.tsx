// Home (careerux): the first-week guide, "Needs you" and Get ready's steps. Home itself is the old
// Week page (Week.tsx) with the next night up top; these are its new parts.
import { useState } from "react";
import { useT } from "../../i18n";
import type { Tab } from "./parts";
import type { TabProps } from "./tabProps";
import { oldWaiting, type Night, type View } from "./types";
import { featureOn } from "./more/Links";
import { openMore } from "./more/pages";

const SEEN = "ls.career.guide.seen";
const OFF = "ls.career.guide.off";

function read(key: string): string[] {
  try {
    return JSON.parse(localStorage.getItem(key) ?? "[]") as string[];
  } catch {
    return [];
  }
}
/** A page you've opened, for the guide's ticks (Career.tsx calls it on every move) */
export function markSeen(career: string, tab: string) {
  try {
    const all = read(SEEN);
    const k = `${career}:${tab}`;
    if (!all.includes(k)) localStorage.setItem(SEEN, JSON.stringify([...all, k].slice(-200)));
  } catch {
    /* private window: the guide just doesn't tick */
  }
}

/** Get ready's first step for a night: Scout them for a match, Plan & practice for the rest */
export const readyStart = (n: Night): Tab => (n.kind === "match" || n.kind === "lan" ? "scouting" : "practice");

/** The first-week guide: six steps you do anyway, ticked as you do them. Only in a career's first
 *  week (until its first match night is played), and gone for good with Skip. */
export function FirstWeek({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const c = view.career;
  const [off, setOff] = useState(() => read(OFF).includes(c.id));
  if (off || c.nights.some((n) => n.state === "done" && n.kind === "match")) return null;
  const seen = (tab: string) => read(SEEN).includes(`${c.id}:${tab}`);
  const played = c.nights.some((n) => n.state === "done");
  const steps: { id: string; done: boolean; go: Tab }[] = [
    { id: "team", done: seen("team"), go: "team" },
    { id: "locker", done: seen("locker") && !oldWaiting(c), go: "locker" },
    { id: "ready", done: seen("practice") || seen("scouting") || played, go: "practice" },
    { id: "play", done: played, go: "night" },
    { id: "result", done: seen("result"), go: "result" },
    { id: "match", done: false, go: "scouting" },
  ];
  const at = steps.findIndex((s) => !s.done);
  const cur = steps[at] ?? steps[steps.length - 1];
  const skip = () => {
    try {
      localStorage.setItem(OFF, JSON.stringify([...read(OFF), c.id]));
    } catch {
      /* private window */
    }
    setOff(true);
  };
  return (
    <section className="hm-guide" aria-label={t("guide.title")}>
      <div className="hm-guide-now">
        <span className="hm-lbl">{t("guide.title")} · {t("guide.of", { n: at + 1, count: steps.length })}</span>
        <b>{t(`guide.steps.${cur.id}.title`)}</b>
        <p>{t(`guide.steps.${cur.id}.text`)}</p>
        <div className="hm-guide-row">
          <button type="button" className="btn primary small" onClick={() => openTab(cur.go)}>{t(`guide.steps.${cur.id}.go`)}</button>
          <button type="button" className="link" onClick={skip}>{t("guide.skip")}</button>
        </div>
      </div>
      <ol className="hm-guide-steps">
        {steps.map((s, i) => (
          <li key={s.id} className={s.done ? "done" : i === at ? "cur" : ""}>
            <button type="button" onClick={() => openTab(s.go)}>{t(`guide.steps.${s.id}.title`)}</button>
          </li>
        ))}
      </ol>
    </section>
  );
}

/** What waits for you this week, at most a few lines, each with its one button. Nothing: no box. */
export function NeedsYou({ view, openTab }: Pick<TabProps, "view" | "openTab">) {
  const { t } = useT("career");
  const c = view.career;
  const rows: { key: string; text: string; go: string; act: () => void; tag?: string }[] = [];
  if (view.waiting > 0) rows.push({ key: "locker", text: t("night.waitingAnswers", { count: view.waiting }), go: t("night.toLocker"), act: () => openTab("locker") });
  const cup = view.more?.cups?.cup;
  if (cup?.state === "offer" && featureOn(view, "cups")) rows.push({ key: "cup", tag: t("home.new"), text: t("home.cupOffer", { name: cup.name, entry: view.more?.cups.entry ?? 5, prize: view.more?.cups.prize ?? 30 }), go: t("home.look"), act: () => openMore(openTab as never, "m-cup") });
  const tired = (view.more?.rest?.players ?? []).filter((p) => p.word === "tired" || p.word === "worn");
  if (tired.length && featureOn(view, "burnout")) {
    const names = tired.map((p) => c.players.find((x) => x.id === p.id)?.name ?? p.id);
    rows.push({ key: "tired", text: t("home.tired", { count: names.length, names: names.join(", ") }), go: t("home.look"), act: () => openMore(openTab as never, "m-life") });
  }
  if (!rows.length) return null;
  return (
    <section className="hm-needs wk-box" aria-label={t("home.needs")}>
      <h2>{t("home.needs")}</h2>
      <ul>
        {rows.map((r) => (
          <li key={r.key}>
            <span>{r.tag && <em className="hm-tag">{r.tag}</em>}{r.text}</span>
            <button type="button" className="wk-btn wk-small" onClick={r.act}>{r.go}</button>
          </li>
        ))}
      </ul>
    </section>
  );
}

/** Get ready's steps, over Scouting, Practice and the match night page: one way through the
 *  evening, each step skippable, Play always there. */
export function GetReadyRail({ view, tab, openTab }: Pick<TabProps, "view" | "openTab"> & { tab: Tab }) {
  const { t } = useT("career");
  const next = view.career.nights.find((n) => n.state !== "done");
  const steps: Tab[] = ["scouting", "practice", "night"];
  const i = steps.indexOf(tab);
  if (i < 0 || !next) return null;
  return (
    <nav className="hm-rail" aria-label={t("menu.getReady")}>
      {steps.map((s, k) => (
        <button key={s} type="button" aria-current={s === tab ? "step" : undefined} className={k < i ? "done" : ""} onClick={() => openTab(s)}>
          <b>{k + 1}. {t(`home.steps.${s}.name`)}</b>
          <small>{t(`home.steps.${s}.sub`)}</small>
        </button>
      ))}
      {tab !== "night" && (
        <button type="button" className="hm-rail-play" onClick={() => openTab("night")}>{t("home.playNow")}</button>
      )}
    </nav>
  );
}

export type { View };
