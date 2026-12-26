import { memo, useDeferredValue, useEffect, useMemo, useState } from "react";
import { addFromFile, currentTarget, getJsonAt, isSharedId, ON_THIS_COMPUTER, postJson, targetKey, useActions, useStable, withTarget } from "../api";
import { useAppInfo, useMaps, useServers, useSetupJob, waitForSetupJob } from "../queries";
import { useNav } from "../store";
import { usePlayDrafts } from "../stores/playDraft";
import type { MapInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Sheet, Switch, useCommand, useConfirm, useToast } from "../ui";
import { ReadyForBots } from "./tools/common/ReadyForBots";
import { JobProgress } from "./JobProgress";
import { CommunityChip, communityMap, useCommunity, useOrigins } from "./tools/community/chip";
import { MenuButton } from "./tools/common/Menu";
import { CATS, CopyFromGame, CopyToServers } from "./MapCopy";
import { tr, useT, serverList, serverText } from "../i18n";

/** A reply's sentences (`lines`, each translated), or its `message` when it has none */
const linesText = (r: object | null | undefined) => {
  const lines = serverList(r, "lines");
  return lines.length ? lines.join(" ") : serverText(r, "message");
};
import { remixUpdates, type RemixUpdate } from "./tools/editor/compileApi"; // Parity A

/** Where a map came from and whether it's hidden or new to the bots: one menu, so the chips stay about map types. */
const SHOW = (): [string, string][] => [
  ["all", tr("maps:allMaps")], ["stock", tr("maps:cameWithTheGame")], ["download", tr("maps:downloaded")], ["added", tr("maps:addedByYou")],
  ["nonav", tr("maps:card.notLearned")], ["hidden", tr("maps:hidden")],
  ["community", tr("maps:fromCommunity")], ["mine", tr("maps:madeByMe")], // (community: origins, from Tools > Community)
];
const TEACH_INFO = () => tr("maps:teach.how");
const RELEARN_INFO = () => tr("maps:teach.relearnNote");
const SEND_INFO = () => tr("maps:card.sendNav");
const SHOW_INFO = () => tr("maps:hiddenNote");
const SORTS = (): [string, string][] => [["name", tr("maps:aToZ")], ["name-desc", tr("maps:zToA")], ["played", tr("maps:recentlyPlayed")], ["favs", tr("maps:favoritesFirst")], ["type", tr("maps:byType")], ["source", tr("maps:downloadedFirst")]];
const SOURCE_ORDER = ["download", "added", "stock"];
const SOURCE = () => ({ stock: tr("maps:cameWithTheGame"), download: tr("maps:origin.gamebanana"), added: tr("maps:addedByYou"), server: tr("maps:origin.joined") });
/** Where a map came from: one added with "Add a map file" is filed as a download (with a negative mod) but is yours. */
const sourceOf = (m: MapInfo): MapInfo["source"] => (m.source === "download" && (m.mod ?? 0) < 0 ? "added" : m.source);
/** A map only in the other game's folder that this game can't load: a Condition Zero map
 *  in Counter-Strike 1.6 (Condition Zero loads 1.6's maps too). */
const cantLoad = (m: MapInfo) => (!!m.other && m.otherGame === "Condition Zero") || !!m.broken;
/** What a map from the other game's folder says about itself: short on its card, whole on its sheet. */
const otherNote = (m: MapInfo): [string, string] =>
  m.otherGame === "Condition Zero"
    ? [tr("maps:forConditionZero"), tr("maps:origin.czOnly")]
    : [m.otherGame ? tr("maps:origin.fromGame", { game: m.otherGame }) : tr("maps:origin.fromOther"), tr("maps:origin.cs16")];
/** Cards drawn at first: a few thousand at once makes the page slow; the rest come with Show more. */
const PAGE = 150;

/** One collator for every map sort: localeCompare builds a new one on each call. */
export const COLLATOR = new Intl.Collator();

/** What a map without a screenshot shows: its type and name, like a map-loading screen. */
export function NoPicture({ name }: { name: string }) {
  const i = name.indexOf("_");
  const kind = i > 0 && i <= 5 ? name.slice(0, i) : "";
  return (
    <div className="no-pic" aria-hidden="true">
      {kind && <span className="no-pic-kind">{kind}</span>}
      <span className="no-pic-name">{kind ? name.slice(i + 1) : name}</span>
    </div>
  );
}

/** A map's card. Memoised: the Maps page has hundreds of them, so the handlers take the
 *  map instead of being made per card, and a card only redraws when its own map changes. */
export const MapCard = memo(function MapCard({ map, onClick, current, onFav, selected, originalUpdated, tag }: { map: MapInfo; onClick: (map: MapInfo) => void; current?: boolean; onFav?: (map: MapInfo) => void; selected?: boolean; originalUpdated?: boolean; tag?: string }) {
  useT("maps"); // (memo: re-render on a language change)
  // the picture can fail while the app is still looking for one: a newer answer in the
  // map list (thumb changes) tries again, with ?v= so the browser doesn't reuse the 404
  const [brokenFor, setBrokenFor] = useState<MapInfo["thumb"] | undefined>(undefined);
  const broken = brokenFor === map.thumb;
  const cm = communityMap(useCommunity(), map.name); // (community chip)
  const mine = useOrigins()?.maps[map.name.toLowerCase()]?.kind === "mine"; // (origin: a map you made)
  const card = (
    <button className={`map-card${selected ? " selected" : ""}`} onClick={() => onClick(map)} aria-current={current ? "true" : undefined} aria-pressed={selected === undefined ? undefined : selected} title={map.title || map.name}>
      <div className={`map-pic${map.thumb === "radar" ? " radar" : ""}`}>
        {(map.thumb !== "radar" || broken) && <NoPicture name={map.name} />}
        {map.thumb && !broken && <img src={withTarget(`/thumb/${encodeURIComponent(map.name)}.png?v=${map.thumb}`)} alt="" loading="lazy" onError={() => setBrokenFor(map.thumb)} />}
        {!onFav && map.fav && <span className="fav-star" aria-label={tr("maps:favorite")}>★</span>}
      </div>
      <span className="map-label"><bdi>{map.name}</bdi></span>
      {tag && <span className="map-sub"><span className="map-tag">{tag}</span></span>}
      {map.other && <span className="map-sub" title={otherNote(map)[1]}>{otherNote(map)[0]}</span>}
      {cm && <span className="map-sub" title={cm.author ? tr("maps:fromCommunityBy", { name: cm.name, author: cm.author }) : tr("maps:fromCommunityName", { name: cm.name })}>{cm.author ? tr("maps:communityBy", { author: cm.author }) : tr("maps:community")}</span>}
      {!cm && mine && <span className="map-sub" title={tr("maps:card.madeByMe")}>{tr("maps:madeByMe")}</span>}
      {originalUpdated && <span className="map-sub" title={tr("maps:card.originalUpdated")}>{tr("maps:originalUpdated")}</span>}
    </button>
  );
  if (!onFav) return card;
  // the star is its own button next to the card's, laid over the picture
  return (
    <div className="card-wrap">
      {card}
      <div className="card-pic-overlay">
        <button
          type="button"
          className={`fav-toggle${map.fav ? " on" : ""}`}
          aria-label={map.fav ? tr("maps:fav.removeNamed", { name: map.name }) : tr("maps:fav.addNamed", { name: map.name })}
          title={map.fav ? tr("maps:removeFromFavorites") : tr("maps:addToFavorites")}
          onClick={() => onFav(map)}
        >
          {map.fav ? "★" : "☆"}
        </button>
      </div>
    </div>
  );
});

/** `current`: the map being played; `live`: a game is running to change maps on. Not the
 *  whole game state, which is new every 2 seconds. */
/** getMore: a server's way to the map browser. Your own game's Get maps opens Get more on maps
 *  (Back comes back here). */
export function Maps({ current: currentMap, live, maps, loading, reload: reloadProp, refresh: refreshProp, getMore }: { current?: string; live: boolean; maps: MapInfo[]; loading?: boolean; reload: () => void; refresh: () => void; getMore?: () => void }) {
  const { t } = useT("maps");
  const reload = useStable(reloadProp);
  const refresh = useStable(refreshProp);
  const ask = useConfirm();
  const run = useCommand(refresh);
  const toast = useToast();
  const go = useNav((s) => s.go);
  const getMaps = currentTarget() ? getMore : () => go("more", "maps");
  const game = useAppInfo().data?.game?.id;
  /** No game running: the map goes into Play's Start a game form, and Play opens. */
  const startOn = (name: string) => {
    if (game) usePlayDrafts.getState().set(game, { map: name });
    setPicked(null);
    go("play");
  };
  // only for the error state and Try again: the list itself comes from the caller
  const mapsQ = useMaps();
  const isLoading = loading ?? mapsQ.isLoading;
  const [cat, setCat] = useState("all");
  const [show, setShow] = useState("all");
  const community = useCommunity(); // (community: chips and the From Community filter)
  // Parity A: your remixes whose original was updated in Community (the list the app has; your game only)
  const [remixUpd, setRemixUpd] = useState<RemixUpdate[]>([]);
  useEffect(() => {
    if (currentTarget()) return;
    let live = true;
    void remixUpdates().then((r) => live && setRemixUpd(r.updates ?? []));
    return () => {
      live = false;
    };
  }, []);
  const updOf = (name: string) => remixUpd.find((u) => u.map.toLowerCase() === name.toLowerCase());
  const origins = useOrigins(); // (origin: the Made by me filter)
  const [q, setQ] = useState("");
  // typing stays quick: the list filters a moment behind the box
  const search = useDeferredValue(q);
  const [sort, setSortRaw] = useState(() => {
    try {
      return localStorage.getItem("ls.mapSort") || "name";
    } catch {
      return "name";
    }
  });
  // how many cards to draw: back to one page as soon as the filters change (in the same
  // render, so a big list never draws at the old limit first)
  const filterKey = `${cat}|${show}|${search}|${sort}`;
  const [lim, setLim] = useState({ key: filterKey, n: PAGE });
  const limit = lim.key === filterKey ? lim.n : PAGE;
  const setLimit = (n: number) => setLim({ key: filterKey, n });
  const setSort = (v: string) => {
    setSortRaw(v);
    try {
      localStorage.setItem("ls.mapSort", v);
    } catch {
      /* private window */
    }
  };
  const [picked, setPicked] = useState<MapInfo | null>(null);
  const { run: once, busy } = useActions();
  const key = (what: string) => `maps:${targetKey()}:${what}`;
  const changeMap = (name: string) => once(key("change"), () => run("gm_map", [name]), t("changingTo", { name }));
  const current = currentMap?.toLowerCase();

  // teaching bots maps: this computer's own game only (from its window or the owner's phone)
  const canTeach = !currentTarget();
  // copying a map file to a server: from the computer's window only
  const canCopy = ON_THIS_COMPUTER && canTeach;
  const [picking, setPicking] = useState(false);
  const [chosen, setChosen] = useState<Set<string>>(() => new Set());
  const [relearn, setRelearn] = useState(false);
  // copying maps between your game and servers: on the computer only
  const server = currentTarget();
  // a server a friend shared with you: maps come from GameBanana there, not from this computer
  const shared = isSharedId(server);
  const serversQ = useServers(ON_THIS_COMPUTER);
  const serverList = serversQ.data?.servers ?? [];
  const hasServers = serverList.some((s) => s.ready);
  const serverName = serverList.find((s) => s.id === server)?.name ?? "this server";
  const [copyMap, setCopyMap] = useState<string | null>(null);
  const [copyFrom, setCopyFrom] = useState(false);
  const jobQ = useSetupJob();
  const learning = jobQ.data?.state === "running" && jobQ.data.kind === "navlearn";
  const togglePick = useStable((m: MapInfo) => !cantLoad(m) && setChosen((c) => {
    const n = new Set(c);
    if (n.has(m.name)) n.delete(m.name);
    else n.add(m.name);
    return n;
  }));
  const stopPicking = () => {
    setPicking(false);
    setChosen(new Set());
  };
  const teach = () => once(key("learn"), async () => {
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/navs/learn", { maps: [...chosen], relearn }).catch(() => ({ error: t("unreachable") }));
    if (r.error) return toast(serverText(r), true);
    stopPicking();
    const j = await waitForSetupJob();
    const res = await getJsonAt<{ result?: { message?: string } | null }>("/api/navs/learn", null).catch(() => null);
    const msg = linesText(res?.result);
    if (!j) toast(t("teach.lostTrack"), true);
    else if (j.state === "done") toast(msg || t("teach.done"));
    else toast(msg || serverText(j) || t("teach.failed"), true);
    reload();
  }, t("teach.busy"));
  const stopTeaching = () => once(key("learn-stop"), async () => {
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/navs/learn/stop").catch(() => ({ error: t("unreachable") }));
    if (r.error) toast(serverText(r), true);
  }, t("stopping"));
  const sendNav = (name: string) => once(key(`send:${name}`), async () => {
    type Sent = { ok?: boolean; error?: string; message?: string; sent?: number };
    const r = await postJson<Sent>("/api/navs/send", { map: name }).catch((): Sent => ({ error: t("unreachable") }));
    if (r.error) return toast(serverText(r), true);
    toast(r.message ? linesText(r) : t("sent"));
  }, tr("maps:sendingNav", { name }));

  // the other game's maps (a Condition Zero map in CS 1.6, a CS 1.6 map in Condition
  // Zero) only show when asked for
  const otherGame = maps.find((m) => m.other)?.otherGame;
  const shows = otherGame ? [...SHOW(), ["other", t("otherGameMaps", { game: otherGame })] as [string, string]] : SHOW();
  const shown = useMemo(() => {
    const query = search.trim().toLowerCase();
    let list = show === "other" ? maps.filter((m) => m.other) : maps.filter((m) => !m.other && (show === "hidden" ? m.hidden : !m.hidden));
    if (show === "nonav") list = list.filter((m) => !m.nav);
    else if (show === "community") list = list.filter((m) => !!communityMap(community, m.name));
    else if (show === "mine") list = list.filter((m) => origins?.maps[m.name.toLowerCase()]?.kind === "mine");
    else if (show === "stock" || show === "download" || show === "added") list = list.filter((m) => sourceOf(m) === show);
    if (cat === "fav") list = list.filter((m) => m.fav);
    else if (cat === "recent") list = list.filter((m) => m.recent >= 0).sort((a, b) => a.recent - b.recent);
    else if (cat !== "all") list = list.filter((m) => m.cat === cat);
    if (query) list = list.filter((m) => `${m.name} ${m.title ?? ""} ${m.by}`.toLowerCase().includes(query));
    if (cat !== "recent") {
      const byName = (a: MapInfo, b: MapInfo) => COLLATOR.compare(a.name, b.name);
      const played = (m: MapInfo) => (m.recent >= 0 ? m.recent : 1e9);
      const order: Record<string, (a: MapInfo, b: MapInfo) => number> = {
        name: byName,
        "name-desc": (a, b) => byName(b, a),
        played: (a, b) => played(a) - played(b) || byName(a, b),
        favs: (a, b) => Number(b.fav) - Number(a.fav) || byName(a, b),
        type: (a, b) => COLLATOR.compare(a.cat, b.cat) || byName(a, b),
        source: (a, b) => SOURCE_ORDER.indexOf(sourceOf(a)) - SOURCE_ORDER.indexOf(sourceOf(b)) || byName(a, b),
      };
      list = [...list].sort(order[sort] ?? byName);
    }
    return list;
  }, [maps, cat, show, search, sort, community, origins]);
  // other filters start from the top again

  const remove = async (map: MapInfo) => {
    if (!map.mod) return;
    const others = (map.pack ?? []).filter((n) => n.toLowerCase() !== map.name.toLowerCase());
    const msg = others.length
      ? t(others.length > 6 ? "removePackAskMore" : "removePackAsk", { name: map.name, pack: map.modName ?? t("aPack"), count: others.length, list: others.slice(0, 6).join(", ") })
      : t("removeAsk", { name: map.name });
    if (!(await ask(msg, { ok: t("remove"), danger: true }))) return;
    await once(key(`remove:${map.mod}`), async () => {
      const r = await postJson<{ ok?: boolean; error?: string; maps?: string[] }>("/api/gb/uninstall", { mod: map.mod, section: "maps" }).catch((): { ok?: boolean; error?: string; maps?: string[] } => ({ error: t("removeFailed") }));
      if (r.error) return toast(serverText(r), true);
      toast(tr("maps:removedNames", { names: (r.maps ?? [map.name]).join(", ") }));
      setPicked(null);
      reload();
    }, tr("maps:removingName", { name: map.name }));
  };

  const flag = (map: MapInfo, f: "fav" | "hidden", on: boolean) => once(key(`flag:${f}:${map.name}`), async () => {
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/mapflag", { flag: f, map: map.name, on }).catch(() => ({ error: t("saveFailed") }));
    if (r.error) return toast(serverText(r), true);
    if (f === "hidden") toast(on ? t("nowHidden", { name: map.name }) : t("backInList", { name: map.name }));
    if (f === "fav") toast(on ? tr("maps:fav.added", { name: map.name }) : tr("maps:fav.removed", { name: map.name }));
    setPicked(null);
    reload();
  }, f === "fav" ? (on ? tr("maps:fav.adding", { name: map.name }) : tr("maps:fav.removing", { name: map.name })) : on ? tr("maps:hidingNamed", { name: map.name }) : tr("maps:showingNamed", { name: map.name }));

  // the same function for every card, so the cards' memo holds
  const toggleFav = useStable((m: MapInfo) => flag(m, "fav", !m.fav));

  return (
    <div className="stack">
      <div>
        <SectionHead docs="maps" title={t("maps")} note={live ? t("hint.playNow") : currentTarget() ? t("hint.startServer") : t("hint.start")}>
          {canTeach && !picking && (
            <span className="row">
              <BusyButton busy={learning || busy(key("learn"))} label={t("teach.title")} busyLabel={t("botsAreLearning")} onClick={() => setPicking(true)} />
              <Info text={TEACH_INFO()} />
            </span>
          )}
          {/* one Get maps: GameBanana (Get maps & more) or made with Loner-Strike (Community); a server's only from GameBanana */}
          {getMaps && (currentTarget() || !ON_THIS_COMPUTER ? (
            <button className="btn" onClick={getMaps}>{t("getMaps")}</button>
          ) : (
            <MenuButton label={<>{t("getMaps")} ▾</>} icon={false} items={[
              { label: t("fromGameBanana"), onClick: getMaps },
              { label: t("fromCommunity"), onClick: () => go("tools", "community:browse:map") },
            ]} />
          ))}
          {ON_THIS_COMPUTER && server && !shared && (
            <button className="btn" onClick={() => setCopyFrom(true)}>{t("copyFromGame")}</button>
          )}
          {ON_THIS_COMPUTER && !shared && (
            <BusyButton busy={busy(key("add-file"))} label={t("addAMapFile")} busyLabel={t("adding")} onClick={() => once(key("add-file"), async () => {
              const r = await addFromFile("maps");
              if (r) toast(serverText(r, "message"), !r.ok);
              if (r?.ok) reload();
            }, t("addingFile"))} />
          )}
          <span className="random-map" title={live ? undefined : t("hint.startGame")}>
            <BusyButton busy={busy(key("change"))} disabled={!live} label={t("randomMap")} busyLabel={t("changing")} onClick={() => {
              const pool = shown.filter((m) => !m.hidden && !m.other && m.name.toLowerCase() !== current);
              if (!live) return;
              if (!pool.length) return toast(t("noOtherMatch"), true);
              changeMap(pool[Math.floor(Math.random() * pool.length)].name);
            }} />
          </span>
        </SectionHead>
        <div className="toolbar">
          <input className="search maps-search" type="search" aria-label={t("searchMaps")} placeholder={t("searchPlaceholder")} value={q} onChange={(e) => setQ(e.target.value)} />
          <label className="sort">
            <span>{t("show")}</span>
            <select value={show} onChange={(e) => setShow(e.target.value)}>
              {shows.map(([id, label]) => <option key={id} value={id}>{label}</option>)}
            </select>
          </label>
          <Info text={SHOW_INFO()} />
          <label className="sort">
            <span>{t("sort")}</span>
            <select value={sort} onChange={(e) => setSort(e.target.value)} disabled={cat === "recent"}>
              {SORTS().map(([id, label]) => <option key={id} value={id}>{label}</option>)}
            </select>
          </label>
          {/* (after Sort, so the filters Show and Sort sit together) */}
          <div className="chips" role="group" aria-label={t("mapType")}>
            {CATS().map(([id, label]) => (
              <button key={id} className="chip" aria-pressed={cat === id} onClick={() => setCat(id)}>{label}</button>
            ))}
          </div>
        </div>
      </div>
      {canTeach && learning && (
        <div className="panel stack-tight">
          <JobProgress title={t("teach.busy")} onEnd={() => reload()} />
          <div className="row">
            <BusyButton className="btn" busy={busy(key("learn-stop"))} label={t("stop")} busyLabel={t("stopping")} onClick={stopTeaching} />
            <span className="muted small-note">{t("teach.stopNote")}</span>
          </div>
        </div>
      )}
      {canTeach && picking && (
        <div className="panel stack-tight">
          <h3>{t("teach.title")}</h3>
          <p className="muted measure">{t("pickBelow")} {chosen.size ? t("picked", { count: chosen.size }) : t("teach.nonePicked")}</p>
          <div className="row">
            <button className="btn" onClick={() => setChosen(new Set(shown.filter((m) => !m.nav && !m.other).map((m) => m.name)))}>{t("teach.pickUnknown")}</button>
            <button className="btn" disabled={!chosen.size} onClick={() => setChosen(new Set())}>{t("clear")}</button>
          </div>
          <div className="setting">
            <span className="name">{t("reLearn")}<Info text={RELEARN_INFO()} /></span>
            <Switch on={relearn} label={t("teach.relearn")} onChange={setRelearn} />
          </div>
          <div className="row">
            <BusyButton className="btn primary" busy={busy(key("learn"))} disabled={!chosen.size || learning} label={t("teach.start")} busyLabel={t("starting")} onClick={teach} />
            <button className="btn" onClick={stopPicking}>{t("cancel")}</button>
          </div>
        </div>
      )}
      {!maps.length && mapsQ.isError && !isLoading ? (
        <LoadError text={t("loadFailed")} onRetry={() => void mapsQ.refetch()} />
      ) : !maps.length && !isLoading ? (
        <div className="panel">
          <h3>{t("noMapsYet")}</h3>
          <p className="muted measure">
            {currentTarget()
              ? t("empty.server")
              : t("empty.game")}
          </p>
          {getMaps && <div className="row"><button className="btn primary" onClick={getMaps}>{t("getMaps")}</button></div>}
        </div>
      ) : (
        <div className="maps grid">
          {shown.slice(0, limit).map((m) => (
            picking
              ? <MapCard key={m.name} map={m} selected={chosen.has(m.name)} onClick={togglePick} />
              : <MapCard key={m.name} map={m} current={m.name.toLowerCase() === current} onClick={setPicked} onFav={toggleFav} originalUpdated={!!updOf(m.name)} />
          ))}
          {!shown.length && (maps.length ? <p className="muted">{t("noMapsMatch")} <button type="button" className="link inline" onClick={() => { setQ(""); setCat("all"); setShow("all"); }}>{t("showAllMaps")}</button></p> : Array.from({ length: 10 }, (_, i) => <div key={i} className="map-card ghost" aria-hidden="true"><div className="map-pic" /><span className="ghost-label" /></div>))}
        </div>
      )}
      {shown.length > limit && (
        <div className="row center">
          <button className="btn" onClick={() => setLimit(limit + PAGE * 2)}>{t("showMore", { count: shown.length - limit })}</button>
        </div>
      )}

      {picked && (
        <Sheet label={picked.name} onClose={() => setPicked(null)}>
          <div className={`sheet-pic${picked.thumb === "radar" ? " radar" : ""}`}>
            {picked.thumb !== "radar" && <NoPicture name={picked.name} />}
            {picked.thumb && <img src={withTarget(`/thumb/${encodeURIComponent(picked.name)}.png?v=${picked.thumb}`)} alt="" onError={(e) => (e.currentTarget.style.display = "none")} />}
          </div>
          <div className="sheet-body">
            <h2 className="map-title"><bdi>{picked.name}</bdi></h2>
            <p className="muted">
              {picked.title && picked.title !== picked.name ? `${picked.title} · ` : ""}
              {picked.by !== "Other" ? t("byAuthor", { author: picked.by }) : ""} <CommunityChip chip={communityMap(community, picked.name)} />
              {!picked.nav && t("notLearnedSuffix")}
            </p>
            <p className="muted">
              {SOURCE()[sourceOf(picked)]}
              {picked.source === "download" && (picked.mod ?? 0) > 0 && picked.modName ? `: ${picked.modName}` : ""}
              {picked.pack && picked.pack.length > 1 ? ` ${t("packOf", { count: picked.pack.length })}` : ""}
            </p>
            {picked.other && <p className="muted">{otherNote(picked)[1]}.</p>}
            {(() => {
              const u = updOf(picked.name);
              return u ? (
                <p className="muted" data-testid="remix-updated">
                  {t("remixUpdated", { original: u.original })}{" "}
                  <a href={u.url} target="_blank" rel="noreferrer">{t("seeWhatChanged")}</a> {t("yourMapStays")}
                </p>
              ) : null;
            })()}
            {!live && currentTarget() && !cantLoad(picked) && <p className="muted">{t("card.startServer")}</p>}
            {picked.broken && <p className="err-text" data-testid="map-broken">{picked.broken}</p>}
            {!live && !currentTarget() && picked.hidden && !picked.broken && <p className="muted">{t("card.hiddenNote")}</p>}
            <div className="row">
              {cantLoad(picked) ? null : live ? (
                <BusyButton className="btn primary" busy={busy(key("change"))} label={t("playName", { name: picked.name })} busyLabel={t("changing")} onClick={() => { setPicked(null); changeMap(picked.name); }} />
              ) : (
                !currentTarget() && !picked.hidden && <button className="btn primary" onClick={() => startOn(picked.name)}>{t("startOn", { map: picked.name })}</button>
              )}
              <BusyButton busy={busy(key(`flag:fav:${picked.name}`))} label={picked.fav ? t("removeFromFavorites") : t("addToFavorites")} busyLabel={t("saving")} onClick={() => flag(picked, "fav", !picked.fav)} />
              {!picked.broken && <BusyButton busy={busy(key(`flag:hidden:${picked.name}`))} label={picked.hidden ? t("showAgain") : t("hide")} busyLabel={picked.hidden ? t("showing") : t("hiding")} onClick={() => flag(picked, "hidden", !picked.hidden)} />}
              {canTeach && picked.nav && (
                <span className="row">
                  <BusyButton busy={busy(key(`send:${picked.name}`))} label={t("sendToServers")} busyLabel={t("sending")} onClick={() => sendNav(picked.name)} />
                  <Info text={SEND_INFO()} />
                </span>
              )}
              {canCopy && hasServers && !picked.broken && (
                <button className="btn" onClick={() => { setCopyMap(picked.name); setPicked(null); }}>{t("copyToAServer")}</button>
              )}
              {/* look inside it (Tools is on this computer only, and reads your own game's maps) */}
              {ON_THIS_COMPUTER && !currentTarget() && !picked.other && (
                <button className="btn" onClick={() => { go("tools", `map:${picked.name}`); setPicked(null); }}>{t("openInTools")}</button>
              )}
              {ON_THIS_COMPUTER && picked.source === "download" && picked.mod && (
                <BusyButton className="btn danger" busy={busy(key(`remove:${picked.mod}`))} label={t("remove")} busyLabel={t("removing")} onClick={() => remove(picked)} />
              )}
              <button className="btn" onClick={() => setPicked(null)}>{t("close")}</button>
            </div>
            {/* 2.0 (P5): what bots have for it, under the actions (your own game's maps; the tools read those) */}
            {ON_THIS_COMPUTER && !currentTarget() && !picked.other && !picked.broken && <ReadyForBots map={picked.name} onOpen={() => setPicked(null)} />}
          </div>
        </Sheet>
      )}
      {canCopy && copyMap && <CopyToServers map={copyMap} onClose={() => setCopyMap(null)} />}
      {ON_THIS_COMPUTER && server && copyFrom && <CopyFromGame server={server} name={serverName} onClose={() => setCopyFrom(false)} onDone={reload} />}
    </div>
  );
}
