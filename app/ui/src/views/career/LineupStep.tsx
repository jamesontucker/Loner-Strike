// Get ready's first step (careerux): tonight's five and the bench, swapped in two clicks, with your
// spot and who calls. The same /lineup and /role calls as the Team page (lineup.rs, role.rs); the
// Team page keeps its 3D stage, this step is about tonight.
import { useState } from "react";
import { postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { useToast } from "../../ui";
import { Portrait } from "./models";
import { RolePanel } from "./parts";
import type { TabProps } from "./tabProps";
import { failed, type Fail, type View } from "./types";

const YOU = "you";
const ORDER = ["entry", "awp", "anchor", "support", "lurk"];

export default function LineupStep({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const by = (id: string) => c.players.find((p) => p.id === id);
  const youPlay = view.role?.kind !== "coach" && view.next?.you_play !== false;
  const home = view.next?.home ?? c.players.filter((p) => p.clan === c.clan.id && !p.bench).map((p) => p.id);
  const posOf = (id: string) => (id === YOU ? view.you_pos : (by(id)?.pos ?? ""));
  const five = [...home.filter((id) => by(id)), ...(youPlay ? [YOU] : [])].sort((a, b) => ((ORDER.indexOf(posOf(a)) + 6) % 6) - ((ORDER.indexOf(posOf(b)) + 6) % 6));
  const bench = c.players.filter((p) => p.clan === c.clan.id && !five.includes(p.id));
  const nameOf = (id: string) => (id === YOU ? t("lineup.you") : (by(id)?.name ?? id));
  const [pick, setPick] = useState<string | null>(null);
  const key = `career:lineup:${c.id}`;
  const swap = (a: string, b: string) =>
    run(key, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/lineup`, { a, b }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      setPick(null);
      toast(t("team2.swapped", { a: nameOf(a), b: nameOf(b) }));
    }, t("team2.swapping"));
  // (two of your clan, never two on the bench, and you only trade places with one of the five)
  const benched = (id: string) => id !== YOU && !five.includes(id);
  const ok = (a: string, b: string) => a !== b && !(benched(a) && benched(b)) && !(a === YOU && benched(b)) && !(b === YOU && benched(a));
  const click = (id: string) => {
    if (busy(key)) return;
    if (!pick) return setPick(id);
    if (pick === id) return setPick(null);
    if (ok(pick, id)) return swap(pick, id);
    setPick(id);
  };
  const card = (id: string) => {
    return (
      <button key={id} type="button" className={`lu-card${pick === id ? " sel" : ""}${pick && pick !== id && !ok(pick, id) ? " off" : ""}`} aria-pressed={pick === id} onClick={() => click(id)}>
        <Portrait id={id === YOU ? `you:${c.id}` : id} name={nameOf(id)} game={c.game} size={64} />
        <span>
          <b>{nameOf(id)}</b>
          <span className="sm dim">{t(`lineup.pos.${posOf(id) || "anchor"}`)}</span>
        </span>
      </button>
    );
  };
  return (
    <div className="wk-page lu-page">
      <section className="wk-hdr">
        <div>
          <h2>{t("lineupStep.title")}</h2>
          <p className="wk-dim">{pick ? t("lineupStep.picking", { name: nameOf(pick) }) : t("lineupStep.sub")}</p>
        </div>
        {busy(key) && <span className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("team2.swapping")}</span>}
      </section>
      <section className="wk-box">
        <h2>{t("lineupStep.five")}</h2>
        <div className="lu-row">{five.map((id) => card(id))}</div>
        {bench.length > 0 && (
          <>
            <h2 className="lu-gap">{t("team2.bench")}</h2>
            <div className="lu-row">{bench.map((p) => card(p.id))}</div>
          </>
        )}
      </section>
      {/* (your spot and who calls; the Captain/Coach switch and the trail stay on Team; F-14) */}
      {view.role && <RolePanel view={view} setView={setView} compact line />}
      <p className="wk-sm wk-dim">
        {t("lineupStep.more")} <button type="button" className="link inline" onClick={() => openTab("team")}>{t("menu.roster")}</button>
      </p>
    </div>
  );
}
