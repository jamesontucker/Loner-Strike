import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { addFromFile, getJson, isAbort, ON_THIS_COMPUTER, isSharedId, postJson, targetKey, useActions, usePoll, useStable } from "../api";
import { useAppInfo, useGameState, useMaps, useServers } from "../queries";
import { useNav, type Section } from "../store";
import { usePlayDrafts } from "../stores/playDraft";
import type { GbDetails, GbItem, GbJob, GbPage, GbSection } from "../types";
import { openDownloadsPage } from "./Downloads";
import { BusyButton, LoadError, SectionHead, Segmented, Sheet, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { crossGo } from "../hubs";
import { LicenseTerms, type Licence } from "./tools/community/Terms";
import { fmtDate, hasText, serverText, tr, useT, fmtFixed } from "../i18n";
import { LeftOutNotice } from "./LeftOut";
import { showOwnPlugins } from "./Mods";
/** (community) Get more sections → the Community browser's kinds */
const COMMUNITY_KIND: Record<string, string> = { maps: "map", sprays: "spray", textures: "texture" };

/** A section's name in a form (name: a tab, lower: inside a sentence, one: a single item);
 *  the server's English name for a section the catalog doesn't know. */
const sectionText = (id: string, form: "name" | "lower" | "one", english: string) =>
  hasText(`getMore:section.${id}.${form}`) ? tr(`getMore:section.${id}.${form}`) : english;

const SORTS = (): [string, string][] => [["popular", tr("getMore:mostDownloaded")], ["new", tr("getMore:newest")], ["liked", tr("getMore:mostLiked")]];
// Shown until the server sends its own list
const FALLBACK_SECTIONS = (): GbSection[] => [["maps", tr("getMore:maps"), [[5474, tr("getMore:allMaps")]]]];
const NOTES = (): Record<string, string> => ({
  maps: tr("getMore:note.maps"),
  default: tr("getMore:note.replace"),
});
/** A dedicated server can only send players what has a name of its own: maps, and weapon
 *  skins and player models, which go in under new names (servercontent.rs). */
const SERVER_SECTIONS = ["maps", "skins", "players"];
const SERVER_NOTE = () => tr("getMore:note.serverDownload");
type Slots = { map?: string; models?: number; sounds?: number; generic?: number };
type ServerContent = { items: { mod: number; section: string }[]; slots: Slots | null; limit: number; ours: number };
/** Shared by the browser and the lists of what you have, so removing shows on both. */
const removeKey = (section: string, mod: number) => `getmore:${targetKey()}:remove:${section}:${mod}`;
/** Every kind GameBanana's browser has: a page elsewhere opens Get more on one with
 *  go("more", kind). */
const KINDS = ["maps", "skins", "players", "sprays", "sprites", "gui", "sounds"];
/** Where what you have of each kind lives in My library (removing is there too): page, its
 *  focus (Sounds' own tab) and name. */
const LIBRARY = (): [Section, string | undefined, string][] => [["maps", undefined, tr("getMore:maps")], ["skins", undefined, tr("getMore:skinsModels")], ["sounds", "yours", tr("getMore:sounds")]];
const size = (n: number) => (n > 1048576 ? tr("common:units.mb", { n: fmtFixed(n / 1048576, 1) }) : tr("common:units.kb", { n: Math.max(1, Math.round(n / 1024)) }));

/** GameBanana's Counter-Strike 1.6 section: maps, skins, models, sounds and more.
 *  server: for a dedicated server (maps, skins and player models it sends players).
 *  only: just these sections, opened from the page that manages them (a server's Maps or
 *  Skins & models), with a way back there instead of the links to My library.
 *  Your own game's Get more opens on the kind in the nav focus ("skins"), from a page's Get button. */
export function GetMore({ onInstalled: onInstalledProp, server, only, title = tr("getMore:getMore"), back }: { onInstalled: () => void; server?: boolean; only?: string[]; title?: string; back?: { label: string; go: () => void } }) {
  const onInstalled = useStable(onInstalledProp);
  // where Install puts it, named on the button: your game, or the open server (UX audit B, P5)
  const openId = useNav((n) => n.server);
  const serverName = useServers(!!server).data?.servers.find((x) => x.id === openId)?.name;
  const ask = useConfirm();
  const toast = useToast();
  const [section, setSection] = useState(() => {
    const f = useNav.getState().focus;
    return only?.[0] ?? (!server && f && KINDS.includes(f) ? f : "maps");
  });
  const installLabel = server ? (section !== "maps" ? tr("getMore:useOnThisServer") : serverName ? tr("getMore:installOn", { name: serverName }) : tr("getMore:install")) : tr("getMore:installInGame");
  const [sections, setSections] = useState<GbSection[]>(FALLBACK_SECTIONS());
  const [cat, setCat] = useState<number | null>(null);
  const [sort, setSort] = useState("popular");
  const [q, setQ] = useState("");
  const [query, setQuery] = useState("");
  const [items, setItems] = useState<GbItem[]>([]);
  const [page, setPage] = useState(0);
  const [done, setDone] = useState(false);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [open, setOpen] = useState<GbDetails | null>(null);
  const [jobs, setJobs] = useState<GbJob[]>([]);
  const { run, busy } = useActions();
  const key = (what: string) => `getmore:${targetKey()}:${what}`;
  const seenDone = useRef(new Set<string>());
  // a downloaded map can go straight into Play's Start a game form (your own game, not running)
  const allMaps = useMaps().data;
  const gameId = useAppInfo().data?.game?.id;
  const live = !!useGameState().state?.online;
  const startMap = open && !server && !live && gameId && section === "maps" && open.installed ? allMaps?.find((m) => m.mod === open.id && !m.hidden)?.name : undefined;
  const startOn = (name: string) => {
    if (gameId) usePlayDrafts.getState().set(gameId, { map: name });
    setOpen(null);
    useNav.getState().go("play");
  };
  const cats = sections.find((s) => s[0] === section)?.[2] ?? [];
  // a Get button elsewhere: that kind, also when this page is already open
  const focus = useNav((s) => s.focus);
  useEffect(() => {
    if (!focus || only || server || !KINDS.includes(focus)) return;
    useNav.getState().clearFocus();
    if (focus === section) return;
    setSection(focus);
    setCat(null);
    setItems([]);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [focus]);

  // only the newest browse request may fill the grid (searches and tabs change fast)
  const latest = useRef(0);
  // what the last request was (a fresh page or the next one), for Try again
  const lastReset = useRef(true);
  const load = useCallback(
    async (reset: boolean) => {
      const mine = ++latest.current;
      lastReset.current = reset;
      setLoading(true);
      setError("");
      const next = reset ? 1 : page + 1;
      try {
        const r = await getJson<GbPage & { error?: string }>(
          `/api/gb/browse?section=${section}${cat ? `&cat=${cat}` : ""}&sort=${sort}&q=${encodeURIComponent(query)}&page=${next}`,
        );
        if (mine !== latest.current) return;
        if (r.error) throw new Error(r.error);
        setItems((old) => (reset ? r.items : [...old, ...r.items]));
        const allowed = only ?? (server ? SERVER_SECTIONS : null);
        if (r.sections?.length) setSections(allowed ? r.sections.filter((s) => allowed.includes(s[0])) : r.sections);
        setPage(next);
        setDone(r.done || !r.items.length);
      } catch (e) {
        if (mine !== latest.current) return;
        // a new search that failed: the old results aren't its results
        if (reset) setItems([]);
        setError((e as Error).message.includes("Start") || (e as Error).message.includes("game") ? (e as Error).message : tr("getMore:gbUnreachable"));
      } finally {
        if (mine === latest.current) setLoading(false);
      }
    },
    [section, cat, sort, query, page],
  );

  useEffect(() => {
    load(true);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [section, cat, sort, query]);

  // searched on Enter or the Search button only (GameBanana isn't asked on every keystroke);
  // clearing the box goes back to browsing at once
  useEffect(() => {
    if (!q.trim() && query) setQuery("");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [q]);
  const search = () => {
    const t = q.trim();
    if (t === query) load(true);
    else setQuery(t);
  };
  // a new search (or browse) on its way back
  const searching = loading && lastReset.current;

  // install progress
  const first = useRef(true);
  usePoll(async () => {
    const list = await getJson<GbJob[]>("/api/gb/jobs").catch(() => [] as GbJob[]);
    if (!Array.isArray(list)) return;
    setJobs(list);
    // jobs that had already ended before this page opened were announced then
    if (first.current) {
      first.current = false;
      list.filter((j) => j.state === "done" || j.state === "error").forEach((j) => seenDone.current.add(j.id));
      return;
    }
    for (const j of list) {
      if ((j.state === "done" || j.state === "error") && !seenDone.current.has(j.id)) {
        seenDone.current.add(j.id);
        toast(j.message ? serverText(j, "message") : (j.state === "done" ? tr("getMore:installed") : tr("getMore:installFailed")), j.state === "error");
        if (j.state === "done") {
          onInstalled();
          setItems((old) => old.map((m) => (m.id === j.mod ? { ...m, installed: true } : m)));
        }
      }
    }
  }, 1500);

  const details = (id: number, name: string) => run(key(`details:${id}`), async () => {
    // (opening another server meanwhile cancels it: nothing to say then)
    const d = await getJson<GbDetails>(`/api/gb/mod/${id}?section=${section}`).catch((e) => (isAbort(e) ? undefined : null));
    if (d === undefined) return;
    if (d && !(d as unknown as { error?: string }).error) setOpen(d);
    else toast(tr("getMore:detailsFailed"), true);
  }, tr("getMore:openingName", { name }));
  const install = (mod: number, file: number, name: string) => run(key(`install:${mod}:${file}`), async () => {
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/gb/install", { mod, file, section }).catch(() => ({ error: tr("getMore:downloadFailed") }));
    if (r.error) toast(serverText(r), true);
    else {
      toast(tr("getMore:downloading"));
      setOpen(null);
    }
  }, tr("getMore:installingName", { name }));
  const remove = async (mod: number, name: string) => {
    if (!(await ask(tr("getMore:removeAsk", { name, what: section === "maps" ? tr("getMore:mapsDeletedUnknown") : tr("getMore:originalsBack") }), { ok: tr("getMore:remove"), danger: true }))) return;
    await run(removeKey(section, mod), async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/gb/uninstall", { mod, section }).catch(() => ({ error: tr("getMore:removeFailed") }));
      if (r.error) return toast(serverText(r), true);
      toast(tr("getMore:removedName", { name }));
      setOpen(null);
      setItems((old) => old.map((m) => (m.id === mod ? { ...m, installed: false } : m)));
      onInstalled();
    }, tr("getMore:removingName", { name }));
  };

  // one sound preview at a time, straight from the grid
  const player = useRef<HTMLAudioElement | null>(null);
  const [playing, setPlaying] = useState<number | null>(null);
  const preview = (id: number, url: string) => {
    player.current?.pause();
    if (playing === id) return setPlaying(null);
    const a = new Audio(url);
    a.onended = () => setPlaying(null);
    // a pause from the next click rejects play() with AbortError: that's not a failure
    a.play().then(() => setPlaying(id)).catch((e: Error) => e.name !== "AbortError" && toast(tr("getMore:previewFailed"), true));
    player.current = a;
  };
  useEffect(() => () => player.current?.pause(), []);
  useEffect(() => {
    player.current?.pause();
    setPlaying(null);
  }, [section]);

  const active = jobs.filter((j) => !["done", "error"].includes(j.state));
  const jobFor = (mod: number) => active.find((j) => j.mod === mod);
  const jobText = (j: GbJob) => (j.size && (j.got ?? 0) < j.size ? tr("getMore:downloadingPercent", { percent: Math.round(((j.got ?? 0) / j.size) * 100) }) : j.size ? tr("getMore:installing") : tr("getMore:downloading"));
  const label = sections.find((s) => s[0] === section)?.[1] ?? tr("getMore:maps");

  return (
    <div className="stack">
      <div>
        <SectionHead docs="get-more" title={title} note={tr("getMore:fromGameBanana", { more: server ? (section === "maps" ? NOTES().maps : SERVER_NOTE()) : NOTES()[section] ?? NOTES().default })}>
          {back && <button className="btn" onClick={back.go}>{back.label}</button>}
          {ON_THIS_COMPUTER && !isSharedId(targetKey()) && (
            <BusyButton busy={busy(key(`add-file:${section}`))} label={tr("getMore:addFromAFile")} busyLabel={tr("getMore:adding")} onClick={() => run(key(`add-file:${section}`), async () => {
              const r = await addFromFile(section);
              if (!r) return;
              toast(serverText(r, "message"), !r.ok);
              if (r.ok) onInstalled();
            }, tr("getMore:addingFromFile", { what: sectionText(section, "lower", label) }))} />
          )}
        </SectionHead>
        {/* 2.0 onboarding: the AI models and other downloads live in Settings › Downloads & features */}
        {!server && ON_THIS_COMPUTER && (
          <p className="muted small dl-link">
            <button type="button" className="link" onClick={openDownloadsPage}>{tr("downloads:linkGetMore")}</button>
          </p>
        )}
        {/* where from: GameBanana here, things made with Loner-Strike in Community (its browser on
            the same kind); Community's header links back here, so the two read as one place */}
        {!server && !only && ON_THIS_COMPUTER && (
          <div className="source-row">
            <span className="muted">{tr("getMore:source")}</span>
            <Segmented
              label={tr("getMore:source")}
              options={[["gamebanana", tr("getMore:sourceGameBanana")], ["community", <span key="c" title={tr("getMore:sourceCommunityInfo")}>{tr("getMore:sourceCommunity")}</span>]]}
              current="gamebanana"
              onPick={(v) => v === "community" && useNav.getState().go("tools", `community:browse:${COMMUNITY_KIND[section] ?? "all"}`)}
            />
          </div>
        )}
        {server && !only && <SlotsBar />}
        {/* where what's downloaded is: under the heading, so the tabs sit on the search they go with */}
        {!only && !server && (
          <p className="muted small-note">
            {tr("getMore:libraryNote")}{" "}
            {LIBRARY().map(([id, f, name], i) => (
              <span key={id}>
                {i ? (i === LIBRARY().length - 1 ? tr("common:listLastSep") : tr("common:listSep")) : ""}
                <button type="button" className="link inline" onClick={() => useNav.getState().go(id, f)}>{name}</button>
              </span>
            ))}
            .
          </p>
        )}
        {/* GameBanana's AMX Mod X plugins aren't in this catalog: where they go (UX audit B, P8) */}
        {!only && ON_THIS_COMPUTER && !isSharedId(targetKey()) && (
          <p className="muted small-note" data-testid="gb-plugins">
            {tr("getMore:pluginsNote")}{" "}
            <button type="button" className="link inline" onClick={() => showOwnPlugins(!!server)}>{tr(server ? "getMore:pluginsWhereServer" : "getMore:pluginsWhere")}</button>
          </p>
        )}
        {(!only || sections.length > 1) && <div className="chips section-tabs" role="tablist" aria-label={tr("getMore:whatToGet")}>
          {sections.map(([id, name]) => (
            <button key={id} className="chip" role="tab" aria-selected={section === id} onClick={() => {
              // the same tab again keeps what's shown and checks for new
              if (id === section) return void load(true);
              setSection(id);
              setCat(null);
              setItems([]);
            }}>
              {sectionText(id, "name", name)}
            </button>
          ))}
        </div>}
        {active.map((j) => (
          <div className="job" key={j.id}>
            <span>{j.message || j.state}</span>
            {j.size ? <progress max={j.size} value={j.got ?? 0} /> : null}
          </div>
        ))}
        <div className="toolbar">
          <form className="gb-search" role="search" onSubmit={(e) => { e.preventDefault(); search(); }}>
            <input className="search" type="search" aria-label={tr("getMore:searchWhat", { what: sectionText(section, "lower", label) })} placeholder={tr("getMore:searchWhat", { what: sectionText(section, "lower", label) })} value={q} onChange={(e) => setQ(e.target.value)} />
            <BusyButton type="submit" busy={searching && !!query} label={tr("getMore:search")} busyLabel={tr("getMore:searching")} />
          </form>
          {searching && !query && <span className="search-status" role="status"><span className="spinner" aria-hidden="true" />{tr("getMore:loading")}</span>}
          {cats.length > 1 && (
            <select value={cat ?? cats[0][0]} onChange={(e) => setCat(+e.target.value)} aria-label={tr("getMore:type")}>
              {cats.map(([id, name]) => <option key={id} value={id}>{serverText({ m: name, m_key: `content.cat.${section}.c${id}`, m_args: {} }, "m")}</option>)}
            </select>
          )}
          <div className="seg" role="group" aria-label={tr("getMore:sort")}>
            {SORTS().map(([id, l]) => (
              <button key={id} aria-pressed={sort === id} onClick={() => setSort(id)}>{l}</button>
            ))}
          </div>
        </div>
      </div>
      {error && !items.length && !loading && <LoadError text={error} onRetry={() => load(lastReset.current)} />}
      <div className={`maps grid${searching && items.length ? " stale" : ""}`} aria-busy={searching}>
        {items.map((m) => {
          const job = jobFor(m.id);
          return (
            <div key={m.id} className="card-wrap">
              <button className="map-card" aria-busy={busy(key(`details:${m.id}`))} onClick={() => details(m.id, m.name)} title={m.name}>
                <div className="map-pic">
                  {m.image ? (
                    <img src={m.image} alt="" loading="lazy" />
                  ) : (
                    <div className="no-pic" aria-hidden="true">
                      <span className="no-pic-kind">{sectionText(section, "one", label)}</span>
                      <span className="no-pic-name small-name">{m.name}</span>
                    </div>
                  )}
                  {m.installed && !job && !busy(key(`details:${m.id}`)) && <span className="badge">{tr("getMore:installed")}</span>}
                  {job && <span className="badge busy" role="status">{jobText(job)}</span>}
                  {!job && busy(key(`details:${m.id}`)) && <span className="badge busy" role="status"><span className="spinner" aria-hidden="true" />{tr("getMore:opening")}</span>}
                </div>
                <span className="map-label"><bdi>{m.name}</bdi></span>
                <span className="map-sub">{m.author} · ♥ {m.likes}</span>
              </button>
              {m.audio && (
                <div className="card-pic-overlay">
                  <button
                    type="button"
                    className={`play-preview${playing === m.id ? " on" : ""}`}
                    aria-label={playing === m.id ? tr("getMore:stopName", { name: m.name }) : tr("getMore:playName", { name: m.name })}
                    onClick={() => preview(m.id, m.audio!)}
                  >
                    {playing === m.id ? "■" : "▶"}
                  </button>
                </div>
              )}
            </div>
          );
        })}
        {!items.length && !loading && !error && <p className="muted">{tr("getMore:noMatch")}</p>}
        {!items.length && loading && Array.from({ length: 10 }, (_, i) => <div key={i} className="map-card ghost" aria-hidden="true"><div className="map-pic" /><span className="ghost-label" /></div>)}
      </div>
      {!done && items.length > 0 && (
        <div className="row center">
          {error && !loading && <p className="err-text" role="alert">{error}</p>}
          <BusyButton busy={loading} label={error ? tr("getMore:tryAgain") : tr("getMore:showMore")} busyLabel={tr("getMore:loading")} onClick={() => load(error ? lastReset.current : false)} />
        </div>
      )}

      {open && (
        <Sheet className="sheet wide" label={open.name} onClose={() => setOpen(null)}>
          <div className="sheet-pic">{open.images[0] && <img src={open.images[0]} alt="" />}</div>
          <div className="sheet-body">
            <h2>{open.name}</h2>
            <p className="muted">{open.type ? tr("getMore:byAuthorType", { author: open.author, type: open.type }) : tr("getMore:byAuthor", { author: open.author })}</p>
            {open.audio && <audio controls src={open.audio} className="preview" />}
            <p className="gb-text">{open.text}</p>
            <LicenseTerms licence={(open as { licence?: Licence }).licence} />{/* (credits: the terms before download) */}
            {open.installed ? (
              <div className="banner">
                <div>{ON_THIS_COMPUTER ? tr("getMore:installedDone") : tr("getMore:installedDoneRemote")}</div>
                {startMap && <button className="btn primary" onClick={() => startOn(startMap)}>{tr("getMore:startOn", { map: startMap })}</button>}
                {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={busy(removeKey(section, open.id))} label={tr("getMore:remove")} busyLabel={tr("getMore:removing")} onClick={() => remove(open.id, open.name)} />}
              </div>
            ) : (
              <ul className="files">
                {open.files.map((f) => (
                  <li key={f.id}>
                    <div>
                      <span>{f.file} <small>{size(f.size)}</small></span>
                      {f.replaces && f.replaces.length > 0 && (
                        <p className="muted small-note">{f.replaces.length === 1 ? tr("getMore:replacesOne", { file: f.replaces[0] }) : tr(f.replaces.length > 3 ? "getMore:replacesMore" : "getMore:replacesFew", { count: f.replaces.length, list: f.replaces.slice(0, 3).join(", ") })}</p>
                      )}
                      {f.conflicts && f.conflicts.length > 0 && (
                        <p className="err-text small-note">{tr("getMore:conflicts", { list: [...new Set(f.conflicts.map((c) => c.name))].join(", ") })}</p>
                      )}
                      {f.listed === false && <p className="muted small-note">{tr("getMore:checkedAfter")}</p>}
                    </div>
                    {f.virus ? <span className="muted">{tr("getMore:virusFlag")}</span> : f.supported ? (
                      <BusyButton className="btn primary" busy={busy(key(`install:${open.id}:${f.id}`))} disabled={!!jobFor(open.id)} label={jobFor(open.id) ? jobText(jobFor(open.id)!) : installLabel} busyLabel={tr("getMore:installing")} onClick={() => install(open.id, f.id, open.name)} />
                    ) : <span className="muted">{tr("getMore:cantOpen")}</span>}
                  </li>
                ))}
              </ul>
            )}
            <div className="row">
              <a className="btn" href={open.url} target="_blank" rel="noreferrer">{tr("getMore:openOnGamebanana")}</a>
              <button className="btn" onClick={() => setOpen(null)}>{tr("getMore:close")}</button>
            </div>
          </div>
        </Sheet>
      )}
    </div>
  );
}

type Installed = { mod: number; section: string; name: string; author?: string | null; url?: string | null; date?: number; maps?: string[]; files?: number; local?: boolean; server?: boolean; who?: string; on?: boolean; class?: string | null; classes?: string[] | null };
const WHO = (): [string, string][] => [["all", tr("getMore:everyone")], ["ct", tr("getMore:cts")], ["t", tr("getMore:ts")], ["admin", tr("getMore:adminsOnly")]];
/** the stock player classes by name (a player model on a server can be for one of them) */
const CLASS_NAME: Record<string, string> = { urban: "SEAL Team 6", gsg9: "GSG-9", sas: "SAS", gign: "GIGN", spetsnaz: "Spetsnaz", terror: "Phoenix Connexion", leet: "Elite Crew", arctic: "Arctic Avengers", guerilla: "Guerilla Warfare", militia: "Midwest Militia" };

/** What the last map loaded, against the engine's 512-a-kind limit (over it the server stops). */
function SlotsBar() {
  const { t } = useT("getMore");
  const [d, setD] = useState<ServerContent | null>(null);
  useEffect(() => {
    getJson<ServerContent>("/api/servercontent").then(setD).catch(() => setD(null));
  }, []);
  if (!d) return null;
  const s = d.slots;
  if (!s || s.models === undefined) {
    return <p className="muted small-note">{t("precacheNote")}</p>;
  }
  const near = (n?: number) => (n ?? 0) >= d.limit - 32;
  return (
    <p className={`small-note slots-bar${near(s.models) || near(s.sounds) ? " err-text" : " muted"}`}>
      {s.map ? tr("getMore:slotsMap", { map: s.map, models: s.models, sounds: s.sounds, limit: d.limit }) : tr("getMore:slots", { models: s.models, sounds: s.sounds, limit: d.limit })}
      {" "}{near(s.models) || near(s.sounds) ? tr("getMore:slotsNear") : tr("getMore:slotsNote")}
    </p>
  );
}
const SECTION_NAME = (): Record<string, string> => ({ maps: tr("getMore:map"), skins: tr("getMore:weaponSkin"), players: tr("getMore:playerModel"), sounds: tr("getMore:sound"), sprays: tr("getMore:spray"), sprites: tr("getMore:effect"), gui: tr("getMore:hudMenus"), textures: tr("getMore:texturePack") });

/** Everything downloaded into this game, in one place, to remove what you don't want. */
function InstalledList({ onChanged, server, only, empty = tr("getMore:nothingYet") }: { onChanged: () => void; server?: boolean; only?: string[]; empty?: string }) {
  const { t } = useT("getMore");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [list, setList] = useState<Installed[] | null>(null);
  const [failed, setFailed] = useState(false);
  const load = () => {
    setFailed(false);
    return getJson<Installed[]>("/api/gb/installed")
      .then((l) => setList(Array.isArray(l) ? l.filter((it) => !only || only.includes(it.section)) : []))
      .catch((e) => !isAbort(e) && setFailed(true));
  };
  useEffect(() => {
    load();
  }, []);
  const remove = async (it: Installed) => {
    const what = it.section === "maps" ? t("mapsDeleted", { count: it.maps?.length ?? 0 }) : it.server ? t("offNextMap") : t("originalsBack");
    if (!(await ask(t("removeAsk", { name: it.name, what }), { ok: t("remove"), danger: true }))) return;
    await run(removeKey(it.section, it.mod), async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/gb/uninstall", { mod: it.mod, section: it.section }).catch(() => ({ error: t("removeFailed") }));
      if (r.error) return toast(serverText(r), true);
      toast(tr("getMore:removedName", { name: it.name }));
      load();
      onChanged();
    }, tr("getMore:removingName", { name: it.name }));
  };
  const setKey = (it: Installed) => `getmore:${targetKey()}:set:${it.section}:${it.mod}`;
  const setItem = (it: Installed, change: { who?: string; on?: boolean; class?: string }) =>
    run(setKey(it), async () => {
      const r = await postJson<{ ok?: boolean; error?: string }>("/api/servercontent/set", { mod: it.mod, section: it.section, ...change }).catch(() => ({ error: t("saveFailed") }));
      if (r.error) return toast(serverText(r), true);
      toast(t("changedNext", { name: it.name }));
      load();
    }, tr("getMore:savingName", { name: it.name }));
  if (failed && !list) return <LoadError text={t("installedLoadFailed")} onRetry={load} />;
  if (!list) return <Skeleton />;
  if (!list.length) return <p className="muted">{empty}</p>;
  return (
    <>
    {!ON_THIS_COMPUTER && <p className="muted small-note">{t("computerOnly")}</p>}
    <ul className="people installed-list">
      {list.map((it) => (
        <li key={`${it.section}:${it.mod}`}>
          <div className="person">
            <span className="person-name">
              {it.name}
              <i className="role-badge">{SECTION_NAME()[it.section] ?? it.section}</i>
            </span>
            <span className="person-sub">
              {it.local ? t("addedFromAFile") : it.author ? tr("getMore:byAuthor", { author: it.author }) : ""}
              {it.maps?.length ? ` · ${it.maps.length > 3 ? tr("getMore:mapCount", { count: it.maps.length }) : it.maps.join(", ")}` : ""}
              {it.date ? tr("getMore:addedOn", { date: fmtDate(it.date * 1000, { day: "numeric", month: "short", year: "numeric" }) }) : ""}
            </span>
          </div>
          <div className="row">
            {server && it.server && (
              <>
                <select aria-label={t("whoSees", { name: it.name })} value={it.class ? `class:${it.class}` : it.who ?? "all"} disabled={busy(setKey(it))} onChange={(e) => {
                  const v = e.target.value;
                  setItem(it, v.startsWith("class:") ? { class: v.slice(6) } : { who: v });
                }}>
                  {WHO().map(([w, l]) => <option key={w} value={w}>{l}</option>)}
                  {(it.classes?.length ?? 0) > 0 && (
                    <optgroup label={t("oneClass")}>
                      {it.classes!.map((c) => <option key={c} value={`class:${c}`}>{t("classOnly", { name: CLASS_NAME[c] ?? c })}</option>)}
                    </optgroup>
                  )}
                </select>
                <Switch on={it.on !== false} label={it.on !== false ? tr("getMore:nameOn", { name: it.name }) : tr("getMore:nameOff", { name: it.name })} disabled={busy(setKey(it))} onChange={(v) => setItem(it, { on: v })} />
              </>
            )}
            {it.url && <a className="btn" href={it.url} target="_blank" rel="noreferrer">{t("openOnGamebanana")}</a>}
            {ON_THIS_COMPUTER && <BusyButton className="btn danger" busy={busy(removeKey(it.section, it.mod))} label={t("remove")} busyLabel={t("removing")} onClick={() => remove(it)} />}
          </div>
        </li>
      ))}
    </ul>
    </>
  );
}

/** A server's weapon skins and player models: what it uses, who sees each, and the map's
 *  model and sound count against the engine's limit. Getting more opens the browser. */
/** What you have of some kinds of GameBanana content in your own game, with Remove on each
 *  and a way to get more of that kind (Get more, opened on it): a chip per kind when there's
 *  more than one. */
const KIND_NAMES = (): Record<string, string> => ({ skins: tr("getMore:weaponSkins"), players: tr("getMore:playerModels"), sprays: tr("getMore:section.sprays.name"), sprites: tr("getMore:effects"), gui: tr("getMore:hudMenus"), sounds: tr("getMore:sounds"), textures: tr("getMore:section.textures.name") });
export function MyContent({ kinds, title, note, empty, extra, docs }: { kinds: string[]; title: string; note: string; empty: string; /** shown under the heading (Skins & models: Skin Studio) */ extra?: ReactNode; /** its docs section (SectionHead) */ docs?: string }) {
  const { t } = useT("getMore");
  const [kind, setKind] = useState<string>(kinds.length > 1 ? "all" : kinds[0]);
  const these = kind === "all" ? kinds : [kind];
  const name = kind === "all" ? title.toLowerCase() : KIND_NAMES()[kind]?.toLowerCase() ?? kind;
  // Get more, on this kind (Back comes back here)
  const shop = () => useNav.getState().go("more", these[0]);
  return (
    <div className="stack">
      {/* the heading, its filter and note together (as Get more and Maps have them), then the list */}
      <div>
        <SectionHead docs={docs} title={title} note={note}>
          <button className="btn" onClick={shop}>{tr("getMore:getName", { name })}</button>
        </SectionHead>
        {kinds.length > 1 && (
          <div className="chips" role="group" aria-label={t("show")}>
            {["all", ...kinds].map((k) => (
              <button key={k} className="chip" aria-pressed={kind === k} onClick={() => setKind(k)}>{k === "all" ? tr("getMore:all") : KIND_NAMES()[k] ?? k}</button>
            ))}
          </div>
        )}
      </div>
      {extra}
      <InstalledList key={kind} only={these} onChanged={() => {}} empty={empty} />
    </div>
  );
}

/** Skin Studio from Skins & models: a cross-link (the studio says Back to Skins & models) */
function OpenSkinStudio() {
  const ask = useConfirm();
  return <button className="btn" onClick={() => void crossGo("tools:skins", ask)}>{tr("skins:openStudio")}</button>;
}

export function MySkins() {
  const { t } = useT("getMore");
  return (
    <MyContent
      kinds={["skins", "players", "sprays", "sprites", "gui"]}
      docs="skins"
      title={t("skinsModels")}
      note={t("skins.note")}
      empty={t("skins.none")}
      extra={
        <div className="banner row">
          <span>{tr("skins:makeOwnHint")}</span>
          <OpenSkinStudio />
        </div>
      }
    />
  );
}

export function ServerSkins() {
  const { t } = useT("getMore");
  const [shop, setShop] = useState<string | null>(null);
  // a new list after the browser, for what was added there
  const [seen, setSeen] = useState(0);
  if (shop) {
    return (
      <GetMore
        server
        only={[shop]}
        title={shop === "skins" ? t("getWeaponSkins") : t("getPlayerModels")}
        back={{ label: t("skins.back"), go: () => { setShop(null); setSeen((n) => n + 1); } }}
        onInstalled={() => {}}
      />
    );
  }
  return (
    <div className="stack">
      <div>
        <SectionHead docs="server-skins" title={t("skinsModels")} note={t("skins.noteServer")}>
          <span className="row">
            <button className="btn" onClick={() => setShop("skins")}>{t("getWeaponSkins")}</button>
            <button className="btn" onClick={() => setShop("players")}>{t("getPlayerModels")}</button>
          </span>
        </SectionHead>
        <SlotsBar />
        <p className="muted small-note">{t("modesKeepModels")}</p>
        <LeftOutNotice />
      </div>
      <InstalledList
        key={seen}
        server
        only={["skins", "players"]}
        onChanged={() => {}}
        empty={t("skins.noneServer")}
      />
    </div>
  );
}
