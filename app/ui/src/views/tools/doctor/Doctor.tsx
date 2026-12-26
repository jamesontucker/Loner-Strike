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
import { ReadyForBots } from "../common/ReadyForBots";
import "./doctor.css";
import { fmtNumber, serverList, serverText, tr, Trans, type Vars } from "../../../i18n";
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
        title={tx("pickMapCheck")}
        note={<>{tx("findsMapMissingFixes")} <Info text={tx("doctorLooksTextureFiles")} /></>}
        action={tx("check")}
        problem={() => null}
        badges={(m, f) => {
          const b: MapBadge[] = [];
          if (f?.missingWads?.length) b.push({ text: tx("textureFilesMissing", { count: f.missingWads.length }), tone: "bad" });
          if (f?.nav?.matchesMap === false) b.push({ text: tx("navAnotherVersion"), tone: "warn" });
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
  ["files", tx("mapFiles")],
  ["textures", tx("texturesWads")],
  ["res", tx("downloadListRes")],
  ["nav", tx("botsNavPlacesKnowledge")],
  ["overview", tx("overviewRadar")],
]);
const WORD = (): Record<Tone, string> => ({ ok: tx("passed"), warn: tx("worthLook"), bad: tx("problem") });
/** "3 files", "1 problem": doctor:count.<what> with its plural forms */
const plural = (n: number, what: string) => tx(`count.${what}`, { count: n });

function FileList({ rows }: { rows: FileRow[] }) {
  return (
    <ul className="doc-files">
      {rows.map((f) => (
        <li key={f.path} className={f.status}>
          <code>{f.path}</code>
          <span className="muted small-note">
            {f.status === "ok" ? f.stock ? tx("inFolderStock", { folder: f.folder }) : tx("inFolder", { folder: f.folder }) : f.status === "elsewhere" ? tx("onlyIn", { folder: f.folder }) : tx("notComputer")}
            {f.error ? tx("cantRead", { error: f.error }) : ""}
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
    if (r.error || !r.ok) toast(serverText(r) || fail, true);
    // (a reply's sentences, each in the current language, when it has them)
    else if (!quiet) toast((serverList(r, "lines").join(" ") || serverText(r, "message")) || tx("done"));
    reload();
    return !r.error && !!r.ok;
  };

  const teach = async (relearn: boolean) => {
    setBusy("learn");
    const r = await learnMap(map, relearn);
    if (r.error) {
      setBusy(null);
      return toast(serverText(r), true);
    }
    const j = await waitForSetupJob();
    const res = await learnResult();
    setBusy(null);
    // (the run's sentences, each in the current language)
    const lines = serverList(res?.result, "lines");
    const msg = lines.length ? lines.join(" ") : serverText(res?.result, "message");
    if (!j) toast(tx("lostTrackBotsLearning"), true);
    else if (j.state === "done") toast(msg || tx("botsLearnedMap"));
    else toast(msg || serverText(j) || tx("botsCouldntLearnMap"), true);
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
        <LoadError title={tx("couldntCheck", { map })} text={(q.error as Error)?.message || tx("couldntCheckMap")} onRetry={() => q.refetch()} />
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
  const copyLabel = tx("copy", { count: elsewhere.length });
  const resLabel = r.res.exists ? tx("updateDownloadList") : tx("makeDownloadList");
  const fixNames = [elsewhere.length ? copyLabel : "", resFix || elsewhere.length ? resLabel : ""].filter(Boolean);
  const search = `https://gamebanana.com/search?_sSearchString=${encodeURIComponent(r.name)}`;

  const copyAll = () => act("copy", () => copyFiles(map, elsewhere.map((f) => f.path)), tx("couldntCopyFiles"));
  const saveRes = () => act("res", () => writeRes(map), tx("couldntSaveList"));
  const fixAll = async () => {
    setBusy("all");
    let copied = 0;
    let res = false;
    if (elsewhere.length) {
      const c = await copyFiles(map, elsewhere.map((f) => f.path));
      if (c.error || !c.ok) {
        setBusy(null);
        reload();
        return toast(serverText(c) || tx("couldntCopyFiles"), true);
      }
      copied = elsewhere.length;
    }
    if (resFix || elsewhere.length) {
      const w = await writeRes(map);
      if (w.error || !w.ok) {
        setBusy(null);
        reload();
        return toast(serverText(w) || tx("couldntSaveList"), true);
      }
      res = true;
    }
    setBusy(null);
    toast(copied && res ? tx("fixedBoth", { count: copied, name: r.name }) : copied ? tx("fixedCopied", { count: copied }) : res ? tx("fixedRes", { name: r.name }) : tx("nothingFix"));
    reload();
  };

  // the fix buttons, by check
  const actions: Record<string, ReactNode> = {
    copy: <BusyButton className="btn primary small" busy={busy === "copy"} disabled={off} label={copyLabel} busyLabel={tx("copying")} onClick={copyAll} />,
    get: (
      <>
        {r.gamebanana ? <a className="btn small primary" href={r.gamebanana.url} target="_blank" rel="noreferrer">{tx("gamebananaPage")}</a> : <a className="btn small" href={search} target="_blank" rel="noreferrer">{tx("searchGamebanana")}</a>}
        <button className="btn small" onClick={() => useNav.getState().go("more")}>{tx("getMore")}</button>
      </>
    ),
    res: <BusyButton className="btn primary small" busy={busy === "res"} disabled={off} label={resLabel} busyLabel={tx("saving")} onClick={saveRes} />,
    teach: <BusyButton className="btn primary small" busy={busy === "learn"} disabled={off || learning} label={tx("teachBotsMap")} busyLabel={tx("starting")} onClick={() => teach(false)} />,
    reteach: <BusyButton className="btn small" busy={busy === "learn"} disabled={off || learning} label={tx("teachBotsAgain")} busyLabel={tx("starting")} onClick={() => teach(true)} />,
    navfix: <button className="btn small" onClick={() => go(`navfix:${map}`)}>{tx("openNavFixer")}</button>,
    places: <button className="btn small" onClick={() => go(`callouts:${map}`)}>{r.nav.places ? tx("editPlaceNames") : tx("namePlaces")}</button>,
    radar: <button className="btn small" onClick={() => go(`radar:${map}`)}>{ov.data?.current?.imageFound ? tx("openRadarMaker") : tx("makeOne")}</button>,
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
        <BusyButton className="btn" busy={q.isFetching && !busy} label={tx("checkAgain")} busyLabel={tx("checkingAlt")} onClick={() => reload()} />
      </div>
      {locked && <Banner><Trans t={tx} k="theGameHasLoadedChange" vars={{ map }} /></Banner>}

      <div className="tools-viewer doc-body">
        <div className="doc-report">
          {/* 2.0 (P5): what bots have for this map, at the top of the report */}
          {!unreadable && <ReadyForBots map={map} teach={learning ? undefined : () => teach(false)} refresh={q.dataUpdatedAt} />}
          <div className="doc-summary">
            <div className={`doc-verdict ${count.bad ? "bad" : count.warn ? "warn" : "ok"}`}>
              <strong>{count.bad ? plural(count.bad, "problem") : count.warn ? plural(count.warn, "thingWorthLook") : tx("allGood")}</strong>
              <span className="muted small-note">
                {unreadable ? tx("otherChecksNeedReadable") : count.bad || count.warn ? tx("checksPassed", { ok: count.ok, count: shownChecks.length }) : tx("checksPassedMapEverything", { count: shownChecks.length })}
              </span>
            </div>
            <div className="doc-counts" aria-label={tx("checks")}>
              <span className="doc-count bad">{count.bad}<small>{tx("tally.problems")}</small></span>
              <span className="doc-count warn">{count.warn}<small>{tx("tally.warnings")}</small></span>
              <span className="doc-count ok">{count.ok}<small>{tx("tally.passed")}</small></span>
            </div>
            {todo > 0 && !unreadable && <Segmented label={tx("show")} values="todo all" labels={[tx("viewTodo"), tx("viewAll")].join("|")} current={view} onPick={(v) => setFilter(v as "all" | "todo")} />}
          </div>
          {learning && <div className="panel"><JobProgress title={tx("teachingBotsMap")} onEnd={() => reload()} /></div>}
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
                  <span className="muted small-note push">{tx("passedOf", { passed: rows.filter((c) => c.tone === "ok").length, total: rows.length })}</span>
                </h3>
                {list.length ? <ul className="doc-lines">{list.map((c) => <Row key={c.id} c={c} />)}</ul> : <p className="small-note muted doc-allok">{tx("allPassed")}</p>}
              </section>
            );
          })}
          {view === "todo" && todo === 0 && <Empty plain text={tx("nothingNeedsLook")} />}
        </div>

        <aside className="tools-side">
          <section className="tools-panel">
            <h3>{tx("map")}</h3>
            <dl className="doc-facts">
              <dt>{tx("game")}</dt><dd>{r.game}</dd>
              {r.size != null && <><dt>{tx("size")}</dt><dd>{tr("common:units.mb", { n: fmtNumber(r.size / 1048576, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) })}</dd></>}
              <dt>{tx("textures")}</dt><dd>{r.textures.total}{r.textures.embedded ? tx("built", { embedded: r.textures.embedded }) : ""}</dd>
              {r.nav.exists && <><dt>{tx("nav")}</dt><dd>{plural(r.nav.areas ?? 0, "area")}, {plural(r.nav.places ?? 0, "place")}</dd></>}
              {r.gamebanana && <><dt>{tx("from")}</dt><dd><a href={r.gamebanana.url} target="_blank" rel="noreferrer">{r.gamebanana.name}</a></dd></>}
            </dl>
            <p className="small-note muted"><Trans t={tx} k="lookedWhereTheGameLooks" vars={{ join: r.looksIn.join(tx("thenSep")) }} /></p>
          </section>
          {missing.length > 0 && (
            <section className="tools-panel">
              <h3>{tx("missingFiles")}</h3>
              <p className="small-note"><Trans t={tx} k="onThisComputerGettingThe" vars={{ count: missing.length, source: r.gamebanana ? `("${r.gamebanana.name}")` : tx("found") }} /></p>
              <div className="row">{actions.get}</div>
            </section>
          )}
          <section className="tools-panel">
            <h3>{tx("otherTools")}</h3>
            {unreadable ? (
              <p className="small-note muted">{tx("otherToolsNeedReadable")}</p>
            ) : (
              <div className="doc-links">
                <button className="btn small" onClick={() => go(`map:${map}`)}>{tx("mapViewer")}</button>
                <button className="btn small" disabled={!r.nav.exists} title={r.nav.exists ? undefined : tx("needsBotNavFirst")} onClick={() => go(`navfix:${map}`)}>{tx("navFixer")}</button>
                <button className="btn small" disabled={!r.nav.exists} title={r.nav.exists ? undefined : tx("needsBotNavFirst")} onClick={() => go(`callouts:${map}`)}>{tx("callouts")}</button>
                <button className="btn small" onClick={() => go(`radar:${map}`)}>{tx("radarMaker")}</button>
                <button className="btn small" onClick={() => go(`health:${map}`)}>{tx("simulateMatch")}</button>
              </div>
            )}
          </section>
        </aside>
      </div>
      <ActionBar
        dirty={false}
        working={busy === "all" ? tx("fixing") : busy === "copy" ? tx("copying") : busy === "res" ? tx("saving") : busy === "learn" ? tx("starting") : null}
        status={busy ? undefined : <span className={`tl-ab-state doc-ab ${count.bad ? "bad" : count.warn ? "warn" : "ok"}`}>{count.bad || count.warn ? tx("look", { todo }) : tx("allGoodAlt")}</span>}
        where={fixNames.length > 1 ? tx(r.res.exists ? "safeFixesUpdate" : "safeFixesMake", { count: elsewhere.length }) : undefined}
        info={tx("safeFixesInfo")}
        save={safe ? { label: fixNames.length > 1 ? tx("fixAllSafe") : fixNames[0], busyLabel: tx("fixing"), onClick: fixAll, disabled: off } : null}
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
    ? { id: "bsp", group: "files", tone: "ok", title: tx("mapFileReadsFine"), detail: r.size ? tx("mb", { n: fmtNumber(r.size / 1048576, { minimumFractionDigits: 1, maximumFractionDigits: 1 }) }) : undefined }
    : { id: "bsp", group: "files", tone: "bad", title: tx("mapFileDamaged"), detail: tx("gameMayNotLoad", { error: String(r.bsp.error ?? "").replace(/\.+$/, "") }) });
  const kinds: [FileRow["kind"], string][] = [["sky", tx("kind.sky")], ["model", tx("kind.models")], ["sprite", tx("kind.sprites")], ["sound", tx("kind.sounds")]];
  for (const [k, label] of kinds) {
    const rows = r.files.filter((f) => f.kind === k);
    if (!rows.length) continue;
    const bad = rows.filter((f) => f.status !== "ok");
    add({
      id: `files-${k}`,
      group: "files",
      tone: bad.some((f) => f.status === "missing") ? "bad" : bad.length ? "warn" : "ok",
      title: bad.length ? tx("notGameLooks", { label, count: bad.length, count2: rows.length }) : tx("all", { label, count: rows.length }),
      more: <FileList rows={[...bad, ...rows.filter((f) => f.status === "ok")]} />,
      moreOpen: bad.length > 0 && bad.length <= 6,
    });
  }
  if (!r.files.length) add({ id: "files-none", group: "files", tone: "ok", title: tx("noExtraFilesNeeded"), detail: tx("mapUsesNoCustom") });
  if (elsewhere.length)
    add({ id: "elsewhere", group: "files", tone: "warn", title: tx("anotherGamesFolder", { count: elsewhere.length }), detail: tx("doesntLookCopyingPuts", { value: [...new Set(elsewhere.map((f) => f.folder))].join(", "), game: r.game }) });
  if (missing.length)
    add({ id: "missing", group: "files", tone: "bad", title: tx("computer", { count: missing.length }), detail: tx("usuallyComeMapsDownload"), more: <FileList rows={missing} /> });

  // ---- textures
  add(r.textures.missing.length === 0
    ? { id: "tex", group: "textures", tone: "ok", title: tx("allTexturesFound", { count: r.textures.total }), detail: r.textures.embedded ? tx("builtMap", { embedded: r.textures.embedded }) : undefined }
    : {
        id: "tex-missing",
        group: "textures",
        tone: "bad",
        title: tx("missingShownCheckerboard", { count: r.textures.missing.length }),
        detail: r.textures.fixable ? tx("copyingTextureFilesBrings", { fixable: r.textures.fixable }) : undefined,
        more: <p className="doc-tex">{r.textures.missing.join(", ")}</p>,
      });
  if (r.textures.wads.length) {
    const bad = r.textures.wads.filter((f) => f.status !== "ok");
    add({ id: "wads", group: "textures", tone: bad.some((f) => f.status === "missing") ? "bad" : bad.length ? "warn" : "ok", title: bad.length ? tx("wadFilesNotGame", { count: bad.length, count2: r.textures.wads.length }) : tx("allWadFiles", { count: r.textures.wads.length }), more: <FileList rows={r.textures.wads} /> });
  }

  // ---- .res
  if (r.res.stockMap) add({ id: "res", group: "res", tone: "ok", title: tx("oneGamesOwnMaps"), detail: tx("playerFilesNeedsNo") });
  else if (r.res.wanted === 0 && !r.res.exists) add({ id: "res", group: "res", tone: "ok", title: tx("noListNeeded"), detail: tx("mapUsesFilesPlayer") });
  else if (r.res.missing.length)
    add({
      id: "res-missing",
      group: "res",
      tone: "warn",
      title: r.res.exists ? tx("resMissing", { name: r.name, missingCount: plural(r.res.missing.length, "file") }) : tx("theresNoRes", { name: r.name }),
      detail: (r.res.exists ? tx("playersJoiningWontGet") : tx("playersJoiningMapOnly")),
      more: <ul className="doc-files">{r.res.missing.map((p) => <li key={p}><code>{p}</code></li>)}</ul>,
    });
  else add({ id: "res", group: "res", tone: "ok", title: tx("resLists", { name: r.name, listed: plural(r.res.listed, "file") }), detail: r.res.wanted ? tx("everythingPlayersMayNot") : undefined });
  if (!r.res.stockMap && r.res.exists && r.res.broken.length)
    add({ id: "res-broken", group: "res", tone: "warn", title: tx("resNamesNotComputer", { name: r.name, brokenCount: plural(r.res.broken.length, "file") }), detail: tx("updatingListLeaves"), more: <ul className="doc-files">{r.res.broken.map((p) => <li key={p}><code>{p}</code></li>)}</ul> });

  // ---- nav
  if (!r.nav.exists) add({ id: "nav-none", group: "nav", tone: "warn", title: tx("noBotNav"), detail: tx("botsCantFindWay") });
  else if (r.nav.error) add({ id: "nav-damaged", group: "nav", tone: "bad", title: tx("botNavDamaged"), detail: `${r.nav.file}: ${r.nav.error}` });
  else {
    if (r.nav.matchesMap === false) add({ id: "nav-old", group: "nav", tone: "warn", title: tx("navAnotherVersionMap"), detail: (r.nav.namedAreas ? tx("botsMayWalkWallsNamed") : tx("botsMayWalkWalls")) });
    else add({ id: "nav-ok", group: "nav", tone: "ok", title: tx("botsNav", { count: r.nav.areas ?? 0 }) });
    add(r.nav.places
      ? { id: "places", group: "nav", tone: "ok", title: tx("named", { count: r.nav.places }), detail: tx("areasBotsUseRadio", { namedAreas: r.nav.namedAreas, count: r.nav.areas }) }
      : { id: "places", group: "nav", tone: "warn", title: tx("noPlacesNamed"), detail: tx("botsCantSayEnemy") });
    if (!r.lsv.exists) add({ id: "lsv", group: "nav", tone: "ok", title: tx("botKnowledgeMadeFirst"), detail: tx("botsWorkSightlinesCover") });
    else if (r.lsv.error) add({ id: "lsv", group: "nav", tone: "warn", title: tx("botKnowledgeCantRead"), detail: tx("botsMakeNewOne", { error: r.lsv.error }) });
    else if (r.lsv.fits === false) add({ id: "lsv", group: "nav", tone: "warn", title: tx("botKnowledgeAnotherNav"), detail: tx("workAgainNextTime") });
    else add({ id: "lsv", group: "nav", tone: "ok", title: r.lsv.done ? tx("botsKnowSightlinesCover") : tx("botsStillLearningMap", { stage: r.lsv.stage }), detail: r.lsv.done ? undefined : tx("carryNextPlay") });
  }

  // ---- overview
  if (ovLoading) add({ id: "overview-wait", group: "overview", tone: "ok", title: tx("lookingOverview") });
  else if (ovError) add({ id: "overview-err", group: "overview", tone: "warn", title: tx("couldntCheckOverview"), detail: ovError instanceof Error ? ovError.message : undefined });
  else if (ov) {
    if (!ov.current) add({ id: "overview", group: "overview", tone: "warn", title: tx("noOverview"), detail: tx("spectatorsHltvViewersSee") });
    else if (!ov.current.imageFound) add({ id: "overview", group: "overview", tone: "bad", title: tx("overviewsPictureMissing"), detail: tx("namesPictureIsnt", { file: ov.current.file }) });
    else add({ id: "overview", group: "overview", tone: "ok", title: ov.current.ours ? tx("overviewMade") : tx("overview"), detail: ov.current.file });
  }
  return out;
}
