import { tr } from "../i18n";
import { useEffect, useRef, useState } from "react";
import { clock, usePoll, useStable } from "../api";
import { reloadServers, useSetupJob } from "../queries";
import { SteamProgress } from "../ui";
import type { Step, Transfer } from "./Setup";

/** "184 MB", "1.2 GB", "640 KB" */
function bytes(n: number) {
  if (n >= 1e9) return tr("common:units.gb", { n: (n / 1e9).toFixed(1) });
  if (n >= 1e7) return tr("common:units.mb", { n: Math.round(n / 1e6) });
  if (n >= 1e6) return tr("common:units.mb", { n: (n / 1e6).toFixed(1) });
  return tr("common:units.kb", { n: Math.max(1, Math.round(n / 1e3)) });
}
/** The bytes a step reports moving, if any (and sensible). */
function transferOf(step?: Step): Transfer | null {
  const t = step?.transfer ?? step?.upload;
  return t && t.total > 0 && t.sent >= 0 ? t : null;
}
/** "Uploading 280 MB of 970 MB, 4 MB/s, about 3 min left" */
function transferText(label: string, t: Transfer) {
  const verb = /^download/i.test(label) ? "downloading" : /^copy/i.test(label) ? "copying" : "uploading";
  const parts = [tr(`misc:job.${verb}`, { done: bytes(Math.min(t.sent, t.total)), total: bytes(t.total) })];
  if (t.rate && t.rate > 0) parts.push(`${bytes(t.rate)}/s`);
  const left = t.left ?? (t.rate && t.rate > 0 ? (t.total - t.sent) / t.rate : undefined);
  if (left !== undefined && isFinite(left) && left >= 0 && t.sent < t.total) parts.push(left < 60 ? tr("misc:job.underMinute") : tr("misc:job.minutesLeft", { count: Math.round(left / 60) }));
  return parts.join(", ");
}

/** The setup job's progress. A failed job stays on screen with why it stopped until
 *  Close (and Try again, when the caller can start it again). */
export function JobProgress({ onEnd: onEndProp, onClose, onRetry, title, long, server }: {
  onEnd: (ok: boolean) => void;
  onClose?: () => void;
  onRetry?: () => void;
  /** what it's doing, e.g. "Updating Valve's server files…" */
  title?: string;
  /** setting up a machine (setup, Wipe and rebuild): it takes 5 to 15 minutes */
  long?: boolean;
  /** the server this bar is for: another server's job isn't this one */
  server?: string;
}) {
  const onEnd = useStable(onEndProp);
  const q = useSetupJob();
  // a job that had already ended before this bar opened isn't this one
  const [startId] = useState(() => q.data?.id);
  const seen = useRef(false);
  const ended = useRef(false);
  const [lost, setLost] = useState(false);
  const [opened] = useState(() => Date.now());
  const [, tick] = useState(0);
  const fetched = q.isFetchedAfterMount ? q.data : undefined;
  // (a job that doesn't say which server it's for counts for any)
  const jobServer = (fetched as { server?: string } | undefined)?.server;
  const data = fetched && (!server || !jobServer || jobServer === server) ? fetched : undefined;
  const job = data && (data.state === "running" || seen.current || (data.state !== "idle" && data.id !== startId)) ? data : null;
  if (job) seen.current = true;
  const over = !!job && (job.state === "done" || job.state === "error");
  // finished, but some of Loner-Strike's plugins didn't build (they won't load): said, not hidden
  const unbuilt = job?.state === "done" && !!job.failed_compiles?.length;
  const why = job?.notes?.find((t) => t.includes("Couldn't compile"));

  useEffect(() => {
    if (!over || ended.current) return;
    ended.current = true;
    onEnd(job!.state === "done" && !job!.failed_compiles?.length);
  }, [over, job, onEnd]);
  // the shared query only polls a running job: ask until this one shows up, and give up
  // (saying so) if it never does or the app stops answering
  const latest = useRef(q);
  latest.current = q;
  const misses = useRef(0);
  usePoll(async () => {
    const cur = latest.current;
    const d = cur.isFetchedAfterMount ? cur.data : undefined;
    // another server's job has started since this one was seen: this one is over (how it went
    // shows on the server itself), so the bar stops instead of waiting on a job it can't see
    const other = (d as { server?: string } | undefined)?.server;
    if (server && seen.current && other && other !== server && !ended.current) {
      ended.current = true;
      void reloadServers();
      tick((n) => n + 1);
      return;
    }
    if (cur.isError || !seen.current || d?.state !== "running") {
      if (++misses.current >= 15 && !ended.current) {
        ended.current = true;
        setLost(true);
        onEnd(false);
      }
      if (d?.state !== "running") await cur.refetch();
    } else misses.current = 0;
    // the elapsed time moves on
    tick((n) => n + 1);
  }, 1000, [], !over && !lost);

  // the job's id ends in when it started (ms)
  const began = Number(/-(\d{12,})$/.exec(job?.id ?? "")?.[1]) || opened;
  const elapsed = Math.max(0, Math.round((Date.now() - began) / 1000));
  const failed = lost || job?.state === "error" || unbuilt;
  const steps = job?.steps ?? [];
  const now = steps.find((s) => s.state === "running");
  const n = now ? steps.indexOf(now) + 1 : steps.filter((s) => s.state === "done").length;
  // an upload that reports its bytes moves the bar by them, through its step's share
  const transfer = !failed ? transferOf(now) : null;
  const base = job?.progress ?? 0;
  let value = base;
  if (transfer && now) {
    const end = steps.length > 1 ? (steps.indexOf(now) + 1) / steps.length : 1;
    value = Math.max(base, base + (Math.max(base, end) - base) * Math.min(1, transfer.sent / transfer.total));
  }
  // what's moving, under the bar: the bytes when known, else a word that it's still going
  const uploading = !!now && /^upload/i.test(now.label);
  const under = transfer && now ? transferText(now.label, transfer) : uploading && !now?.detail ? tr("misc:job.bigBatches") : "";
  const foot = failed
    ? ""
    : [steps.length > 1 && n > 0 ? tr("misc:job.step", { n, total: steps.length }) : "", tr("misc:job.soFar", { time: clock(elapsed) }), long ? tr("misc:job.usually") : ""].filter(Boolean).join(" · ");
  const name = title ?? (job?.kind === "server" ? tr("misc:job.settingUp") : tr("misc:job.installing"));
  return (
    <div className="job-progress">
      <SteamProgress
        value={value}
        title={unbuilt ? tr("misc:job.unbuiltTitle", { name: name.replace(/…$/, "") }) : failed ? tr("misc:job.stopped", { name: `${name.charAt(0).toLowerCase()}${name.slice(1).replace(/…$/, "")}` }) : name}
        text={unbuilt ? `${tr("misc:job.unbuilt", { names: job!.failed_compiles!.join(", ") })}${why ? ` ${why}` : ""} ${tr("misc:job.unbuiltRetry")}` : lost ? tr("misc:job.lost") : job?.state === "error" ? job.error : now ? `${now.label}${now.detail ? ` · ${now.detail}` : ""}` : tr("misc:job.gettingReady")}
        error={failed}
        foot={foot}
      />
      {under && (
        <p className="job-detail" aria-live="polite">
          {!transfer && <span className="spinner" aria-hidden="true" />}
          {under}
        </p>
      )}
      {failed && (onRetry || onClose) && (
        <div className="row">
          {onRetry && <button className="btn primary" onClick={onRetry}>{tr("misc:job.retry")}</button>}
          {onClose && <button className="btn" onClick={onClose}>{tr("misc:job.close")}</button>}
        </div>
      )}
    </div>
  );
}

/** One line for a server whose Loner-Strike updates are going in: the step it's on and how far
 * the whole update has got (the same job the setup bar follows). Before the job starts, the
 * server is being stopped. */
const PHASE: Record<string, string> = {
  stopping: "stopping it first",
  preparing: "getting ready",
  installing: "putting in the new files",
  machine: "updating the machine",
  engine: "updating the engine files",
  uploading: "sending the files to the server",
  starting: "starting it again",
};

export function UpdateProgress({ restarts, phase, job: jobId }: { restarts?: boolean; phase?: string | null; job?: string | null }) {
  const q = useSetupJob();
  // (the shared query only polls a running job: this one asks while it's on screen, so a job
  // that starts after the server stops is picked up)
  const refetch = q.refetch;
  useEffect(() => {
    const t = window.setInterval(() => void refetch(), 2000);
    return () => window.clearInterval(t);
  }, [refetch]);
  // (its own job only: another setup job's steps aren't this server's)
  const job = q.data?.state === "running" && jobId && q.data.id === jobId ? q.data : null;
  const steps = job?.steps ?? [];
  const now = steps.find((s) => s.state === "running");
  const transfer = transferOf(now);
  const base = job?.progress ?? 0;
  let value = base;
  if (transfer && now) {
    const end = steps.length > 1 ? (steps.indexOf(now) + 1) / steps.length : 1;
    value = Math.max(base, base + (Math.max(base, end) - base) * Math.min(1, transfer.sent / transfer.total));
  }
  const n = now ? steps.indexOf(now) + 1 : 0;
  const what = now ? `${now.label}${steps.length > 1 ? ` ${tr("misc:job.stepParen", { n, total: steps.length })}` : ""}` : (phase && phase in PHASE ? tr(`misc:job.phase.${phase}`) : tr("misc:job.phase.working"));
  return (
    <p className="muted small-note update-progress" role="status">
      <span className="spinner" aria-hidden="true" />
      {tr("misc:job.updates", { what })}{job ? ` · ${Math.round(value * 100)}%` : ""}…{restarts ? ` ${tr("misc:job.restarts")}` : ""}
    </p>
  );
}
