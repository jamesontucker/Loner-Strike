// Demo to clip (tools/clip.rs): the last 30 seconds of a demo, or a part you pick (up to a
// minute), as an MP4 or a GIF small enough for Discord. The game plays the demo in a small
// window and records it; the app turns that into the file.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { BusyButton, Segmented, useToast } from "../../../ui";
import { clipStatus, makeClip, revealClip, stopClip, type ClipStatus, type Demo } from "./demosApi";
import { fmtNumber, serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "demos");

const mb = (n: number) => fmtNumber(n / 1e6, { maximumFractionDigits: 0 });
const mmss = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
/** "1:23" or "83" to seconds; null when it isn't a time */
const seconds = (t: string): number | null => {
  const m = t.trim().match(/^(?:(\d+):)?(\d{1,2}(?:\.\d+)?)$/);
  return m ? Number(m[1] ?? 0) * 60 + Number(m[2]) : null;
};

export function ClipBox({ demo, gameOpen, folder }: { demo: Demo; gameOpen: boolean; folder: string }) {
  const toast = useToast();
  const qc = useQueryClient();
  const st = useQuery({
    queryKey: ["tools", "demos", "clip"],
    queryFn: ({ signal }) => clipStatus(signal),
    refetchInterval: (q) => ((q.state.data as ClipStatus | undefined)?.active ? 1000 : false),
  });
  const [range, setRange] = useState<"end" | "pick">("end");
  const [format, setFormat] = useState<"mp4" | "gif">("mp4");
  const len = Math.max(0, demo.seconds ?? 0);
  const max = st.data?.maxSeconds ?? 60;
  const [from, setFrom] = useState(() => mmss(Math.max(0, len - 30)));
  const [to, setTo] = useState(() => mmss(len));
  const [busy, setBusy] = useState<"start" | "stop" | "reveal" | null>(null);
  const job = st.data?.clip ?? null;
  const mine = job && job.demo === demo.name;
  const active = !!st.data?.active;

  const f = seconds(from), t = seconds(to);
  const problem = range === "pick" && (f == null || t == null || t - f < 1 || t - f > max || t > len + 1) ? tx("clipRangeHint", { max }) : null;
  const go = async () => {
    setBusy("start");
    const r = await makeClip(demo, range === "pick" && f != null && t != null ? { from: f, to: t, format } : { format });
    setBusy(null);
    if (r.error) return toast(serverText(r), true);
    qc.invalidateQueries({ queryKey: ["tools", "demos", "clip"] });
  };
  const stop = async () => {
    setBusy("stop");
    await stopClip();
    setBusy(null);
    st.refetch();
  };
  const reveal = async () => {
    setBusy("reveal");
    const r = await revealClip();
    setBusy(null);
    if (r.error) toast(serverText(r), true);
  };

  const phase = job?.phase;
  const doing = active && mine;
  const status =
    phase === "recording" && job
      ? tx("clipRecording", { n: job.frames, of: job.expected })
      : phase === "downloading" && job
        ? tx("clipDownloading", { got: mb(job.got), total: mb(job.total) })
        : phase === "seeking"
        ? tx("clipSeeking")
        : phase === "encoding"
          ? tx("clipEncoding")
          : tx("clipStarting");
  const sizeMb = job ? fmtNumber(job.size / 1e6, { maximumFractionDigits: 1 }) : "";

  return (
    <div className="dm-clip">
      <span className="dm-label">{tx("clipTitle")}</span>
      {doing ? (
        <div className="dm-clip-run" role="status" aria-live="polite">
          <span className="row">
            <span className="spinner" aria-hidden="true" />
            {status}
          </span>
          <span className="muted small-note">{tx(phase === "downloading" ? "clipFirstTime" : "clipGameWindow")}</span>
          <BusyButton className="btn small" busy={busy === "stop"} label={tx("clipStop")} busyLabel={tx("clipStopping")} onClick={stop} />
        </div>
      ) : (
        <>
          <Segmented label={tx("clipPart")} values="end pick" labels={[tx("clipLast30"), tx("clipPick")].join("|")} current={range} onPick={(v) => setRange(v as typeof range)} />
          {range === "pick" && (
            <span className="dm-clip-range">
              <label>
                {tx("clipFrom")}
                <input value={from} onChange={(e) => setFrom(e.target.value)} inputMode="numeric" aria-invalid={!!problem} />
              </label>
              <label>
                {tx("clipTo")}
                <input value={to} onChange={(e) => setTo(e.target.value)} inputMode="numeric" aria-invalid={!!problem} />
              </label>
            </span>
          )}
          {problem && <span className="dm-bad small-note">{problem}</span>}
          <Segmented label={tx("clipFormat")} values="mp4 gif" labels="MP4|GIF" current={format} onPick={(v) => setFormat(v as typeof format)} />
          <BusyButton className="btn" busy={busy === "start"} disabled={active || gameOpen || !!problem || !!demo.problem || !demo.playable || len < 1} label={mine && phase === "failed" ? tx("clipRetry") : tx("clipMake")} busyLabel={tx("clipStartingBtn")} title={gameOpen ? tx("clipCloseGame") : undefined} onClick={go} />
          {mine && phase === "done" && job?.file && (
            <span className="dm-clip-done" role="status">
              <span>{tx("clipSaved", { file: job.file, size: sizeMb })}</span>
              {job.size > (st.data?.limit ?? 1e7) && <span className="dm-bad small-note">{tx("clipTooBig")}</span>}
              <BusyButton className="btn small" busy={busy === "reveal"} label={tx("showAlt", { FOLDER: folder })} busyLabel={tx("opening")} onClick={reveal} />
            </span>
          )}
          {mine && phase === "failed" && job?.error && <span className="dm-bad small-note">{job.error}</span>}
          {st.data && !(mine && phase === "failed") && (st.data.ffmpeg === "installed" ? <span className="muted small-note">{tx("clipUsingInstalled")}</span> : !st.data.ffmpeg && <span className="muted small-note">{tx("clipFirstTime")}</span>)}
        </>
      )}
    </div>
  );
}
