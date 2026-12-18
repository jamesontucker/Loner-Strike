// The coach beyond the three notes (career/halftime.rs): his map on the result (v5 mockup
// 12-result: where your clan died, where theirs did, and a numbered pin where a note points),
// his half-time notes for the overlay, the phone page and the match page, and, with AI
// Conversation on, each note in his own words (the written note stays when the model can't).
import { useEffect, useState } from "react";
import { getJson, postJson } from "../../api";
import { useT } from "../../i18n";
import { nickOf } from "./parts";
import type { Career as CareerData, Night, Note } from "./types";
import "./coach.css";

/** A night's half-time notes (career/halftime.rs: the night's extra "half") */
export type HalfTime = { match: string; round: number; score: [number, number]; map: string; notes: Note[] };
export const halfOf = (n: Night | undefined | null) => (n as (Night & { half?: HalfTime }) | undefined | null)?.half ?? null;

// (asked once per career, night, part and set of notes in this window: the overlay, the phone page
// and the match page may all show the same notes, and a page shown again reads the same answer. A
// replayed night or the next match's half has other notes, so it asks again; U-058)
const asked = new Map<string, Promise<(string | null)[]>>();

/** What identifies a set of notes: their keys and facts, short (a replayed night writes new ones) */
export function notesTag(notes: Note[]) {
  const s = JSON.stringify(notes.map((x) => [x.key, x.args]));
  let h = 5381;
  for (let i = 0; i < s.length; i++) h = ((h * 33) ^ s.charCodeAt(i)) >>> 0;
  return `${notes.length}.${h.toString(36)}`;
}

/** With AI Conversation on, the coach says notes in his own words once (kept with the night);
 *  returns whether he's writing now. `onSaid` gets the lines when they come, and [] first whenever
 *  the night or its notes change, so words for another night or try never stay on screen. */
export function useCoachWords(careerId: string, night: string, half: boolean, notes: Note[], talk: boolean, onSaid: (said: (string | null)[]) => void) {
  const [writing, setWriting] = useState(false);
  const need = talk && !!careerId && !!night && notes.length > 0 && notes.some((x) => !x.said);
  const key = `${careerId}:${night}:${half ? "half" : "result"}:${notesTag(notes)}`;
  useEffect(() => {
    onSaid([]);
    if (!need) {
      setWriting(false);
      return;
    }
    let p = asked.get(key);
    if (!p) {
      const mine: Promise<(string | null)[]> = postJson<{ ok?: boolean; said?: (string | null)[] }>(`/api/career/${encodeURIComponent(careerId)}/coach-say`, { night, half })
        .then((r) => (Array.isArray(r?.said) ? r.said : []))
        .catch(() => [] as (string | null)[])
        .then((said) => {
          // (nothing said, the model off, slow or filtered: a later page may ask again)
          if (!said.some(Boolean) && asked.get(key) === mine) asked.delete(key);
          return said;
        });
      p = mine;
      asked.set(key, p);
    }
    let gone = false;
    setWriting(true);
    p.then((said) => {
      if (gone) return;
      onSaid(said);
      setWriting(false);
    });
    return () => {
      gone = true;
    };
  }, [key, need]);
  return writing;
}

/** A note's words: the coach's own when he said it, else the written one */
export function useNoteText() {
  const { t } = useT("career");
  return (x: Note, said?: string | null) => said || x.said || t(x.key, x.args as Record<string, string>);
}

type MapData = { ok?: boolean; error?: string; map: string; w: number; h: number; picture: string; dots: { round: number; t: number; fell: [number, number]; at: [number, number]; ours: boolean; of: string; by: string }[]; pins: { n: number; kind: string; at: [number, number] }[] };

/** Whether the coach-map answer has everything the map draws (halftime.rs api_map) */
const wholeMap = (d: unknown): d is MapData => {
  const m = d as Partial<MapData> | null;
  return !!m && typeof m.picture === "string" && typeof m.w === "number" && typeof m.h === "number" && Array.isArray(m.dots) && Array.isArray(m.pins);
};

/** The coach's map of a night: the map from above, your deaths (crosses), theirs (dots), and a
 *  numbered pin for each note about a place. `focus`: a note's rounds stand out. */
export function CoachMap({ c, n, focus }: { c: CareerData; n: Night; focus?: number[] | null }) {
  const { t } = useT("coachnotes");
  const [data, setData] = useState<MapData | null>(null);
  const [failed, setFailed] = useState("");
  useEffect(() => {
    let gone = false;
    setData(null);
    setFailed("");
    getJson<MapData>(`/api/career/${encodeURIComponent(c.id)}/coach-map/${encodeURIComponent(n.id)}`)
      // (only a whole answer is drawn: anything else, an older app's or a broken one, says the map isn't there)
      .then((d) => !gone && (d?.error ? setFailed(d.error) : wholeMap(d) ? setData(d) : setFailed(t("map.noMap", { map: n.result?.map ?? n.map }))))
      .catch(() => !gone && setFailed(t("map.noMap", { map: n.result?.map ?? n.map })));
    return () => {
      gone = true;
    };
  }, [c.id, n.id]);
  // (the map picture is drawn on the first open of a map, which takes a moment: a spinner and
  // a label over the box until it's in, never a blank box; the deaths and pins show already)
  const picture = data?.picture ?? "";
  const [pic, setPic] = useState<"loading" | "ready" | "failed">("loading");
  useEffect(() => {
    if (!picture) return;
    let gone = false;
    setPic("loading");
    const img = new Image();
    img.onload = () => !gone && setPic("ready");
    img.onerror = () => !gone && setPic("failed");
    img.src = picture;
    return () => {
      gone = true;
    };
  }, [picture]);
  if (failed) return <p className="wk-sm wk-dim cm-none">{failed}</p>;
  if (!data) return <p className="wk-sm wk-dim cm-none"><span className="spinner" aria-hidden="true" /> {t("map.loading")}</p>;
  // (the part of the picture the map is on: the dots and pins with some room, at least a quarter of it)
  const xs = data.dots.flatMap((d) => [d.fell[0]]).concat(data.pins.map((p) => p.at[0]));
  const ys = data.dots.flatMap((d) => [d.fell[1]]).concat(data.pins.map((p) => p.at[1]));
  const pad = 70;
  let [x0, x1, y0, y1] = xs.length ? [Math.min(...xs) - pad, Math.max(...xs) + pad, Math.min(...ys) - pad, Math.max(...ys) + pad] : [0, data.w, 0, data.h];
  const minW = data.w / 2.2;
  if (x1 - x0 < minW) [x0, x1] = [(x0 + x1) / 2 - minW / 2, (x0 + x1) / 2 + minW / 2];
  // (the picture's 4:3 kept)
  const w = Math.max(x1 - x0, ((y1 - y0) * 4) / 3);
  const h = (w * 3) / 4;
  const cx = (x0 + x1) / 2;
  const cy = (y0 + y1) / 2;
  const vb = [Math.max(0, Math.min(data.w - w, cx - w / 2)), Math.max(0, Math.min(data.h - h, cy - h / 2)), Math.min(w, data.w), Math.min(h, data.h)];
  const on = (r: number) => !focus || focus.includes(r);
  const s = vb[2] / 300;
  return (
    <figure className="cm" aria-label={t("map.label", { map: data.map })} aria-busy={pic === "loading" || undefined}>
      {pic !== "ready" && (
        <p className="cm-wait" role="status">
          {pic === "loading" ? <><span className="spinner" aria-hidden="true" /> {t("map.drawing")}</> : t("map.noPicture")}
        </p>
      )}
      <svg viewBox={vb.join(" ")} role="img">
        {pic === "ready" && <image href={data.picture} x={0} y={0} width={data.w} height={data.h} />}
        {data.dots.filter((d) => !d.ours).map((d, i) => (
          <circle key={`t${i}`} className={`cm-them${on(d.round) ? "" : " off"}`} cx={d.fell[0]} cy={d.fell[1]} r={3.2 * s}>
            <title>{t("map.death", { round: String(d.round), t: String(d.t), of: nickOf(c, d.of), by: nickOf(c, d.by) })}</title>
          </circle>
        ))}
        {data.pins.map((p) => (
          <g key={`p${p.n}`} className={`cm-pin ${p.kind}`} transform={`translate(${p.at[0]} ${p.at[1]})`}>
            <rect x={-8 * s} y={-8 * s} width={16 * s} height={16 * s} />
            <text y={4.5 * s} fontSize={12 * s} textAnchor="middle">{p.n + 1}</text>
          </g>
        ))}
        {data.dots.filter((d) => d.ours).map((d, i) => (
          <g key={`u${i}`} className={`cm-us${on(d.round) ? "" : " off"}`} transform={`translate(${d.fell[0]} ${d.fell[1]})`}>
            <title>{t("map.death", { round: String(d.round), t: String(d.t), of: nickOf(c, d.of), by: nickOf(c, d.by) })}</title>
            <path className="cm-us-edge" d={`M${-4 * s} ${-4 * s}L${4 * s} ${4 * s}M${4 * s} ${-4 * s}L${-4 * s} ${4 * s}`} strokeWidth={3.4 * s} />
            <path d={`M${-4 * s} ${-4 * s}L${4 * s} ${4 * s}M${4 * s} ${-4 * s}L${-4 * s} ${4 * s}`} strokeWidth={1.8 * s} />
          </g>
        ))}
      </svg>
      <figcaption className="wk-sm wk-dim">
        <span className="cm-key us" aria-hidden="true">✕</span> {t("map.yourDeaths")} <span className="cm-key them" aria-hidden="true">●</span> {t("map.theirDeaths")}
      </figcaption>
    </figure>
  );
}

/** Half-time notes ready to show: the score at the half and each note's words */
export type HalfView = { round: number; score: [number, number]; notes: { kind: string; text: string; /** "later": the side it waits for (career/coach.rs half_notes) */ again?: string }[]; writing?: boolean };

/** The half-time notes as the overlay, the phone page and the match page show them */
export function HalfTimeList({ h, compact }: { h: HalfView; compact?: boolean }) {
  const { t } = useT("coachnotes");
  return (
    <section className={`cm-half${compact ? " compact" : ""}`} aria-label={t("half.title")} data-half-notes>
      <h4>
        {t("half.title")} <span className="cm-half-score">{t("half.score", { us: String(h.score[0]), them: String(h.score[1]), round: String(h.round) })}</span>
      </h4>
      {h.notes.length === 0 ? (
        <p className="cm-dim">{t("half.none")}</p>
      ) : (
        <ol>
          {h.notes.map((x, i) => (
            <li key={i} className={x.kind}>
              <b>{t(`half.kind.${x.kind}`, { side: x.again ?? "" })}</b> {x.text}
            </li>
          ))}
        </ol>
      )}
      {h.writing && <p className="cm-dim"><span className="spinner" aria-hidden="true" /> {t("words.writing")}</p>}
      {!compact && <p className="cm-dim">{t("half.what")}</p>}
    </section>
  );
}

/** A night's half-time notes in words, with the coach's own when AI Conversation is on (asked once) */
export function useHalfView(c: CareerData | undefined, n: Night | undefined | null, talk: boolean): HalfView | null {
  const words = useNoteText();
  const half = halfOf(n);
  const [said, setSaid] = useState<(string | null)[]>([]);
  const writing = useCoachWords(c?.id ?? "", n?.id ?? "", true, half?.notes ?? [], talk && !!c && !!n, setSaid);
  if (!half) return null;
  return { round: half.round, score: half.score, notes: half.notes.map((x, i) => ({ kind: x.kind, text: words(x, said[i]), again: typeof x.args?.again === "string" ? x.args.again : undefined })), writing };
}

/** The coach's half-time notes for a night (the match page) */
export function HalfTimeNotes({ c, n, talk, compact }: { c: CareerData; n: Night; talk: boolean; compact?: boolean }) {
  const h = useHalfView(c, n, talk);
  return h ? <HalfTimeList h={h} compact={compact} /> : null;
}
