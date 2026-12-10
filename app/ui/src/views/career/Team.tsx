// The Team tab (mockup v5 07-team, 08-kick): the five standing in front of the clan's wall in
// 3D with the lines between them, a plate under each, the bench and who's looking for a clan,
// and the side card: click someone to see them, click another to swap them (or drag one onto
// another), or kick them. Your role (kind, position, who calls) sits under it. Tonight's other
// five moved to Scouting.
import { Suspense, useEffect, useLayoutEffect, useMemo, useRef, useState, type DragEvent, type ReactElement } from "react";
import { postJson, useActions } from "../../api";
import { hasText, tr, useT } from "../../i18n";
import { BusyButton, useToast } from "../../ui";
import { clanLogo, Crest, tagOf } from "./art";
import { CT_MODELS, Lineup3D, modelOf, Portrait, T_MODELS } from "./models";
import { formWord, gk, memoryText, RolePanel } from "./parts";
import type { TabProps } from "./tabProps";
import { failed, STATS, type Career, type Fail, type Player, type View } from "./types";
import { Ringer } from "./CareerFriends";
import "../botfriends/botfriends.css";
import type { Heads, StagePerson } from "./Lineup3D";
import "./team.css";
import MoreLinks from "./more/Links";

const YOU = "you";
/** left to right on the stage, as the mockup stands them: the anchor in the middle */
const ORDER = ["support", "entry", "anchor", "awp", "lurk"];
const XS = [0.165, 0.33, 0.5, 0.67, 0.835];
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));
const signed = (v: number) => (v > 0 ? `+${v}` : v < 0 ? `−${-v}` : "0");

// ---- the lines between people, from what's real: how each feels about you and why, duo
// partners (the kick's "closest mates": nearest in age), shared hobbies, home, two wanting the
// same position, and teamkills in your results -----------------------------------------------

export type Tie = { a: string; b: string; v: number; key: string; args: Record<string, string>; w: number };

const hobbies = (p: Player) => ((p as Player & { traits?: string }).traits ?? "").split(/\s+/).filter((t) => t.startsWith("hobby=")).map((t) => t.slice(6));

export function tiesOf(c: Career, ids: string[], posOf: (id: string) => string): Tie[] {
  const by = (id: string) => c.players.find((p) => p.id === id);
  const mine = c.players.filter((p) => p.clan === c.clan.id);
  const on = ids.filter((id) => id !== YOU).map(by).filter((p): p is Player => !!p);
  const out: Tie[] = [];
  // how each feels about you, worded by the memory that weighs most
  for (const p of on) {
    const m = [...p.memories].reverse().reduce<Player["memories"][number] | null>((best, x) => (!best || Math.abs(x.weight) * x.count > Math.abs(best.weight) * best.count ? x : best), null);
    if (Math.abs(p.feel) < 2 && !(m && Math.abs(m.weight) >= 2)) continue;
    const k = m ? `team2.tie.you.${m.key.replace(/^memories\./, "").replace(/\./g, "_")}` : "";
    const sameWay = m && Math.sign(m.weight) === Math.sign(p.feel || m.weight);
    const key = k && sameWay && hasText(k, "career") ? k : p.feel >= 0 ? "team2.tie.you.likes" : "team2.tie.you.doubts";
    out.push({ a: p.id, b: YOU, v: p.feel, key, args: {}, w: Math.abs(p.feel) * 0.5 + (m ? Math.abs(m.weight) * 0.5 : 0) });
  }
  // teamkills between two of them, in any night's result
  const tk = new Map<string, { n: number; map: string }>();
  for (const n of c.nights) {
    for (const k of n.result?.kills ?? []) {
      if (k.by === k.of || !on.some((p) => p.id === k.by) || !on.some((p) => p.id === k.of)) continue;
      const key = [k.by, k.of].sort().join("|");
      tk.set(key, { n: (tk.get(key)?.n ?? 0) + 1, map: n.map });
    }
  }
  for (const [key, t] of tk) {
    const [a, b] = key.split("|");
    out.push({ a, b, v: -Math.min(3, t.n), key: "team2.tie.tk", args: { map: t.map }, w: 3 + t.n });
  }
  // duo partners: each one's nearest in age in the clan, when it's close
  const nearest = (p: Player) => mine.filter((q) => q.id !== p.id).sort((x, y) => Math.abs(x.age - p.age) - Math.abs(y.age - p.age) || x.id.localeCompare(y.id))[0];
  for (let i = 0; i < on.length; i++) {
    for (let j = i + 1; j < on.length; j++) {
      const p = on[i], q = on[j];
      const both = hobbies(p).filter((h) => hobbies(q).includes(h));
      const hobby = both.find((h) => hasText(`team2.tie.hobby.${h}`, "career"));
      const duo = (nearest(p)?.id === q.id || nearest(q)?.id === p.id) && Math.abs(p.age - q.age) <= 4;
      if (duo) out.push({ a: p.id, b: q.id, v: 1, key: hobby ? `team2.tie.hobby.${hobby}` : "team2.tie.duo", args: {}, w: hobby ? 2.5 : 2 });
      else if (hobby) out.push({ a: p.id, b: q.id, v: 1, key: `team2.tie.hobby.${hobby}`, args: {}, w: 1.2 });
      else if (p.region === q.region && p.region !== c.clan.region) out.push({ a: p.id, b: q.id, v: 1, key: "team2.tie.region", args: { region: p.region }, w: 1 });
      if (posOf(p.id) === posOf(q.id)) out.push({ a: p.id, b: q.id, v: -1, key: posOf(p.id) === "awp" ? "team2.tie.oneAwp" : "team2.tie.samePos", args: { pos: posOf(p.id) }, w: 2.6 });
    }
  }
  // one line a pair (the strongest), strongest first
  const best = new Map<string, Tie>();
  for (const t of out) {
    const k = [t.a, t.b].sort().join("|");
    if (!best.has(k) || best.get(k)!.w < t.w) best.set(k, t);
  }
  return [...best.values()].sort((x, y) => y.w - x.w || x.a.localeCompare(y.a));
}

/** what the stage shows: the strongest line to you, then the strongest between them */
function shownTies(all: Tie[], n: number) {
  const you = all.filter((t) => t.b === YOU);
  const pairs = all.filter((t) => t.b !== YOU);
  const pick = [...you.slice(0, 1), ...pairs.slice(0, n - Math.min(1, you.length))];
  for (const t of you.slice(1)) if (pick.length < n) pick.push(t);
  return pick;
}

// ---- small parts ------------------------------------------------------------------------------

function Mood({ v, you }: { v: number; you?: boolean }) {
  const { t } = useT("career");
  if (you) return <span className="team-mood">{t("team2.yourClan")}</span>;
  const n = clamp(Math.round((v + 5) / 2), 1, 5);
  return (
    <span className={`team-mood${v >= 3 ? " ok" : v <= -2 ? " bad" : ""}`}>
      <i aria-hidden="true">{[1, 2, 3, 4, 5].map((x) => <u key={x} className={x <= n ? "on" : ""} />)}</i>
      <span>{t(`lineup.moods.${clamp(v, -5, 5)}`)}</span>
    </span>
  );
}

function Bars({ rows }: { rows: [string, number][] }) {
  return (
    <div className="team-bars">
      {rows.map(([l, v]) => (
        <div key={l} className="team-bar" role="meter" aria-label={l} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round(v)}>
          <span>{l}</span>
          <u><i style={{ width: `${clamp(v, 0, 100)}%` }} /></u>
          <b>{Math.round(v)}</b>
        </div>
      ))}
    </div>
  );
}

/** a figure's stand-in on the stage (no 3D here, or his model isn't in the game's files) */
function Silhouette() {
  return (
    <svg viewBox="0 0 60 150" preserveAspectRatio="xMidYMax meet" aria-hidden="true">
      <circle cx="30" cy="14" r="11" />
      <path d="M14 30h32l6 46-6 2-3-30v40l3 56h-11l-5-50-5 50H14l3-56V48l-3 30-6-2Z" />
    </svg>
  );
}

// ---- the tab ----------------------------------------------------------------------------------

export default function Team({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const by = (id: string) => c.players.find((p) => p.id === id);
  const [sel, setSel] = useState<string | null>(null);
  const [hover, setHover] = useState<string | null>(null);
  const [kicking, setKicking] = useState<string | null>(null);
  const [heads, setHeads] = useState<Heads | null>(null);
  const [missing, setMissing] = useState<string[]>([]);
  const [no3d, setNo3d] = useState(false);
  const stageRef = useRef<HTMLElement>(null);
  const [box, setBox] = useState({ w: 0, h: 0 });

  // tonight's five (the bench player in your place when you watch, skip or coach), you among them
  const youPlay = view.role?.kind !== "coach" && view.next?.you_play !== false;
  const home = view.next?.home ?? c.players.filter((p) => p.clan === c.clan.id && !p.bench).map((p) => p.id);
  const posOf = (id: string) => (id === YOU ? view.you_pos : (by(id)?.pos ?? ""));
  const five = useMemo(() => {
    const ids = [...home.filter((id) => by(id)), ...(youPlay ? [YOU] : [])];
    const rank = (id: string) => (ORDER.indexOf(posOf(id)) + 6) % 6;
    return ids.map((id, i) => ({ id, i })).sort((a, b) => rank(a.id) - rank(b.id) || a.i - b.i).map((x) => x.id);
  }, [home.join(","), youPlay, view.you_pos, c.players]); // eslint-disable-line react-hooks/exhaustive-deps
  const xs = five.length === 5 ? XS : five.map((_, i) => 0.165 + (0.67 * (i + 0.5)) / Math.max(1, five.length));
  const mid = Math.floor(five.length / 2);
  const bench = c.players.filter((p) => p.clan === c.clan.id && !five.includes(p.id));
  const cands = c.players.filter((p) => p.clan === "trial");
  const members = c.players.filter((p) => p.clan === c.clan.id);
  const nameOf = (id: string) => (id === YOU ? t("lineup.you") : (by(id)?.name ?? id));

  // the stage's size: the mockup's at 1440, smaller between, the phone's
  useLayoutEffect(() => {
    const el = stageRef.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setBox({ w: el.clientWidth, h: el.clientHeight }));
    ro.observe(el);
    setBox({ w: el.clientWidth, h: el.clientHeight });
    return () => ro.disconnect();
  }, []);
  const phone = box.w > 0 && box.w < 700;
  const tall = phone ? 230 : box.w < 1000 ? 340 : 385;
  const feet = phone ? 16 : 26;
  const stand = (i: number) => (i === mid ? feet - 12 : feet);

  // where the heads are: the 3D's, else the stand-ins'
  const headAt = (id: string, i: number) => heads?.[id] ?? { x: xs[i] * box.w, y: box.h - stand(i) - tall * 0.93 };
  const drawn = !no3d && heads != null && Object.keys(heads).length > 0;
  const ties = useMemo(() => tiesOf(c, five, posOf), [c, five.join(",")]); // eslint-disable-line react-hooks/exhaustive-deps
  const shown = shownTies(ties, 3);
  const game = c.game;
  const logo = clanLogo(c.clan);
  const tag = c.clan.tag || tagOf(c.clan.name);
  const lum = (h: string) => parseInt(h.slice(1, 3), 16) * 0.3 + parseInt(h.slice(3, 5), 16) * 0.59 + parseInt(h.slice(5, 7), 16) * 0.11;
  const paint = [logo.c1, logo.c3, logo.c2].find((x) => lum(x) < 110) ?? "#2b3124";
  // (you wear a model none of the other four on the stage wears)
  const youModel = (() => {
    const taken = five.filter((id) => id !== YOU).map((id) => modelOf(id, game));
    const all = [...T_MODELS, ...CT_MODELS];
    const start = all.indexOf(modelOf(`you:${c.id}`, game));
    return all.map((_, i) => all[(Math.max(0, start) + i) % all.length]).find((m) => !taken.includes(m)) ?? all[0];
  })();
  const stagePeople: StagePerson[] = five.map((id, i) => ({ id, model: id === YOU ? youModel : modelOf(id, game), gun: id === YOU ? "m4a1" : (by(id)?.gun ?? "ak47"), x: xs[i], front: i === mid }));

  // clicking: pick someone; with someone picked, the next one you click swaps with them
  const swappable = (id: string) => id === YOU || members.some((p) => p.id === id);
  const swap = (a: string, b: string) =>
    run(`career:lineup:${c.id}`, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/lineup`, { a, b }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      setSel(null);
      const benched = (id: string) => id !== YOU && !five.includes(id);
      toast(benched(a) || benched(b) ? t("team2.swappedIn", { in: nameOf(benched(a) ? a : b), out: nameOf(benched(a) ? b : a) }) : t("team2.swapped", { a: nameOf(a), b: nameOf(b) }));
    }, t("team2.swapping"));
  const click = (id: string) => {
    if (busy(`career:lineup:${c.id}`)) return;
    if (sel === id) return setSel(null);
    if (sel && swappable(sel) && swappable(id) && !(by(sel)?.bench && by(id)?.bench && !five.includes(sel) && !five.includes(id))) return swap(sel, id);
    setSel(id);
  };
  const drag = (id: string) => ({
    draggable: swappable(id),
    onDragStart: (e: DragEvent) => {
      e.dataTransfer.setData("text/x-ls-person", id);
      e.dataTransfer.effectAllowed = "move";
    },
    onDragOver: (e: DragEvent) => swappable(id) && e.dataTransfer.types.includes("text/x-ls-person") && e.preventDefault(),
    onDrop: (e: DragEvent) => {
      const from = e.dataTransfer.getData("text/x-ls-person");
      e.preventDefault();
      if (from && from !== id && swappable(from) && swappable(id)) void swap(from, id);
    },
  });
  // (a new view: whoever was picked may be gone)
  useEffect(() => {
    if (sel && sel !== YOU && !by(sel)) setSel(null);
  }, [c.players]); // eslint-disable-line react-hooks/exhaustive-deps

  const avg = (k: keyof Player["stats"]) => {
    const ps = five.map(by).filter((p): p is Player => !!p);
    return ps.length ? ps.reduce((s, p) => s + p.stats[k], 0) / ps.length : 0;
  };
  const line = (id: string) => {
    if (id === YOU) return t(hasText(`team2.youLines.${view.you_pos}`, "career") ? `team2.youLines.${view.you_pos}` : "team2.youLines.anchor");
    const p = by(id)!;
    return hasText(`team2.lines.${id}`, "career") ? t(`team2.lines.${id}`) : hasText(`team2.posLines.${p.pos}`, "career") ? t(`team2.posLines.${p.pos}`) : "";
  };

  return (
    <div className="team-tab">
      <MoreLinks view={view} openTab={openTab} tab="team" />
      <section ref={stageRef} className={`team-stage${drawn ? " drawn" : ""}`} aria-label={t("team2.stage")}>
        {!drawn && (
          <div className="team-wall" aria-hidden="true">
            <div className="team-paint" style={{ color: paint }}>{c.clan.name}</div>
            {!phone && <Crest clan={c.clan} size={128} className="team-spray" />}
          </div>
        )}
        {!no3d && box.w > 0 && (
          <Suspense fallback={null}>
            <Lineup3D
              people={stagePeople}
              game={game}
              name={c.clan.name}
              logo={logo}
              tag={tag}
              paint={paint}
              selected={sel}
              hover={hover}
              picking={!!sel}
              tall={tall}
              feet={feet}
              onHeads={(h, miss) => {
                setHeads(h);
                setMissing(miss);
              }}
              onFail={() => setNo3d(true)}
            />
          </Suspense>
        )}
        <div className={`team-men${sel ? " picking" : ""}`}>
          {five.map((id, i) => (
            <button
              key={id}
              type="button"
              className={`team-man${sel === id ? " sel" : ""}`}
              style={{ left: `${xs[i] * 100}%`, bottom: stand(i), height: tall + 4, zIndex: i === mid ? 3 : 2 }}
              aria-pressed={sel === id}
              aria-label={`${nameOf(id)}, ${t(`lineup.pos.${posOf(id)}`)}`}
              onClick={() => click(id)}
              onMouseEnter={() => setHover(id)}
              onMouseLeave={() => setHover((h) => (h === id ? null : h))}
              {...drag(id)}
            >
              {(!drawn || missing.includes(id)) && <Silhouette />}
            </button>
          ))}
        </div>
        {box.w > 0 && (
          <Wires
            ties={shown}
            at={(id) => headAt(id, five.indexOf(id))}
            w={box.w}
            phone={phone}
            label={(x) => t(x.key, { ...x.args, pos: x.args.pos ? t(`lineup.pos.${x.args.pos}`) : "", region: x.args.region ? t(`regions.${x.args.region}`) : "" })}
            name={nameOf}
          />
        )}
      </section>

      <section className="team-plates" aria-label={t("lineup.title")}>
        {five.map((id) => (
          <div key={id} className="team-plate">
            <b>{nameOf(id)}{by(id)?.ringer && <> <span className="bf-mark">{tr("botfriends:career.ringerTitle")}</span></>}</b>
            <span className="r">{t(`lineup.pos.${posOf(id)}`)}</span>
            <p>{line(id)}</p>
            <Mood v={by(id)?.feel ?? 0} you={id === YOU} />
          </div>
        ))}
      </section>

      <section className="team-under">
        <div className="team-bench">
          <h2>{t("team2.bench")}</h2>
          <div className="row">
            {bench.length ? (
              bench.map((p) => (
                <button key={p.id} type="button" className={`team-pers${sel === p.id ? " sel" : ""}`} aria-pressed={sel === p.id} onClick={() => click(p.id)} {...drag(p.id)}>
                  <Portrait id={p.id} name={p.name} game={game} size={64} />
                  <span>
                    <b>{p.name}</b>
                    <span className="sm">{t("team2.benchLine", { pos: t(`lineup.pos.${p.pos}`), form: t(`team2.form.${formWord(p)}`) })}</span>
                    <Mood v={p.feel} />
                  </span>
                </button>
              ))
            ) : (
              <p className="muted">{t("team2.benchEmpty")}</p>
            )}
          </div>
        </div>
        <div className="team-lfc-box">
          <h2>{t("team2.lfc")}</h2>
          {cands.length ? (
            <div className="team-lfc">
              {cands.map((p) => {
                const r = p.range?.aim;
                const aim = p.known === "seen" || !r ? String(p.stats.aim) : `${r[0]}–${r[1]}`;
                const full = members.length >= (view.tryouts?.max ?? 5);
                return (
                  <button key={p.id} type="button" className={`team-pers${sel === p.id ? " sel" : ""}${full ? " off" : ""}`} aria-pressed={sel === p.id} onClick={() => click(p.id)}>
                    <Portrait id={p.id} name={p.name} game={game} size={64} />
                    <span>
                      <b>{p.name}</b>
                      <span className="sm dim">{t("team2.candLine", { pos: t(`lineup.pos.${p.pos}`), aim })}</span>
                      <span className={`sm ${p.cond ? "warn" : "ok"}`}>{p.cond ? t(gk(`team2.cond.${p.cond}`, p.g), { fee: view.tryouts?.fee ?? 0 }) : t("team2.wantsIn")}</span>
                    </span>
                  </button>
                );
              })}
            </div>
          ) : (
            <p className="muted">{t("team2.lfcEmpty")}</p>
          )}
        </div>
        <div className="team-sheet panel" aria-live="polite">
          {sel ? (
            <Sheet id={sel} view={view} setView={setView} openTab={openTab} ties={ties} nameOf={nameOf} onKick={() => setKicking(sel)} swapping={busy(`career:lineup:${c.id}`)} />
          ) : (
            <>
              <h2>{c.clan.name}</h2>
              <Bars rows={[[t("lineup.aim"), avg("aim")], [t("lineup.nerve"), avg("nerve")], [t("team2.teamplay"), avg("teamwork")]]} />
              <p className="sm dim team-hint">{t("team2.hint")}</p>
            </>
          )}
        </div>
      </section>

      {/* (a bot friend as a ringer for the next night: CareerFriends) */}
      {view.next && <Ringer view={view} setView={setView} />}

      {view.role && (
        <div className="team-role">
          <RolePanel view={view} setView={setView} />
        </div>
      )}

      {kicking && by(kicking) && <KickDialog c={c} p={by(kicking)!} five={five} setView={setView} onClose={() => setKicking(null)} onKicked={() => (setKicking(null), setSel(null))} />}
    </div>
  );
}

// ---- the lines ---------------------------------------------------------------------------------

function Wires({ ties, at, w, phone, label, name }: { ties: Tie[]; at: (id: string) => { x: number; y: number }; w: number; phone: boolean; label: (t: Tie) => string; name: (id: string) => string }) {
  const used: [number, number][] = [];
  const paths: ReactElement[] = [];
  const labels: ReactElement[] = [];
  const sorted = [...ties].sort((x, y) => Math.abs(at(x.a).x - at(x.b).x) - Math.abs(at(y.a).x - at(y.b).x));
  sorted.forEach((tie, n) => {
    let A = at(tie.a), B = at(tie.b);
    if (A.x > B.x) [A, B] = [B, A];
    const d = B.x - A.x;
    const lift = Math.min(phone ? 34 : 46, 24 + d * 0.05) + (d > w * 0.25 ? (phone ? 26 : 34) : 0);
    const my = Math.max(phone ? 18 : 24, Math.min(A.y, B.y) - lift);
    const x = A.x, y = A.y - 3, X = B.x, Y = B.y - 3, mx = (x + X) / 2;
    const good = tie.v > 0;
    let path = `M${x} ${y}C${x + d * 0.15} ${my - 6} ${X - d * 0.15} ${my - 6} ${X} ${Y}`;
    if (!good) {
      // a jagged line for a bad feeling
      path = `M${x} ${y}`;
      const k = Math.max(8, Math.round(d / 16));
      for (let i = 1; i < k; i++) {
        const u = i / k, q = 1 - u;
        const px = q * q * q * x + 3 * q * q * u * (x + d * 0.15) + 3 * q * u * u * (X - d * 0.15) + u * u * u * X;
        const py = q * q * q * y + 3 * q * q * u * (my - 6) + 3 * q * u * u * (my - 6) + u * u * u * Y;
        path += `L${px} ${py + (i % 2 ? -6 : 6)}`;
      }
      path += `L${X} ${Y}`;
    }
    const color = good ? "#c3d49b" : "#e0785a";
    paths.push(
      <g key={n}>
        <path d={path} fill="none" stroke="#1a1e14" strokeWidth={6} opacity={0.6} />
        <path d={path} fill="none" stroke={color} strokeWidth={3} />
        {[[x, y], [X, Y]].map(([cx, cy], i) => <circle key={i} cx={cx} cy={cy} r={5} fill={color} stroke="#1a1e14" strokeWidth={2} />)}
      </g>,
    );
    let ly = (y + Y) / 8 + (my - 6) * 0.75;
    const lx = mx;
    for (const u of used) if (Math.abs(u[0] - lx) < (phone ? 100 : 150) && Math.abs(u[1] - ly) < 24) ly = u[1] - 26;
    used.push([lx, ly]);
    labels.push(
      <span key={n} className={`team-wl ${good ? "g" : "f"}`} style={{ left: clamp(lx, 60, w - 60), top: Math.max(13, ly) }} title={`${name(tie.a)}, ${name(tie.b)}`}>
        {label(tie)} <b>{signed(tie.v)}</b>
      </span>,
    );
  });
  return (
    <>
      <svg className="team-wire" aria-hidden="true">{paths}</svg>
      <div className="team-wls">{labels}</div>
    </>
  );
}

// ---- the side card -----------------------------------------------------------------------------

function Sheet({ id, view, setView, openTab, ties, nameOf, onKick, swapping }: { id: string; view: View; setView: (v: View) => void; openTab: TabProps["openTab"]; ties: Tie[]; nameOf: (id: string) => string; onKick: () => void; swapping: boolean }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const p = c.players.find((x) => x.id === id);
  const swapNote = swapping ? (
    <p className="sm sig team-swapnote" role="status"><span className="spinner" aria-hidden="true" /> {t("team2.swapping")}</p>
  ) : (
    <p className="sm sig team-swapnote">{t("team2.swapNow")}</p>
  );
  if (id === YOU) {
    return (
      <>
        <h2>{t("lineup.you")}</h2>
        <p className="sm">{t("team2.youBio", { pos: t(`lineup.pos.${view.you_pos}`).toLowerCase() })}</p>
        <p className="sm dim">{t("lineup.youNote")}</p>
        {swapNote}
      </>
    );
  }
  if (!p) return null;
  const mine = ties.filter((x) => x.a === id || x.b === id);
  if (p.clan === "trial") {
    const info = view.tryouts;
    const known = (p.known ?? "unknown") as "unknown" | "report" | "seen";
    const tryoutOn = c.nights.find((n) => n.kind === "tryout" && n.state !== "done");
    const act = (what: "report" | "night" | "sign") =>
      run(`career:tryout:${p.id}:${what}`, async () => {
        const r = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/tryout`, { player: p.id, what }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
        if (failed(r)) return toast(r.error, true);
        setView(r);
        if (what === "sign") toast(t("tryouts.signed", { name: p.name }));
        if (what === "night") {
          toast(t("tryouts.nightOn", { name: p.name }));
          openTab("week");
        }
      }, what === "night" ? t("tryouts.settingUp") : t("night.saving"));
    const b = (w: string) => busy(`career:tryout:${p.id}:${w}`);
    return (
      <>
        <h2>{p.name}</h2>
        <p className="sm">{t("lineup.age", { age: p.age, region: t(`regions.${p.region}`) })}. &ldquo;{t(`tryouts.lines.${p.line ?? 0}`)}&rdquo;</p>
        {p.cond && <p className="sm warn">{t(gk(`tryouts.cond.${p.cond}`, p.g), { fee: info?.fee ?? 0 })}</p>}
        {known === "seen" ? (
          <Bars rows={STATS.map((s) => [t(`lineup.${s}`), p.stats[s]])} />
        ) : (
          <div className="team-bars">
            {STATS.map((s) => {
              const r = p.range?.[s] ?? [0, 100];
              return (
                <div key={s} className="team-bar range" role="meter" aria-label={t(`lineup.${s}`)} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((r[0] + r[1]) / 2)} aria-valuetext={`${r[0]}–${r[1]}`}>
                  <span>{t(`lineup.${s}`)}</span>
                  <u><i style={{ marginLeft: `${r[0]}%`, width: `${Math.max(2, r[1] - r[0])}%` }} /></u>
                  <b>{r[0]}&ndash;{r[1]}</b>
                </div>
              );
            })}
          </div>
        )}
        {known === "report" && p.report && <p className="sm dim">{t("tryouts.reportLine", { best: t(`lineup.${p.report.best}`).toLowerCase(), worst: t(`lineup.${p.report.worst}`).toLowerCase() })}</p>}
        {p.tryout && <p className="sm">{t("tryouts.tryoutLine", { k: p.tryout.k, d: p.tryout.d, us: p.tryout.score[0], them: p.tryout.score[1] })}</p>}
        <p className="sm dim">{t(gk(`tryouts.known.${known}`, p.g))}</p>
        <div className="row team-acts">
          {known === "unknown" && <BusyButton className="btn small" busy={b("report")} label={t("tryouts.report")} busyLabel={t("night.saving")} onClick={() => act("report")} />}
          {known !== "seen" && <BusyButton className="btn small" busy={b("night")} label={t("tryouts.night")} busyLabel={t("tryouts.settingUp")} disabled={!!tryoutOn} onClick={() => act("night")} />}
          <BusyButton className="btn small primary" busy={b("sign")} label={t(gk("tryouts.sign", p.g))} busyLabel={t("night.saving")} disabled={!info || c.players.filter((x) => x.clan === c.clan.id).length >= info.max} onClick={() => act("sign")} />
        </div>
      </>
    );
  }
  const ours = p.clan === c.clan.id;
  const last = [...p.memories].reverse()[0];
  return (
    <>
      <h2>{p.name}</h2>
      <p className="sm team-bio">{hasText(`bios.${p.id}`, "career") ? t(`bios.${p.id}`) : t("lineup.age", { age: p.age, region: t(`regions.${p.region}`) })}</p>
      <Bars rows={STATS.map((s) => [t(s === "teamwork" ? "team2.teamplay" : `lineup.${s}`), p.stats[s]])} />
      <p className="sm team-facts">
        <span>{t("lineup.form")}: <b>{t(`lineup.forms.${formWord(p)}`)}</b></span>
        <span>{t("lineup.feel")}: <b>{t(`lineup.moods.${clamp(p.feel, -5, 5)}`)}</b></span>
        <span>{t("lineup.morale")}: <b>{t(`lineup.moods.${clamp(p.morale, -5, 5)}`)}</b></span>
      </p>
      {mine.length > 0 && (
        <ul className="sm team-ties">
          {mine.slice(0, 3).map((x) => (
            <li key={x.a + x.b} className={x.v > 0 ? "ok" : "bad"}>
              {x.b === YOU && x.a === id ? t("team2.aboutYou") : nameOf(x.a === id ? x.b : x.a)}: {t(x.key, { ...x.args, pos: x.args.pos ? t(`lineup.pos.${x.args.pos}`) : "", region: x.args.region ? t(`regions.${x.args.region}`) : "" })} ({signed(x.v)})
            </li>
          ))}
        </ul>
      )}
      {last && <p className="sm dim">{t("team2.remembers")} {memoryText(last)}</p>}
      {ours && swapNote}
      {ours && (
        <button type="button" className="btn danger small team-kick" onClick={onKick}>
          {t("kick.open", { name: p.name })}
        </button>
      )}
    </>
  );
}

// ---- kicking (08-kick) -------------------------------------------------------------------------

type Way = { fate: "gone" | "revenge"; mates: { id: string; d: number }[] };
type Preview = { player: string; nights: number; relieved: string[]; sub: string | null; left: number; need: number; temper: boolean; ego: boolean; sulking: boolean; clan: string | null; site: string | null; plans: string[]; dm: Way; topic: Way };

function KickDialog({ c, p, five, setView, onClose, onKicked }: { c: Career; p: Player; five: string[]; setView: (v: View) => void; onClose: () => void; onKicked: () => void }) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [how, setHow] = useState<"dm" | "topic">("dm");
  const [pre, setPre] = useState<Preview | null>(null);
  const [error, setError] = useState("");
  const close = useRef<HTMLButtonElement>(null);
  const key = `career:kick:${c.id}`;
  const g = p.g;
  useEffect(() => {
    close.current?.focus();
    let live = true;
    postJson<Preview | Fail>(`/api/career/${encodeURIComponent(c.id)}/kick-preview`, { player: p.id })
      .then((r) => live && (failed(r) ? setError(r.error) : setPre(r)))
      .catch(() => live && setError(t("errors.unreachable")));
    const esc = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", esc);
    return () => {
      live = false;
      window.removeEventListener("keydown", esc);
    };
  }, [p.id]); // eslint-disable-line react-hooks/exhaustive-deps
  const kick = () =>
    run(key, async () => {
      const v = await postJson<(View & { kicked?: { fate: string } }) | Fail>(`/api/career/${encodeURIComponent(c.id)}/kick`, { player: p.id, told: how === "dm" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      onKicked();
      toast(t(v.kicked?.fate === "revenge" ? "kick.wentRevenge" : "kick.wentGone", { name: p.name }));
    }, t("kick.kicking"));
  const name = (id: string) => c.players.find((x) => x.id === id)?.name ?? id;
  const way = pre?.[how];
  const reasons = pre ? [pre.temper && t("team2.kick.why.temper"), pre.ego && t("team2.kick.why.ego"), how === "topic" && t("team2.kick.why.topic"), pre.nights >= 4 && t("team2.kick.why.time", { count: pre.nights }), pre.sulking && t(gk("team2.kick.why.sulking", g))].filter(Boolean) : [];
  const inFive = five.includes(p.id);
  return (
    <>
      <div className="team-scrim" onClick={onClose} />
      <div className="team-dlg panel" role="dialog" aria-modal="true" aria-labelledby="team-kick-title">
        <button ref={close} type="button" className="btn team-x" aria-label={t("team2.close")} onClick={onClose}>✕</button>
        <div className="team-kh">
          <Portrait id={p.id} name={p.name} game={c.game} size={72} />
          <div>
            <h2 id="team-kick-title">{t("team2.kick.title", { name: p.name, clan: c.clan.name })}</h2>
            <p className="sm dim">{t("team2.kick.sub", { pos: t(`lineup.pos.${p.pos}`), count: pre?.nights ?? 0 })}</p>
          </div>
        </div>
        <h3>{t(gk("team2.kick.how", g))}</h3>
        <div className="team-seg" role="radiogroup" aria-label={t(gk("team2.kick.how", g))}>
          {(["dm", "topic"] as const).map((w) => (
            <button key={w} type="button" role="radio" aria-checked={how === w} onClick={() => setHow(w)}>
              {t(`team2.kick.${w}`)}
              <small>{t(gk(`team2.kick.${w}Note`, g))}</small>
            </button>
          ))}
        </div>
        <h3>{t("team2.kick.what")}</h3>
        {!pre && !error && <p className="sm dim" role="status"><span className="spinner" aria-hidden="true" /> {t("team2.kick.working")}</p>}
        {error && <p className="sm bad">{error}</p>}
        {pre && way && (
          <ul className="team-dots sm">
            <li>
              <b>{t("team2.kick.clan")}</b>{" "}
              {way.mates.length || pre.relieved.length
                ? [
                    ...way.mates.map((m) => t(gk("team2.kick.mate", g), { name: name(m.id), d: signed(m.d) })),
                    ...(pre.relieved.length ? [t("team2.kick.relieved", { names: pre.relieved.map(name).join(", ") })] : []),
                  ].join(", ")
                : t("team2.kick.nobody")}
              .
            </li>
            <li>
              <b>{t("team2.kick.five")}</b>{" "}
              {inFive && pre.sub ? t("team2.kick.sub2", { name: name(pre.sub) }) : inFive ? t("team2.kick.short", { count: pre.left }) : t("team2.kick.noChange")}{" "}
              {pre.left <= pre.need ? t("team2.kick.noBench", { count: pre.left }) : ""}
            </li>
            <li>
              <b>{t(gk("team2.kick.after", g))}</b>{" "}
              {way.fate === "revenge" ? <span className="bad">{t("team2.kick.revenge")}</span> : <span className="ok">{t("team2.kick.gone")}</span>}{" "}
              {reasons.length ? t("team2.kick.because", { why: reasons.join(", ") }) : ""}
              {way.fate === "revenge" && pre.clan ? ` ${t(gk("team2.kick.wouldJoin", g), { clan: pre.clan })}` : ""}
            </li>
            {way.fate === "revenge" ? (
              <li>
                <b>{t(gk("team2.kick.ifBack", g))}</b> {t(gk("team2.kick.backText", g))}{" "}
                {pre.plans.length ? t("team2.kick.plans", { plans: pre.plans.join(", "), site: pre.site ?? "" }) : t("team2.kick.noPlans")}
              </li>
            ) : (
              <li>
                <b>{t(gk("team2.kick.ifGone", g))}</b> {t("team2.kick.goneText")}
              </li>
            )}
          </ul>
        )}
        <p className="sm dim">{t("team2.kick.odds")}</p>
        <div className="row team-dlg-acts">
          <BusyButton className="btn danger" busy={busy(key)} label={t("team2.kick.do", { name: p.name })} busyLabel={t("kick.kicking")} disabled={!pre} onClick={kick} />
          <button type="button" className="btn" disabled={busy(key)} onClick={onClose}>{t(gk("team2.kick.keep", g))}</button>
        </div>
      </div>
    </>
  );
}
