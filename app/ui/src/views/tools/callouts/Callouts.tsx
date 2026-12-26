// The callout editor: name places on a map's bot nav ("Catwalk", "Apartments"), so bots say
// where they are on the radio and bot chat and voice commands understand the names.
//
// Layout: the nav seen from above fills the stage; the side has the name palette (the brush),
// the places with their counts and colours, suggestions and checks. Pick areas and name them,
// or pick a name and paint it on (P), erase (E). Undo/Redo and Save are in the bar.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useState } from "react";
import { useDirty, useNav } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { useReportAddress } from "../common/address";
import { Banner, BusyButton, Info, LoadError, Segmented, useAskText, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { Empty, Loading } from "../common";
import { MapBrowser, NAV_MAP_FILTERS, rememberMap } from "../common/MapBrowser";
import { ActionBar } from "../common/ActionBar";
import type { ToolProps } from "../registry";
import { loadCallouts, placeColours, saveCallouts, spoken, suggest, validPlace, type Area, type CalloutNav, type Change } from "./calloutsApi";
import { TopDown, type Tool } from "./TopDown";
import "./callouts.css";
import { serverList, serverText, tr, Trans, useLang, type Vars } from "../../../i18n";
import { ClipText } from "../common/ClipText";
const tx = (k: string, v?: Vars) => tr(k, v, "callouts");

export default function Callouts({ maps }: ToolProps) {
  const arg = useToolArg();
  const [map, setMap] = useState<string | null>(arg);
  useReportAddress("callouts", map ? `callouts:${map}` : null);
  useEffect(() => {
    if (arg) setMap(arg);
  }, [arg]);
  useEffect(() => {
    if (map) rememberMap("callouts", map);
  }, [map]);
  if (!map)
    return (
      <MapBrowser
        tool="callouts"
        maps={maps}
        onPick={setMap}
        title={tx("pickMapNamePlaces")}
        note={<>{tx("mapsBotNav")} <Info text={tx("botsSayNamesRadio")} /></>}
        action={tx("namePlaces")}
        filter={(m, f) => !!(f ? f.nav : m.nav)}
        filters={NAV_MAP_FILTERS()}
        none={tx("noNavMaps")}
        badges={(_m, f) => (!f?.nav ? [] : f.nav.places ? [{ text: tx("placeCount", { count: f.nav.places }), tone: "ok" }] : [{ text: tx("noPlacesYet"), tone: "warn" }])}
      />
    );
  return <Editor map={map} onBack={() => setMap(null)} />;
}

/** names by area id */
type Names = Record<number, string>;
type Issue = { key: string; tone: "warn" | "bad" | "info"; text: string; areas: number[]; fix?: { label: string; run: () => void } };

const TOOL_HINT = (): Record<Tool, string> => ({
  pick: tx("clickPickShiftAdds"),
  paint: tx("dragOverAreasGive"),
  erase: tx("dragOverAreasTake"),
});

const norm = (n: string) => n.toLowerCase().replace(/[_\s]/g, "");

function Editor({ map, onBack }: { map: string; onBack: () => void }) {
  const toast = useToast();
  const confirm = useConfirm();
  const askText = useAskText();
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["tools", "callouts", map], queryFn: () => loadCallouts(map), retry: false, refetchOnWindowFocus: false });
  const nav: CalloutNav | undefined = q.data;

  // the names as loaded, and the edits on top (with undo)
  const original = useMemo<Names>(() => {
    const o: Names = {};
    for (const a of nav?.areas ?? []) o[a[0]] = a[6] ? nav!.places[a[6] - 1] ?? "" : "";
    return o;
  }, [nav]);
  const [history, setHistory] = useState<{ names: Names; what: string }[]>([{ names: {}, what: "" }]);
  const [at, setAt] = useState(0);
  const edits = history[at].names;
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [flash, setFlash] = useState<Set<number>>(new Set());
  const [tool, setTool] = useState<Tool>("pick");
  const [name, setName] = useState("");
  const [saving, setSaving] = useState(false);
  const [suggesting, setSuggesting] = useState<string | null>(null);
  const [stamp, setStamp] = useState<string | null>(null);
  const [hover, setHover] = useState<Area | null>(null);

  useEffect(() => {
    setHistory([{ names: {}, what: "" }]);
    setAt(0);
    setSelected(new Set());
    setStamp(nav?.stamp ?? null);
  }, [nav]);

  const areas = useMemo<Area[]>(
    () => (nav?.areas ?? []).map(([id, x0, y0, x1, y1, z]) => ({ id, x0, y0, x1, y1, z, place: edits[id] ?? original[id] ?? "" })),
    [nav, edits, original],
  );
  const zLimits = useMemo<[number, number]>(() => {
    if (!areas.length) return [0, 0];
    let [lo, hi] = [Infinity, -Infinity];
    for (const a of areas) {
      lo = Math.min(lo, a.z);
      hi = Math.max(hi, a.z);
    }
    return [Math.floor(lo), Math.ceil(hi)];
  }, [nav]); // eslint-disable-line react-hooks/exhaustive-deps
  const [zRange, setZRange] = useState<[number, number]>([-99999, 99999]);
  useEffect(() => setZRange(zLimits), [zLimits]);

  const counts = useMemo(() => {
    const m = new Map<string, number>();
    for (const a of areas) if (a.place) m.set(a.place, (m.get(a.place) ?? 0) + 1);
    return [...m.entries()].sort((a, b) => a[0].localeCompare(b[0]));
  }, [areas]);
  const trimmed = name.trim();
  const nameOk = validPlace(trimmed);
  // the brush's colour: its own if the place exists, else the one it would get
  const colours = useMemo(() => placeColours([...counts.map((c) => c[0]), ...(nameOk ? [trimmed] : [])]), [counts, nameOk, trimmed]);
  const voice = useMemo(() => new Set(nav?.voice ?? []), [nav]);
  const changes: Change[] = useMemo(() => Object.entries(edits).filter(([id, p]) => (original[+id] ?? "") !== p).map(([id, p]) => ({ id: +id, place: p })), [edits, original]);
  // (asked about before leaving: the crumbs, Back, another section)
  useDirty("callouts", changes.length > 0);
  const unnamed = areas.length - counts.reduce((s, c) => s + c[1], 0);

  const push = (next: Names, what: string) => {
    setHistory([...history.slice(0, at + 1), { names: next, what }]);
    setAt(at + 1);
  };
  const setNames = (ids: number[], place: string, what?: string) => {
    const next = { ...edits };
    for (const id of ids) next[id] = place;
    push(next, what ?? (place ? tx("nameAreas", { count: ids.length, place }) : tx("takeNameOffAreas", { count: ids.length })));
  };
  const undo = () => at > 0 && setAt(at - 1);
  const redo = () => at < history.length - 1 && setAt(at + 1);

  // keys: V/P/E tools, Escape clears the pick, Cmd/Ctrl+Z undoes, with Shift redoes
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement;
      if (["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName) || document.querySelector(".sheet-backdrop")) return;
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "z") {
        e.preventDefault();
        if (e.shiftKey) redo();
        else undo();
        return;
      }
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      if (e.key === "Escape") {
        setSelected(new Set());
        setFlash(new Set());
      } else if (e.code === "KeyV") setTool("pick");
      else if (e.code === "KeyP") setTool("paint");
      else if (e.code === "KeyE") setTool("erase");
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });

  const picked = [...selected].map((i) => areas[i]).filter(Boolean);
  const applyName = () => {
    if (!nameOk || !picked.length) return;
    setNames(picked.map((a) => a.id), trimmed);
  };
  const clearName = () => picked.length && setNames(picked.map((a) => a.id), "");
  const pickPlace = (place: string, add: boolean) => {
    const next = add ? new Set(selected) : new Set<number>();
    areas.forEach((a, i) => a.place === place && next.add(i));
    setSelected(next);
    setFlash(new Set());
    setName(place);
  };
  const showAreas = (ids: number[]) => {
    const want = new Set(ids);
    const s = new Set<number>();
    areas.forEach((a, i) => want.has(a.id) && s.add(i));
    setFlash(s);
    setSelected(s);
  };
  const rename = async (place: string) => {
    const to = await askText(tx("renameArea", { place }), { label: tx("newName"), placeholder: place, max: 31 }, { ok: tx("renameAlt") });
    if (to === null || !to || to === place) return;
    if (!validPlace(to)) return toast(tx("useLettersNumbersStarting"), true);
    setNames(areas.filter((a) => a.place === place).map((a) => a.id), to, tx("historyRename", { from: place, to }));
  };
  const onPaint = (list: number[]) => {
    if (tool === "erase") return setNames(list.map((i) => areas[i].id).filter((id, k) => areas[list[k]].place !== ""), "");
    if (!nameOk) return toast(tx("typePickNameFirst"), true);
    const ids = list.filter((i) => areas[i].place !== trimmed).map((i) => areas[i].id);
    if (ids.length) setNames(ids, trimmed);
  };

  const fetchSuggest = async (from: "usual" | "other" | "marks") => {
    setSuggesting(from);
    const r = await suggest(map, from);
    setSuggesting(null);
    if (r.error) return toast(serverText(r), true);
    // (the server works from the saved names: a name given here since then stays as it is)
    const mine = (id: number) => edits[id] !== undefined && edits[id] !== (original[id] ?? "");
    const c = (r.changes ?? []).filter((x) => !mine(x.id));
    const kept = (r.changes ?? []).length - c.length;
    if (c.length) {
      const next = { ...edits };
      for (const x of c) next[x.id] = x.place;
      push(next, from === "marks" ? tx("historyFromMarks") : from === "usual" ? tx("historyUsual") : tx("historyOtherNav"));
      showAreas(c.map((x) => x.id));
    }
    toast((serverText(r, "message") || tx("done")) + (kept ? tx("areaNamedYourselfKept", { count: kept }) : ""));
  };

  const save = async () => {
    if (!stamp || !changes.length) return;
    setSaving(true);
    const r = await saveCallouts(map, stamp, changes);
    setSaving(false);
    if (r.error || !r.ok) return toast(serverText(r) || tx("couldntSaveNames"), true);
    toast((r.notes ? serverList(r, "notes").join(" ") : serverText(r, "message")) || tx("saved"));
    await qc.invalidateQueries({ queryKey: ["tools", "callouts", map] });
  };

  const back = async () => {
    if (changes.length && !(await confirm(tx("unsavedNameChangeLeave", { count: changes.length }), { ok: tx("leave"), danger: true }))) return;
    onBack();
  };

  // ---- checks: two spellings of one place, a place in pieces far apart, one-area places, unnamed areas
  const lang = useLang((s) => s.lang);
  const issues = useMemo<Issue[]>(() => {
    const out: Issue[] = [];
    const byNorm = new Map<string, string[]>();
    for (const [p] of counts) byNorm.set(norm(p), [...(byNorm.get(norm(p)) ?? []), p]);
    const count = new Map(counts);
    for (const names of byNorm.values()) {
      if (names.length < 2) continue;
      const keep = [...names].sort((a, b) => (count.get(b) ?? 0) - (count.get(a) ?? 0))[0];
      const others = names.filter((n) => n !== keep);
      out.push({
        key: `spell-${keep}`,
        tone: "bad",
        text: tx(names.length === 2 ? "lookLikeOnePlaceTwo" : "lookLikeOnePlaceMany", { names: names.join(", ") }),
        areas: areas.filter((a) => names.includes(a.place)).map((a) => a.id),
        fix: { label: tx("use", { keep }), run: () => setNames(areas.filter((a) => others.includes(a.place)).map((a) => a.id), keep, tx("historyUse", { keep, others: others.join(", ") })) },
      });
    }
    for (const [p, n] of counts) {
      const mine = areas.filter((a) => a.place === p);
      const parts = pieces(mine);
      if (parts.length > 1) out.push({ key: `split-${p}`, tone: "warn", text: tx("spotsFarApart", { p, count: parts.length }), areas: mine.map((a) => a.id) });
      else if (n === 1 && mine[0] && (mine[0].x1 - mine[0].x0) * (mine[0].y1 - mine[0].y0) < 128 * 128) out.push({ key: `one-${p}`, tone: "info", text: tx("namesOneSmallArea", { p }), areas: mine.map((a) => a.id) });
    }
    if (unnamed && counts.length) out.push({ key: "unnamed", tone: "info", text: tx("areaWithoutName", { unnamed, count: unnamed }), areas: areas.filter((a) => !a.place).map((a) => a.id) });
    return out;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [areas, counts, unnamed, lang]);

  const title = (
    <>
      <span className="map-title">{map}</span>
      {nav?.file && <span className="muted small-note">{nav.file}</span>}
      <button className="btn small" onClick={back}>{tx("otherMap")}</button>
    </>
  );

  if (q.isPending)
    return (
      <div className="tools-page">
        <div className="tools-bar">{title}</div>
        <div className="tools-stage co-empty"><Loading text={tx("readingSNav", { map })} /></div>
      </div>
    );
  if (q.isError || !nav)
    return (
      <div className="tools-page">
        <div className="tools-bar">{title}</div>
        <LoadError title={tx("couldntOpenSNav", { map })} text={(q.error as Error)?.message || tx("couldntLoadNav")} onRetry={() => q.refetch()} />
      </div>
    );

  const locked = nav.inUse;
  const brushColour = nameOk ? colours.get(trimmed) ?? null : null;
  const known = [...new Set([...nav.voice, ...nav.chat])].filter((n) => !counts.some((c) => c[0] === n));
  const floorsCut = zRange[0] !== zLimits[0] || zRange[1] !== zLimits[1];

  return (
    <div className="tools-page co-page">
      <div className="tools-bar">
        {title}
        <span className="push" />
        <Segmented label={tx("dragging")} values="pick paint erase" labels={[tx("toolPick"), tx("toolPaint"), tx("toolErase")].join("|")} current={tool} onPick={(v) => setTool(v as Tool)} />
        <button className="btn" onClick={undo} disabled={at === 0} title={at ? tx("undoModZ", { what: history[at].what }) : tx("nothingUndo")}>{tx("undo")}</button>
        <button className="btn" onClick={redo} disabled={at >= history.length - 1} title={at < history.length - 1 ? tx("redo", { what: history[at + 1].what }) : tx("nothingRedo")}>{tx("redoAlt")}</button>
      </div>
      {locked && <Banner><Trans t={tx} k="theGameHasLoadedYou" vars={{ map }} /></Banner>}
      {nav.matchesMap === false && <Banner>{tx("navMadeAnotherVersion")}</Banner>}

      <div className="tools-viewer">
        <div className="tools-stage">
          <div className={`tools-canvas co-stage co-${tool}`}>
            {areas.length ? (
              <TopDown areas={areas} colours={colours} selected={selected} onSelect={(s) => (setSelected(s), setFlash(new Set()))} zRange={zRange} fitKey={map + (nav.areas.length || 0)} tool={tool} brush={brushColour} onPaint={onPaint} flash={flash} onHoverArea={setHover} />
            ) : (
              <div className="tools-overlay"><Empty plain title={tx("navNoAreas")} text={tx("theresNothingNameTeach")} /></div>
            )}
            {tool === "paint" && (
              <div className="co-brush" aria-live="polite">
                {nameOk ? <><span className="co-swatch" style={{ background: brushColour ?? undefined }} /> {tx("painting")} <strong>{trimmed}</strong></> : tx("pickNamePaint")}
              </div>
            )}
          </div>
          <div className="tools-status">
            {/* the pick count stays while the pointer is over the map (QA4-T2 L8) */}
            <ClipText className="mono"><Trans t={tx} k="areasPlaces" vars={{ areas: tx("count.areas", { count: areas.length }), places: tx("count.places", { count: counts.length }), picked: picked.length ? tx("picked", { count: picked.length }) : "" }} /></ClipText>
            <ClipText className="tools-hover">{hover ? <>{hover.place || <span className="muted">{tx("noName")}</span>}<span className="muted"> {" "}<Trans t={tx} k="areaHeight" vars={{ id: hover.id, round: Math.round(hover.z) }} /></span></> : ""}</ClipText>
            <span className="tools-hint">{TOOL_HINT()[tool]}</span>
          </div>
        </div>

        <aside className="tools-side">
          <section className="tools-panel">
            <h3>{tool === "pick" ? (picked.length ? tx("namePickedArea", { count: picked.length }) : tx("name")) : tool === "paint" ? tx("brush") : tx("erase")}</h3>
            <form
              className="co-name"
              onSubmit={(e) => {
                e.preventDefault();
                applyName();
              }}
            >
              <input className="search" list="co-names" placeholder={tx("placeNameEG")} aria-label={tx("placeName")} maxLength={31} value={name} onChange={(e) => setName(e.target.value.replace(/\s+/g, ""))} />
              <datalist id="co-names">
                {[...new Set([...counts.map((c) => c[0]), ...nav.voice, ...nav.chat])].map((n) => (
                  <option key={n} value={n}>{voice.has(n) ? tx("botsSayRadio") : tx("chat")}</option>
                ))}
              </datalist>
              {tool === "pick" && (
                <div className="row">
                  <button className="btn primary small" type="submit" disabled={!picked.length || !nameOk}>{tx("namePicked", { count: picked.length })}</button>
                  <button className="btn small" type="button" disabled={!picked.length} onClick={clearName}>{tx("removeName")}</button>
                </div>
              )}
            </form>
            {trimmed && !nameOk && <p className="co-bad small-note">{tx("lettersNumbersStartingLetter")}</p>}
            {nameOk && <p className="muted small-note">{voice.has(trimmed) ? tx("saidRadio") : tx("chatOnly")}: “{spoken(trimmed)}”</p>}
            {known.length > 0 && (
              <details className="co-known">
                <summary>{tx("namesBotsKnow")}</summary>
                <div className="chips">
                  {known.slice(0, 80).map((n) => (
                    <button key={n} className="chip" aria-pressed={trimmed === n} title={voice.has(n) ? tx("botsSayRadioAlt") : tx("botChatKnows")} onClick={() => setName(n)}>{n}</button>
                  ))}
                </div>
              </details>
            )}
          </section>

          <section className="tools-panel">
            <h3>
              {tx("places")} <span className="muted small-note">{counts.length}</span>
              <Info text={tx("clickPlacePickAreas")} />
            </h3>
            {counts.length === 0 ? (
              <Empty plain text={nav.usual ? tx("noPlacesYetPaint") : tx("noPlacesYetPick")} />
            ) : (
              <ul className="co-places">
                {counts.map(([p, n]) => (
                  <li key={p}>
                    <button className="co-place" aria-pressed={trimmed === p} onClick={(e) => pickPlace(p, e.shiftKey)} title={tx("pickAreasPaintShift")}>
                      <span className="co-swatch" style={{ background: colours.get(p) }} />
                      <span className="co-place-name">{p}</span>
                      {voice.has(p) && <span className="co-voice" role="img" aria-label={tx("radioVoiceLine")} title={tx("botsSayRadioAlt")}>🔊</span>}
                      <span className="muted small-note push">{n}</span>
                    </button>
                    <button className="btn small" onClick={() => rename(p)} aria-label={tx("rename", { p })} title={tx("rename", { p })}>{tx("renameAlt")}</button>
                  </li>
                ))}
              </ul>
            )}
          </section>

          <section className="tools-panel">
            <h3>{tx("suggestions")} <Info text={tx("suggestionsFillNamesMap")} /></h3>
            <div className="co-suggest">
              <BusyButton className="btn small" busy={suggesting === "marks"} label={tx("bombSitesSpawns")} busyLabel={tx("working")} disabled={suggesting !== null} onClick={() => fetchSuggest("marks")} />
              {nav.usual && <BusyButton className="btn small" busy={suggesting === "usual"} label={tx("usualCallouts")} busyLabel={tx("working")} disabled={suggesting !== null} onClick={() => fetchSuggest("usual")} />}
              {nav.other && <BusyButton className="btn small" busy={suggesting === "other"} label={tx("nav", { game: nav.other === "czero" ? tx("conditionZeros") : tx("cs16s") })} busyLabel={tx("working")} disabled={suggesting !== null} onClick={() => fetchSuggest("other")} />}
            </div>
          </section>

          {issues.length > 0 && (
            <section className="tools-panel">
              <h3>{tx("checks")} <span className="muted small-note">{issues.filter((i) => i.tone !== "info").length || ""}</span></h3>
              <ul className="co-issues">
                {issues.map((i) => (
                  <li key={i.key} className={`co-issue ${i.tone}`}>
                    <span>{i.text}</span>
                    <div className="row">
                      <button className="btn small" onClick={() => showAreas(i.areas)}>{tx("showMe")}</button>
                      {i.fix && <button className="btn small" onClick={i.fix.run}>{i.fix.label}</button>}
                    </div>
                  </li>
                ))}
              </ul>
            </section>
          )}

          <section className="tools-panel">
            <h3>
              {tx("floors")} <Info text={tx("showAreasBetweenTwo")} />
              {floorsCut && <button className="btn small co-all" onClick={() => setZRange(zLimits)}>{tx("all")}</button>}
            </h3>
            <label className="co-range"><span className="small-note">{tx("from")}</span><input type="range" min={zLimits[0]} max={zLimits[1]} value={zRange[0]} aria-label={tx("lowestFloorShown")} onChange={(e) => setZRange([Math.min(+e.target.value, zRange[1]), zRange[1]])} /><NumBox className="co-num" value={zRange[0]} min={zLimits[0]} max={zLimits[1]} label={tx("lowestFloorShown")} onChange={(n) => setZRange([Math.min(n, zRange[1]), zRange[1]])} /></label>
            <label className="co-range"><span className="small-note">{tx("to")}</span><input type="range" min={zLimits[0]} max={zLimits[1]} value={zRange[1]} aria-label={tx("highestFloorShown")} onChange={(e) => setZRange([zRange[0], Math.max(+e.target.value, zRange[0])])} /><NumBox className="co-num" value={zRange[1]} min={zLimits[0]} max={zLimits[1]} label={tx("highestFloorShown")} onChange={(n) => setZRange([zRange[0], Math.max(n, zRange[0])])} /></label>
          </section>

          <p className="small-note muted co-foot">
            {nav.knowledge === false ? tx("botsMapKnowledgeAnother") : tx("namesDontMoveAreas")}
            <button className="linkish" onClick={() => useNav.getState().go("tools", `doctor:${map}`)}>{tx("checkMapMapDoctor")}</button>
          </p>
        </aside>
      </div>
      <ActionBar
        dirty={changes.length > 0}
        working={saving ? tx("saving") : null}
        where={changes.length ? tx("areaRenamed", { count: changes.length, file: nav.file }) : nav.file}
        info={tx("oldNavKeptBak", { file: nav.file })}
        save={{ label: tx("saveNames"), onClick: save, disabled: !changes.length || locked, title: locked ? tx("gameMapLoaded") : undefined }}
        undo={() => push({}, "put every name back")}
      />
    </div>
  );
}

/** A place's areas in spots: areas within 600 units of each other (and on about the same floor) are one spot. */
function pieces(list: Area[]): Area[][] {
  const near = (a: Area, b: Area) => a.x0 - 600 <= b.x1 && b.x0 - 600 <= a.x1 && a.y0 - 600 <= b.y1 && b.y0 - 600 <= a.y1 && Math.abs(a.z - b.z) < 200;
  const group = new Array<number>(list.length).fill(-1);
  const groups: Area[][] = [];
  for (let i = 0; i < list.length; i++) {
    if (group[i] >= 0) continue;
    const g: Area[] = [];
    group[i] = groups.length;
    const todo = [i];
    while (todo.length) {
      const k = todo.pop()!;
      g.push(list[k]);
      for (let j = 0; j < list.length; j++) if (group[j] < 0 && near(list[k], list[j])) (group[j] = groups.length), todo.push(j);
    }
    groups.push(g);
  }
  return groups;
}
