// Practice > Grenades: the lineup library for a map (shipped era and book lineups, plus your own
// /savethrow ones) with your record on each, starting grenade practice on one, and the jump
// throw key (asked first: it goes in your own game config).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { serverText, useT } from "../../i18n";
import { BusyButton, Segmented, useAskText, useConfirm, useToast } from "../../ui";
import { deleteLineup, editLineup, loadLineups, setJumpThrow, THROW_GROUPS, throwGroup, type Lineup, type Mistake, type Overview } from "./practiceApi";
import { ANY, MapSelect, PQ, useStart } from "./shared";

const SOURCES = ["era", "book", "mine", "community"] as const;

export function Lineups({ overview, maps, map, setMap }: { overview: Overview; maps: string[]; map: string; setMap: (m: string) => void }) {
  const { t } = useT("practice");
  const q = useQuery({ queryKey: [...PQ, "lineups", map], queryFn: () => loadLineups(map), enabled: !!map });
  const [side, setSide] = useState("");
  const [kind, setKind] = useState("");
  const [source, setSource] = useState("");
  const [throwBy, setThrowBy] = useState("");
  const [pick, setPick] = useState<number | null>(null);
  const all = q.data?.lineups ?? [];
  // (each filter's counts are over what the other filters leave)
  const bySide = all.filter((l) => (!side || l.side === side) && (!kind || l.kind === kind));
  const bySource = bySide.filter((l) => !throwBy || throwGroup(l.how) === throwBy);
  const byThrow = bySide.filter((l) => !source || l.source === source);
  const shown = bySource.filter((l) => !source || l.source === source);
  const sel = shown.find((l) => l.id === pick) ?? shown[0];
  const { busy, run } = useStart();
  const nadeDrills = overview.drills.filter((d) => d.kind === "grenades" && (d.map === map || d.map === ANY));
  const allNades = nadeDrills.find((d) => d.id === "grenades") ?? nadeDrills.find((d) => d.map === ANY);
  const missed = (q.data?.mistakes ?? []).filter((m): m is Extract<Mistake, { type: "lineup" }> => m.type === "lineup");

  return (
    <div className="prac-pane">
      <div className="panel">
        <div className="prac-filters">
          <MapSelect maps={maps} value={map} onChange={(m) => { setMap(m); setPick(null); }} />
          <div className="field prac-field">
            <span>{t("lineups.side")}</span>
            <Segmented label={t("lineups.side")} current={side} onPick={setSide} options={[["", t("lineups.all")], ["t", "T"], ["ct", "CT"]]} />
          </div>
          <div className="field prac-field">
            <span>{t("lineups.grenade")}</span>
            <Segmented label={t("lineups.grenade")} current={kind} onPick={setKind} options={[["", t("lineups.all")], ["smoke", t("lineups.smoke")], ["flash", t("lineups.flash")], ["he", t("lineups.he")]]} />
          </div>
        </div>
        <div className="chips prac-chips" role="group" aria-label={t("lineups.title")}>
          <button type="button" className="chip" aria-pressed={source === ""} onClick={() => setSource("")}>
            {t("lineups.allSources")}
            <span className="chip-n">{bySource.length}</span>
          </button>
          {SOURCES.map((s) => {
            const n = bySource.filter((l) => l.source === s).length;
            return n || source === s ? (
              <button key={s} type="button" className="chip" aria-pressed={source === s} onClick={() => setSource(s)}>
                {t(`source.${s}`)}
                <span className="chip-n">{n}</span>
              </button>
            ) : null;
          })}
        </div>
        <div className="chips prac-chips" role="group" aria-label={t("lineups.throwBy")}>
          <span className="prac-chips-label">{t("lineups.throwBy")}</span>
          <button type="button" className="chip" aria-pressed={throwBy === ""} onClick={() => setThrowBy("")}>
            {t("lineups.all")}
            <span className="chip-n">{byThrow.length}</span>
          </button>
          {THROW_GROUPS.map((g) => (
            <button key={g} type="button" className="chip" aria-pressed={throwBy === g} onClick={() => setThrowBy(g)}>
              {t(`lineups.throwGroup.${g}`)}
              <span className="chip-n">{byThrow.filter((l) => throwGroup(l.how) === g).length}</span>
            </button>
          ))}
        </div>
        {q.isLoading ? (
          <p className="empty">…</p>
        ) : q.isError || q.data?.error ? (
          <p className="err-text">{q.data ? serverText(q.data) : t("lineups.loadFailed")}</p>
        ) : shown.length === 0 ? (
          <p className="empty">{t("lineups.none", { map })}</p>
        ) : (
          <table className="prac-lu">
            <thead>
              <tr>
                <th>{t("lineups.lineup")}</th>
                <th>{t("lineups.from")}</th>
                <th>{t("lineups.you")}</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((l) => (
                <tr key={l.id} className={l.id === sel?.id ? "on" : undefined} onClick={() => setPick(l.id)} tabIndex={0} aria-selected={l.id === sel?.id} onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && setPick(l.id)}>
                  <td>
                    <i className={`prac-k ${l.kind}`} aria-hidden="true" />
                    {l.name}
                    {l.tag && <span className="prac-tag">{l.tag}</span>}
                    <small>
                      {[l.from, l.to].filter(Boolean).join(" → ")} · {howLabel(t, l.how)}
                    </small>
                  </td>
                  <td>
                    <span className={`prac-src ${l.source}`}>{t(`source.${l.source}`)}</span>
                    <small>{l.source === "era" && l.n ? t("lineups.eraCount", { n: l.n }) : l.used_by.length ? `${t("lineups.usedBy")}: ${l.used_by.join(", ")}` : ""}</small>
                  </td>
                  <td className="prac-rec">{record(t, l)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        <p className="muted small-note">{t("lineups.saveHint")}</p>
        {missed.length > 0 && (
          <div className="prac-missed">
            <b>{t("lineups.missed", { map })}</b>
            <ul>
              {missed.slice(0, 4).map((m) => (
                <li key={m.id}>
                  <button type="button" className="prac-linkish" onClick={() => setPick(m.id)}>
                    {all.find((l) => l.id === m.id)?.name ?? `#${m.id}`}
                  </button>{" "}
                  <span className="muted">{t("record", { landed: m.landed, tries: m.tries })}</span>
                </li>
              ))}
            </ul>
          </div>
        )}
      </div>
      <div className="prac-stack">
        {all.length > 0 && <Picture lineups={shown} sel={sel?.id} onPick={setPick} />}
        {sel && <Detail key={sel.id} l={sel} map={map} />}
        <div className="panel">
          <div className="row prac-actions">
            {sel && (
              <BusyButton className="btn primary" busy={busy === "one"} disabled={busy !== null || !allNades} label={t("lineups.practiceThis")} busyLabel={overview.running ? t("switching") : t("starting")} onClick={() => allNades && void run("one", allNades.id, { map: allNades.map === ANY ? map : undefined, lineup: sel.id })} />
            )}
            {allNades && <BusyButton className="btn" busy={busy === "all"} disabled={busy !== null} label={t("lineups.practiceAll", { map })} busyLabel={overview.running ? t("switching") : t("starting")} onClick={() => void run("all", allNades.id, { map: allNades.map === ANY ? map : undefined })} />}
            {nadeDrills
              .filter((d) => d !== allNades)
              .map((d) => (
                <BusyButton key={d.id} className="btn" busy={busy === d.id} disabled={busy !== null} label={d.name} busyLabel={overview.running ? t("switching") : t("starting")} title={d.description} onClick={() => void run(d.id, d.id, { map: d.map === ANY ? map : undefined })} />
              ))}
          </div>
        </div>
        <JumpKey />
      </div>
    </div>
  );
}

type TFn = (k: string, v?: Record<string, string | number>) => string;
const howLabel = (t: TFn, how: string) => (["stand", "duck", "jump", "run"].includes(how) ? t(`lineups.how.${how}`) : how);
function record(t: TFn, l: Lineup) {
  const r = l.record;
  if (!r || !r.tries) return <span className="muted">{t("notTried")}</span>;
  // (U-101: "closest N units off", with what a unit is and which way is better on hover)
  return r.best >= 0 ? <span className="prac-best" title={t("recordBestTip")}>{t("recordBest", { landed: r.landed, tries: r.tries, best: r.best })}</span> : t("record", { landed: r.landed, tries: r.tries });
}

/** The lineups seen from above: where each is thrown from (a dot) and where it lands (a ring) */
function Picture({ lineups, sel, onPick }: { lineups: Lineup[]; sel?: number; onPick: (id: number) => void }) {
  const { t } = useT("practice");
  const box = useMemo(() => {
    const xs = lineups.flatMap((l) => [l.at[0], l.land[0]]);
    const ys = lineups.flatMap((l) => [l.at[1], l.land[1]]);
    if (!xs.length) return null;
    const [x0, x1, y0, y1] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
    const span = Math.max(x1 - x0, y1 - y0, 512) * 1.12;
    return { cx: (x0 + x1) / 2, cy: (y0 + y1) / 2, span };
  }, [lineups]);
  if (!box) return null;
  const X = (x: number) => ((x - box.cx) / box.span + 0.5) * 400;
  const Y = (y: number) => (0.5 - (y - box.cy) / box.span) * 400;
  return (
    <figure className="prac-map panel" aria-label={t("lineups.picture")}>
      <svg viewBox="0 0 400 400" role="img" aria-label={t("lineups.picture")}>
        {lineups.map((l) => {
          const on = l.id === sel;
          return (
            <g key={l.id} className={`prac-throw ${l.kind}${on ? " on" : ""}`} onClick={() => onPick(l.id)}>
              <line x1={X(l.at[0])} y1={Y(l.at[1])} x2={X(l.land[0])} y2={Y(l.land[1])} />
              <circle cx={X(l.at[0])} cy={Y(l.at[1])} r={on ? 5 : 3.5} />
              <circle className="land" cx={X(l.land[0])} cy={Y(l.land[1])} r={on ? 9 : 6} />
              <title>{l.name}</title>
            </g>
          );
        })}
      </svg>
      <figcaption className="muted small-note">{t("lineups.picture")}</figcaption>
    </figure>
  );
}

function Detail({ l, map }: { l: Lineup; map: string }) {
  const { t } = useT("practice");
  const ask = useConfirm();
  const askText = useAskText();
  const toast = useToast();
  const qc = useQueryClient();
  const [busy, setBusy] = useState<string | null>(null);
  const mine = l.id < 5000;
  const act = async (key: string, call: () => Promise<{ error?: string }>, done: string) => {
    setBusy(key);
    const r = await call().catch(() => ({ error: t("failed") }));
    setBusy(null);
    if (r.error) toast(serverText(r), true);
    else toast(done);
    void qc.invalidateQueries({ queryKey: [...PQ, "lineups", map] });
  };
  const rename = async () => {
    const name = await askText(t("lineups.renameAsk"), { label: t("lineups.rename"), value: l.name, max: 40 }, { ok: t("lineups.rename") });
    if (name?.trim()) await act("rename", () => editLineup(map, { op: "rename", id: l.id, name: name.trim() }), t("lineups.saved"));
  };
  const tip = async () => {
    const v = await askText(t("lineups.tipAsk"), { label: t("lineups.tip"), value: l.tip, max: 80 }, { ok: t("lineups.editTip") });
    if (v !== null) await act("tip", () => editLineup(map, { op: "tip", id: l.id, tip: v.trim() }), t("lineups.saved"));
  };
  const del = async () => {
    const text = t("lineups.deleteAsk", { name: l.name, map }) + (l.used_by.length ? ` ${t("lineups.deleteUsed", { plans: l.used_by.join(", ") })}` : "");
    if (await ask(text, { ok: t("lineups.delete"), danger: true })) await act("delete", () => deleteLineup(map, l.id), t("lineups.deleted"));
  };
  return (
    <div className="panel prac-detail">
      <div className="prac-drill-top">
        <h3>
          <i className={`prac-k ${l.kind}`} aria-hidden="true" />
          {l.name}
        </h3>
        <span className={`prac-src ${l.source}`}>{t(`source.${l.source}`)}</span>
      </div>
      {l.tag && <span className="prac-tag">{l.tag}</span>}
      {!!l.breaks?.length && <p className="muted small-note prac-breaks">{t("lineups.breaksNote")}</p>}
      {l.doors?.some((d) => d.state === "open") && <p className="muted small-note prac-breaks">{t("lineups.opensNote")}</p>}
      {l.doors?.some((d) => d.state === "shut") && <p className="muted small-note prac-breaks">{t("lineups.shutNote")}</p>}
      <dl>
        <dt>{t("lineups.stand")}</dt>
        <dd>
          {l.from || "–"}
          {l.exact && <small className="muted"> · {t("lineups.exact")}</small>}
        </dd>
        <dt>{t("lineups.throw")}</dt>
        <dd>{howLabel(t, l.how)}</dd>
        <dt>{t("lineups.lands")}</dt>
        <dd>{l.to || "–"}</dd>
        {l.tip && (
          <>
            <dt>{t("lineups.tip")}</dt>
            <dd>{l.tip}</dd>
          </>
        )}
        <dt>{t("lineups.you")}</dt>
        <dd>{record(t, l)}</dd>
        {l.used_by.length > 0 && (
          <>
            <dt>{t("lineups.usedBy")}</dt>
            <dd>{l.used_by.join(", ")}</dd>
          </>
        )}
      </dl>
      {mine && (
        <div className="row prac-actions">
          <BusyButton className="btn small" busy={busy === "rename"} disabled={busy !== null} label={t("lineups.rename")} busyLabel={t("saving")} onClick={() => void rename()} />
          <BusyButton className="btn small" busy={busy === "tip"} disabled={busy !== null} label={t("lineups.editTip")} busyLabel={t("saving")} onClick={() => void tip()} />
          <BusyButton className="btn small danger" busy={busy === "delete"} disabled={busy !== null} label={t("lineups.delete")} busyLabel={t("removing")} onClick={() => void del()} />
        </div>
      )}
    </div>
  );
}

function JumpKey() {
  const { t } = useT("practice");
  const ask = useConfirm();
  const toast = useToast();
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState<"set" | "clear" | null>(null);
  const clean = key.toLowerCase().replace(/[^a-z0-9_]/g, "").slice(0, 16);
  const go = async (k: string) => {
    if (!(await ask(k ? t("jump.ask", { key: k }) : t("jump.clearAsk"), { ok: k ? t("jump.askOk") : t("jump.clear"), danger: !k }))) return;
    setBusy(k ? "set" : "clear");
    const r = await setJumpThrow(k).catch(() => ({ error: t("failed") }) as { error: string; key?: string });
    setBusy(null);
    if (r.error) toast(serverText(r), true);
    else toast(k ? t("jump.done", { key: r.key ?? k }) : t("jump.cleared"));
  };
  return (
    <div className="panel prac-jump">
      <b>{t("jump.title")}</b>
      <p className="muted small-note">{t("jump.note")}</p>
      <div className="row prac-actions">
        <label className="prac-inline">
          <span>{t("jump.key")}</span>
          <input className="search" value={key} onChange={(e) => setKey(e.target.value)} placeholder={t("jump.placeholder")} maxLength={16} aria-label={t("jump.key")} />
        </label>
        <BusyButton className="btn" busy={busy === "set"} disabled={busy !== null || !clean} label={t("jump.set")} busyLabel={t("saving")} onClick={() => void go(clean)} />
        <BusyButton className="btn small" busy={busy === "clear"} disabled={busy !== null} label={t("jump.clear")} busyLabel={t("removing")} onClick={() => void go("")} />
      </div>
    </div>
  );
}
