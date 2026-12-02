// Installed: everything that came from Community, where it went (maps in your game, prefabs in
// the editor, modes in your mode list), with Update when a newer version is listed, Remove (the
// way it went in, each file kept by the safety net first), and Remix for Game Mode Studio modes.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { useNav } from "../../../store";
import { BusyButton, LoadError, Segmented, useToast } from "../../../ui";
import { errorText, useBusy } from "../common/api";
import { Empty, Loading } from "../common";
import { useOrigins } from "./chip";
import { KIND_LABEL, ago, goBack, library, remix, uninstall, update, updateAll, updateNotes, type Details, type Installed, type Model } from "./communityApi";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");

const keyOf = (model: Model, id: number) => `${model === "Spray" ? "spray" : "mod"}-${id}`;

function where(it: Installed): string {
  switch (it.kind) {
    case "map":
      return it.maps.length ? tx("inYourMaps", { join: it.maps.join(", ") }) : tx("inYourMaps2");
    case "mode":
      return it.mode ? tx("inYourModesAs", { mode: it.mode }) : tx("inYourModes2");
    case "prefab":
      return `In the map editor's prefab library${it.prefabs.length > 1 ? ` (${it.prefabs.length} prefabs)` : ""}`;
    case "spray":
      return tx("yourSprayInTheGame");
    case "texture":
      return tx("textureFilesInYourGame");
    default:
      return "";
  }
}

/** Update / Remove / Remix for one installed creation (its list row and its page). */
export function InstalledActions({ d, it: given, onChanged }: { d?: Details; it?: Installed; onChanged?: () => void }) {
  const toast = useToast();
  const qc = useQueryClient();
  const lib = useQuery({ queryKey: ["tools", "community", "library"], queryFn: ({ signal }) => library(signal), staleTime: 30_000, retry: false, enabled: !given });
  const it = given ?? (d ? lib.data?.items.find((x) => x.key === keyOf(d.model, d.id)) : undefined);
  const [sure, setSure] = useState(false);
  const { working, run } = useBusy();
  if (!it) return null;
  const refresh = () => {
    qc.invalidateQueries({ queryKey: ["tools", "community"] });
    onChanged?.();
  };
  const remove = () =>
    run("Removing…", async () => {
      const r = await uninstall(it.key);
      setSure(false);
      if (r.error) return toast(r.error, true);
      // a map that comes with Loner-Strike: only Community's record went, the map stays
      toast(r.kept?.length ? tx("comesWithLonerStrikeSo", { join: r.kept.join(", ") }) : tx("removed", { name: it.name }));
      refresh();
    });
  const [notes, setNotes] = useState(false);
  const upd = () =>
    run("Updating…", async () => {
      const r = await update(it.key);
      setNotes(false);
      if (r.error) return toast(r.error, true);
      toast(r.state === "waiting" ? r.message ?? tx("isInUseTheNew", { name: it.name }) : r.job ? tx("downloadingTheNewVersionOf", { name: it.name }) : tx("isUpdated", { name: it.name }));
      setTimeout(refresh, r.job ? 4000 : 0);
    });
  const back = () =>
    run("Going back…", async () => {
      const r = await goBack(it.key);
      if (r.error) return toast(r.error, true);
      toast(tx("theEarlierVersionIsBack", { name: it.name }));
      setTimeout(refresh, r.job ? 4000 : 0);
    });
  const rmx = () =>
    run("Making your copy…", async () => {
      const r = await remix(it.key);
      if (r.error) return toast(r.error, true);
      toast(tx("isInYourGameMode", { name: r.name, v2: it.author || tx("itsMaker") }));
      useNav.getState().go("tools", `studio:${r.id}`);
    });
  return (
    <div className="cm-installed">
      <div className="row cm-actions">
        {it.update && !notes && <button className="btn primary" disabled={working !== null} onClick={() => setNotes(true)}>{tx("update")}</button>}
        {it.pending > 0 && <span className="small-note cm-warn">{tx("newVersionWaitingItGoes")}</span>}
        {it.canGoBack && (
          <BusyButton className="btn" busy={working === "Going back…"} busyLabel={tx("goingBack")} label={tx("goBackToThePrevious")} disabled={working !== null} onClick={back} />
        )}
        {it.kind === "mode" && (
          <BusyButton className="btn" busy={working === "Making your copy…"} busyLabel={tx("makingYourCopy")} label={tx("remixInGameModeStudio")} disabled={working !== null} onClick={rmx} />
        )}
        {!sure ? (
          <button className="btn" disabled={working !== null} onClick={() => setSure(true)}>{tx("remove")}</button>
        ) : (
          <span className="cm-confirm-inline" role="alertdialog" aria-label={tx("removeIt")}>
            <span>{it.builtin ? <><Trans t={tx} k="removeFromCommunityItComes" vars={{ name: it.name }} /></> : <><Trans t={tx} k="removeServersCarryingItDrop" vars={{ name: it.name, v2: it.kind === "map" ? tx("andItsFiles") : "" }} /></>}</span>
            <BusyButton className="btn danger" busy={working === "Removing…"} busyLabel={tx("removing")} label={tx("remove")} onClick={remove} />
            <button className="btn" onClick={() => setSure(false)}>{tx("keepIt")}</button>
          </span>
        )}
      </div>
      {it.update && notes && (
        <div className="cm-confirm" role="dialog" aria-label={tx("update2", { name: it.name })}>
          <UpdateNotes model={it.model} id={it.gb} />
          <p className="muted small-note">
            The version you have is kept until the new one works, and you can go back to it in one click. If it's in use now (the map loaded, the mode running) it goes in at the next map change; servers carrying it get it when nobody's playing it there. Things you copied into your own work (placed prefabs, remixes) don't change.
          </p>
          <div className="row">
            <BusyButton className="btn primary" busy={working === "Updating…"} busyLabel={tx("updating")} label={tx("update3")} onClick={upd} />
            <button className="btn" onClick={() => setNotes(false)}>{tx("notNow")}</button>
          </div>
        </div>
      )}
      {it.gone && !it.pulled && <p className="muted small-note">{it.gone}</p>}
      {it.pulled && <p className="cm-warn small-note">{tx("theLonerStrikeTeamPulled")}</p>}
    </div>
  );
}

/** The creator's update notes from GameBanana (what changed), newest first. */
function UpdateNotes({ model, id }: { model: Model; id: number }) {
  const q = useQuery({ queryKey: ["tools", "community", "notes", model, id], queryFn: ({ signal }) => updateNotes(model, id, signal), retry: false, staleTime: 300_000 });
  if (q.isPending) return <Loading text={tx("readingWhatChanged")} />;
  if (q.isError || !q.data.notes.length) return <p className="muted small-note">{tx("theCreatorDidnTWrite")}</p>;
  return (
    <div className="cm-notes">
      {q.data.notes.slice(0, 3).map((n, i) => (
        <div key={i}>
          <strong>{n.title || tx("update3")}</strong>{n.version ? ` · ${n.version}` : ""}<span className="muted small-note"> · {ago(n.date)}</span>
          {n.changes.length > 0 && (
            <ul className="cm-facts">
              {n.changes.map((c, j) => <li key={j}>{c.cat ? <span className="muted">{c.cat}: </span> : null}{c.text}</li>)}
            </ul>
          )}
          {n.text && <p className="small-note cm-text">{n.text}</p>}
        </div>
      ))}
    </div>
  );
}

export default function InstalledList({ onOpen, onBrowse }: { onOpen: (model: Model, id: number) => void; onBrowse: () => void }) {
  const q = useQuery({ queryKey: ["tools", "community", "library"], queryFn: ({ signal }) => library(signal), retry: false });
  const [kind, setKind] = useState("all");
  // (origin: the Studio modes you made from these)
  const origins = useOrigins();
  const remixedFrom = (it: Installed) =>
    Object.entries(origins?.modes ?? {}).filter(([, o]) => o.kind === "remix" && o.url === it.url).map(([id]) => id).join(", ");
  // updates first, then the newest installs
  const items = useMemo(
    () => (q.data?.items ?? []).filter((i) => kind === "all" || i.kind === kind).sort((a, b) => Number(!!b.update) - Number(!!a.update) || b.installed - a.installed),
    [q.data, kind],
  );
  const toast = useToast();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const all = () =>
    run("Updating everything…", async () => {
      const r = await updateAll();
      if (r.error) return toast(r.error, true);
      const bad = r.updates.filter((u) => u.error);
      const waiting = r.updates.filter((u) => u.result?.state === "waiting").length;
      toast(bad.length ? tx("couldnTBeUpdated", { count: bad.length, name: bad[0].name, error: bad[0].error }) : `${r.updates.length - waiting} updating${waiting ? `, ${waiting} waiting for the next map change` : ""}.`, bad.length > 0);
      setTimeout(() => qc.invalidateQueries({ queryKey: ["tools", "community"] }), 4000);
    });
  if (q.isPending) return <Loading text={tx("loadingWhatYouInstalled")} />;
  if (q.isError) return <LoadError text={errorText(q.error, tx("couldnTLoadWhatYou"))} onRetry={() => q.refetch()} />;
  if (!q.data.items.length)
    return (
      <Empty title={tx("nothingInstalledFromCommunityYet")} text={tx("tryAMapModeOr")}>
        <button className="btn primary" onClick={onBrowse}>{tx("browseCreations")}</button>
      </Empty>
    );
  const updates = q.data.items.filter((i) => i.update).length;
  return (
    <div className="stack-tight">
      <div className="toolbar cm-toolbar">
        <Segmented label={tx("kind")} values="all map mode prefab spray texture" labels="All Maps Modes Prefabs Sprays Textures" current={kind} onPick={setKind} />
        <span className="muted small-note" aria-live="polite">
          {q.data.items.length} installed{updates ? ` · ${updates} update${updates === 1 ? "" : "s"} available` : ""}
          {q.data.waiting ? ` · ${q.data.waiting} waiting for the next map change` : ""}
        </span>
        {updates > 1 && <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("updating")} label={tx("updateAll")} onClick={all} />}
      </div>
      {items.length === 0 ? (
        <Empty plain title={tx("noneOfThese")} text={tx("pickAllToSeeEverything")} />
      ) : (
        <ul className="cm-lib" aria-label={tx("installedFromCommunity")}>
          {items.map((it) => (
            <li key={it.key} className="panel cm-lib-row">
              <div className="cm-lib-main">
                <button className="cm-lib-name" onClick={() => onOpen(it.model, it.gb)} title={tx("openItsPage")}>{it.name}</button>
                <span className="muted small-note">
                  <Trans t={tx} k="installed2" vars={{ v1: KIND_LABEL[it.kind], v2: it.author ? tx("by", { author: it.author }) : "", ago: ago(it.installed) }} />
                </span>
                <span className="small-note">{where(it)}</span>
                {it.update && <span className="tag cm-badge cm-badge-update">{tx("updateAvailable")}</span>}
                {remixedFrom(it) && <span className="tag cm-chip"><Trans t={tx} k="youRemixedThis" vars={{ remixedFrom: remixedFrom(it) }} /></span>}
              </div>
              <InstalledActions it={it} />
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
