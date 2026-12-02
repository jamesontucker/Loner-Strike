// The map doctor: pick a map (a downloaded one, usually) and see what it's missing or has
// broken, as a checklist: the map file, texture files, sky/models/sprites/sounds, the download
// list players get (.res), the bots' nav, place names and knowledge, the overview. Fixes that
// are safe are one click ("Fix all safe" does every one); for the rest it says where to get
// the files, or opens the tool that fixes it.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState, type ReactNode } from "react";
import { useSetupJob, waitForSetupJob } from "../../../queries";
import { useNav } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { useReportAddress } from "../common/address";
import { Banner, BusyButton, Info, LoadError, Segmented, useToast } from "../../../ui";
import { JobProgress } from "../../JobProgress";
import type { ToolProps } from "../registry";
import { overviewInfo } from "../overview/overviewApi";
import { checkMap, copyFiles, learnMap, learnResult, writeRes, type FileRow, type Report } from "./doctorApi";
import { Empty, Loading } from "../common";
import { MapBrowser, rememberMap, type MapBadge } from "../common/MapBrowser";
import { ActionBar } from "../common/ActionBar";
import "./doctor.css";
import { tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "doctor");

export default function Doctor({ maps }: ToolProps) {
  const arg = useToolArg();
  const [map, setMap] = useState<string | null>(arg);
  useReportAddress("doctor", map ? `doctor:${map}` : null);
  useEffect(() => {
    if (arg) setMap(arg);
  }, [arg]);
  useEffect(() => {
    if (map) rememberMap("doctor", map);
  }, [map]);
  if (!map)
    return (
      <MapBrowser
        tool="doctor"
        maps={maps}
        onPick={setMap}
        title={tx("pickAMapToCheck")}
        note={<>{tx("findsWhatAMapIs")} <Info text="The doctor looks for the texture files, models, sounds and sky a map needs, the list of files players download with it, the bots' nav and the overview, and fixes what it safely can. The badges here are a quick look; the full check runs when you open a map." /></>}
        action="Check"
        problem={() => null}
        badges={(m, f) => {
          const b: MapBadge[] = [];
          if (f?.missingWads?.length) b.push({ text: tx("textureFileMissing", { count: f.missingWads.length, v2: f.missingWads.length === 1 ? "" : "s" }), tone: "bad" });
          if (f?.nav?.matchesMap === false) b.push({ text: tx("navForAnotherVersion"), tone: "warn" });
          if (!(f ? f.nav : m.nav)) b.push({ text: tx("noBotNav"), tone: "warn" });
          return b.length ? b : f ? [{ text: tx("looksOk"), tone: "ok" }] : [];
        }}
      />
    );
  return <Checkup map={map} onBack={() => setMap(null)} />;
}

type Tone = "ok" | "warn" | "bad";
type Group = "files" | "textures" | "res" | "nav" | "overview";
type Check = { id: string; group: Group; tone: Tone; title: string; detail?: ReactNode; action?: ReactNode; more?: ReactNode; moreOpen?: boolean };

const GROUPS = (): [Group, string][] => ([
  ["files", tx("mapAndFiles")],
  ["textures", tx("texturesAndWads")],
  ["res", "Download list (.res)"],
  ["nav", tx("botsNavPlacesKnowledge")],
  ["overview", tx("overviewRadar")],
]);
const WORD = (): Record<Tone, string> => ({ ok: "Passed", warn: tx("worthALook"), bad: "Problem" });
const plural = (n: number, one: string, many = `${one}s`) => `${n} ${n === 1 ? one : many}`;

function FileList({ rows }: { rows: FileRow[] }) {
  return (
    <ul className="doc-files">
      {rows.map((f) => (
        <li key={f.path} className={f.status}>
          <code>{f.path}</code>
          <span className="muted small-note">
            {f.status === "ok" ? `in ${f.folder}${f.stock ? " (every player has it)" : ""}` : f.status === "elsewhere" ? `only in ${f.folder}` : "not on this computer"}
            {f.error ? ` · can't be read: ${f.error}` : ""}
          </span>
        </li>
      ))}
    </ul>
  );
}

function Row({ c }: { c: Check }) {
  return (
    <li className={`doc-line ${c.tone}`}>
      <span className="doc-mark" role="img" aria-label={WORD()[c.tone]} title={WORD()[c.tone]}>{c.tone === "ok" ? "✓" : c.tone === "warn" ? "!" : "✕"}</span>
      <div className="doc-text">
        <strong>{c.title}</strong>
        {c.detail && <span className="doc-detail">{c.detail}</span>}
        {c.more && (
          <details className="doc-more" open={c.moreOpen}>
            <summary>{tx("details")}</summary>
            {c.more}
          </details>
        )}
      </div>
      {c.action && <div className="doc-action">{c.action}</div>}
    </li>
  );
}

function Checkup({ map, onBack }: { map: string; onBack: () => void }) {
  const toast = useToast();
  const qc = useQueryClient();
  const go = (address: string) => useNav.getState().go("tools", address);
  const q = useQuery({ queryKey: ["tools", "doctor", map], queryFn: () => checkMap(map), retry: false });
  const ov = useQuery({ queryKey: ["tools", "overview", map], queryFn: ({ signal }) => overviewInfo(map, signal), retry: false, enabled: q.isSuccess && !!q.data?.bsp.ok });
  const [busy, setBusy] = useState<string | null>(null);
  const [filter, setFilter] = useState<"all" | "todo">("todo");
  const job = useSetupJob();
  const learning = job.data?.state === "running" && job.data.kind === "navlearn";

  const reload = () => {
    void qc.invalidateQueries({ queryKey: ["tools", "doctor", map] });
    void qc.invalidateQueries({ queryKey: ["tools", "overview", map] });
  };

  const act = async (key: string, fn: () => Promise<{ ok?: boolean; error?: string; message?: string }>, fail: string, quiet = false) => {
    setBusy(key);
    const r = await fn();
    setBusy(null);
    if (r.error || !r.ok) toast(r.error || fail, true);
    else if (!quiet) toast(r.message || tx("done"));
    reload();
    return !r.error && !!r.ok;
  };

  const teach = async (relearn: boolean) => {
    setBusy("learn");
    const r = await learnMap(map, relearn);
    if (r.error) {
      setBusy(null);
      return toast(r.error, true);
    }
    const j = await waitForSetupJob();
    const res = await learnResult();
    setBusy(null);
    const msg = res?.result?.message;
    if (!j) toast(tx("lostTrackOfTheBots"), true);
    else if (j.state === "done") toast(msg || tx("botsLearnedTheMap"));
    else toast(msg || j.error || tx("botsCouldnTLearnThe"), true);
    reload();
  };

  const r: Report | undefined = q.data;
  const checks = useMemo(() => (r ? buildChecks(r, ov.data, ov.isPending && ov.fetchStatus !== "idle", ov.error) : []), [r, ov.data, ov.isPending, ov.fetchStatus, ov.error]);

  const title = (
    <>
      <span className="map-title">{map}</span>
      {r?.title && r.title !== map && <span className="muted small-note">{r.title}</span>}
      <button className="btn small" onClick={onBack}>{tx("otherMap")}</button>
    </>
  );

  if (q.isPending)
    return (
      <div className="tools-page">
        <div className="tools-bar">{title}</div>
        <div className="panel"><Loading text={tx("checking", { map })} /></div>
      </div>
    );
  if (q.isError || !r)
    return (
      <div className="tools-page">
        <div className="tools-bar">{title}</div>
        <LoadError title={tx("couldnTCheck", { map })} text={(q.error as Error)?.message || tx("couldnTCheckThatMap")} onRetry={() => q.refetch()} />
      </div>
    );

  const locked = r.inUse;
  const off = locked || busy !== null;
  const all = [...r.textures.wads, ...r.files];
  const elsewhere = all.filter((f) => f.status === "elsewhere");
  const missing = all.filter((f) => f.status === "missing");
  const resFix = !r.res.stockMap && (r.res.missing.length > 0 || r.res.broken.length > 0);
  const safe = (elsewhere.length ? 1 : 0) + (resFix ? 1 : 0);
  // 1.0.1: each safe fix has one name, used by its check's button, the bar's summary and the bar's button
  const copyLabel = tx("copy", { plural: plural(elsewhere.length, "file") });
  const resLabel = r.res.exists ? tx("updateTheDownloadList") : tx("makeTheDownloadList");
  const fixNames = [elsewhere.length ? copyLabel : "", resFix || elsewhere.length ? resLabel : ""].filter(Boolean);
  const search = `https://gamebanana.com/search?_sSearchString=${encodeURIComponent(r.name)}`;

  const copyAll = () => act("copy", () => copyFiles(map, elsewhere.map((f) => f.path)), tx("couldnTCopyTheFiles"));
  const saveRes = () => act("res", () => writeRes(map), tx("couldnTSaveTheList"));
  const fixAll = async () => {
    setBusy("all");
    const done: string[] = [];
    if (elsewhere.length) {
      const c = await copyFiles(map, elsewhere.map((f) => f.path));
      if (c.error || !c.ok) {
        setBusy(null);
        reload();
        return toast(c.error || tx("couldnTCopyTheFiles"), true);
      }
      done.push(`copied ${plural(elsewhere.length, "file")}`);
    }
    if (resFix || elsewhere.length) {
      const w = await writeRes(map);
      if (w.error || !w.ok) {
        setBusy(null);
        reload();
        return toast(w.error || tx("couldnTSaveTheList"), true);
      }
      done.push(`updated ${r.name}.res`);
    }
    setBusy(null);
    toast(done.length ? tx("fixed", { join: done.join(", ") }) : tx("nothingToFix"));
    reload();
  };

  // the fix buttons, by check
  const actions: Record<string, ReactNode> = {
    copy: <BusyButton className="btn primary small" busy={busy === "copy"} disabled={off} label={copyLabel} busyLabel={tx("copying")} onClick={copyAll} />,
    get: (
      <>
        {r.gamebanana ? <a className="btn small primary" href={r.gamebanana.url} target="_blank" rel="noreferrer">{tx("itsGamebananaPage")}</a> : <a className="btn small" href={search} target="_blank" rel="noreferrer">{tx("searchGamebanana")}</a>}
        <button className="btn small" onClick={() => useNav.getState().go("more")}>{tx("getMore")}</button>
      </>
    ),
    res: <BusyButton className="btn primary small" busy={busy === "res"} disabled={off} label={resLabel} busyLabel={tx("saving")} onClick={saveRes} />,
    teach: <BusyButton className="btn primary small" busy={busy === "learn"} disabled={off || learning} label={tx("teachBotsThisMap")} busyLabel={tx("starting")} onClick={() => teach(false)} />,
    reteach: <BusyButton className="btn small" busy={busy === "learn"} disabled={off || learning} label={tx("teachBotsAgain")} busyLabel={tx("starting")} onClick={() => teach(true)} />,
    navfix: <button className="btn small" onClick={() => go(`navfix:${map}`)}>{tx("openInNavFixer")}</button>,
    places: <button className="btn small" onClick={() => go(`callouts:${map}`)}>{r.nav.places ? tx("editPlaceNames") : tx("namePlaces")}</button>,
    radar: <button className="btn small" onClick={() => go(`radar:${map}`)}>{ov.data?.current?.imageFound ? tx("openInRadarMaker") : tx("makeOne")}</button>,
  };
  // a map that can't be read: only that problem (the other checks can't run on it, QA4-T2 UX-M4)
  const unreadable = !r.bsp.ok;
  const shownChecks = checks.filter((c) => !unreadable || c.id === "bsp").map((c) => ({ ...c, action: c.action ?? (c.id in ACTION_FOR ? ACTION_FOR[c.id](actions, c) : undefined) }));
  const count = { ok: 0, warn: 0, bad: 0 } as Record<Tone, number>;
  for (const c of shownChecks) count[c.tone]++;
  const todo = count.warn + count.bad;
  const view = todo === 0 ? "all" : filter;

  return (
    <div className="tools-page doc-page">
      <div className="tools-bar">
        {title}
        <span className="push" />
        <BusyButton className="btn" busy={q.isFetching && !busy} label={tx("checkAgain")} busyLabel={tx("checking2")} onClick={() => reload()} />
      </div>
      {locked && <Banner><Trans t={tx} k="theGameHasLoadedChange" vars={{ map }} /></Banner>}

      <div className="tools-viewer doc-body">
        <div className="doc-report">
          <div className="doc-summary">
            <div className={`doc-verdict ${count.bad ? "bad" : count.warn ? "warn" : "ok"}`}>
              <strong>{count.bad ? plural(count.bad, "problem") : count.warn ? plural(count.warn, "thing") + " worth a look" : tx("allGood")}</strong>
              <span className="muted small-note">
                {unreadable ? tx("otherChecksNeedAReadable") : count.bad || count.warn ? tx("ofChecksPassed", { ok: count.ok, count: shownChecks.length }) : tx("checksPassedThisMapHas", { count: shownChecks.length })}
              </span>
            </div>
            <div className="doc-counts" aria-label={tx("checks")}>
              <span className="doc-count bad">{count.bad}<small>problems</small></span>
              <span className="doc-count warn">{count.warn}<small>warnings</small></span>
              <span className="doc-count ok">{count.ok}<small>passed</small></span>
            </div>
            {todo > 0 && !unreadable && <Segmented label={tx("show")} values="todo all" labels="Needs a look|All checks" current={view} onPick={(v) => setFilter(v as "all" | "todo")} />}
          </div>
          {learning && <div className="panel"><JobProgress title={tx("teachingBotsTheMap")} onEnd={() => reload()} /></div>}
          {GROUPS().map(([g, label]) => {
            const rows = shownChecks.filter((c) => c.group === g);
            const list = view === "all" ? rows : rows.filter((c) => c.tone !== "ok");
            if (!rows.length) return null;
            const worst: Tone = rows.some((c) => c.tone === "bad") ? "bad" : rows.some((c) => c.tone === "warn") ? "warn" : "ok";
            return (
              <section key={g} className={`panel doc-group ${worst}`}>
                <h3>
                  <span className={`doc-dot ${worst}`} aria-hidden="true" />
                  {label}
                  <span className="muted small-note push">{rows.filter((c) => c.tone === "ok").length}/{rows.length} passed</span>
                </h3>
                {list.length ? <ul className="doc-lines">{list.map((c) => <Row key={c.id} c={c} />)}</ul> : <p className="small-note muted doc-allok">{tx("allPassed")}</p>}
              </section>
            );
          })}
          {view === "todo" && todo === 0 && <Empty plain text={tx("nothingNeedsALook")} />}
        </div>

        <aside className="tools-side">
          <section className="tools-panel">
            <h3>{tx("thisMap")}</h3>
            <dl className="doc-facts">
              <dt>{tx("game")}</dt><dd>{r.game}</dd>
              {r.size != null && <><dt>{tx("size")}</dt><dd>{(r.size / 1048576).toFixed(1)} MB</dd></>}
              <dt>{tx("textures")}</dt><dd>{r.textures.total}{r.textures.embedded ? tx("builtIn", { embedded: r.textures.embedded }) : ""}</dd>
              {r.nav.exists && <><dt>{tx("nav")}</dt><dd>{plural(r.nav.areas ?? 0, "area")}, {plural(r.nav.places ?? 0, "place")}</dd></>}
              {r.gamebanana && <><dt>{tx("from")}</dt><dd><a href={r.gamebanana.url} target="_blank" rel="noreferrer">{r.gamebanana.name}</a></dd></>}
            </dl>
            <p className="small-note muted"><Trans t={tx} k="lookedWhereTheGameLooks" vars={{ join: r.looksIn.join(", then ") }} /></p>
          </section>
          {missing.length > 0 && (
            <section className="tools-panel">
              <h3>{tx("missingFiles")}</h3>
              <p className="small-note"><Trans t={tx} k="onThisComputerGettingThe" vars={{ plural: plural(missing.length, "file isn't", "files aren't"), v2: r.gamebanana ? `("${r.gamebanana.name}")` : tx("fromWhereYouFoundIt") }} /></p>
              <div className="row">{actions.get}</div>
            </section>
          )}
          <section className="tools-panel">
            <h3>{tx("otherTools")}</h3>
            {unreadable ? (
              <p className="small-note muted">{tx("theOtherToolsNeedA")}</p>
            ) : (
              <div className="doc-links">
                <button className="btn small" onClick={() => go(`map:${map}`)}>{tx("mapViewer")}</button>
                <button className="btn small" disabled={!r.nav.exists} title={r.nav.exists ? undefined : tx("needsABotNavFirst")} onClick={() => go(`navfix:${map}`)}>{tx("navFixer")}</button>
                <button className="btn small" disabled={!r.nav.exists} title={r.nav.exists ? undefined : tx("needsABotNavFirst")} onClick={() => go(`callouts:${map}`)}>{tx("callouts")}</button>
                <button className="btn small" onClick={() => go(`radar:${map}`)}>{tx("radarMaker")}</button>
                <button className="btn small" onClick={() => go(`health:${map}`)}>{tx("simulateAMatch")}</button>
              </div>
            )}
          </section>
        </aside>
      </div>
      <ActionBar
        dirty={false}
        working={busy === "all" ? tx("fixing") : busy === "copy" ? tx("copying") : busy === "res" ? tx("saving") : busy === "learn" ? tx("starting") : null}
        status={busy ? undefined : <span className={`tl-ab-state doc-ab ${count.bad ? "bad" : count.warn ? "warn" : "ok"}`}>{count.bad || count.warn ? tx("toLookAt", { todo }) : "✓ All good"}</span>}
        where={fixNames.length > 1 ? tx("safeFixes", { count: fixNames.length, join: fixNames.map((n) => n[0].toLowerCase() + n.slice(1)).join(", ") }) : undefined}
        info="Safe fixes never replace a file: copying only adds files from another game's folder, and the download list (.res) only lists files. Both are kept in History."
        save={safe ? { label: fixNames.length > 1 ? tx("fixAllSafe") : fixNames[0], busyLabel: "Fixing…", onClick: fixAll, disabled: off } : null}
      />
    </div>
  );
}

/** which fix buttons a check gets (by its id) */
const ACTION_FOR: Record<string, (a: Record<string, ReactNode>, c: Check) => ReactNode> = {
  elsewhere: (a) => a.copy,
  missing: (a) => a.get,
  "tex-missing": (a) => a.get,
  "res-missing": (a) => a.res,
  "res-broken": (a) => a.res,
  "nav-none": (a) => a.teach,
  "nav-damaged": (a) => a.reteach,
  "nav-old": (a) => a.reteach,
  "nav-ok": (a) => a.navfix,
  places: (a) => a.places,
  overview: (a) => a.radar,
};

function buildChecks(r: Report, ov: Awaited<ReturnType<typeof overviewInfo>> | undefined, ovLoading: boolean, ovError: unknown): Check[] {
  const out: Check[] = [];
  const add = (c: Check) => out.push(c);
  const all = [...r.textures.wads, ...r.files];
  const elsewhere = all.filter((f) => f.status === "elsewhere");
  const missing = all.filter((f) => f.status === "missing");

  // ---- map and files
  add(r.bsp.ok
    ? { id: "bsp", group: "files", tone: "ok", title: tx("theMapFileReadsFine"), detail: r.size ? tx("mb", { toFixed: (r.size / 1048576).toFixed(1) }) : undefined }
    : { id: "bsp", group: "files", tone: "bad", title: tx("theMapFileIsDamaged"), detail: `${String(r.bsp.error ?? "").replace(/\.+$/, "")}. The game may not load it; getting it again usually fixes this.` });
  const kinds: [FileRow["kind"], string][] = [["sky", "Sky"], ["model", "Models"], ["sprite", "Sprites"], ["sound", "Sounds"]];
  for (const [k, label] of kinds) {
    const rows = r.files.filter((f) => f.kind === k);
    if (!rows.length) continue;
    const bad = rows.filter((f) => f.status !== "ok");
    add({
      id: `files-${k}`,
      group: "files",
      tone: bad.some((f) => f.status === "missing") ? "bad" : bad.length ? "warn" : "ok",
      title: bad.length ? tx("ofNotWhereTheGame", { label, count: bad.length, count2: rows.length }) : tx("allThere", { label, count: rows.length }),
      more: <FileList rows={[...bad, ...rows.filter((f) => f.status === "ok")]} />,
      moreOpen: bad.length > 0 && bad.length <= 6,
    });
  }
  if (!r.files.length) add({ id: "files-none", group: "files", tone: "ok", title: tx("noExtraFilesNeeded"), detail: tx("theMapUsesNoCustom") });
  if (elsewhere.length)
    add({ id: "elsewhere", group: "files", tone: "warn", title: tx("inAnotherGameSFolder", { plural: plural(elsewhere.length, tx("fileIs"), tx("filesAre")) }), detail: `In ${[...new Set(elsewhere.map((f) => f.folder))].join(", ")}, where ${r.game} doesn't look. Copying puts them in ${r.game}; nothing is replaced.` });
  if (missing.length)
    add({ id: "missing", group: "files", tone: "bad", title: tx("onThisComputer", { plural: plural(missing.length, tx("fileIsnT"), tx("filesArenT")) }), detail: tx("theyUsuallyComeWithThe"), more: <FileList rows={missing} /> });

  // ---- textures
  add(r.textures.missing.length === 0
    ? { id: "tex", group: "textures", tone: "ok", title: tx("allTexturesFound", { total: r.textures.total }), detail: r.textures.embedded ? tx("builtIntoTheMap", { embedded: r.textures.embedded }) : undefined }
    : {
        id: "tex-missing",
        group: "textures",
        tone: "bad",
        title: tx("missingShownAsACheckerboard", { plural: plural(r.textures.missing.length, "texture") }),
        detail: r.textures.fixable ? tx("copyingTheTextureFilesBrings", { fixable: r.textures.fixable }) : undefined,
        more: <p className="doc-tex">{r.textures.missing.join(", ")}</p>,
      });
  if (r.textures.wads.length) {
    const bad = r.textures.wads.filter((f) => f.status !== "ok");
    add({ id: "wads", group: "textures", tone: bad.some((f) => f.status === "missing") ? "bad" : bad.length ? "warn" : "ok", title: bad.length ? tx("ofWadFilesNotWhere", { count: bad.length, count2: r.textures.wads.length }) : tx("allWadFilesThere", { count: r.textures.wads.length }), more: <FileList rows={r.textures.wads} /> });
  }

  // ---- .res
  if (r.res.stockMap) add({ id: "res", group: "res", tone: "ok", title: tx("oneOfTheGameS"), detail: "Every player has it and its files; it needs no list." });
  else if (r.res.wanted === 0 && !r.res.exists) add({ id: "res", group: "res", tone: "ok", title: tx("noListNeeded"), detail: tx("theMapOnlyUsesFiles") });
  else if (r.res.missing.length)
    add({
      id: "res-missing",
      group: "res",
      tone: "warn",
      title: r.res.exists ? `${r.name}.res is missing ${plural(r.res.missing.length, "file")}` : `There's no ${r.name}.res`,
      detail: tx("playersJoiningYourServerAnd", { v1: r.res.exists ? tx("wonTGetThose") : tx("onlyGetTheMapItself") }),
      more: <ul className="doc-files">{r.res.missing.map((p) => <li key={p}><code>{p}</code></li>)}</ul>,
    });
  else add({ id: "res", group: "res", tone: "ok", title: `${r.name}.res lists ${plural(r.res.listed, "file")}`, detail: r.res.wanted ? tx("everythingPlayersMayNotHave") : undefined });
  if (!r.res.stockMap && r.res.exists && r.res.broken.length)
    add({ id: "res-broken", group: "res", tone: "warn", title: `${r.name}.res names ${plural(r.res.broken.length, "file")} not on this computer`, detail: tx("updatingTheListLeavesThem"), more: <ul className="doc-files">{r.res.broken.map((p) => <li key={p}><code>{p}</code></li>)}</ul> });

  // ---- nav
  if (!r.nav.exists) add({ id: "nav-none", group: "nav", tone: "warn", title: tx("noBotNav"), detail: tx("botsCanTFindTheir") });
  else if (r.nav.error) add({ id: "nav-damaged", group: "nav", tone: "bad", title: tx("theBotNavIsDamaged"), detail: `${r.nav.file}: ${r.nav.error}` });
  else {
    if (r.nav.matchesMap === false) add({ id: "nav-old", group: "nav", tone: "warn", title: tx("theNavIsForAnother"), detail: tx("botsMayWalkIntoWalls", { v1: r.nav.namedAreas ? tx("placeNamesWouldNeedNaming") : "" }) });
    else add({ id: "nav-ok", group: "nav", tone: "ok", title: tx("botsHaveANav", { plural: plural(r.nav.areas ?? 0, "area") }) });
    add(r.nav.places
      ? { id: "places", group: "nav", tone: "ok", title: tx("named", { plural: plural(r.nav.places, "place") }), detail: tx("ofAreasBotsUseThem", { namedAreas: r.nav.namedAreas, areas: r.nav.areas }) }
      : { id: "places", group: "nav", tone: "warn", title: tx("noPlacesNamed"), detail: tx("botsCanTSayWhere") });
    if (!r.lsv.exists) add({ id: "lsv", group: "nav", tone: "ok", title: tx("botKnowledgeMadeOnFirst"), detail: tx("botsWorkOutSightlinesAnd") });
    else if (r.lsv.error) add({ id: "lsv", group: "nav", tone: "warn", title: tx("botKnowledgeCanTBe"), detail: tx("theBotsMakeANew", { error: r.lsv.error }) });
    else if (r.lsv.fits === false) add({ id: "lsv", group: "nav", tone: "warn", title: tx("botKnowledgeIsForAnother"), detail: tx("theyWorkItOutAgain") });
    else add({ id: "lsv", group: "nav", tone: "ok", title: r.lsv.done ? tx("botsKnowTheSightlinesAnd") : tx("botsAreStillLearningThe", { stage: r.lsv.stage }), detail: r.lsv.done ? undefined : tx("theyCarryOnWhenThey") });
  }

  // ---- overview
  if (ovLoading) add({ id: "overview-wait", group: "overview", tone: "ok", title: tx("lookingForTheOverview") });
  else if (ovError) add({ id: "overview-err", group: "overview", tone: "warn", title: tx("couldnTCheckTheOverview"), detail: ovError instanceof Error ? ovError.message : undefined });
  else if (ov) {
    if (!ov.current) add({ id: "overview", group: "overview", tone: "warn", title: tx("noOverview"), detail: tx("spectatorsAndHltvViewersSee") });
    else if (!ov.current.imageFound) add({ id: "overview", group: "overview", tone: "bad", title: tx("theOverviewSPictureIs"), detail: tx("namesAPictureThatIsn", { file: ov.current.file }) });
    else add({ id: "overview", group: "overview", tone: "ok", title: ov.current.ours ? tx("hasAnOverviewMadeHere") : tx("hasAnOverview"), detail: ov.current.file });
  }
  return out;
}
