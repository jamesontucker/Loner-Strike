// New career (mockup v5 03-new-career, 04-new-career-build): six choices, then you're in. The
// world (the year it starts in and how long its seasons are, with the estimate updating as you
// pick: length.rs; its code and its people), Consequences, Pace (Real time's nights and time), Rival skill
// with its range chart, you in the clan (role, position, who calls), and your clan: take one over
// (Ascension, the story clan, or a league clan), build your own, or bring a roster file. The
// summary at the side (a sticky bar on a phone) starts it.
import { useEffect, useState, type ReactNode } from "react";
import { getJson } from "../../api";
import { Trans, useT } from "../../i18n";
import { BusyButton, Info, Skeleton } from "../../ui";
import { NumBox } from "../../numberSlider";
import { Crest } from "./art";
import { Term } from "./glossary";
import { Portrait } from "./models";
import { FilePick, MakePlayer, REGIONS, TAG_STYLES, weekday, type NewClan, type StartOpts, type StartWith, type TakeOption } from "./parts";
import "./rooms.css";
import CustomWorld from "./more/CustomWorld";
import { LeaguePage, LeaguePick, type LeagueState } from "./league/LeaguePick";
import { DEFAULT_CHOICES, estimate, estimateLine, hoursText, realLine, type LengthChoices } from "./length";
import { KeepRunning, useNotify } from "../notify/NotifySettings";
import { ON_THIS_COMPUTER } from "../../api";
import { useAppInfo } from "../../queries";
import { NoGameHelp } from "../NoGameHelp";
import { DocsLink, HowToPlayLink } from "../DocsLink";

/** a division's level range for new clans (ladder.rs level) */
const BASE: Record<string, [number, number]> = { open: [50, 66], main: [58, 70], premier: [64, 76], invite: [70, 82] };
const DIVS = ["open", "main", "premier", "invite"];
/** Rival skill's range, season by season from the start year's spring (2004 unless picked), going
 *  up a league a year (curve.rs level: the setting's shift, more so higher up, and the years since
 *  the start; a little growth over a season) */
/** Match simulation's levels (season.rs LEVELS) */
const SIM_LEVELS = ["quick", "light", "balanced", "full"];

export function rivalCurve(setting: string, from = 2004) {
  return Array.from({ length: 8 }, (_, i) => {
    const step = i >> 1;
    const years = step + (i % 2) * 0.5;
    const [shift, perYear] = setting === "gentle" ? [-3 - step, 0.5] : setting === "steep" ? [2 + step * 2, 1.5] : [0, 1];
    const d = shift + Math.round(years * perYear);
    const m = (x: number) => Math.max(35, Math.min(92, x + d));
    return { year: from + step, half: i % 2, div: DIVS[step], lo: m(BASE[DIVS[step]][0]), hi: m(BASE[DIVS[step]][1]) };
  });
}

/** a phone-width window, kept up to date */
function usePhone() {
  const q = "(max-width: 760px)";
  const [phone, setPhone] = useState(() => !!window.matchMedia?.(q).matches);
  useEffect(() => {
    const m = window.matchMedia?.(q);
    if (!m) return;
    const on = () => setPhone(m.matches);
    m.addEventListener("change", on);
    return () => m.removeEventListener("change", on);
  }, []);
  return phone;
}

function RivalChart({ setting, from }: { setting: string; from: number }) {
  const { t } = useT("career");
  const c = rivalCurve(setting, from);
  const phone = usePhone();
  const W = phone ? 360 : 640, H = phone ? 190 : 210, L = 34, R = 8, T = 24, B = 40, n = c.length;
  const x = (i: number) => L + ((i + 0.5) * (W - L - R)) / n;
  const y = (v: number) => T + (1 - v / 100) * (H - T - B);
  const band = c.map((p, i) => `${x(i).toFixed(1)},${y(p.hi).toFixed(1)}`).join(" ") + " " + c.map((p, i) => `${x(i).toFixed(1)},${y(p.lo).toFixed(1)}`).reverse().join(" ");
  const mid = c.map((p, i) => `${x(i).toFixed(1)},${y((p.lo + p.hi) / 2).toFixed(1)}`).join(" ");
  const tierX = (k: number) => L + (k * 2 * (W - L - R)) / n;
  return (
    <figure className="rooms-rc">
      <svg viewBox={`0 0 ${W} ${H}`} role="img" aria-label={t("rooms.newc.chartLabelFrom", { lo: c[0].lo, hi: c[0].hi, lo2: c[n - 1].lo, hi2: c[n - 1].hi, y1: c[0].year, y2: c[n - 1].year })}>
        {[25, 50, 75].map((v) => (
          <g key={v}>
            <line x1={L} x2={W - R} y1={y(v)} y2={y(v)} className="grid" />
            <text x={L - 6} y={y(v) + 4} textAnchor="end" className="ax">{v}</text>
          </g>
        ))}
        {DIVS.map((d, k) => (
          <g key={d}>
            <line x1={tierX(k)} x2={tierX(k)} y1={T - 14} y2={H - B} className="tier" />
            <text x={tierX(k) + 5} y={T - 4} className="tl">{t(`ladder.divisions.${d}`)}</text>
          </g>
        ))}
        <polygon points={band} className="band" />
        <polyline points={mid} className="mid" />
        {c.map((p, i) => (
          <g key={i} className="hit">
            <rect x={x(i) - (W - L - R) / n / 2} y={T} width={(W - L - R) / n} height={H - T - B} />
            <title>{`${t(`seasons.${p.half ? "fall" : "spring"}`)} ${p.year}, ${t(`ladder.divisions.${p.div}`)}: ${p.lo}–${p.hi}`}</title>
          </g>
        ))}
        {[0, 1, 2, 3].map((k) => (
          <text key={k} x={(x(k * 2) + x(k * 2 + 1)) / 2} y={H - B + 18} textAnchor="middle" className="ax">{from + k}</text>
        ))}
        <text x={L} y={H - 4} className="ax">{t(phone ? "rooms.newc.chartAxisPhone" : "rooms.newc.chartAxis")}</text>
      </svg>
    </figure>
  );
}

const POSITIONS = ["entry", "awp", "lurk", "support", "anchor"] as const;
// Real time's nights, Monday first (0 is Sunday)
const WEEK = [1, 2, 3, 4, 5, 6, 0];
const TIMES = ["19:30", "20:00", "21:00"];
const timeLabel = (hm: string) => {
  const [h, m] = hm.split(":").map(Number);
  return new Intl.DateTimeFormat(undefined, { hour: "numeric", minute: "2-digit" }).format(new Date(2026, 0, 1, h || 0, m || 0));
};

/** A segmented choice (the mockup's .seg): buttons, the picked one pressed in */
function Seg<V extends string>({ label, value, set, options, disabled, className = "", radio }: { label: string; value: V; set: (v: V) => void; options: { v: V; name: string; sub?: string }[]; disabled?: boolean; className?: string; radio?: boolean }) {
  return (
    <div className={`rooms-seg ${className}`} role={radio ? "radiogroup" : "group"} aria-label={label}>
      {options.map((o) => (
        <button key={o.v} type="button" role={radio ? "radio" : undefined} aria-checked={radio ? value === o.v : undefined} aria-pressed={radio ? undefined : value === o.v} disabled={disabled} onClick={() => set(o.v)}>
          {o.name}
          {o.sub && <small>{o.sub}</small>}
        </button>
      ))}
    </div>
  );
}

/** A step's section; `n` its step's number when the step is one section (U-066: a step of several
 *  sections numbers none of them, the step bar above has the number) */
function Sec({ n, title, children, sub }: { n?: number; title: string; children: ReactNode; sub?: string }) {
  return (
    <section className="rooms-box rooms-ncs">
      <h2>{n !== undefined && <span className="rooms-pin">{n}</span>}{title}{sub && <span className="rooms-dim"> {sub}</span>}</h2>
      {children}
    </section>
  );
}

/** A region a home country can put a new clan in (regions.rs) */
type RegionChoice = { id: string; league: string; countries: string[] };

export default function NewCareer({ start: begin, importCareer, busy, cancel }: { start: (own?: StartWith, opts?: StartOpts) => void; importCareer: (file: File) => void; busy: boolean; cancel?: () => void }) {
  const { t } = useT("career");
  const [level, setLevel] = useState("standard");
  const [door, setDoor] = useState<"quick" | number>("quick");
  const [sim, setSim] = useState("balanced");
  // Living world preset and a Custom world (mockup v6 18; a Custom world is never Hardcore)
  const [livingWorld, setLivingWorld] = useState("standard");
  const [customWorld, setCustomWorld] = useState(false);
  // a league of your own (league/LeaguePick.tsx; a Custom world only), and its editor page open
  const [ownLeague, setOwnLeague] = useState<LeagueState>(null);
  const [editing, setEditing] = useState(false);
  const [pace, setPace] = useState("own");
  const [nights, setNights] = useState<number[]>([0, 3]);
  const [time, setTime] = useState("19:30");
  const minute = (() => { const [h, m] = time.split(":").map(Number); return (h || 0) * 60 + (m || 0); })();
  const paceOk = pace === "own" || (nights.length >= 1 && nights.length <= 3);
  const [women, setWomen] = useState(10);
  // when it starts and how long its seasons are (length.rs; the app sends the choices)
  const [choices, setChoices] = useState<LengthChoices>(DEFAULT_CHOICES);
  const [startYear, setStartYear] = useState(DEFAULT_CHOICES.default);
  const [length, setLength] = useState("normal");
  const [rivals, setRivals] = useState("normal");
  const [code, setCode] = useState("");
  const [kind, setKind] = useState<"player" | "coach">("player");
  const [pos, setPos] = useState<string>("anchor");
  const [caller, setCaller] = useState<"you" | "bot">("bot");
  const [mode, setMode] = useState<"take" | "build" | "file">("take");
  const [pick, setPick] = useState("");
  const [roster, setRoster] = useState<string | null>(null);
  const [world, setWorld] = useState<TakeOption[] | null>(null);
  // (the world's regions: a home country places a new clan in its region's league, regions.rs)
  const [regions, setRegions] = useState<RegionChoice[]>([]);
  useEffect(() => {
    getJson<{ clans: TakeOption[]; length?: LengthChoices; regions?: RegionChoice[] }>("/api/career/world")
      .then((r) => {
        setWorld(Array.isArray(r?.clans) ? r.clans : []);
        if (r?.length?.years?.length) setChoices(r.length);
        if (Array.isArray(r?.regions)) setRegions(r.regions);
      })
      .catch(() => setWorld([]));
  }, []);
  // (Take over a clan: the region picked, and its Open's clans when it isn't North America's)
  const [takeRegion, setTakeRegion] = useState("na");
  const [regionClans, setRegionClans] = useState<Record<string, { clans: TakeOption[]; league: string }>>({});
  // (another region's clans are made from the world's seed: the preview and the career it starts
  // use the same one, the world code when one is typed, so the stars shown are the ones you get; C-023)
  const [previewSeed] = useState(() => `w${Math.random().toString(36).slice(2, 10)}`);
  const worldSeed = code.trim() || previewSeed;
  const regionKey = `${takeRegion}|${worldSeed}`;
  useEffect(() => {
    if (takeRegion === "na" || regionClans[regionKey]) return;
    getJson<{ clans: TakeOption[]; league?: string }>(`/api/career/world?region=${encodeURIComponent(takeRegion)}&seed=${encodeURIComponent(worldSeed)}`)
      .then((r) => setRegionClans((m) => ({ ...m, [regionKey]: { clans: Array.isArray(r?.clans) ? r.clans : [], league: r?.league ?? "" } })))
      .catch(() => setRegionClans((m) => ({ ...m, [regionKey]: { clans: [], league: "" } })));
  }, [takeRegion, regionClans, regionKey, worldSeed]);
  const [own, setOwn] = useState<NewClan>({ name: "", tag: "", style: TAG_STYLES[0], region: "us", colors: ["#24395c", "#1a2740", "#d9cf8d"] });
  const set = (k: keyof NewClan, v: string) => setOwn((o) => ({ ...o, [k]: v }));
  const setColor = (i: number, v: string) => setOwn((o) => ({ ...o, colors: o.colors.map((c, j) => (j === i ? v : c)) }));
  const canMake = own.name.trim().length >= 2 && own.tag.trim().length > 0;
  const homeRegion = regions.find((g) => g.countries.includes(own.region));
  // the clans to take over: the story clan first (the pre-made world), then the league's; a league
  // of your own: its clans, tier by tier from the top
  const league = customWorld ? ownLeague : null;
  const inRegion = !league && takeRegion !== "na" ? regionClans[regionKey] : undefined;
  const takeList = takeRegion === "na" || league ? world : inRegion?.clans ?? null;
  const clans = league ? [...league.options].sort((a, b) => b.tier - a.tier || a.rank - b.rank) : takeList ? [...takeList.filter((o) => o.premade), ...takeList.filter((o) => !o.premade)] : [];
  const sel = clans.find((o) => o.id === pick) ?? clans[0];
  // the league this career starts in (your own league, your home country's region, the region of
  // the clan you take over; the CXL Open in North America), for the world's lines (C-016)
  const startLeague =
    league?.league.name ||
    (mode === "build" ? homeRegion?.league : mode === "take" && takeRegion !== "na" ? inRegion?.league || regions.find((g) => g.id === takeRegion)?.league : "") ||
    t("rooms.newc.premadeLeague");
  // B-W3 (c13 Windows bench): a career's nights are played in the player's own game, so without one
  // the page says so up front, with where to get it, and Start career waits for it
  const app = useAppInfo();
  const noGame = app.isSuccess && !app.data?.game;
  const ready = !noGame && paceOk && (mode === "take" ? (league ? !!sel : !!takeList && !!sel) : mode === "build" ? canMake : !!roster);
  const opts = (): StartOpts => ({
    consequences: level,
    pace,
    ...(pace === "realtime" ? { nights, minute } : {}),
    women,
    rivals,
    ...(code.trim() ? { seed: code.trim() } : mode === "take" && takeRegion !== "na" && !league ? { seed: previewSeed } : {}),
    role: kind,
    pos,
    caller,
    ...(livingWorld !== "standard" ? { world: livingWorld } : {}),
    ...(customWorld ? { custom_world: true } : {}),
    ...(league ? { league: league.league } : {}),
    ...(startYear !== choices.default ? { start_year: startYear } : {}),
    ...(length !== "normal" ? { length } : {}),
    ...(sim !== "balanced" ? { level: sim } : {}),
  });
  const go = () => {
    if (!ready) return;
    if (mode === "build") return begin(own, opts());
    if (mode === "file" && roster) return begin({ roster }, opts());
    return begin(sel && !sel.premade ? { takeover: sel.id, ...(!league && takeRegion !== "na" ? { region: takeRegion } : {}) } : undefined, opts());
  };
  const curve = rivalCurve(rivals, startYear);
  // (a league of your own sets its season length: the file's wins, custom.rs; K-23)
  const seasonLen = league?.league.length || length;
  const lengthLine = estimateLine(t, choices, startYear, seasonLen);
  const est = estimate(choices, startYear, seasonLen, 2);
  const realTimeLine = pace === "realtime" && nights.length ? realLine(t, choices, startYear, seasonLen, nights.length) : "";
  // the rivals you'd really meet: the other clans of the list in the tier you'd take over in, by the
  // strength the list shows (C-021 did this for Career settings; K-23, K-42); else the chart's typical league
  const tierOf = (o: TakeOption) => ("tierName" in o ? String((o as { tierName: string }).tierName) : "");
  const rivalsNow = mode === "take" && sel ? clans.filter((o) => o.id !== sel.id && tierOf(o) === tierOf(sel) && o.strength > 0).map((o) => Math.round(o.strength)) : [];
  // (the world's clans as the list shows them, moved as the Rival skill setting moves them at the start: curve.rs)
  const shift = curve[0].lo - rivalCurve("normal", startYear)[0].lo;
  const rivalRange = rivalsNow.length ? { lo: Math.min(...rivalsNow) + shift, hi: Math.max(...rivalsNow) + shift } : { lo: curve[0].lo, hi: curve[0].hi };
  const pastSeasons = Math.max(0, startYear - 2003) * choices.seasonsPerYear;
  const name = mode === "take" ? sel?.name ?? t("rooms.newc.yourClan") : mode === "build" ? own.name.trim() || t("rooms.newc.yourClan") : t("rooms.newc.yourClan");
  const nightList = WEEK.filter((d) => nights.includes(d)).map((d) => weekday(d)).join(t("rooms.newc.and")) || t("rooms.newc.noNights");
  const posName = (p: string) => t(`lineup.pos.${p}`);
  const youLine = kind === "coach" ? t("rooms.newc.kinds.coach.name") : `${t("rooms.newc.kinds.player.name")}, ${posName(pos)}`;
  const callsLine = caller === "bot" ? t("rooms.newc.callers.bot.name") : t("rooms.newc.callers.you.name");
  const crest = mode === "take" && sel ? <Crest clan={sel} size={84} /> : mode === "build" && own.name.trim() ? <Crest clan={{ name: own.name, tag: own.tag || "?", colors: own.colors }} size={84} /> : <Crest logo={{ sh: 6, pat: 0, sym: 17, c1: "#353c2f", c2: "#353c2f", c3: "#e0e5db" }} tag="?" size={84} />;
  const startButton = <BusyButton className="btn primary large rooms-go rooms-start-btn" busy={busy} label={t("rooms.newc.startCareer")} busyLabel={t("first.starting")} disabled={!ready} onClick={go} />;
  const notReady = !paceOk ? t("rooms.newc.pickNights") : mode === "build" && !canMake ? t("rooms.newc.needName") : "";

  const secWhen = (n: number) => (
          <Sec n={n} title={t("rooms.newc.more")}>
            <div className="rooms-rl">
              <span className="rooms-lab">{t("rooms.newc.simLevel")}</span>
              <Seg radio label={t("rooms.newc.simLevel")} value={sim} set={setSim} disabled={busy} options={SIM_LEVELS.map((l) => ({ v: l, name: t(`league.levels.${l}.name`), sub: l === "balanced" ? t("rooms.newc.recommended") : undefined }))} />
              <p className="rooms-small rooms-dim">{t(`league.levels.${sim}.text`)}</p>
            </div>

            <p className="rooms-small rooms-dim">{t("rooms.newc.worldTextYear", { year: startYear, finale: choices.finale, league: startLeague })} {t("terms.parody")}</p>
            <div className="rooms-rl rooms-when">
              <span className="rooms-lab">{t("rooms.newc.startYear")}</span>
              <Seg radio label={t("rooms.newc.startYear")} value={String(startYear)} set={(v) => setStartYear(Number(v))} disabled={busy} className="rooms-years" options={choices.years.map((y) => ({ v: String(y), name: t("rooms.newc.springYear", { year: y }), sub: t(`rooms.newc.yearSub.${y}`, { rounds: y <= 2004 ? 12 : 15 }) }))} />
              <p className="rooms-small rooms-dim">{pastSeasons > 0 ? t("rooms.newc.pastText", { count: pastSeasons, year: startYear }) : t("rooms.newc.pastNone", { league: startLeague })}</p>
            </div>
            <div className="rooms-rl rooms-length">
              <span className="rooms-lab">{t("rooms.newc.seasonLength")}</span>
              {league ? (
                <p className="rooms-small rooms-dim" data-length-league>{t("rooms.newc.lengthLeague", { league: league.league.name, name: t(`rooms.newc.lengths.${seasonLen}.name`) })}</p>
              ) : (
                <>
                  <Seg radio label={t("rooms.newc.seasonLength")} value={length} set={setLength} disabled={busy} options={choices.lengths.map((l) => ({ v: l, name: t(`rooms.newc.lengths.${l}.name`), sub: t(`rooms.newc.lengths.${l}.sub`, { clans: choices.clans[l], weeks: choices.weeks[l] }) }))} />
                  <p className="rooms-small rooms-dim">{t(`rooms.newc.lengths.${length}.text`, { clans: choices.clans[length], rr: (choices.weeks[length] ?? 8) - 1, weeks: choices.weeks[length], lock: choices.lockWeek[length] })}</p>
                </>
              )}
            </div>
            <p className="rooms-estimate" role="status" aria-live="polite">
              <b>{lengthLine}</b>
              {realTimeLine && <span>{realTimeLine}</span>}
              <Info text={t("rooms.newc.estimateInfo", { minutes: choices.minutesPerNight })} />
            </p>
            <div className="career-slider rooms-people">
              <span className="rooms-lab">{t("rooms.newc.players")}<Info text={t("people.note")} /></span>
              <span>{t("people.men")}</span>
              <input type="range" min={0} max={100} step={5} value={women} aria-label={t("people.slider")} aria-valuetext={t("people.value", { women, men: 100 - women })} onChange={(e) => setWomen(Number(e.target.value))} />
              <span>{t("people.women")}</span>
              {/* (the share of women, as the slider; the line under it says both) */}
              <NumBox value={women} min={0} max={100} step={5} suffix="%" label={t("people.slider")} valueText={t("people.value", { women, men: 100 - women })} onChange={setWomen} />
              <output className="rooms-dim">{t("people.value", { women, men: 100 - women })}</output>
            </div>
            <p className="rooms-small rooms-dim">{t("people.written")}</p>
            <details className="rooms-adv">
              <summary>{t("rooms.newc.seed")} <span className="rooms-dim">{t("rooms.newc.seedNote")}</span></summary>
              <label className="career-code">
                <span>{t("era.code")}<Info text={t("era.codeInfo")} /></span>
                <input value={code} maxLength={40} onChange={(e) => setCode(e.target.value.replace(/[^A-Za-z0-9-]/g, ""))} placeholder={t("era.codePlaceholder")} aria-label={t("era.code")} />
              </label>
            </details>
            <CustomWorld only="custom" world={livingWorld} setWorld={setLivingWorld} custom={customWorld} setCustom={(on) => { setCustomWorld(on); if (on && level === "hardcore") setLevel("standard"); }} busy={busy} />
            {customWorld && <LeaguePick value={ownLeague} set={(v) => (setOwnLeague(v), setPick(""))} open={() => setEditing(true)} busy={busy} startTier={mode === "take" && sel && tierOf(sel) ? tierOf(sel) : undefined} />}
          </Sec>
  );
  const secFate = (n?: number) => (
          <Sec n={n} title={t("rooms.newc.fate")}>
            <div className="rooms-opts" role="radiogroup" aria-label={t("fate.title")}>
              {["relaxed", "standard", "hardcore"].map((l) => (
                <button key={l} type="button" role="radio" aria-checked={level === l} className={`rooms-opt ${l}`} disabled={busy || (customWorld && l === "hardcore")} onClick={() => setLevel(l)}>
                  <b>{t(`fate.levels.${l}.name`)}</b>
                  <span>{customWorld && l === "hardcore" ? t("morePeople.nc.noHardcore") : t(`rooms.newc.fateShort.${l}`)}</span>
                  {l === "standard" && <span className="rooms-rec">{t("rooms.newc.recommended")}</span>}
                </button>
              ))}
            </div>
            <p className="rooms-small rooms-dim rooms-note">{t("rooms.newc.fateNote")} {level !== "standard" && t(`fate.levels.${level}.text`)}</p>
            {level === "hardcore" && <p className="career-warn rooms-small">{t("fate.hardcoreWarn")}</p>}
          </Sec>
  );
  const secPace = (n?: number) => (
          <Sec n={n} title={t("rooms.newc.pace")}>
            <div className="rooms-opts two" role="radiogroup" aria-label={t("clock.title")}>
              {["own", "realtime"].map((p) => (
                <button key={p} type="button" role="radio" aria-checked={pace === p} className={`rooms-opt ${p === "realtime" ? "rt" : "op"}`} disabled={busy} onClick={() => setPace(p)}>
                  <b>{t(`clock.paces.${p}.name`)}</b>
                  <span>{t(`rooms.newc.paceShort.${p}`)}</span>
                  {p === "own" && <span className="rooms-rec">{t("rooms.newc.recommended")}</span>}
                </button>
              ))}
            </div>
            {/* (the rules where you choose: a missed night is a forfeit, and the choice is one-way; F-08) */}
            <p className="rooms-small" data-pace-rules>{t(`clock.paces.${pace}.text`)} {t(pace === "realtime" ? "choose.paceRealtime" : "choose.paceOwn")}</p>
            {pace === "realtime" ? (
              <>
                <div className="rooms-nights">
                  <span className="rooms-dim rooms-small">{t("rooms.newc.matchNights")}</span>
                  <div className="rooms-seg rooms-days" role="group" aria-label={t("clock.nights")}>
                    {WEEK.map((d) => (
                      <button key={d} type="button" aria-label={weekday(d)} aria-pressed={nights.includes(d)} disabled={busy || (!nights.includes(d) && nights.length >= 3)} onClick={() => setNights((x) => (x.includes(d) ? x.filter((y) => y !== d) : [...x, d].sort()))}>
                        {weekday(d).slice(0, 3)}
                      </button>
                    ))}
                  </div>
                  <div className="rooms-seg rooms-times" role="group" aria-label={t("rooms.newc.matchTime")}>
                    {TIMES.map((hm) => (
                      <button key={hm} type="button" aria-pressed={time === hm} onClick={() => setTime(hm)}>{timeLabel(hm)}</button>
                    ))}
                    <label className="rooms-time">
                      <span className="rooms-dim rooms-small">{t("clock.time")}</span>
                      <input type="time" value={time} onChange={(e) => setTime(e.target.value)} />
                    </label>
                  </div>
                </div>
                <p className="rooms-small rooms-dim"><Trans t={t} k="rooms.newc.nightsReal" vars={{ nights: nightList, time: timeLabel(time) }} components={{ 0: <Term k="scrim" /> }} /></p>
                {!paceOk && <p className="career-warn rooms-small">{t("clock.pickNights")}</p>}
                {ON_THIS_COMPUTER && <RealTimeKeep />}
              </>
            ) : (
              <p className="rooms-small rooms-dim rooms-note">{t("rooms.newc.nightsOwn")}</p>
            )}
          </Sec>
  );
  const secRivals = (n?: number) => (
          <Sec n={n} title={t("rooms.newc.rivals")}>
            <Seg radio label={t("rivals.title")} value={rivals} set={setRivals} disabled={busy} options={["gentle", "normal", "steep"].map((r) => ({ v: r, name: t(`rivals.${r}.name`), sub: t(`rooms.newc.rivalsSub.${r}`) }))} />
            <p className="rooms-small rooms-rivals-text">{t("rooms.newc.rivalsText")} {t(`rivals.${rivals}.text`)}</p>
            <RivalChart setting={rivals} from={startYear} />
            <p className="rooms-small rooms-dim">
              <Trans t={t} k="rooms.newc.rivalsLineFrom" vars={{ lo: curve[0].lo, hi: curve[0].hi, lo2: curve[7].lo, hi2: curve[7].hi, y1: curve[0].year, y2: curve[7].year }} components={{ 0: <b className="rooms-sig" />, 1: <Term k="open" />, 2: <b className="rooms-sig" /> }} />
            </p>
            <p className="rooms-small rooms-dim" data-rivals-typical>{t("rooms.newc.rivalsTypical")}</p>
          </Sec>
  );
  const secYou = (n: number) => (
          <Sec n={n} title={t("rooms.newc.you")}>
            <div className="rooms-rl">
              <span className="rooms-lab">{t("rooms.newc.howPart")}</span>
              <Seg label={t("rooms.newc.howPart")} value={kind} set={setKind} options={(["player", "coach"] as const).map((k) => ({ v: k, name: t(`rooms.newc.kinds.${k}.name`), sub: t(`rooms.newc.kinds.${k}.sub`) }))} />
            </div>
            {kind === "player" && (
              <div className="rooms-rl">
                <span className="rooms-lab">{t("rooms.newc.pos")} <span className="rooms-dim rooms-small">{t("rooms.newc.posNote")}</span></span>
                <div className="rooms-pos" role="radiogroup" aria-label={t("rooms.newc.pos")}>
                  {POSITIONS.map((p) => (
                    <button key={p} type="button" role="radio" aria-checked={pos === p} className="rooms-opt" onClick={() => setPos(p)}>
                      <b>{posName(p)}</b>
                      <span><Trans t={t} k={`rooms.newc.posText.${p}.text`} components={{ 0: <Term k="awp" plain /> }} /></span>
                      <small>{t(`rooms.newc.posText.${p}.sides`)}</small>
                    </button>
                  ))}
                </div>
                <p className="rooms-small rooms-dim">{t("rooms.newc.posFill")}</p>
              </div>
            )}
            <div className="rooms-rl">
              <span className="rooms-lab"><Term k="igl">{t("rooms.newc.igl")}</Term> <span className="rooms-dim rooms-small">{t("rooms.newc.iglNote")}</span></span>
              <Seg label={t("rooms.newc.igl")} value={caller} set={setCaller} options={[{ v: "you" as const, name: t(kind === "coach" ? "rooms.newc.callers.youCoach.name" : "rooms.newc.callers.you.name"), sub: t("rooms.newc.callers.you.sub") }, { v: "bot" as const, name: t("rooms.newc.callers.bot.name"), sub: t("rooms.newc.callers.bot.sub") }]} />
              <p className="rooms-small rooms-dim">{caller === "bot" ? (mode === "build" ? t("rooms.newc.callerText.botOwn") : t(kind === "coach" ? "rooms.newc.callerText.botCoach" : "rooms.newc.callerText.bot")) : kind === "coach" ? t("rooms.newc.callerText.coach") : t("rooms.newc.callerText.you")}</p>
            </div>
          </Sec>
  );
  const secClan = (n: number) => (
          <Sec n={n} title={t("rooms.newc.clan")}>
            <Seg className="rooms-big2" label={t("rooms.newc.clan")} value={mode} set={setMode} options={(["take", "build", "file"] as const).map((k) => ({ v: k, name: t(`rooms.newc.starts.${k}.name`), sub: t(`rooms.newc.starts.${k}.sub`) }))} />
            {mode === "take" && (
              <>
                {!league && regions.length > 0 && (
                  <div className="rooms-take-regions" role="group" aria-label={t("rooms.newc.takeRegion")}>
                    {regions.map((g) => (
                      <button key={g.id} type="button" aria-pressed={g.id === takeRegion} onClick={() => (setTakeRegion(g.id), setPick(""))}>{t(`league2.regions.${g.id}.name`)}</button>
                    ))}
                  </div>
                )}
                <p className="rooms-small rooms-dim rooms-take-note" data-take-region={takeRegion}>
                  {league ? t("leagueEditor.takeNote") : takeRegion === "na" ? t("rooms.newc.takeNote") : t("rooms.newc.takeNoteRegion", { league: inRegion?.league || regions.find((g) => g.id === takeRegion)?.league || "", region: t(`league2.regions.${takeRegion}.name`), note: t(`league2.regions.${takeRegion}.note`) })}
                </p>
                {!takeList ? <Skeleton rows={3} /> : (
                  <div className="rooms-tko">
                    <ul className="rooms-tlist" role="radiogroup" aria-label={t("rooms.newc.starts.take.name")}>
                      {clans.map((o) => (
                        <li key={o.id}>
                          <button type="button" role="radio" aria-checked={sel?.id === o.id} className={`career-take goal-${o.goal}`} onClick={() => setPick(o.id)}>
                            <Crest clan={o} size={32} />
                            <span><b>{o.name}</b><small className="rooms-dim">{o.premade ? t("rooms.newc.premadeTag") : t(`takeover.goals.${o.goal}.label`).replace(/\.$/, "")}{"tierName" in o && ` · ${(o as { tierName: string }).tierName}`}</small></span>
                            <em>{t("header.ord", { count: o.rank, ordinal: true, n: o.rank })}</em>
                          </button>
                        </li>
                      ))}
                    </ul>
                    {sel && (
                      <div className="rooms-tdet">
                        <h3>{sel.name}</h3>
                        <p className="rooms-small"><b className="rooms-sig">{sel.premade ? t("rooms.newc.premadeGoal") : t(`takeover.goals.${sel.goal}.label`)}</b> {sel.premade ? t("rooms.newc.premadeText") : t(`takeover.goals.${sel.goal}.text`)}</p>
                        <p className="rooms-small rooms-dim">{t("takeover.rank", { rank: sel.rank, strength: Math.round(sel.strength) })} · {t(`takeover.styles.${sel.style}`)}</p>
                        <ul className="rooms-stars">
                          {sel.stars.slice(0, 3).map((p) => (
                            <li key={p.id}><Portrait id={p.id} name={p.name} game={app.data?.game?.id ?? "cstrike"} size={40} /><span><b>{p.name}</b><small className="rooms-dim">{t("rooms.newc.aim", { pos: posName(p.pos), aim: p.aim })}</small></span></li>
                          ))}
                        </ul>
                      </div>
                    )}
                  </div>
                )}
              </>
            )}
            {mode === "build" && (
              <form className="career-own rooms-bn" onSubmit={(e) => { e.preventDefault(); go(); }}>
                <label className="rooms-bn-name">
                  <span className="rooms-lab">{t("first.name")}</span>
                  <input value={own.name} maxLength={24} onChange={(e) => set("name", e.target.value)} placeholder={t("first.namePlaceholder")} />
                </label>
                <label className="rooms-bn-tag">
                  <span className="rooms-lab">{t("first.tag")}</span>
                  <input value={own.tag} maxLength={5} onChange={(e) => set("tag", e.target.value.replace(/\s/g, ""))} placeholder="MM" />
                </label>
                <label>
                  <span className="rooms-lab">{t("first.style")}</span>
                  <select value={own.style} onChange={(e) => set("style", e.target.value)}>
                    {TAG_STYLES.map((st) => <option key={st} value={st}>{st.replace("tag", own.tag || "MM")}Player</option>)}
                  </select>
                </label>
                <label>
                  <span className="rooms-lab">{t("first.region")}</span>
                  <select value={own.region} onChange={(e) => set("region", e.target.value)} data-home-country>
                    {regions.length
                      ? regions.map((g) => (
                          <optgroup key={g.id} label={t(`league2.regions.${g.id}.name`)}>
                            {g.countries.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}
                          </optgroup>
                        ))
                      : REGIONS.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}
                  </select>
                </label>
                {homeRegion && !league && <p className="rooms-small rooms-dim" style={{ gridColumn: "1 / -1", margin: 0 }} data-region-line={homeRegion.id}>{t("first.regionLine", { league: homeRegion.league, region: t(`league2.regions.${homeRegion.id}.name`) })}</p>}
                <div className="rooms-logo">
                  <span className="rooms-lab">{t("rooms.newc.logo")}</span>
                  <div className="rooms-lslot">
                    <div className="rooms-lnow">
                      <Crest clan={{ name: own.name || "?", tag: own.tag || "?", colors: own.colors }} size={72} />
                      <fieldset className="career-colors">
                        <legend className="rooms-small rooms-dim">{t("first.colors")}</legend>
                        {own.colors.map((col, i) => (
                          <label key={i} title={t(`first.color.${i}`)}>
                            <span className="rooms-small">{t(`first.color.${i}`)}</span>
                            <input type="color" value={col} onChange={(e) => setColor(i, e.target.value)} />
                          </label>
                        ))}
                      </fieldset>
                    </div>
                    <div className="rooms-lnext">
                      <b>{t("rooms.newc.logoNext")}</b>
                      <span className="rooms-small">{t("rooms.newc.logoNextText")}</span>
                    </div>
                  </div>
                </div>
                <p className="rooms-small rooms-dim rooms-bn-note">{league ? t("leagueEditor.buildNote", { tier: league.league.tiers[league.league.start]?.name ?? "" }) : <Trans t={t} k="rooms.newc.buildNote" components={{ 0: <Term k="open" /> }} />}</p>
                <button type="submit" hidden />
              </form>
            )}
            {mode === "file" && (
              <div className="rooms-file">
                <p className="rooms-small rooms-dim">{t("first.orRoster")} {t("rooms.newc.rosterNote")}</p>
                <div className="rooms-row">
                  <FilePick label={t("first.roster")} accept=".lsroster,.json" disabled={busy} onText={setRoster} />
                  {roster && <span className="rooms-ok rooms-small">✓ {t("rooms.newc.rosterPicked")}</span>}
                </div>
                {/* (one job here, a roster as your starting clan; UX-d P5: a career file goes on from
                    the Careers page's Import, and the player editor makes a file for someone else) */}
                <p className="rooms-small rooms-dim nc-file-aside" data-career-import-aside>
                  {t("rooms.newc.fileCareerAside")}{" "}
                  {cancel ? (
                    <button type="button" className="link inline" onClick={cancel}>{t("rooms.newc.fileCareerBack")}</button>
                  ) : (
                    <FilePick label={t("first.import")} accept=".lscareer,.json" disabled={busy} onFile={importCareer} />
                  )}
                </p>
                <details className="rooms-small nc-make-fold" data-make-fold>
                  <summary>{t("rooms.newc.makeFold")}</summary>
                  <MakePlayer />
                </details>
              </div>
            )}
          </Sec>
  );
  const secLiving = () => <CustomWorld only="preset" world={livingWorld} setWorld={setLivingWorld} custom={customWorld} setCustom={setCustomWorld} busy={busy} />;

  // (careerux: two doors. Quick start lists every choice in plain words with Change links; "Set it up
  // yourself" is 4 short steps with the summary beside them, and Start works from any step.)
  const STEPS = ["clan", "you", "plays", "more"] as const;
  const body = door === "quick" ? null : door === 1 ? secClan(1) : door === 2 ? secYou(2) : door === 3 ? (
    <>
      {secFate()}
      <section className="rooms-box rooms-ncs">{secLiving()}</section>
      {secPace()}
      {secRivals()}
    </>
  ) : secWhen(4);
  const row = (k: string, value: ReactNode, step: number) => (
    <li key={k} data-quick={k}>
      <span className="rooms-lab">{t(`rooms.newc.quick.${k}`)}</span>
      <span className="nc-q-val">{value}</span>
      <button type="button" className="link inline" onClick={() => setDoor(step)}>{t("rooms.newc.quick.change")}</button>
    </li>
  );
  const quick = (
    <section className="rooms-box nc-quick" data-quick-start>
      <h2>{t("rooms.newc.quick.title")} <em className="rooms-rec-tag">{t("rooms.newc.quick.first")}</em></h2>
      <ul className="nc-q">
        {row("clan", <><b>{name}</b> {mode === "take" && sel?.premade && <span className="nc-q-sub">{t("rooms.newc.quick.clanStory")}</span>}{league && <span className="nc-q-sub" data-league-name>{league.league.name}</span>}</>, 1)}
        {/* (plain words: who calls, not "A bot teammate"; F-13) */}
        {row("you", <>{youLine} · {t(caller === "bot" ? "rooms.newc.quick.callsBot" : "rooms.newc.quick.callsYou")}</>, 2)}
        {row("results", <><b>{t(`fate.levels.${level}.name`)}</b> <span className="nc-q-sub">{t(`rooms.newc.fateShort.${level}`)}</span></>, 3)}
        {row("pace", <><b>{t(`clock.paces.${pace}.name`)}</b> <span className="nc-q-sub">{t(`rooms.newc.paceShort.${pace}`)}</span></>, 3)}
        {row("world", <><b>{t(`morePeople.world.presets.${livingWorld}.name`)}</b> <span className="nc-q-sub">{t(`morePeople.world.presets.${livingWorld}.text`)}</span></>, 3)}
        {row("rivals", <><b>{t(`rivals.${rivals}.name`)}</b> <span className="nc-q-sub">{t(`rooms.newc.rivalsSub.${rivals}`)}</span></>, 3)}
        {row("more", <><b>{t("rooms.newc.quick.seasonLine", { year: startYear, length: t(`rooms.newc.lengths.${seasonLen}.name`).toLowerCase(), sim: t(`league.levels.${sim}.name`) })}</b> <span className="nc-q-sub">{lengthLine}</span> <span className="nc-q-sub">{t(sim === "quick" ? "rooms.newc.quick.simQuick" : "rooms.newc.quick.simReal")}</span></>, 4)}
      </ul>
      <div className="rooms-row">
        {startButton}
        <button type="button" className="btn" onClick={() => setDoor(1)}>{t("rooms.newc.quick.yourself")}</button>
      </div>
    </section>
  );
  if (editing && league) return <LeaguePage value={league} done={(v) => (setOwnLeague(v), setEditing(false))} cancel={() => setEditing(false)} />;

  return (
    <div className="career rooms-new career-first">
      <header className="rooms-hdr">
        <div>
          {cancel && <button type="button" className="rooms-back" onClick={cancel}>‹ {t("rooms.newc.back")}</button>}
          <h1>{t("rooms.newc.title")}</h1>
          <p className="rooms-dim">{door === "quick" ? t("rooms.newc.quick.lead") : t("rooms.newc.sub")}</p>
        </div>
        <div className="rooms-row">
          <HowToPlayLink />
          <DocsLink to="career-start" what={t("rooms.newc.title")} small={false} />
        </div>
      </header>
      {noGame && <NoGameHelp title={t("rooms.noGame.title")} need={t("rooms.noGame.need")} compact />}
      {door === "quick" ? quick : (
      <div className="rooms-ncg">
        <div className="rooms-ncl">
          <nav className="nc-steps" aria-label={t("rooms.newc.quick.steps")}>
            <button type="button" className="link inline" onClick={() => setDoor("quick")}>‹ {t("rooms.newc.quick.title")}</button>
            {STEPS.map((k, i) => (
              <button key={k} type="button" aria-current={door === i + 1 ? "step" : undefined} onClick={() => setDoor(i + 1)}>{i + 1}. {t(`rooms.newc.quick.step.${k}`)}</button>
            ))}
          </nav>
          {body}
          <div className="rooms-row nc-nav">
            {(door as number) > 1 && <button type="button" className="btn" onClick={() => setDoor((door as number) - 1)}>‹ {t("rooms.newc.quick.back")}</button>}
            {(door as number) < 4 && <button type="button" className="btn" onClick={() => setDoor((door as number) + 1)}>{t("rooms.newc.quick.next")} ›</button>}
          </div>
        </div>

        <aside className="rooms-box rooms-ncr" aria-label={t("rooms.newc.summary")}>
          <span className="rooms-dim rooms-small">{t("rooms.newc.summary")}</span>
          <div className="rooms-ncsum">
            {crest}
            <div>
              <b>{name}</b>
              <span className="rooms-dim rooms-small">{t("rooms.newc.springYear", { year: startYear })}</span>
            </div>
          </div>
          <div className="rooms-bdgs">
            <span className={`rooms-bdg ${level}`}>{t(`rooms.careers.badges.${level}`)}</span>
            {customWorld && <span className="mp-badge" data-custom-badge>{t("morePeople.nc.badge")}</span>}
            {league && <span className="rooms-bdg own" data-league-badge>{league.league.name}</span>}
            <span className={`rooms-bdg ${pace === "realtime" ? "realtime" : "own"}`}>{t(`rooms.careers.badges.${pace === "realtime" ? "realtime" : "own"}`)}</span>
            {level === "hardcore" && pace === "realtime" && <span className="rooms-bdg ultimate">{t("rooms.careers.badges.ultimate")}</span>}
          </div>
          <dl className="rooms-sumd">
            <dt>{t("rooms.newc.sumLength")}</dt><dd>{t("rooms.newc.sumLengthLine", { name: t(`rooms.newc.lengths.${seasonLen}.name`), count: est.seasons, hours: hoursText(est.hours) })}{realTimeLine && <><br />{realTimeLine}</>}</dd>
            <dt>{t("rooms.newc.sumNights")}</dt><dd>{pace === "realtime" ? `${nightList}, ${timeLabel(time)}` : t("rooms.newc.sumOwn")}</dd>
            <dt>{t("rooms.newc.sumRivals")}</dt><dd>{t("rooms.newc.sumRivalsLine", { name: t(`rivals.${rivals}.name`), lo: rivalRange.lo, hi: rivalRange.hi })}</dd>
            <dt>{t("rooms.newc.sumYou")}</dt><dd>{youLine}</dd>
            <dt>{t("rooms.newc.sumCalls")}</dt><dd>{callsLine}</dd>
            {/* (the two choices that cost time and CPU; F-25) */}
            <dt>{t("rooms.newc.sumWorld")}</dt><dd>{t(`morePeople.world.presets.${livingWorld}.name`)}</dd>
            <dt>{t("rooms.newc.sumSim")}</dt><dd>{t(`league.levels.${sim}.name`)}{sim !== "quick" && ` ${t("rooms.newc.sumSimCpu")}`}</dd>
            <dt>{t("rooms.newc.sumFund")}</dt><dd>{t("rooms.newc.sumFundLine")} <Info text={t("header.fundInfo")} /></dd>
          </dl>
          {pace === "realtime" && <p className="rooms-small rooms-dim">{t("rooms.newc.realNote")}</p>}
          {notReady && <p className="career-warn rooms-small">{notReady}</p>}
          {startButton}
        </aside>
      </div>
      )}
      {door !== "quick" && <div className="rooms-stick">
        <span className="rooms-small"><b>{name}</b> · {t("rooms.newc.springYear", { year: startYear })} · {t(`fate.levels.${level}.name`)} · {t(`rooms.careers.badges.${pace === "realtime" ? "realtime" : "own"}`)}</span>
        <BusyButton className="btn primary large rooms-go" busy={busy} label={t("rooms.newc.startCareer")} busyLabel={t("first.starting")} disabled={!ready} onClick={go} />
      </div>}
    </div>
  );
}

/** Real time's setup: keep the app running in the tray so its reminders come with the window
 *  closed (Settings › Notifications' switch; off unless chosen, never at login) */
function RealTimeKeep() {
  const info = useNotify().data;
  return (
    <div className="notify-rt-keep">
      <KeepRunning info={info} compact />
    </div>
  );
}
