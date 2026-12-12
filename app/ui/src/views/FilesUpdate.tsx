import { useState } from "react";
import { ON_THIS_COMPUTER, postJson, targetKey, useActions } from "../api";
import type { AppInfo } from "../types";
import { gameTitle } from "../games";
import { BusyButton, Sheet, useToast } from "../ui";
import type { Scan } from "./Setup";
import { JobProgress } from "./JobProgress";
import { serverText, tr } from "../i18n";

/** One game (or server) with parts waiting: Loner-Strike's own (outdated) and mods the
 *  player had before Loner-Strike, without its bot fixes (theirs). */
type Behind = { id: string; hl: string; dedicated: boolean; outdated: string[]; theirs: string[] };

/** "6 parts", "2 mods without the bot fixes", "6 parts, 2 mods" */
const count = (g: Behind) =>
  g.outdated.length && g.theirs.length
    ? `${tr("misc:files.parts", { count: g.outdated.length })}, ${tr("misc:files.mods", { count: g.theirs.length })}`
    : g.outdated.length
      ? tr("misc:files.parts", { count: g.outdated.length })
      : tr("misc:files.modsNoFix", { count: g.theirs.length });
/** "a, b and c" */
const and = (xs: string[]) => (xs.length < 2 ? xs.join("") : tr("misc:files.and", { list: xs.slice(0, -1).join(", "), last: xs[xs.length - 1] }));
/** what's waiting, so a dismissed bar comes back when something new is */
const signature = (gs: Behind[]) => gs.map((g) => `${g.id}:${[...g.outdated, ...g.theirs].sort().join(",")}`).join("|");
const DISMISS = () => `ls.files-bar.dismissed:${targetKey()}`;
function dismissedSig() {
  try { return localStorage.getItem(DISMISS()); } catch { return null; }
}

/** After an app update: the parts of Loner-Strike whose files changed, in the picked game and
 *  (Parity A) the other game set up in the same Half-Life folder, or in one server. One bar for
 *  all of them; Update all does each game in turn. Settings, admins and maps stay. */
export function FilesUpdate({ app, scan, gameOpen, reloadApp, server, serverPage, withOthers }: { app: AppInfo | null; scan: Scan | null; gameOpen: boolean; reloadApp: () => void; server?: string; /** the server's page is open: its own notice has the Loner-Strike parts (apply-updates), this only its own mods */ serverPage?: boolean; withOthers?: boolean }) {
  const toast = useToast();
  // the update in progress: the game now, and the ones after it
  const [current, setCurrent] = useState<{ g: Behind; ids: string[]; i: number; n: number; names: string[] } | null>(null);
  const [queue, setQueue] = useState<{ g: Behind; ids: string[] }[]>([]);
  const [dismissed, setDismissed] = useState(dismissedSig);
  const [open, setOpen] = useState(false);
  const { run, busy } = useActions();
  // one update at a time, whichever button started it
  const key = `files:${targetKey()}:update`;
  const updating = busy(key) || !!current;

  const a = app?.game;
  const games: Behind[] = [];
  if (a) {
    const g = { id: a.id, hl: a.hl, dedicated: !!a.dedicated, outdated: serverPage ? [] : a.outdated ?? [], theirs: a.unmanaged ?? [] };
    if (g.outdated.length || g.theirs.length) games.push(g);
    if (withOthers && !a.dedicated)
      for (const o of a.others ?? []) if (o.outdated.length) games.push({ id: o.id, hl: o.hl, dedicated: false, outdated: o.outdated, theirs: [] });
  }
  const sig = signature(games);
  if (!current && (!games.length || dismissed === sig)) return null;

  const name = (id: string) => (id === "core" ? tr("misc:files.core") : id === "foundation" ? tr("misc:files.foundation") : scan?.catalog.find((c) => c.id === id)?.name ?? id);
  const title = (g: Behind) => (server ? server : gameTitle(g.id));
  const blocked = gameOpen && games.some((g) => !g.dedicated);
  const all = (g: Behind) => [...g.outdated, ...g.theirs];

  // start one game's update; true when the app took it
  const start = async (g: Behind, ids: string[], i: number, n: number, names: string[]) => {
    const components = ids.filter((c) => c !== "core" && c !== "foundation");
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/setup/install", { hl: g.hl, games: [g.id], components, repair: true }).catch(() => ({ error: tr("misc:files.unreachable") }));
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    setCurrent({ g, ids, i, n, names });
    return true;
  };
  // each game in turn: the next starts when the one before finishes
  const update = (list: { g: Behind; ids: string[] }[]) =>
    run(key, async () => {
      if (await start(list[0].g, list[0].ids, 1, list.length, list.map((x) => title(x.g)))) setQueue(list.slice(1));
    }, tr("misc:files.updating", { name: title(list[0].g) }));
  const ended = async (ok: boolean) => {
    const done = current!;
    if (ok && queue.length) {
      const [next, ...rest] = queue;
      setQueue(rest);
      if (await start(next.g, next.ids, done.i + 1, done.n, done.names)) return reloadApp();
    }
    setCurrent(null);
    setQueue([]);
    toast(ok ? tr("misc:files.updated", { names: and(done.names) }) : tr("misc:files.stopped"), !ok);
    reloadApp();
  };

  if (current)
    return (
      <div className="panel files-update">
        <JobProgress
          key={`${current.g.id}-${current.i}`}
          title={`${tr("misc:files.updating", { name: title(current.g) })}${current.n > 1 ? ` ${tr("misc:files.ofN", { i: current.i, n: current.n })}` : ""}`}
          // a failed update stays on screen with its reason until closed
          onEnd={(ok) => void ended(ok)}
          onClose={() => { setCurrent(null); setQueue([]); }}
        />
      </div>
    );

  const whose = and(games.map((g) => `${title(g)} (${count(g)})`));
  // (QA4-CORE: a disabled button says why when pointed at)
  const closeFirst = tr("misc:files.closeFirst", { names: and([...new Set(games.map((g) => gameTitle(g.id)))]) });
  const scope = ` ${server ? tr("misc:files.scopeServer") : tr("misc:files.scope")}`;
  const dismiss = () => {
    try { localStorage.setItem(DISMISS(), sig); } catch { /* hidden for this session only */ }
    setDismissed(sig);
  };
  return (
    <>
      <div className="files-bar" role="status">
        <span>
          {tr("misc:files.waiting", { whose })}
          {blocked ? ` ${tr("misc:files.closeToUpdate", { names: and([...new Set(games.map((g) => gameTitle(g.id)))]) })}` : ""}
          <span className="muted">{scope}</span>
        </span>
        <span className="files-bar-actions">
          {/* the files are on the computer: a phone only says so */}
          {ON_THIS_COMPUTER ? (
            <>
              <button className="btn small" onClick={() => setOpen(true)}>{tr("misc:files.details")}</button>
              <BusyButton className="btn small primary" busy={updating} disabled={blocked} title={blocked ? closeFirst : undefined} label={tr("misc:files.updateAll")} busyLabel={tr("misc:files.updatingShort")} onClick={() => update(games.map((g) => ({ g, ids: all(g) })))} />
            </>
          ) : (
            <span className="muted">{tr("misc:files.onComputer")}</span>
          )}
          <button className="files-bar-close" aria-label={tr("misc:files.hide")} onClick={dismiss}>×</button>
        </span>
      </div>
      {open && (
        <Sheet label={tr("misc:files.title")} onClose={() => setOpen(false)} className="sheet files-sheet">
          <div className="sheet-body">
            <h2>{tr("misc:files.title")}</h2>
            <p className="muted small-note">
              {server
                ? tr("misc:files.madeHere")
                : tr("misc:files.newer")}
            </p>
            {games.map((g) => (
              <section key={g.id} className="files-update-game">
                <div className="files-update-row">
                  <h3>{title(g)}</h3>
                  <button className="btn small" disabled={blocked || updating} title={blocked ? closeFirst : undefined} onClick={() => { setOpen(false); update([{ g, ids: all(g) }]); }}>{tr("misc:files.update")}</button>
                </div>
                <ul className="files-update-list">
                  {g.outdated.map((id) => <li key={id}>{name(id)}</li>)}
                  {/* yours is backed up and comes back if you remove the fixed one */}
                  {g.theirs.map((id) => <li key={id}>{name(id)} <span className="muted">{tr("misc:files.yourCopy")}</span></li>)}
                </ul>
              </section>
            ))}
            {blocked && <p className="muted small-note">{tr("misc:files.closeGame")}</p>}
            <div className="row">
              <BusyButton className="btn primary" busy={updating} disabled={blocked} title={blocked ? closeFirst : undefined} label={tr("misc:files.updateAll")} busyLabel={tr("misc:files.updatingShort")} onClick={() => { setOpen(false); update(games.map((g) => ({ g, ids: all(g) }))); }} />
              <button className="btn" onClick={() => setOpen(false)}>{tr("misc:files.close")}</button>
            </div>
          </div>
        </Sheet>
      )}
    </>
  );
}
