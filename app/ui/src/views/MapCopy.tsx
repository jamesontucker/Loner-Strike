// Copying maps from your own game to servers (mapcopy.rs): the picker of servers on a
// map's sheet, the picker of maps on a server's Maps page, and the progress while it runs.
// Computer only.

import { useDeferredValue, useEffect, useMemo, useRef, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { getJson, getJsonAt, postJson, useActions } from "../api";
import { useSetupJob, useSetupJobWatch, waitForSetupJob } from "../queries";
import type { MapInfo } from "../types";
import { BusyButton, Sheet, useToast } from "../ui";
import { JobProgress } from "./JobProgress";
import { tr, serverList, serverText, fmtFixed } from "../i18n";
import { TabLink } from "./goto";
import { fitsMode, MODE_PREFIX, STOCK_NAME } from "../modeMaps";

const COPY_NOTE = () => (tr("mapCopy:copyNote.playersDownloadEachMapThe"));
const KIND = "mapcopy";
export const CATS = (): [string, string][] => ([
  ["all", tr("mapCopy:cats.all")], ["fav", tr("mapCopy:cats.favorites")], ["recent", tr("mapCopy:cats.recentlyPlayed")], ["defuse", tr("mapCopy:cats.bombDefusal")],
  ["hostage", tr("mapCopy:cats.hostageRescue")], ["objective", tr("mapCopy:cats.objectives")], ["surf", tr("mapCopy:cats.surf")], ["jailbreak", tr("mapCopy:cats.jailbreak")], ["zombie", tr("mapCopy:cats.zombie")], ["racing", tr("mapCopy:cats.racing")], ["arena", tr("mapCopy:cats.arenaFun")],
  ["other", tr("mapCopy:cats.other")],
]);

type Reply = { ok?: boolean; error?: string; job?: string };
type Result = { message?: string; copied?: number; stopped?: boolean };
type ServerChoice = { id: string; name: string; game: string; remote: boolean; has: boolean; czOnly: boolean; missing: boolean };
type LocalMap = MapInfo & { files: [string, number][]; czOnly: boolean };

/** About your own game and the servers, whichever page asks: never sent with X-Target. */
async function post(path: string, body: unknown = {}): Promise<Reply> {
  try {
    const r = await fetch(path, { method: "POST", credentials: "same-origin", headers: { "Content-Type": "application/json", "X-Panel": "1" }, body: JSON.stringify(body) });
    return (await r.json()) as Reply;
  } catch {
    return { error: tr("mapCopy:post.couldntReachTheApp") };
  }
}

/** "184 MB", "1.2 GB", "640 KB" */
export function size(bytes: number) {
  if (bytes >= 1e9) return tr("common:units.gb", { n: fmtFixed(bytes / 1e9, 1) });
  if (bytes >= 1e7) return tr("common:units.mb", { n: Math.round(bytes / 1e6) });
  if (bytes >= 1e6) return tr("common:units.mb", { n: fmtFixed(bytes / 1e6, 1) });
  return tr("common:units.kb", { n: Math.max(1, Math.round(bytes / 1e3)) });
}


/** Starts a copy and follows it to the end with a toast. Whether it started. */
function useCopy() {
  const toast = useToast();
  const { run, busy } = useActions();
  const jobQ = useSetupJob();
  const running = jobQ.data?.state === "running" && jobQ.data.kind === KIND;
  const copy = (key: string, maps: string[], servers: string[], label: string, after: () => void) =>
    run(key, async () => {
      const r = await post("/api/mapcopy", { maps, servers });
      if (r.error) return toast(serverText({ ...r }), true);
      const j = await waitForSetupJob();
      const res = await getJsonAt<{ result?: Result | null }>("/api/mapcopy", null).catch(() => null);
      // the run's sentences, each in the current language (`lines`), else its message
      const lines = serverList(res?.result, "lines");
      const msg = lines.length ? lines.join(" ") : serverText(res?.result, "message");
      if (!j) toast(tr("mapCopy:useCopy.lostTrackOfTheCopy"), true);
      else if (j.state === "done") toast(msg || tr("mapCopy:useCopy.copied"));
      else toast(msg || serverText(j) || tr("mapCopy:useCopy.couldntCopyThoseMaps"), true);
      after();
    }, label);
  const stop = () => run("mapcopy:stop", async () => {
    const r = await post("/api/mapcopy/stop");
    if (r.error) toast(serverText({ ...r }), true);
  }, tr("mapCopy:useCopy.stopping"));
  return { copy, stop, running, busy };
}

/** The copy in progress, with Stop. */
function CopyProgress({ stop, stopping }: { stop: () => void; stopping: boolean }) {
  return (
    <div className="stack-tight">
      <JobProgress title={tr("mapCopy:copyProgress.copyingMaps")} onEnd={() => {}} />
      <div className="row">
        <BusyButton className="btn" busy={stopping} label={tr("mapCopy:copyProgress.stop")} busyLabel={tr("mapCopy:useCopy.stopping")} onClick={stop} />
        <span className="muted small-note">{tr("mapCopy:copyProgress.mapsAlreadyCopiedStayOn")}</span>
      </div>
    </div>
  );
}

/** From a map's sheet in your own game: which servers to copy it to. */
export function CopyToServers({ map, onClose }: { map: string; onClose: () => void }) {
  const [list, setList] = useState<ServerChoice[] | null>(null);
  const [error, setError] = useState("");
  const [chosen, setChosen] = useState<Set<string>>(() => new Set());
  const { copy, stop, running, busy } = useCopy();
  const key = `mapcopy:to:${map}`;
  const working = busy(key);
  const load = () =>
    getJsonAt<{ servers?: ServerChoice[]; error?: string }>(`/api/mapcopy/servers?map=${encodeURIComponent(map)}`, null)
      .then((r) => (r.error ? setError(serverText(r)) : setList(r.servers ?? [])))
      .catch(() => setError(tr("mapCopy:post.couldntReachTheApp")));
  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [map]);
  const tick = (id: string, on: boolean) => setChosen((c) => {
    const n = new Set(c);
    if (on) n.add(id);
    else n.delete(id);
    return n;
  });
  const start = () => copy(key, [map], [...chosen], tr("mapCopy:busy.copyingMap", { map }), () => {
    setChosen(new Set());
    void load();
  });
  const cz = list?.some((s) => chosen.has(s.id) && s.czOnly);
  return (
    <Sheet label={tr("mapCopy:copyToServers.copyToAServer", { map })} onClose={onClose}>
      <div className="sheet-body">
        <h2>{tr("mapCopy:copyToServers.copyToAServer", { map })}</h2>
        <p className="muted measure">{tr("mapCopy:copyToServers.theMapGoesWithWhat")}</p>
        {error ? (
          <p className="muted">{error}</p>
        ) : !list ? (
          <p className="muted"><span className="spinner" aria-hidden="true" />{tr("mapCopy:copyToServers.lookingAtYourServers")}</p>
        ) : !list.length ? (
          <p className="muted">{tr("mapCopy:copyToServers.youHaveNoServersThat")}</p>
        ) : (
          <div className="pick-list" role="group" aria-label={tr("mapCopy:copyToServers.servers")}>
            {list.map((s) => (
              <label key={s.id} className="pick-row">
                <input type="checkbox" checked={s.has || chosen.has(s.id)} disabled={s.has || s.missing || working || running} onChange={(e) => tick(s.id, e.target.checked)} />
                <span className="grow">{s.name}</span>
                <span className="muted small-note">
                  {s.has ? tr("mapCopy:copyToServers.hasIt") : s.missing ? tr("mapCopy:copyToServers.notInYourGame") : s.game === "czero" ? tr("mapCopy:copyToServers.conditionZero") : tr("mapCopy:copyToServers.cs16")}
                </span>
              </label>
            ))}
          </div>
        )}
        {cz && <p className="muted small-note">{tr("mapCopy:copyToServers.isAConditionZeroMap", { map })}</p>}
        <p className="muted small-note">{COPY_NOTE()}</p>
        {(working || running) && <CopyProgress stop={stop} stopping={busy("mapcopy:stop")} />}
        <div className="row">
          <BusyButton className="btn primary" busy={working} disabled={!chosen.size || running} label={chosen.size > 1 ? tr("mapCopy:copyToServers.copyToServers", { count: chosen.size }) : tr("mapCopy:copyToServers.copy")} busyLabel={tr("mapCopy:copyFromGame.copying")} onClick={start} />
          <button className="btn" onClick={onClose}>{tr("mapCopy:copyToServers.close")}</button>
        </div>
      </div>
    </Sheet>
  );
}

/** On a server's Maps page: your game's maps it doesn't have yet, to pick and copy. */
export function CopyFromGame({ server, name, onClose, onDone }: { server: string; name: string; onClose: () => void; onDone: () => void }) {
  const [maps, setMaps] = useState<LocalMap[] | null>(null);
  const [error, setError] = useState("");
  const [cat, setCat] = useState("all");
  const [q, setQ] = useState("");
  const search = useDeferredValue(q);
  const [chosen, setChosen] = useState<Set<string>>(() => new Set());
  const { copy, stop, running, busy } = useCopy();
  const key = `mapcopy:from:${server}`;
  const working = busy(key);
  const load = () =>
    getJsonAt<{ maps?: LocalMap[]; error?: string }>(`/api/mapcopy/local?server=${encodeURIComponent(server)}`, null)
      .then((r) => (r.error ? setError(serverText(r)) : setMaps(r.maps ?? [])))
      .catch(() => setError(tr("mapCopy:post.couldntReachTheApp")));
  useEffect(() => {
    void load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [server]);

  const shown = useMemo(() => {
    const query = search.trim().toLowerCase();
    let list = maps ?? [];
    if (cat === "fav") list = list.filter((m) => m.fav);
    else if (cat === "recent") list = list.filter((m) => m.recent >= 0);
    else if (cat !== "all") list = list.filter((m) => m.cat === cat);
    if (query) list = list.filter((m) => `${m.name} ${m.title ?? ""} ${m.by}`.toLowerCase().includes(query));
    return list;
  }, [maps, cat, search]);
  const bytesOf = (m: LocalMap) => m.files.reduce((n, [, b]) => n + b, 0);
  // a texture file two maps share goes once
  const total = useMemo(() => {
    const files = new Map<string, number>();
    for (const m of maps ?? []) if (chosen.has(m.name)) for (const [f, b] of m.files) files.set(f, b);
    let n = 0;
    files.forEach((b) => (n += b));
    return n;
  }, [maps, chosen]);
  const tick = (m: string, on: boolean) => setChosen((c) => {
    const n = new Set(c);
    if (on) n.add(m);
    else n.delete(m);
    return n;
  });
  const allShown = shown.length > 0 && shown.every((m) => chosen.has(m.name));
  const start = () => copy(key, [...chosen], [server], tr("mapCopy:copyFromGame.copyingMapsTo", { name }), () => {
    setChosen(new Set());
    onDone();
    void load();
  });
  const cz = (maps ?? []).some((m) => chosen.has(m.name) && m.czOnly);
  const locked = working || running;

  return (
    <Sheet label={tr("mapCopy:copyFromGame.copyMapsFromYourGame")} className="sheet wide" onClose={onClose}>
      <div className="sheet-body">
        <h2>{tr("mapCopy:copyFromGame.copyMapsFromYourGame")}</h2>
        <p className="muted measure">{tr("mapCopy:copyFromGame.mapsInYourGameThat", { name })}</p>
        {error ? (
          <p className="muted">{error}</p>
        ) : !maps ? (
          <p className="muted"><span className="spinner" aria-hidden="true" />{tr("mapCopy:copyFromGame.lookingAtYourMaps")}</p>
        ) : !maps.length ? (
          <p className="muted">{tr("mapCopy:copyFromGame.hasEveryMapYourGame", { name })}</p>
        ) : (
          <>
            <div className="toolbar">
              <input className="search" type="search" aria-label={tr("mapCopy:copyFromGame.searchYourMaps")} placeholder={tr("mapCopy:copyFromGame.searchMaps")} value={q} onChange={(e) => setQ(e.target.value)} />
              <div className="chips" role="group" aria-label={tr("mapCopy:copyFromGame.mapType")}>
                {CATS().map(([id, label]) => (
                  <button key={id} className="chip" aria-pressed={cat === id} onClick={() => setCat(id)}>{label}</button>
                ))}
              </div>
            </div>
            <div className="row">
              <button className="btn" disabled={locked || !shown.length || allShown} onClick={() => setChosen((c) => new Set([...c, ...shown.map((m) => m.name)]))}>{tr("mapCopy:copyFromGame.selectAll")}</button>
              <button className="btn" disabled={locked || !chosen.size} onClick={() => setChosen(new Set())}>{tr("mapCopy:copyFromGame.clear")}</button>
              <span className="muted">{chosen.size ? tr("mapCopy:copyFromGame.pickedSize", { count: chosen.size, size: size(total) }) : tr("mapCopy:copyFromGame.noMapsPickedYet")}</span>
            </div>
            <div className="pick-list" role="group" aria-label={tr("mapCopy:copyFromGame.yourMaps")}>
              {shown.map((m) => (
                <label key={m.name} className="pick-row">
                  <input type="checkbox" checked={chosen.has(m.name)} disabled={locked} onChange={(e) => tick(m.name, e.target.checked)} />
                  <span className="grow">
                    {m.name}
                    {m.title && m.title !== m.name && <span className="muted small-note"> · {m.title}</span>}
                  </span>
                  <span className="muted small-note">{m.czOnly ? tr("mapCopy:copyFromGame.conditionZero") : ""}{size(bytesOf(m))}</span>
                </label>
              ))}
              {!shown.length && <p className="muted">{tr("mapCopy:copyFromGame.noMapsMatch")}</p>}
            </div>
          </>
        )}
        {cz && <p className="muted small-note">{tr("mapCopy:copyFromGame.conditionZeroMapsUsuallyWork")}</p>}
        <p className="muted small-note">{COPY_NOTE()}</p>
        {locked && <CopyProgress stop={stop} stopping={busy("mapcopy:stop")} />}
        <div className="row">
          <BusyButton className="btn primary" busy={working} disabled={!chosen.size || running} label={chosen.size ? tr("mapCopy:copyFromGame.copyMaps", { count: chosen.size }) : tr("mapCopy:copyFromGame.copy")} busyLabel={tr("mapCopy:copyFromGame.copying")} onClick={start} />
          <button className="btn" onClick={onClose}>{tr("mapCopy:copyFromGame.close")}</button>
        </div>
      </div>
    </Sheet>
  );
}

// ---- a rotation's maps the server doesn't have (Rotation & extras) ---------------------------------

/** One of them: `copy` when your game has it (czOnly: a Condition Zero map), else `mod`, its
 *  GameBanana page where Loner-Strike's catalog knows it. */
export type MissingMap = { name: string; copy: boolean; czOnly?: boolean; mod?: number | null; why?: string };
type Installed = { mod: number; section: string; name?: string; maps?: string[]; copied?: boolean };

/** The copy running for this server, with its label ("Copying 4 maps for Zombie Escape…"), or null.
 *  Only a copy naming this server (mapcopy.rs gives a copy to one server its id): one to several
 *  servers, or started elsewhere, shows where it was started, never on every server's page (STAB UI-04). */
export function useServerCopy(server: string) {
  // (a copy the app starts by itself, after a mode switched in game, shows within a few seconds)
  const job = useSetupJobWatch(4000).data;
  if (job?.state !== "running" || job.kind !== KIND || job.server !== server) return null;
  const step = job.steps.find((s) => s.state === "running") ?? job.steps[0];
  return step?.label || tr("mapCopy:copyProgress.copyingMaps");
}

/** The spinner and label while maps are copied to this server (after a mode is turned on, too). */
export function ServerCopyBusy({ server }: { server: string }) {
  const label = useServerCopy(server);
  if (!label) return null;
  return (
    <p className="muted small-note" role="status" data-testid="rot-copying">
      <span className="spinner" aria-hidden="true" />
      {label}…
    </p>
  );
}

/** Under a server's rotation: the maps it names that the server doesn't have (Copy them for the
 *  ones your game has; the way to get the others), and the ones copied over from your game, each
 *  with Remove. A server on this computer gets them by itself when its mode is turned on (from the
 *  app or in game) or a rotation is saved; one on another machine only when Copy them is clicked. */
export function RotationMaps({ server, maps, installed, onChanged }: { server: string; maps: string[]; installed: Set<string>; onChanged: () => void }) {
  const qc = useQueryClient();
  const toast = useToast();
  const { copy, running } = useCopy();
  const { run, busy } = useActions();
  const copying = useServerCopy(server);
  const lacking = maps.filter((m) => !installed.has(m.toLowerCase()));
  const missingQ = useQuery({
    queryKey: ["rotationMissing", server, lacking.join(",")],
    queryFn: () => getJsonAt<{ missing?: MissingMap[]; error?: string }>(`/api/mapcopy/missing?server=${encodeURIComponent(server)}&maps=${encodeURIComponent(lacking.join(","))}`, null),
    enabled: lacking.length > 0,
  });
  const installedQ = useQuery({ queryKey: ["rotationAdded", server], queryFn: () => getJson<Installed[]>("/api/gb/installed") });
  // a copy that ends (this page's or one a mode switch started): the lists and the maps again
  const was = useRef(copying);
  useEffect(() => {
    if (was.current && !copying) {
      void qc.invalidateQueries({ queryKey: ["rotationMissing", server] });
      void qc.invalidateQueries({ queryKey: ["rotationAdded", server] });
      onChanged();
    }
    was.current = copying;
  }, [copying, qc, server, onChanged]);
  const inList = new Set(maps.map((m) => m.toLowerCase()));
  const added = (Array.isArray(installedQ.data) ? installedQ.data : []).filter((r) => r.copied && r.section === "maps" && (r.maps ?? []).some((m) => inList.has(m.toLowerCase())));
  const missing = lacking.length && !missingQ.data?.error ? missingQ.data?.missing ?? [] : [];
  const can = missing.filter((m) => m.copy);
  const cannot = missing.filter((m) => !m.copy);
  const key = `mapcopy:rotation:${server}`;
  const copyThem = () => copy(key, can.map((m) => m.name), [server], tr("mapCopy:copyFromGame.copying"), () => {
    void qc.invalidateQueries({ queryKey: ["rotationMissing", server] });
    void qc.invalidateQueries({ queryKey: ["rotationAdded", server] });
    onChanged();
  });
  const remove = (r: Installed) => run(`${key}:remove:${r.mod}`, async () => {
    const res = await postJson<{ ok?: boolean; error?: string; maps?: string[] }>("/api/gb/uninstall", { mod: r.mod, section: "maps" }).catch(() => ({ ok: false, error: tr("mapCopy:post.couldntReachTheApp") }) as { ok?: boolean; error?: string; maps?: string[] });
    if (res.error) return toast(serverText(res), true);
    toast(tr("mapCopy:rotation.removed", { maps: (res.maps ?? r.maps ?? []).join(", ") }));
    void qc.invalidateQueries({ queryKey: ["rotationAdded", server] });
    onChanged();
  }, tr("mapCopy:rotation.removing"));
  if (!copying && !missing.length && !added.length) return null;
  const working = busy(key) || !!copying;
  return (
    <div className="stack-tight rot-server-maps" data-testid="rot-server-maps">
      <ServerCopyBusy server={server} />
      {missing.length > 0 && (
        <p className="err-text" data-testid="rot-not-here">{tr("mapCopy:rotation.notOnServer", { count: missing.length })}</p>
      )}
      {can.length > 0 && (
        <div className="row" data-testid="rot-can-copy">
          <span className="muted">{tr("mapCopy:rotation.yourGameHas", { maps: can.map((m) => m.name).join(", ") })}</span>
          <BusyButton className="btn small" busy={working} disabled={running} label={tr("mapCopy:rotation.copyThem")} busyLabel={tr("mapCopy:copyFromGame.copying")} onClick={copyThem} />
        </div>
      )}
      {cannot.length > 0 && (
        <div className="stack-tight" data-testid="rot-get">
          <span className="muted">{tr("mapCopy:rotation.notInYourGame", { count: cannot.length })}</span>
          <ul className="plain-list">
            {cannot.map((m) => (
              <li key={m.name}>
                {m.name}
                {m.mod ? <> · <a href={`https://gamebanana.com/mods/${m.mod}`} target="_blank" rel="noreferrer">{tr("mapCopy:rotation.gameBananaPage")}</a></> : null}
              </li>
            ))}
          </ul>
          <span className="muted small-note"><TabLink tab="maps">{tr("mapCopy:rotation.getMaps")}</TabLink> {tr("mapCopy:rotation.getMapsNote")}</span>
        </div>
      )}
      {added.length > 0 && (
        <div className="stack-tight" data-testid="rot-added">
          <span className="muted">{tr("mapCopy:rotation.added")}</span>
          <ul className="plain-list">
            {added.map((r) => (
              <li key={r.mod} className="row">
                <span className="grow">{(r.maps ?? []).join(", ")}</span>
                <BusyButton className="btn small" busy={busy(`${key}:remove:${r.mod}`)} disabled={working} label={tr("mapCopy:rotation.remove")} busyLabel={tr("mapCopy:rotation.removing")} onClick={() => void remove(r)} />
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}

/** A mode's maps a server doesn't have (UX audit B, P6): the ones its rotation names (its own list
 *  on the server, else the list that came with the mode), else your game's maps named for it (Battle
 *  Royale's br_). `before`: in the mode switch, what switching does about them (a server on this
 *  computer copies the ones its rotation names, from your game, as it switches); after: under the
 *  modes while it plays, with Copy them and the way to get the rest. Nothing when it has them all. */
export function ModeMapsMissing({ server, mode, modeName, serverMaps, before, onGetMaps }: { server: string; mode: string; modeName: string; serverMaps: MapInfo[]; before?: boolean; onGetMaps?: () => void }) {
  const qc = useQueryClient();
  const { copy, running, busy } = useCopy();
  const copying = useServerCopy(server);
  const extrasQ = useQuery({ queryKey: ["modeMapsOwn", server], queryFn: () => getJsonAt<{ rotation?: { modes?: Record<string, string[]> } }>("/api/extras", server), staleTime: 30000 });
  const listQ = useQuery({ queryKey: ["modeMaps", server, mode], queryFn: () => getJsonAt<string[]>(`/api/modes/${encodeURIComponent(mode)}/maps`, server).then((l) => (Array.isArray(l) ? l : [])), staleTime: 60000 });
  const own = extrasQ.data?.rotation?.modes?.[mode];
  const listed = own?.length ? own : listQ.data ?? [];
  // (no list: your game's maps named for the mode, as the switch's map picker suggests them)
  const gameQ = useQuery({ queryKey: ["modeMapsGame", mode], queryFn: () => getJsonAt<MapInfo[]>("/api/maps", null), enabled: listQ.isSuccess && !listed.length && !!MODE_PREFIX[mode], staleTime: 60000 });
  const has = new Set(serverMaps.map((m) => m.name.toLowerCase()));
  const wanted = listed.length ? listed : (Array.isArray(gameQ.data) ? gameQ.data : []).filter((m) => !m.hidden && !m.broken && !STOCK_NAME.test(m.name) && fitsMode(mode, m, false)).map((m) => m.name);
  const lacking = [...new Set(wanted.filter((m) => !has.has(m.toLowerCase())))];
  const missingQ = useQuery({
    queryKey: ["modeMapsMissing", server, mode, lacking.join(",")],
    queryFn: () => getJsonAt<{ missing?: MissingMap[]; error?: string; local?: boolean }>(`/api/mapcopy/missing?server=${encodeURIComponent(server)}&maps=${encodeURIComponent(lacking.join(","))}`, null),
    enabled: lacking.length > 0,
  });
  const missing = lacking.length && !missingQ.data?.error ? missingQ.data?.missing ?? [] : [];
  if (!missing.length && !(copying && !before)) return null;
  const can = missing.filter((m) => m.copy);
  const cannot = missing.filter((m) => !m.copy);
  // a server here copies its rotation's missing maps from your game as it switches (mapcopy.rs)
  const copiesItself = !!missingQ.data?.local && listed.length > 0;
  const key = `mapcopy:mode:${server}:${mode}`;
  const copyThem = () => copy(key, can.map((m) => m.name), [server], tr("mapCopy:copyFromGame.copying"), () => {
    void qc.invalidateQueries({ queryKey: ["modeMapsMissing", server] });
    void qc.invalidateQueries({ queryKey: ["rotationMissing", server] });
  });
  return (
    <div className={`stack-tight mode-maps-missing${before ? " before" : ""}`} data-testid={before ? "mode-maps-before" : "mode-maps-after"}>
      {!before && <ServerCopyBusy server={server} />}
      {missing.length > 0 && <p className={before ? "" : "err-text"}>{tr(before ? "mapCopy:modeMaps.notOnServerBefore" : "mapCopy:modeMaps.notOnServer", { count: missing.length, mode: modeName })}</p>}
      {can.length > 0 && (
        <div className="row">
          <span className="muted">{tr("mapCopy:rotation.yourGameHas", { maps: can.map((m) => m.name).join(", ") })} {before ? tr(copiesItself ? "mapCopy:modeMaps.copiedWhenSwitching" : "mapCopy:modeMaps.copyAfter") : ""}</span>
          {!before && <BusyButton className="btn small" busy={busy(key) || !!copying} disabled={running} label={tr("mapCopy:rotation.copyThem")} busyLabel={tr("mapCopy:copyFromGame.copying")} onClick={copyThem} />}
        </div>
      )}
      {cannot.length > 0 && (
        <p className="muted">
          {tr("mapCopy:rotation.notInYourGame", { count: cannot.length })} {cannot.map((m) => m.name).join(", ")}.{" "}
          {onGetMaps ? <button type="button" className="link inline" onClick={onGetMaps}>{tr("mapCopy:rotation.getMaps")}</button> : <TabLink tab="maps">{tr("mapCopy:rotation.getMaps")}</TabLink>} {tr("mapCopy:rotation.getMapsNote")}
        </p>
      )}
      {!before && <span className="small-note"><TabLink tab="extras">{tr("mapCopy:modeMaps.rotation")}</TabLink></span>}
    </div>
  );
}
