// A night's stops (career/crash.rs): why the game stopped (crash, leaving, or not known), whether it
// counted as leaving, and where the night went on from. The words follow crash.rs words().
import { serverText, useT, type T } from "../../i18n";
import type { Night, Stop } from "./types";

const WHAT: Record<string, string> = { power: "power", hang: "hang", restart: "restart", engine_error: "engineError", killed: "killed", app_crashed: "appCrashed" };

/** The hidden server paused for the game you opened or a server you started (crash.rs, U-062) */
const BUSY: Record<string, string> = { busy_game: "BusyGame", busy_server: "BusyServer" };

function whatKey(s: Stop) {
  if (s.server && BUSY[s.reason]) return `server${BUSY[s.reason]}`;
  if (s.server) return s.reason === "stopped" ? "serverStopped" : s.kind === "crash" ? "serverCrash" : "serverUnknown";
  if (s.reason === "power" || s.reason === "hang") return WHAT[s.reason];
  if (s.kind === "crash") return "crash";
  if (s.kind === "quit") return "quit";
  return WHAT[s.reason] ?? "unknown";
}

/** The plain words for a stop, in the page's language */
export function stopText(t: T, s: Stop, hard: boolean) {
  const what = t(`stop.what.${whatKey(s)}`);
  const count = s.server ? "" : s.forfeit ? t("stop.count.forfeit") : s.kind === "crash" ? t("stop.count.crash") : s.lenient && hard ? t("stop.count.lenient") : s.counts && hard && s.kind === "unknown" ? t("stop.count.unknownCounts") : s.counts && hard ? t("stop.count.quitHardcore") : "";
  const busy = s.server ? BUSY[s.reason] : undefined;
  const next = s.forfeit ? "" : busy ? (s.from_round ? t(`stop.next.round${busy}`, { round: s.from_round }) : t(`stop.next.start${busy}`)) : s.from_round ? t("stop.next.round", { round: s.from_round }) : t("stop.next.start");
  return [what, count, next].filter(Boolean).join(" ");
}

/** A night's note in the page's language: the one its last stop wrote (crash.rs stopNote) in the
 *  stop's own words (and the hidden server's own words after them), else the app's message */
export function noteText(t: T, n: Night, hard: boolean): string {
  const last = n.stoplog?.[n.stoplog.length - 1];
  if (last && n.stopNote && n.stopNote === n.note) {
    const err = last.evidence?.error;
    const why = last.server && typeof err === "string" && err && !last.evidence?.busy ? ` (${err})` : "";
    return stopText(t, last, hard) + why;
  }
  return serverText(n, "note");
}

/** The last stop of a night that's stopped now, in plain words (else the night's note) */
export function StopNote({ n, hard, className }: { n: Night; hard: boolean; className?: string }) {
  const { t } = useT("career");
  const last = n.stoplog?.[n.stoplog.length - 1];
  if (!last) return n.note ? <p className={className ?? "wk-sm wk-dim"}>{serverText(n, "note")}</p> : null;
  return <p className={`${className ?? "wk-sm"} ${last.kind === "crash" || !last.counts ? "wk-dim" : "career-warn"}`}>{stopText(t, last, hard)}</p>;
}

/** Every stop of a night, short: "After round 13: the game crashed (didn't count)" */
export function StopHistory({ n, compact }: { n: Night; compact?: boolean }) {
  const { t } = useT("career");
  const log = n.stoplog ?? [];
  if (!log.length) return null;
  // (more than one stop: each says which try of the night it ended, so two stops after the same round don't read as
  // one listed twice; winfix r65b "After round 1: you left" twice)
  const line = (s: Stop, i: number) => {
    const rounds = s.rounds ?? (s.from_round ? s.from_round - 1 : 0);
    const when = log.length > 1 ? (rounds > 0 ? t("stop.tryAfter", { try: i + 1, round: rounds }) : t("stop.tryBefore", { try: i + 1 })) : rounds > 0 ? t("stop.after", { round: rounds }) : t("stop.before");
    const what = t(`stop.short.${s.server ? whatKey(s) : s.reason === "power" || s.reason === "hang" ? s.reason : s.kind}`);
    const counted = s.server ? "" : s.forfeit ? t("stop.forfeitShort") : s.counts ? t("stop.counted") : s.lenient ? t("stop.doubt") : t("stop.notCounted");
    return `${when}: ${what}${counted ? ` (${counted})` : ""}`;
  };
  if (compact) return <p className="wk-sm wk-dim career-stops">{log.map(line).join(" · ")}</p>;
  return (
    <div className="career-stops">
      <p className="wk-sm"><b>{t("stop.history")}</b></p>
      <ul className="wk-sm wk-dim">
        {log.map((s, i) => (
          <li key={i} title={s.text}>{line(s, i)}</li>
        ))}
      </ul>
    </div>
  );
}
