import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { cmd, getJson, isAbort, isSharedId, ON_THIS_COMPUTER, postJson, SETUP_ON_COMPUTER, useActions, useActivity, useQueuedSave } from "../api";
import { useGameState } from "../queries";
import { useNav } from "../store";
import { openTab } from "./goto";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { fmtNumber, tr, useT, serverText } from "../i18n";
import { ShareButton } from "../share/ShareButton";
import { card } from "../share/cards";

type Settings = {
  max_rounds: number;
  overtime: boolean;
  knife: boolean;
  bots: boolean;
  players: number;
  pauses: number;
  pause_seconds: number;
  ot_money: number;
  ot_half: number;
  bot_eco: boolean;
};
type Player = { name: string; team: "CT" | "T" | "SPEC"; bot: number; ready: number; captain: number };
type Status = {
  phase: "none" | "warmup" | "knife" | "vote" | "live" | "over";
  map: string;
  ready: number;
  needed: number;
  ct: number;
  t: number;
  round: number;
  maxrounds: number;
  half: number;
  overtime: number;
  paused: number;
  pause_pending: number;
  pause_left: number;
  vote_side: string;
  players: Player[];
};
type Team = { name: string; score: number; players: string[] };
type Match = { date: string; ts: number; map: string; maxrounds: number; rounds: number; overtime: number; winner: number; teams: Team[] };
type Data = { settings: Settings; status: Status | null; matches: Match[]; current_mode: string; installed: boolean; plugin: boolean };
type Reply = Data | { ok: false; error: string };
const failed = (r: Reply): r is { ok: false; error: string } => "error" in r && !!r.error;

const MODE = "match";
const PLAYERS = [2, 4, 6, 8, 10];
const PAUSES = [0, 1, 2, 3, 4];
const PAUSE_SECONDS = [30, 60, 90, 120, 180];
const OT_MONEY = [10000, 16000];
const OT_HALF = [3, 5];
const PHASE = (): Record<Status["phase"], string> => ({
  none: tr("match:startingUp"),
  warmup: "Warmup",
  knife: tr("match:knifeRound"),
  vote: tr("match:pickingSides"),
  live: tr("match:live"),
  over: tr("match:matchOver"),
});
const COMMANDS = (): [string, string][] => [
  ["/ready", tr("match:commands.ready")],
  ["/score", tr("match:commands.score")],
  ["/pause, /unpause", tr("match:commands.pause")],
  ["/start", tr("match:commands.start")],
  ["/restart", tr("match:commands.restart")],
  ["/warmup", tr("match:commands.warmup")],
];

/** Where to add something setup installs: Mods ("Run full setup") for your own game; on a
 *  server, Repair in its Mods tab (puts every part of Loner-Strike back, keeping its settings). */
export function setupPlace(server: string | null) {
  if (!ON_THIS_COMPUTER) return SETUP_ON_COMPUTER;
  if (server && isSharedId(server)) return tr("match:missing.askOwner");
  return server ? tr("match:missing.repairServer") : tr("match:missing.runSetup");
}

/** Something setup adds is missing: says so, where to add it, and (for your own game) a way there. */
export function NeedsSetup({ text, after, className = "panel extras-warn" }: { text: ReactNode; after?: ReactNode; className?: string }) {
  const { t } = useT("match");
  const server = useNav((s) => s.server);
  const go = useNav((s) => s.go);
  return (
    <div className={`${className} needs-setup`}>
      <p>
        {text} {setupPlace(server)}
        {after ? <> {after}</> : null}
      </p>
      {ON_THIS_COMPUTER && !isSharedId(server) && <button className="btn" onClick={() => (server ? openTab("mods") : go("mods"))}>{t("openMods")}</button>}
    </div>
  );
}

/** Match mode: settings, the match on now, and past results. */
export function MatchMode({ target = "local" }: { target?: string } = {}) {
  const { t } = useT("match");
  const toast = useToast();
  const ask = useConfirm();
  const [d, setD] = useState<Data | null>(null);
  const [error, setError] = useState("");
  const { run, busy: isBusy } = useActions();
  const key = (what: string) => `matchmode:${target}:${what}`;
  const local = target === "local";
  // one match action at a time
  const busy = useActivity().some(([k]) => k.startsWith(key("act:")));
  const loading = useRef(false);

  const refresh = useCallback(async () => {
    if (loading.current) return;
    loading.current = true;
    try {
      const r = await getJson<Reply>("/api/scrim");
      if (failed(r)) setError(serverText(r));
      else {
        setError("");
        setD(r);
      }
    } catch (e) {
      if (!isAbort(e)) setError(t("unreachable"));
    } finally {
      loading.current = false;
    }
  }, []);

  useEffect(() => {
    setD(null);
    refresh();
    const t = setInterval(() => !document.hidden && refresh(), 3000);
    return () => clearInterval(t);
  }, [refresh, target]);

  const queue = useQueuedSave<Settings>();
  const post = async (path: string, body: unknown, done?: string) => {
    const r = await postJson<Reply>(path, body).catch(() => ({ ok: false as const, error: t("unreachable") }));
    if (failed(r)) {
      toast(serverText(r), true);
      return false;
    }
    setD(r);
    if (done) toast(done);
    return true;
  };
  const save = (s: Partial<Settings>) => d && queue(d.settings, (cur) => ({ ...cur, ...s }), (full) => post("/api/scrim/settings", full, "Saved"));
  const act = async (action: string, done: string, confirm?: string) => {
    if (busy) return;
    if (confirm && !(await ask(confirm, { ok: CONFIRM_OK()[action] ?? t("goAhead"), danger: true }))) return;
    await run(key(`act:${action}`), () => post("/api/scrim/action", { action }, done), `${ACTING()[action] ?? t("sending")}…`);
  };
  // people playing lose their round when the map restarts; with no player list, always ask
  const { state } = useGameState();
  const people = state?.online ? state.players.filter((p) => !p.bot && !p.host).length : null;
  const switchMode = async () => {
    if (people !== 0 && !(await ask(people ? t("switchAskPlayers", { count: people }) : t("switch.ask"), { ok: t("switch.confirm") }))) return;
    await switchNow();
  };
  const switchNow = () => run(key("act:switch"), async () => {
    try {
      await cmd("gm_mode", [MODE]);
      toast(t("switch.done"));
    } catch (e) {
      toast((e as Error).message, true);
    }
    setTimeout(refresh, 4000);
  }, t("switch.busy"));

  if (!d)
    return (
      <div className="stack narrow match">
        <SectionHead docs="match-mode" title={t("matchMode")} />
        {error ? <LoadError text={error} onRetry={() => (setError(""), refresh())} /> : <Skeleton rows={6} />}
      </div>
    );

  return (
    <div className="stack narrow match">
      {!d.installed && (
        <NeedsSetup className="panel match-note" text={local ? t("noMatchGame") : t("noMatchServer")} after={t("settings.kept")} />
      )}
      <Now d={d} local={local} busy={busy} acting={(a) => isBusy(key(`act:${a}`))} act={act} switchMode={switchMode} />
      <MatchSettings s={d.settings} save={save} target={target} />
      <History matches={d.matches} />
      <section>
        <SectionHead docs="commands-match" title={t("commands.title")} note={t("commands.note")} />
        <dl className="match-commands">
          {COMMANDS().map(([c, what]) => (
            <div key={c}>
              <dt>{c}</dt>
              <dd>{what}</dd>
            </div>
          ))}
        </dl>
      </section>
    </div>
  );
}

type Act = (action: string, done: string, confirm?: string) => void;
/** What the top bar says while a match action is sent. */
const ACTING = (): Record<string, string> => ({
  start: tr("match:busy.start"),
  unpause: tr("match:busy.endPause"),
  pause: tr("match:busy.pause"),
  restart: tr("match:busy.restart"),
  warmup: tr("match:busy.stop"),
});
/** The confirm button for an action that asks first. */
const CONFIRM_OK = (): Record<string, string> => ({ restart: tr("match:restartMatch"), warmup: tr("match:stopMatch") });

function Now({ d, local, busy, acting, act, switchMode }: { d: Data; local: boolean; busy: boolean; acting: (action: string) => boolean; act: Act; switchMode: () => void }) {
  const { t } = useT("match");
  const on = d.current_mode === MODE;
  const s = d.status;
  if (!on) {
    return (
      <section>
        <SectionHead docs="match-mode" title={t("now")} />
        <div className="panel match-now">
          <p>{t("off.text")}</p>
          {d.installed && (
            <BusyButton className="btn primary" busy={acting("switch")} disabled={busy} label={t("switch.button")} busyLabel={t("switching")} onClick={switchMode} />
          )}
        </div>
      </section>
    );
  }
  if (!s) {
    return (
      <section>
        <SectionHead docs="match-mode" title={t("now")} />
        {d.plugin ? (
          <p className="panel match-now muted">{local ? t("notRunningGame") : t("notRunningServer")}</p>
        ) : (
          <NeedsSetup className="panel match-now" text={local ? t("noMatchGame") : t("noMatchServer")} />
        )}
      </section>
    );
  }
  const live = s.phase === "live" || s.phase === "over";
  const team = (side: "CT" | "T") => s.players.filter((p) => p.team === side);
  const spec = s.players.filter((p) => p.team === "SPEC");
  return (
    <section>
      <SectionHead docs="match-mode" title={tr("match:now")} note={s.map ? tr("match:onMap", { map: s.map }) : undefined} />
      <div className="panel match-now">
        <div className="match-phase">
          <span className={`match-tag ${s.paused ? "paused" : s.phase}`}>{s.paused ? "Paused" : PHASE()[s.phase]}</span>
          {s.phase === "warmup" && <span>{tr("match:readyCount", { ready: s.ready, needed: s.needed })}</span>}
          {s.phase === "vote" && <span>{s.vote_side === "CT" ? t("ctsPicking") : t("tsPicking")}</span>}
          {s.phase === "live" && (
            <span>
              {s.overtime ? tr("match:roundOvertime", { round: s.round, max: s.maxrounds }) : s.half > 1 ? tr("match:roundSecondHalf", { round: s.round, max: s.maxrounds }) : tr("match:roundFirstHalf", { round: s.round, max: s.maxrounds })}
            </span>
          )}
          {s.pause_pending ? <span>{tr("match:pauseAtFreeze")}</span> : null}
          {s.paused && s.pause_left > 0 ? <span>{t("pauseLeft", { count: s.pause_left })}</span> : null}
        </div>
        {live && (
          <div className="match-score" aria-label={tr("match:scoreLabel", { ct: s.ct, t: s.t })}>
            <span className="ct">CT</span>
            <b>{s.ct}</b>
            <span className="dash">-</span>
            <b>{s.t}</b>
            <span className="t">T</span>
          </div>
        )}
        <div className="match-teams">
          <Roster title={tr("match:counterTerrorists")} players={team("CT")} warmup={s.phase === "warmup"} />
          <Roster title={tr("match:terrorists")} players={team("T")} warmup={s.phase === "warmup"} />
        </div>
        {spec.length > 0 && <p className="muted match-spec">{tr("match:watching", { names: spec.map((p) => p.name).join(", ") })}</p>}
        <div className="row match-actions">
          {s.phase === "warmup" && (
            <BusyButton className="btn primary" busy={acting("start")} disabled={busy} label={tr("match:startNow")} busyLabel={tr("match:starting")} onClick={() => act("start", tr("match:busy.start"))} />
          )}
          {s.phase === "live" &&
            (s.paused || s.pause_pending ? (
              <BusyButton className="btn primary" busy={acting("unpause")} disabled={busy} label={tr("match:pauseEnd")} busyLabel={tr("match:ending")} onClick={() => act("unpause", tr("match:pauseEnded"))} />
            ) : (
              <BusyButton busy={acting("pause")} disabled={busy} label={tr("match:pause")} busyLabel={tr("match:pausing")} onClick={() => act("pause", tr("match:pauseCalled"))} />
            ))}
          {s.phase !== "warmup" && s.phase !== "none" && (
            <>
              <BusyButton
                busy={acting("restart")}
                disabled={busy}
                label={s.phase === "knife" || s.phase === "vote" ? tr("match:restart.knife") : tr("match:restart.title")}
                busyLabel={tr("match:restarting")}
                onClick={() => act("restart", "Restarted", s.phase === "live" ? tr("match:restart.ask") : undefined)}
              />
              <BusyButton
                className="btn danger"
                busy={acting("warmup")}
                disabled={busy}
                label={tr("match:stop.button")}
                busyLabel={tr("match:stopping")}
                onClick={() => act("warmup", tr("match:stop.confirm"), s.phase === "live" ? tr("match:stop.ask") : undefined)}
              />
            </>
          )}
        </div>
      </div>
    </section>
  );
}

function Roster({ title, players, warmup }: { title: string; players: Player[]; warmup: boolean }) {
  const { t } = useT("match");
  return (
    <div className="match-roster">
      <h3>{title}</h3>
      {players.length === 0 ? (
        <p className="muted">{t("nobodyYet")}</p>
      ) : (
        <ul>
          {players.map((p, i) => (
            <li key={`${p.name}-${i}`}>
              <span className="match-name"><bdi>{p.name}</bdi></span>
              {p.captain ? <><span className="match-pill">{t("captain")}</span><Info text={t("captainNote")} /></> : null}
              {p.bot ? <span className="match-pill dim">{t("bot")}</span> : null}
              {warmup && !p.bot && <span className={`match-pill ${p.ready ? "ok" : "dim"}`}>{p.ready ? "Ready" : t("notReady")}</span>}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

function MatchSettings({ s, save: send, target }: { s: Settings; save: (s: Partial<Settings>) => unknown; target: string }) {
  const { t } = useT("match");
  // each setting is off while its own change saves
  const { run, busy } = useActions();
  const key = (s: Partial<Settings>) => `matchmode:${target}:setting:${Object.keys(s).join(",")}`;
  const save = (s: Partial<Settings>) => run(key(s), async () => { await send(s); }, t("settings.saving"));
  const saving = (k: keyof Settings) => busy(key({ [k]: true }));
  return (
    <section>
      <SectionHead
        title={t("settings.title")}
        note={t("settings.note")}
      />
      <div className="settings">
        <Choice
          label={t("length")}
          note={t("settings.lengthNote")}
          values={[30, 24]}
          current={s.max_rounds}
          busy={saving("max_rounds")}
          show={(v) => (v === 30 ? t("settings.mr15") : t("settings.mr12"))}
          pick={(v) => save({ max_rounds: v })}
        />
        <Toggle label={t("overtime")} note={t("settings.overtimeNote")} on={s.overtime} busy={saving("overtime")} set={(v) => save({ overtime: v })} />
        {s.overtime && (
          <>
            <Choice
              label={t("settings.otLength")}
              note={t("settings.otLengthNote")}
              values={OT_HALF}
              current={s.ot_half ?? 3}
              busy={saving("ot_half")}
              show={(v) => t("settings.otMr", { n: v, rounds: v * 2 })}
              pick={(v) => save({ ot_half: v })}
            />
            <Choice
              label={t("settings.otMoney")}
              note={t("settings.otMoneyNote")}
              values={OT_MONEY}
              current={s.ot_money ?? 10000}
              busy={saving("ot_money")}
              show={(v) => `$${fmtNumber(v)}`}
              pick={(v) => save({ ot_money: v })}
            />
          </>
        )}
        <Toggle label={t("knifeRound")} note={t("settings.knifeNote")} on={s.knife} busy={saving("knife")} set={(v) => save({ knife: v })} />
        <Choice
          label={t("settings.playersToStart")}
          note={t("settings.playersNote")}
          values={PLAYERS}
          current={s.players}
          busy={saving("players")}
          show={(v) => `${Math.floor(v / 2)}v${Math.ceil(v / 2)}`}
          pick={(v) => save({ players: v })}
        />
        <Toggle
          label={t("bots")}
          note={t("settings.botsNote")}
          on={s.bots}
          busy={saving("bots")}
          set={(v) => save({ bots: v })}
        />
        {s.bots && <Toggle label={t("settings.botEco")} note={t("settings.botEcoNote")} on={s.bot_eco ?? true} busy={saving("bot_eco")} set={(v) => save({ bot_eco: v })} />}
        <Choice label={t("settings.pauses")} note={t("settings.pausesNote")} values={PAUSES} current={s.pauses} busy={saving("pauses")} show={(v) => (v ? fmtNumber(v) : t("settings.pausesNone"))} pick={(v) => save({ pauses: v })} />
        <Choice
          label={t("settings.pauseLength")}
          note={t("settings.pauseLengthNote")}
          values={PAUSE_SECONDS}
          current={s.pause_seconds}
          busy={saving("pause_seconds")}
          show={(v) => (v < 60 ? tr("common:units.sec", { n: v }) : v % 60 ? `${Math.floor(v / 60)}:${String(v % 60).padStart(2, "0")}` : tr("common:units.min", { n: v / 60 }))}
          pick={(v) => save({ pause_seconds: v })}
        />
      </div>
    </section>
  );
}

function History({ matches }: { matches: Match[] }) {
  const { t } = useT("match");
  return (
    <section>
      <SectionHead title={t("history.title")} note={matches.length ? t("history.note") : undefined} />
      {matches.length === 0 ? (
        <p className="muted">{t("history.none")}</p>
      ) : (
        <ul className="match-history">
          {matches.filter((m) => m.teams?.length >= 2).map((m, i) => (
            <li key={`${m.ts}-${i}`} className="panel">
              <div className="match-history-head">
                <b>{m.map}</b>
                <span className="muted">
                  {m.overtime ? tr("match:dateOvertime", { date: m.date }) : m.date}
                </span>
                <ShareButton card={() => matchCard(m, t)} />
              </div>
              <div className="match-history-teams">
                <Side team={m.teams[0]} won={m.winner === 1} />
                <span className="match-history-score">
                  {m.teams[0].score} - {m.teams[1].score}
                  {m.winner === 0 && <small>{t("draw")}</small>}
                </span>
                <Side team={m.teams[1]} won={m.winner === 2} />
              </div>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}

/** matches.json names a team "Team <captain>" or "Team <number>" (English data the plugin writes):
 *  shown in the app's language. */
function teamName(name: string, t: (k: string, o?: Record<string, string | number>) => string): string {
  const m = /^Team (.+)$/.exec(name);
  if (!m) return name;
  return /^\d+$/.test(m[1]) ? t("teamNumber", { n: Number(m[1]) }) : t("teamCaptain", { name: m[1] });
}

/** A match result card: the score, the map, both teams and who played (what the history shows). */
function matchCard(m: Match, t: (k: string, o?: Record<string, string | number>) => string) {
  return card("match", {
    kicker: tr("share:match.kicker"),
    map: m.map,
    date: m.overtime ? tr("match:dateOvertime", { date: m.date }) : m.date,
    mode: m.winner === 0 ? tr("share:match.draw") : undefined,
    teams: m.teams.slice(0, 2).map((x) => ({ name: teamName(x.name, t), score: x.score, players: x.players })),
    winner: (m.winner === 1 || m.winner === 2 ? m.winner : 0) as 0 | 1 | 2,
  });
}

function Side({ team, won }: { team: Team; won: boolean }) {
  const { t } = useT("match");
  return (
    <div className={`match-side${won ? " won" : ""}`}>
      <b>{teamName(team.name, t)}</b>
      {won && <span className="match-pill ok">{t("won")}</span>}
      <span className="muted">{team.players.length ? team.players.join(", ") : t("noNames")}</span>
    </div>
  );
}

function Toggle({ label, note, on, set, busy }: { label: string; note: ReactNode; on: boolean; set: (v: boolean) => void; busy?: boolean }) {
  return (
    <div className="setting">
      <span className="name">{label}<span className="note">{note}</span></span>
      <Switch on={on} onChange={set} label={label} disabled={busy} />
    </div>
  );
}

function Choice({ label, note, values, current, show, pick, busy }: { label: string; note: string; values: number[]; current: number; show: (v: number) => string; pick: (v: number) => void; busy?: boolean }) {
  const all = values.includes(current) ? values : [...values, current].sort((a, b) => a - b);
  return (
    <div className="setting">
      <span className="name">{label}<span className="note">{note}</span></span>
      <div className="seg" role="group" aria-label={label}>
        {all.map((v) => (
          <button key={v} type="button" aria-pressed={current === v} disabled={busy} onClick={() => pick(v)}>{show(v)}</button>
        ))}
      </div>
    </div>
  );
}
