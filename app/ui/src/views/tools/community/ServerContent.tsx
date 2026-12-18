// A server's "Community content" tab: which maps and Game Mode Studio modes installed from
// Community this server carries. Maps go over with the app's map copy (Linux servers: copied,
// then uploaded; FastDL serves them to players from there); modes are built on this computer
// first, then their plugin and mode files go to the server. Unticking takes them off again.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { useNav } from "../../../store";
import { BusyButton, LoadError, useToast } from "../../../ui";
import { JobProgress } from "../../JobProgress";
import { errorText, useBusy } from "../common/api";
import { Empty, Loading } from "../common";
import { serverContent, setServerContent, type ServerItem } from "./communityApi";
import "./community.css";
import { serverText, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");

export default function ServerContent({ server }: { server: { id: string; name: string } }) {
  const toast = useToast();
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["tools", "community", "server", server.id], queryFn: ({ signal }) => serverContent(server.id, signal), retry: false });
  const [maps, setMaps] = useState<Set<string>>(new Set());
  const [modes, setModes] = useState<Set<string>>(new Set());
  const [copying, setCopying] = useState(false);
  const [problems, setProblems] = useState<string[]>([]);
  // (a server whose menu couldn't read the mode list again on the spot)
  const [modesNote, setModesNote] = useState<string | null>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (!q.data) return;
    setMaps(new Set(q.data.items.filter((i) => i.kind === "map" && i.on).map((i) => i.key)));
    setModes(new Set(q.data.items.filter((i) => i.kind === "mode" && i.on).map((i) => i.key)));
  }, [q.data]);
  const items = q.data?.items ?? [];
  const changed = useMemo(
    () => items.some((i) => (i.kind === "map" ? maps.has(i.key) : modes.has(i.key)) !== i.on),
    [items, maps, modes],
  );
  if (q.isPending) return <Loading text={tx("loadingCommunityContent")} />;
  if (q.isError) return <LoadError text={errorText(q.error, tx("couldntLoadServersCommunity"))} onRetry={() => q.refetch()} />;
  if (!items.length)
    return (
      <Empty title={tx("nothingCommunityCarryYet")} text={tx("mapsGameModeStudio")}>
        <button className="btn primary" onClick={() => useNav.getState().go("tools", "community")}>{tx("browseCommunity")}</button>
      </Empty>
    );
  const toggle = (set: Set<string>, put: (s: Set<string>) => void, key: string) => {
    const n = new Set(set);
    if (n.has(key)) n.delete(key);
    else n.add(key);
    put(n);
  };
  const save = () =>
    run(tx("applying"), async () => {
      const r = await setServerContent(server.id, { maps: [...maps], modes: [...modes] });
      if (r.error) return toast(serverText(r), true);
      setProblems(r.problems ?? []);
      setModesNote(r.modes === "next_map" ? (r.modesNote ?? tx("availableAfterNextMap")) : null);
      if (r.uploaded === false) toast(tx("savedButCouldntReached", { name: server.name }), true);
      if (r.job) setCopying(true);
      else toast(tx("done"));
      qc.invalidateQueries({ queryKey: ["tools", "community", "server", server.id] });
    });
  const row = (i: ServerItem) => {
    const on = i.kind === "map" ? maps.has(i.key) : modes.has(i.key);
    return (
      <li key={i.key} className="cm-srv-row">
        <label className="check-row">
          <input type="checkbox" checked={on} disabled={working !== null || copying} onChange={() => (i.kind === "map" ? toggle(maps, setMaps, i.key) : toggle(modes, setModes, i.key))} />
          <span>
            <strong>{i.name}</strong>
            <span className="muted small-note">
              {" "}
              {i.kind === "map" ? (i.maps.length ? i.maps.join(", ") : tx("map")) : <span title={tx("modeId", { mode: i.mode })}>{tx("gameModeKind")}</span>}
              {i.author ? tx("byAlt", { author: i.author }) : ""}
            </span>
          </span>
        </label>
        <span className={`small-note ${i.there ? "cm-ok" : "muted"}`}>{i.there ? tx("server") : on ? tx("notYet") : ""}</span>
      </li>
    );
  };
  const mapRows = items.filter((i) => i.kind === "map");
  const modeRows = items.filter((i) => i.kind === "mode");
  return (
    <div className="stack-tight">
      <div className="section-head">
        <div className="section-title"><h2>{tx("communityContent")}</h2></div>
        <p>
          <Trans t={tx} k="mapsGameModeStudioAlt" vars={{ name: server.name, uploaded: q.data.server.remote ? tx("uploaded") : "" }} />
        </p>
      </div>
      {copying && (
        <JobProgress
          title={tx("copyingMaps", { name: server.name })}
          onEnd={() => {
            setCopying(false);
            qc.invalidateQueries({ queryKey: ["tools", "community", "server", server.id] });
          }}
        />
      )}
      {mapRows.length > 0 && (
        <section className="panel">
          <h3>{tx("maps")}</h3>
          <ul className="cm-srv">{mapRows.map(row)}</ul>
        </section>
      )}
      {modeRows.length > 0 && (
        <section className="panel">
          <h3>{tx("gameModes")}</h3>
          <ul className="cm-srv">{modeRows.map(row)}</ul>
          {modesNote && <p className="muted small-note"><Trans t={tx} k="listsModeChangesOnceIts" vars={{ modesNote, name: server.name }} /></p>}
        </section>
      )}
      {problems.length > 0 && (
        <div className="panel" role="alert">
          {problems.map((p) => <p key={p} className="cm-line warn">{p}</p>)}
        </div>
      )}
      <div className="row">
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("applying")} label={tx("apply")} disabled={!changed || copying} onClick={save} />
        {changed && <button className="btn" onClick={() => q.data && (setMaps(new Set(items.filter((i) => i.kind === "map" && i.on).map((i) => i.key))), setModes(new Set(items.filter((i) => i.kind === "mode" && i.on).map((i) => i.key))))}>{tx("undoChanges")}</button>}
      </div>
    </div>
  );
}
