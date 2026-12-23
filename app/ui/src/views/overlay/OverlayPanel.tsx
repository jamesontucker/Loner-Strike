// The overlay's panel (mockup v5 18-21): Loner-Strike's controls in a small window over the game.
// Every game: Game (mode, map, bot difficulty, bot count, style), Bots (add, kick), Orders and
// Maps. A Career match adds a Career tab first (score, the caller's plan, timeout, suggest or
// call, other scores, the Locker room), and mode, map and bot count are the league's.
// The panel only draws: what it shows (OvModel) and what its buttons do (OvActions) come from
// LiveOverlay.tsx in the overlay window, and from the Career page's Overlay page as a preview.
import "../career/feel/feel.css";
import { useState, type ReactNode } from "react";
import { useT, Trans } from "../../i18n";
import { Menu } from "../../menu";
import { Crest } from "../career/art";
import { HalfTimeList, type HalfView } from "../career/coachLive";
import "./overlay.css";

export type OvTab = "career" | "game" | "bots" | "orders" | "maps";
export const ORDER_KEYS = ["follow", "hold", "gob", "save", "awp"] as const;

export type OvClan = { id?: string; name: string; tag?: string; colors?: string[]; logo?: unknown };
export type OvCareer = {
  us: OvClan;
  them: OvClan;
  score: [number, number];
  /** the round being played (1-based) */
  round: number;
  /** 1, 2, or 3+ for overtime */
  half: number;
  /** your side now (newer plugins) */
  side?: string;
  /** who calls: a name, or "" when you do */
  caller: string;
  /** the bot caller is dead this round (the live feed): a suggestion waits for the next one */
  callerDown?: boolean;
  plan?: string;
  /** your position's name (Anchor...) */
  pos: string;
  /** your part of the plan now ("Long", "B stack (bombsite b)"), as the plan line in chat says it */
  part?: string;
  /** timeouts left (newer plugins; null: not known) */
  pauses: number | null;
  /** other matches tonight */
  elsewhere: { a: string; b: string; score: [number, number]; bots: boolean }[];
  /** Locker room: people waiting for an answer */
  waiting: number;
  map: string;
  /** game feel (career/feel.rs): tonight's HLTV viewers (invented numbers) and their graph */
  hltv?: { count: number; up: boolean; samples: number[] } | null;
  /** the coach's goals tonight, with his reason and the plugin's count */
  goals?: { text: string; why: string; count: number; target: number; done: boolean }[];
  /** the coach's half-time notes, once the first half is in (career/halftime.rs) */
  halfNotes?: HalfView | null;
};

/** A small line of the viewer count over the night */
function Spark({ samples }: { samples: number[] }) {
  if (samples.length < 2) return null;
  const max = Math.max(...samples, 1);
  const pts = samples.map((v, i) => `${((i / (samples.length - 1)) * 100).toFixed(1)},${(20 - (v / max) * 18).toFixed(1)}`).join(" ");
  return (
    <svg viewBox="0 0 100 22" preserveAspectRatio="none" aria-hidden="true">
      <polyline points={pts} fill="none" stroke="currentColor" strokeWidth="1.5" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

/** HLTV viewers and the coach's goals (the Career tab and the phone) */
export function FeelBits({ c }: { c: OvCareer }) {
  const { t } = useT("career");
  return (
    <>
      {c.hltv && (
        <p className="ov-hltv" data-ov-hltv>
          <span>{t("gameFeel.overlay.hltv")}</span>
          <b>{c.hltv.count.toLocaleString()}</b>
          {c.hltv.up && <span aria-label={t("gameFeel.overlay.rising")}>▲</span>}
          <Spark samples={c.hltv.samples} />
        </p>
      )}
      {c.goals && c.goals.length > 0 && (
        <ul className="ov-goals" data-ov-goals>
          {c.goals.map((g, i) => (
            <li key={i} className={g.done ? "done" : ""}>
              <b>{t("gameFeel.overlay.goal", { text: g.text, got: g.count, target: g.target })}{g.done ? " ✓" : ""}</b>
              <small>{g.why}</small>
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
export type OvModel = {
  online: boolean;
  mode: string;
  modes: { id: string; name: string }[];
  /** the modes in their groups (modeGroups.ts), for the Switch menu; left out: one list */
  modeGroups?: { label: string; modes: { id: string; name: string }[] }[];
  map: string;
  maps: string[];
  nextmap: string;
  difficulty: number | null;
  bots: number;
  maxBots: number;
  style: string | null;
  styles: [string, string][];
  botList: { uid: number; name: string; kills: number }[];
  career: OvCareer | null;
  /** the round's rules (the UX audit's P6): friendly fire and the time limit in minutes (0: none);
   *  null where the game doesn't have the setting, undefined where the panel doesn't show them */
  friendlyFire?: boolean | null;
  timeLimit?: number | null;
};
export type OvActions = {
  mode: (id: string) => void;
  map: (name: string) => void;
  difficulty: (d: number) => void;
  bots: (n: number) => void;
  style: (v: string) => void;
  kick: (uid: number, name: string) => void;
  order: (key: string) => void;
  vote: () => void;
  timeout: () => void;
  /** the round: start it over, friendly fire, the time limit (left out: the panel shows no Round row) */
  restartRound?: () => void;
  friendlyFire?: (on: boolean) => void;
  timeLimit?: (minutes: number) => void;
  /** a slow action is running (spinner + label) */
  busy: (key: string) => boolean;
};

const DIFFS = [0, 1, 2, 3];
/** The time limits offered (minutes; 0: none), as Quick play offers them */
const TIME_LIMITS = [0, 10, 20, 30, 45, 60];

/** The panel, as in the mockup. `head`: its title line's right side (the overlay window puts its own buttons there). */
export function OverlayPanel({ m, a, callBox, head, initial }: { m: OvModel; a: OvActions; callBox?: (close: () => void) => ReactNode; head?: ReactNode; initial?: OvTab }) {
  const { t } = useT("career");
  const k = (s: string) => `overlay2.panel.${s}`;
  const career = m.career;
  const tabs: OvTab[] = career ? ["career", "game", "bots", "orders", "maps"] : ["game", "bots", "orders", "maps"];
  // (the Career tab first while there's a Career match, also when it arrives after the panel)
  const [picked, setTab] = useState<OvTab | null>(initial ?? null);
  const tab = picked && tabs.includes(picked) ? picked : career ? "career" : "game";
  const [calling, setCalling] = useState(false);
  const lock = !!career;
  const L = lock ? { disabled: true, title: t(k("lockedWhy")) } : {};
  const busyLabel = t("overlay2.saving");
  const spin = (key: string, label: ReactNode) => (a.busy(key) ? <><span className="spinner" aria-hidden="true" /> {busyLabel}</> : label);

  const gameTab = (
    <>
      <dl className="ovd">
        <dt>{t(k("mode"))}</dt>
        <dd>
          <span>{lock ? t(k("leagueMode")) : m.mode}</span>
          {lock || !m.online ? (
            <button type="button" className="ovmini" {...L} disabled>{t(k("switch"))}</button>
          ) : (
            <Menu className="ovmini" caret={false} label={spin("mode", t(k("switch")))} groups={(m.modeGroups ?? [{ label: "", modes: m.modes }]).map((g) => ({ title: g.label || undefined, items: g.modes.map((x) => ({ label: x.name, on: () => a.mode(x.id), pressed: x.name === m.mode, busy: a.busy("mode") })) }))} />
          )}
        </dd>
        <dt>{t(k("map"))}</dt>
        <dd>
          <span>{career ? career.map : m.map}</span>
          {lock || !m.online ? (
            <button type="button" className="ovmini" {...L} disabled>{t(k("change"))}</button>
          ) : (
            <Menu className="ovmini" caret={false} label={spin("map", t(k("change")))} items={m.maps.map((x) => ({ label: x, on: () => a.map(x), pressed: x === m.map }))} />
          )}
        </dd>
      </dl>
      <span className="ovl2">{t(k("difficulty"))}</span>
      <div className="ovseg" role="group" aria-label={t(k("difficulty"))}>
        {DIFFS.map((d) => (
          <button key={d} type="button" aria-pressed={m.difficulty === d} disabled={lock || !m.online || m.difficulty === null || a.busy("diff")} title={lock ? t(k("lockedWhy")) : undefined} onClick={() => a.difficulty(d)}>
            {t(`misc:quick.difficulty.${d}`)}
          </button>
        ))}
      </div>
      <div className="ovrow">
        {/* (r5 V-015: "Bots same as Bots" beside the count; what it is is in the tooltip) */}
        <span className="ovl2" title={`${t(k("sameAsBots"))} ${t(k("changesNow"))}`}>{t(k("bots"))}</span>
        <button type="button" className="ovmini" aria-label={t(k("fewer"))} disabled={lock || !m.online || m.bots <= 0 || a.busy("bots")} onClick={() => a.bots(Math.max(0, m.bots - 1))}>−</button>
        <b aria-live="polite">{a.busy("bots") ? <span className="spinner" aria-label={busyLabel} /> : m.bots}</b>
        <button type="button" className="ovmini" aria-label={t(k("more"))} disabled={lock || !m.online || m.bots >= m.maxBots || a.busy("bots")} onClick={() => a.bots(Math.min(m.maxBots, m.bots + 1))}>+</button>
        <span className="ovl2 ovright">{t(k("style"))}</span>
        {lock || !m.online || m.style === null ? (
          <button type="button" className="ovmini" {...L} disabled>{(m.styles.find(([v]) => v === m.style)?.[1] ?? "—") + " ▾"}</button>
        ) : (
          <Menu className="ovmini" caret={false} label={spin("style", `${m.styles.find(([v]) => v === m.style)?.[1] ?? m.style} ▾`)} items={m.styles.map(([v, l]) => ({ label: l, on: () => a.style(v), pressed: v === m.style }))} />
        )}
      </div>
      {a.restartRound && (
        <>
          <span className="ovl2">{t(k("roundRow"))}</span>
          <div className="ovrow ovround" data-ov-round>
            <button type="button" className="ovmini" disabled={lock || !m.online || a.busy("restart")} title={lock ? t(k("lockedWhy")) : undefined} onClick={a.restartRound}>{spin("restart", t(k("restartRound")))}</button>
            <span className="ovl2 ovright">{t(k("friendlyFire"))}</span>
            <div className="ovseg ovseg-small" role="group" aria-label={t(k("friendlyFire"))}>
              {[false, true].map((on) => (
                <button key={String(on)} type="button" aria-pressed={m.friendlyFire === on} disabled={lock || !m.online || m.friendlyFire == null || a.busy("ff")} title={lock ? t(k("lockedWhy")) : undefined} onClick={() => a.friendlyFire?.(on)}>
                  {t(k(on ? "ffOn" : "ffOff"))}
                </button>
              ))}
            </div>
          </div>
          <div className="ovrow">
            <span className="ovl2">{t(k("timeLimit"))}</span>
            {lock || !m.online || m.timeLimit == null ? (
              <button type="button" className="ovmini" {...L} disabled>{(m.timeLimit == null ? "—" : m.timeLimit === 0 ? t(k("noLimit")) : t(k("minutes"), { n: m.timeLimit })) + " ▾"}</button>
            ) : (
              <Menu
                className="ovmini"
                caret={false}
                label={spin("time", `${m.timeLimit === 0 ? t(k("noLimit")) : t(k("minutes"), { n: m.timeLimit })} ▾`)}
                items={[...new Set([...TIME_LIMITS, m.timeLimit])].sort((x, y) => x - y).map((n) => ({ label: n === 0 ? t(k("noLimit")) : t(k("minutes"), { n }), on: () => a.timeLimit?.(n), pressed: n === m.timeLimit }))}
              />
            )}
          </div>
        </>
      )}
      {lock ? <p className="ovnote">{t(k("locked"))}</p> : <p className="ovnote">{t(k("changesNow"))}</p>}
    </>
  );

  const botsTab = (
    <>
      {m.botList.length ? (
        <ul className="ovl">
          {m.botList.map((b) => (
            <li key={b.uid}>
              <span>{t(k("kills"), { name: b.name, count: b.kills })}</span>
              {!lock && <button type="button" className="ovmini" disabled={!m.online || a.busy(`kick:${b.uid}`)} onClick={() => a.kick(b.uid, b.name)}>{spin(`kick:${b.uid}`, t(k("kick")))}</button>}
            </li>
          ))}
        </ul>
      ) : (
        <p className="ovnote">{t(k("noBots"))}</p>
      )}
      {lock ? (
        <p className="ovnote">{t(k("noKick"))}</p>
      ) : (
        <div className="ovb">
          <button type="button" disabled={!m.online || m.bots >= m.maxBots || a.busy("bots")} onClick={() => a.bots(m.bots + 1)}>{spin("bots", t(k("addBot")))}</button>
          {m.style === null || !m.online ? (
            <button type="button" disabled>{t(k("botStyle"))}</button>
          ) : (
            <Menu className="ovbtn" caret={false} label={spin("style", t(k("botStyle")))} items={m.styles.map(([v, l]) => ({ label: l, on: () => a.style(v), pressed: v === m.style }))} />
          )}
        </div>
      )}
    </>
  );

  const ordersTab = (
    <div className="ovb col">
      {ORDER_KEYS.map((o) => (
        <button key={o} type="button" disabled={!m.online || a.busy("order")} onClick={() => a.order(o)}>{t(k(`orders.${o}`))}</button>
      ))}
    </div>
  );

  const nextLine = career ? t(k("nextNone")) : m.nextmap && m.nextmap.toLowerCase() !== m.map.toLowerCase() ? t(k("next"), { map: m.nextmap }) : t(k("nextSame"), { map: m.map });
  const mapsTab = (
    <>
      <ul className="ovl">
        <li>{t(k("now"), { map: career ? career.map : m.map })}</li>
        <li>{nextLine}</li>
      </ul>
      <div className="ovb">
        <button type="button" disabled={lock || !m.online || a.busy("vote")} title={lock ? t(k("lockedWhy")) : undefined} onClick={a.vote}>{spin("vote", t(k("vote")))}</button>
        {lock || !m.online ? (
          <button type="button" disabled title={lock ? t(k("lockedWhy")) : undefined}>{t(k("changeMap"))}</button>
        ) : (
          <Menu className="ovbtn" caret={false} label={spin("map", t(k("changeMap")))} items={m.maps.map((x) => ({ label: x, on: () => a.map(x), pressed: x === m.map }))} />
        )}
      </div>
    </>
  );

  const careerTab = career && (
    <>
      <div className="ovsc">
        <span><Crest clan={career.us} size={26} /><b>{career.us.tag}</b></span>
        <em>{career.score[0]} : {career.score[1]}</em>
        <span><b>{career.them.tag}</b><Crest clan={career.them} size={26} /></span>
      </div>
      <p className="ovc">
        {career.side
          ? t(k("round"), { round: career.round, half: t(k(career.half >= 3 ? "overtime" : career.half === 2 ? "second" : "first")), side: career.side })
          : t(k("roundNoSide"), { round: career.round, half: t(k(career.half >= 3 ? "overtime" : career.half === 2 ? "second" : "first")) })}
      </p>
      <dl className="ovd">
        <dt>{t(k("call"))}</dt>
        <dd><b className={career.callerDown ? "dim" : "ok"}>{career.caller || t(k("youCall"))}</b>{career.caller && career.callerDown && <span className="dim" data-caller-down> {t(k("callerDown"))}</span>}</dd>
        <dt>{t(k("plan"))}</dt>
        <dd>{career.plan || <span className="dim">{t(k("noPlan"))}</span>}</dd>
        <dt>{t(k("you"))}</dt>
        <dd>{career.pos}{career.part && <span data-part> · {career.part}</span>}</dd>
      </dl>
      <FeelBits c={career} />
      {career.halfNotes && <HalfTimeList h={career.halfNotes} compact />}
      <div className="ovb">
        <button type="button" disabled={!m.online || career.pauses === 0 || a.busy("timeout")} onClick={a.timeout}>
          {spin("timeout", career.pauses === null ? t(k("timeoutPlain")) : career.pauses === 0 ? t(k("timeoutNone")) : t(k("timeout"), { count: career.pauses }))}
        </button>
        <button type="button" aria-expanded={calling} disabled={!callBox} onClick={() => setCalling((x) => !x)}>{career.caller ? t(k("suggest")) : t(k("callPlan"))}</button>
      </div>
      {calling && callBox && <div className="ovcall">{callBox(() => setCalling(false))}</div>}
      {career.elsewhere.map((e, i) => (
        <p key={i} className="ovo">
          {t(k("elsewhere"))} {e.a} {e.score[0]} : {e.score[1]} {e.b} {e.bots && <span className="dim">{t(k("bots_"))}</span>}
        </p>
      ))}
      <p className="ovo">
        {t(k("locker"))} {career.waiting > 0 && <span className="cnt">{career.waiting}</span>} {career.waiting > 0 ? t(k("new")) : t(k("nothingNew"))}
      </p>
    </>
  );

  return (
    <div className="ovp" aria-label={t("overlay2.title")}>
      <div className="ovt">
        <b>Loner-Strike</b>
        {head ?? <span>{t(k("hides"))}</span>}
      </div>
      <div className="ovtabs" role="tablist">
        {tabs.map((x) => (
          <button key={x} type="button" role="tab" aria-selected={tab === x} onClick={() => setTab(x)}>{t(k(`tabs.${x}`))}</button>
        ))}
      </div>
      <div className="ovbody" role="tabpanel">
        {tab === "career" ? careerTab : tab === "game" ? gameTab : tab === "bots" ? botsTab : tab === "orders" ? ordersTab : mapsTab}
      </div>
    </div>
  );
}

/** The in-game menu (gamemodes' lsmenu), as the game draws it */
export function GameMenu({ m }: { m: OvModel }) {
  const { t } = useT("career");
  const k = (s: string) => `overlay2.menuLines.${s}`;
  const diff = m.difficulty === null ? "" : t(`misc:quick.difficulty.${m.difficulty}`);
  const lines: [string, string?][] = m.career
    ? [[t(k("timeout")), m.career.pauses !== null ? t(k("left"), { count: m.career.pauses }) : undefined], [t(k("orders"))], [t(k("botsLocked")), t(k("locked"))], [t(k("mapLocked")), t(k("locked"))]]
    : [[t(k("mode")), `(${m.mode})`], [t(k("map"))], [t(k("bots")), `(${m.bots})`], [t(k("difficulty")), diff ? `(${diff})` : undefined], [t(k("style"))], [t(k("orders"))], [t(k("vote"))]];
  return (
    <pre className="amx" aria-label={t("overlay2.menu")}>
      <b>{m.career ? t(k("careerTitle")) : t(k("title"))}</b>
      {"\n\n"}
      {lines.map(([l, s], i) => (
        <span key={i}>
          <i>{i + 1}.</i> {l}{s && <span> {s}</span>}
          {"\n"}
        </span>
      ))}
      {m.career && <span className="amxd">{t(k("callsHint"))}{"\n"}</span>}
      {"\n"}
      <i>0.</i> {t(k("exit"))}
    </pre>
  );
}

/** The phone page's view of the same (the mockup's phone) */
export function PhoneView({ m }: { m: OvModel }) {
  const { t } = useT("career");
  const k = (s: string) => `overlay2.phoneView.${s}`;
  const c = m.career;
  return (
    <div className="phn" aria-label={t("overlay2.phone")}>
      <div className="phs">
        <div className="pht"><b>Loner-Strike</b><span>9:41</span></div>
        {c ? (
          <>
            <div className="ovsc">
              <span><Crest clan={c.us} size={22} /><b>{c.us.tag}</b></span>
              <em>{c.score[0]} : {c.score[1]}</em>
              <span><b>{c.them.tag}</b><Crest clan={c.them} size={22} /></span>
            </div>
            <p className="ovc">{t(k("round"), { round: c.round, caller: c.caller || t("overlay2.panel.youCall"), plan: c.plan || t("overlay2.panel.noPlan") })}</p>
            <FeelBits c={c} />
            {c.halfNotes && <HalfTimeList h={c.halfNotes} compact />}
            <div className="ovb"><button type="button" tabIndex={-1}>{t(k("timeout"))}</button><button type="button" tabIndex={-1}>{t(k("suggest"))}</button></div>
            {c.elsewhere.length > 0 && (
              <ul className="ovl">
                {c.elsewhere.map((e, i) => <li key={i}>{e.a} {e.score[0]} : {e.score[1]} {e.b}</li>)}
              </ul>
            )}
            <h4>{t(k("locker"))} {c.waiting > 0 && <span className="cnt">{c.waiting}</span>}</h4>
          </>
        ) : (
          <>
            <p className="ovc"><Trans t={t} k={k("on")} vars={{ mode: m.mode, map: m.map }} components={{ b: <b /> }} /></p>
            <h4>{t(k("bots"))} <span className="dim">{m.bots}</span></h4>
            <div className="ovb"><button type="button" tabIndex={-1}>{t(k("less"))}</button><button type="button" tabIndex={-1}>{t(k("more"))}</button></div>
            <h4>{t(k("difficulty"))}</h4>
            <div className="ovb">
              {[1, 2, 3].map((d) => <button key={d} type="button" tabIndex={-1} className={m.difficulty === d ? "on" : ""}>{t(`misc:quick.difficulty.${d}`)}</button>)}
            </div>
            <h4>{t(k("orders"))}</h4>
            <div className="ovb"><button type="button" tabIndex={-1}>{t("overlay2.panel.orders.follow")}</button><button type="button" tabIndex={-1}>{t("overlay2.panel.orders.hold")}</button></div>
            <h4>{t(k("map"))}</h4>
            <div className="ovb"><button type="button" tabIndex={-1}>{t(k("change"))}</button><button type="button" tabIndex={-1}>{t(k("vote"))}</button></div>
          </>
        )}
      </div>
    </div>
  );
}
