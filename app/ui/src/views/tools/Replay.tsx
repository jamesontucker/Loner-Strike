// The Replay tool: pick a recorded bot match (gm_simrec), then watch it on its map.

import { useEffect } from "react";
import { useActions } from "../../api";
import { useNav } from "../../store";
import { useTools } from "../../stores/tools";
import { BusyButton, Info, LoadError, Skeleton, useToast } from "../../ui";
import { Empty, Loading } from "./common";
import { Viewer } from "./MapViewer";
import { openRecording, ToolsError, useRecordings, useReplay, useTrace } from "./toolsApi";
import { BundleError } from "./viewer/bundle";
import { fmtDate, fmtNumber, serverText, tr, Trans, type Vars } from "../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "tools");

export default function ReplayTool() {
  const id = useTools((s) => s.replay);
  return id ? <ReplayOpen id={id} /> : <RecordingList />;
}

function when(v: number | string) {
  const n = typeof v === "number" ? v : Number(v);
  if (!Number.isFinite(n) || n <= 0) return "";
  return fmtDate(n * 1000, { dateStyle: "medium", timeStyle: "short" });
}
/** A length: "45 s", "3 min 20 s" (under 10 minutes), "26 min". */
const mins = (s: number) => {
  const t = Math.max(0, Math.round(s));
  if (t < 60) return tx("sec", { sec: t });
  if (t < 600 && t % 60) return tx("minS", { floor: Math.floor(t / 60), sec: t % 60 });
  return tx("min", { round: Math.round(t / 60) });
};
/** Who's in it: bots when it has any, else the players (a demo's path is one person). */
const who = (r: { bots: number; players: number }) => (r.bots > 0 ? tx("botsCount", { count: r.bots, n: fmtNumber(r.bots) }) : tx("playersCount", { count: r.players, n: fmtNumber(r.players) }));

function RecordingList() {
  const list = useRecordings(true);
  const { run, busy } = useActions();
  const toast = useToast();
  const openReplay = useTools((s) => s.openReplay);
  const open = () =>
    run("tools:replay:open", async () => {
      try {
        const r = await openRecording();
        if (!r) return;
        void list.refetch();
        openReplay(r.id, r.recording?.map ?? null);
      } catch (e) {
        toast(e instanceof ToolsError ? e.message : tx("couldntOpenFile"), true);
      }
    }, tx("openingRecording"));
  const recs = list.data?.recordings ?? [];
  const openButton = <BusyButton className="btn" busy={busy("tools:replay:open")} label={tx("openRecording")} busyLabel={tx("opening")} onClick={open} />;
  return (
    <div className="stack-tight">
      {list.isLoading ? (
        <Skeleton rows={3} />
      ) : list.error ? (
        <LoadError text={list.error instanceof Error ? list.error.message : tx("couldntListRecordings")} onRetry={() => void list.refetch()} />
      ) : !recs.length ? (
        <Empty
          title={tx("noRecordingsYet")}
          text={
            <>
              {tx("replaysComeMapSimulator")}
              <Info
                text={
                  <>
                    {list.data?.folders?.[0] ? <Trans t={tx} k="recordingCsvFilePerFolder" vars={{ folder: list.data.folders[0] }} components={{ folder: <span className="mono" /> }} /> : tx("recordingCsvFilePer")}
                  </>
                }
              />
            </>
          }
        >
          <button className="btn primary" onClick={() => useNav.getState().go("tools", "health")}>{tx("openMapSimulator")}</button>
          {openButton}
        </Empty>
      ) : (
        <>
          <div className="tl-head">
            <span className="muted small-note"><Trans t={tx} k="recordingNewestFirstClickOne" vars={{ count: recs.length }} /></span>
            <div className="tl-head-actions">{openButton}</div>
          </div>
        <div className="tools-recs">
          {recs.map((r) => (
            <button key={r.id} className="tools-rec" disabled={!!r.error} title={r.error ? serverText(r) : tx("clickWatch", { file: r.file })} onClick={() => openReplay(r.id, r.map)}>
              <span className="tools-rec-map">{r.map || tx("unknownMap")}</span>
              {r.source && <span className="small-note tools-rec-source">{serverText(r, "source")}</span>}
              <span className="muted small-note">{when(r.when)}</span>
              {r.error ? (
                <span className="tools-warn small-note">{serverText(r)}</span>
              ) : (
                <span className="small-note">
                  {mins(r.seconds)} · {who(r)}
                  {r.kills > 0 ? tx("killsPart", { count: r.kills, n: fmtNumber(r.kills) }) : ""}
                  {r.hasTrace ? tx("botThoughts") : ""}
                </span>
              )}
            </button>
          ))}
        </div>
        </>
      )}
    </div>
  );
}

function ReplayOpen({ id }: { id: string }) {
  const rec = useReplay(id);
  const trace = useTrace(id, !!rec.data?.hasTrace);
  const map = useTools((s) => s.map);
  const openReplay = useTools((s) => s.openReplay);
  // the recording names its map: open that one
  useEffect(() => {
    if (rec.data?.map && rec.data.map !== map) useTools.setState({ map: rec.data.map });
  }, [rec.data, map]);
  const back = () => openReplay(null);
  if (rec.isLoading) return <Loading text={tx("readingRecording")} />;
  if (rec.error || !rec.data) {
    // only a failed connection or a server hiccup is worth trying again; a file that isn't a
    // recording, is too big or damaged stays that way (QA4 L8)
    const e = rec.error;
    const retry = !(e instanceof BundleError) && !(e instanceof ToolsError && ((e.status >= 400 && e.status < 500) || (e.json && e.status < 500)));
    return (
      <LoadError
        title={tx("couldntOpenRecording")}
        text={e instanceof Error ? e.message : tx("somethingWentWrong")}
        action={{ label: tx("backRecordings"), run: back }}
        onRetry={retry ? () => void rec.refetch() : undefined}
      />
    );
  }
  if (!rec.data.map || !rec.data.mapInstalled)
    return (
      <Empty title={tx("mapIsntComputer")} text={tx("recordingGetMapOpen", { map: rec.data.map || tx("mapGameDoesnt") })}>
        <button className="btn primary" onClick={() => useNav.getState().go("maps")}>{tx("getMap")}</button>
        <button className="btn" onClick={back}>{tx("backRecordings")}</button>
      </Empty>
    );
  const file = rec.data.id;
  return (
    <Viewer
      map={rec.data.map}
      replay={{
        data: rec.data,
        trace: trace.data ?? null,
        title: rec.data.map,
        note: tx("text", { players: tx("playersCount", { count: rec.data.players.length, n: fmtNumber(rec.data.players.length) }), mins: mins(rec.data.end - rec.data.start), thoughts: rec.data.hasTrace ? tx("botThoughts") : "" }),
        onBack: back,
      }}
      key={`${file}:${rec.data.map}`}
    />
  );
}
