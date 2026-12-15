import { useEffect, useMemo, useRef, useState } from "react";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { BusyButton, SectionHead, Sheet, Skeleton, useConfirm, useToast } from "../ui";
import { DiscordButton } from "./DiscordButton";
import { tr, serverText } from "../i18n";

/** Find servers, after Steam's old server browser: Internet (the Loner-Strike server list,
 *  the servers hosts chose to share), Favorites, History and LAN. Every server is asked from
 *  this computer, so the latency is yours. */

type Tab = "internet" | "favorites" | "history" | "lan";
type Info = { name: string; map: string; game: string; players: number; bots: number; max_players: number; password: boolean; secure: boolean };
type Row = { address: string; info: Info | null; ping: number | null; answered: boolean; last_played?: number };
type Player = { name: string; score: number; time: number };
type Sort = { key: "name" | "game" | "players" | "bots" | "map" | "ping" | "last"; down: boolean };
type Filters = { game: "" | "cstrike" | "czero"; map: string; people: boolean; notFull: boolean; noPassword: boolean; ping: number };

const TABS = (): [Tab, string][] => ([["internet", tr("serverBrowser:tabs.internet")], ["favorites", tr("serverBrowser:tabs.favorites")], ["history", tr("serverBrowser:tabs.history")], ["lan", "LAN"]]);
const GAMES = (): Record<string, string> => ({ cstrike: "Counter-Strike", czero: tr("serverBrowser:games.conditionZero") });
const PINGS = [0, 50, 100, 150, 250];
const NO_FILTERS: Filters = { game: "", map: "", people: false, notFull: false, noPassword: false, ping: 0 };
const EMPTY = (): Record<Tab, string> => ({
  internet: tr("serverBrowser:empty.noServersAreOnThe"),
  favorites: tr("serverBrowser:empty.noFavoritesYetAddA"),
  history: tr("serverBrowser:empty.serversYouJoinFromHere"),
  lan: tr("serverBrowser:empty.noGamesFoundOnYour"),
});

const humans = (i: Info) => i.players - i.bots;
const ago = (unix: number) => {
  const m = Math.round((Date.now() / 1000 - unix) / 60);
  return m < 1 ? tr("serverBrowser:ago.justNow") : m < 60 ? tr("serverBrowser:ago.min", { count: m }) : m < 1440 ? tr("serverBrowser:ago.h", { count: Math.round(m / 60) }) : tr("serverBrowser:ago.d", { count: Math.round(m / 1440) });
};

export function ServerBrowser() {
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const [tab, setTab] = useState<Tab>("internet");
  const [lists, setLists] = useState<Partial<Record<Tab, Row[]>>>({});
  const [errors, setErrors] = useState<Partial<Record<Tab, string>>>({});
  const [favorites, setFavorites] = useState<string[]>([]);
  const [picked, setPicked] = useState<string | null>(null);
  const [sort, setSort] = useState<Sort>({ key: "players", down: true });
  const [filters, setFilters] = useState<Filters>(NO_FILTERS);
  const [showFilters, setShowFilters] = useState(false);
  const [details, setDetails] = useState<string | null>(null);
  const [adding, setAdding] = useState(false);
  const loading = busy(`browser:${tab}`);
  const asked = useRef<Set<Tab>>(new Set());

  const refresh = (t: Tab = tab) =>
    run(`browser:${t}`, async () => {
      type Reply = { servers?: Row[]; favorites?: string[]; error?: string };
      const r = await getJsonAt<Reply>(`/api/browser/list?tab=${t}`, null).catch((): Reply => ({ error: tr("serverBrowser:serverInfo.couldntReachTheApp") }));
      setLists((l) => ({ ...l, [t]: r.servers ?? [] }));
      setErrors((e) => ({ ...e, [t]: r.error ?? "" }));
      if (r.favorites) setFavorites(r.favorites);
    }, t === "lan" ? tr("serverBrowser:serverBrowser.lookingForGamesOnYour") : tr("serverBrowser:serverBrowser.askingTheServers"));

  // each tab asks its servers the first time it's opened
  useEffect(() => {
    if (!ON_THIS_COMPUTER || asked.current.has(tab)) return;
    asked.current.add(tab);
    refresh(tab);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [tab]);

  const rows = lists[tab] ?? [];
  const shown = useMemo(() => {
    const ok = (r: Row) => {
      const i = r.info;
      if (!i) return !(filters.game || filters.map || filters.people || filters.notFull || filters.noPassword || filters.ping);
      if (filters.game && i.game !== filters.game) return false;
      if (filters.map && !i.map.toLowerCase().includes(filters.map.trim().toLowerCase())) return false;
      if (filters.people && humans(i) === 0) return false;
      if (filters.notFull && i.players >= i.max_players) return false;
      if (filters.noPassword && i.password) return false;
      if (filters.ping && (r.ping === null || r.ping > filters.ping)) return false;
      return true;
    };
    const key = (r: Row): string | number => {
      const i = r.info;
      switch (sort.key) {
        case "name": return (i?.name ?? r.address).toLowerCase();
        case "game": return i?.game ?? "";
        case "players": return i ? humans(i) * 100 + i.players : -1;
        case "bots": return i ? i.bots : -1;
        case "map": return i?.map.toLowerCase() ?? "";
        case "ping": return r.ping ?? 99999;
        case "last": return r.last_played ?? 0;
      }
    };
    return rows.filter(ok).sort((a, b) => {
      const [x, y] = [key(a), key(b)];
      const c = x < y ? -1 : x > y ? 1 : 0;
      return sort.down ? -c : c;
    });
  }, [rows, filters, sort]);
  const row = rows.find((r) => r.address === picked) ?? null;
  const isFavorite = !!picked && favorites.includes(picked);

  const connect = (r: Row, password = "") =>
    run("browser:connect", async () => {
      type Reply = { ok?: boolean; error?: string; need_restart_game?: boolean };
      const send = (restart: boolean) => postJson<Reply>("/api/browser/connect", { address: r.address, password, game: r.info?.game ?? "cstrike", restart }).catch((): Reply => ({ error: tr("serverBrowser:serverInfo.couldntReachTheApp") }));
      let res = await send(false);
      // a game open outside Steam can't be told to join: it's closed only once the person says so
      if (res.need_restart_game) {
        if (!(await ask(tr("serverBrowser:serverBrowser.restartToJoin", { server: r.info?.name ?? r.address }), { ok: tr("serverBrowser:serverBrowser.restartAndJoin"), danger: true }))) return;
        res = await send(true);
      }
      if (res.error) return toast(serverText({ ...res }), true);
      toast(tr("serverBrowser:serverBrowser.joining", { server: r.info?.name ?? r.address }));
      setDetails(null);
    }, tr("serverBrowser:serverBrowser.joiningBusy", { server: r.info?.name ?? r.address }));
  // a password-protected server asks for it in its info window first
  const join = (r: Row) => (r.info?.password ? setDetails(r.address) : connect(r));

  const favorite = (address: string, on: boolean) =>
    run("browser:favorite", async () => {
      type Reply = { favorites?: string[]; error?: string };
      const res = await postJson<Reply>("/api/browser/favorite", { address, on }).catch((): Reply => ({ error: tr("serverBrowser:serverInfo.couldntReachTheApp") }));
      if (res.error) return toast(serverText({ ...res }), true);
      if (res.favorites) setFavorites(res.favorites);
      toast(on ? tr("serverBrowser:serverBrowser.addedToFavorites") : tr("serverBrowser:serverBrowser.removedFromFavorites"));
      // the Favorites tab asks again the next time it's open
      asked.current.delete("favorites");
      if (tab === "favorites") refresh("favorites");
    }, on ? tr("serverBrowser:serverBrowser.addingToFavorites") : tr("serverBrowser:serverBrowser.removingFromFavorites"));

  if (!ON_THIS_COMPUTER) {
    return (
      <div className="stack">
        <h2>{tr("serverBrowser:serverBrowser.findServers")}</h2>
        <p className="muted">{tr("serverBrowser:serverBrowser.findServersIsOnThe")}</p>
      </div>
    );
  }

  const head = (key: Sort["key"], label: string, cls: string) => (
    <button type="button" role="columnheader" className={cls} aria-sort={sort.key === key ? (sort.down ? "descending" : "ascending") : "none"} onClick={() => setSort((s) => ({ key, down: s.key === key ? !s.down : key === "players" || key === "bots" || key === "last" }))}>
      {label}
      {sort.key === key && <span aria-hidden="true">{sort.down ? " ▾" : " ▴"}</span>}
    </button>
  );
  const hidden = rows.length - shown.length;

  return (
    <div className="stack browser">
      <SectionHead
        docs="find-servers"
        title={tr("serverBrowser:serverBrowser.findServers")}
        note={tr("serverBrowser:serverBrowser.serversOtherLonerStrikePlayers")}
      >
        <DiscordButton />
      </SectionHead>
      <div className="browser-window">
        <div className="browser-tabs" role="tablist" aria-label={tr("serverBrowser:serverBrowser.serverLists")}>
          {TABS().map(([id, label]) => (
            <button key={id} type="button" role="tab" aria-selected={tab === id} onClick={() => { setTab(id); setPicked(null); }}>{label}</button>
          ))}
        </div>
        <div className="browser-table" role="grid" aria-label={tr("serverBrowser:tableLabel", { tab: TABS().find((t) => t[0] === tab)![1] })} aria-busy={loading}>
          <div className={`browser-row head${tab === "history" ? " with-last" : ""}`} role="row">
            <span className="c-lock" role="columnheader" aria-label={tr("serverBrowser:serverBrowser.password")}><Lock /></span>
            <span className="c-vac" role="columnheader" aria-label={tr("serverBrowser:serverBrowser.valveAntiCheat")}><Shield /></span>
            {head("name", tr("serverBrowser:serverBrowser.servers"), "c-name")}
            {head("game", tr("serverBrowser:serverBrowser.game"), "c-game")}
            {head("players", tr("serverBrowser:serverBrowser.players"), "c-players")}
            {head("bots", tr("serverBrowser:serverBrowser.bots"), "c-bots")}
            {head("map", tr("serverBrowser:serverBrowser.map"), "c-map")}
            {head("ping", tr("serverBrowser:serverBrowser.latency"), "c-ping")}
            {tab === "history" && head("last", tr("serverBrowser:serverBrowser.lastPlayed"), "c-last")}
          </div>
          {/* a click on empty space, or Escape, lets go of the picked server */}
          <div className="browser-body" onClick={(e) => { if (e.target === e.currentTarget) setPicked(null); }} onKeyDown={(e) => { if (e.key === "Escape") setPicked(null); }}>
            {loading && rows.length === 0 ? (
              <div className="browser-note"><Skeleton rows={3} /></div>
            ) : errors[tab] ? (
              <p className="browser-note err-text">{errors[tab]}</p>
            ) : shown.length === 0 ? (
              <p className="browser-note">{rows.length ? tr("serverBrowser:serverBrowser.noServersMatchTheFilters") : EMPTY()[tab]}</p>
            ) : (
              shown.map((r) => {
                const i = r.info;
                return (
                  <div
                    key={r.address}
                    role="row"
                    tabIndex={0}
                    aria-selected={picked === r.address}
                    className={`browser-row${r.answered ? "" : " quiet"}${tab === "history" ? " with-last" : ""}`}
                    onClick={() => setPicked(r.address)}
                    onDoubleClick={() => join(r)}
                    onKeyDown={(e) => { if (e.key === "Enter") join(r); }}
                  >
                    <span className="c-lock" role="gridcell">{i?.password && <Lock label={tr("serverBrowser:serverBrowser.password")} />}</span>
                    <span className="c-vac" role="gridcell">{i?.secure && <Shield label={tr("serverBrowser:serverBrowser.valveAntiCheat")} />}</span>
                    <span className="c-name" role="gridcell" title={r.address}><bdi>{i?.name || r.address}</bdi></span>
                    <span className="c-game" role="gridcell">{i ? GAMES()[i.game] ?? i.game : ""}</span>
                    <span className="c-players" role="gridcell" title={i ? tr("serverBrowser:serverBrowser.peopleOfSlots", { count: humans(i), slots: i.max_players }) : undefined}>{i ? `${humans(i)} / ${i.max_players}` : ""}</span>
                    <span className="c-bots" role="gridcell">{i ? i.bots : ""}</span>
                    <span className="c-map" role="gridcell"><bdi>{i?.map ?? ""}</bdi></span>
                    <span className="c-ping" role="gridcell">{r.answered && r.ping !== null ? tr("serverBrowser:serverBrowser.ms", { ping: r.ping }) : r.answered ? "" : tr("serverBrowser:serverBrowser.noReply")}</span>
                    {tab === "history" && <span className="c-last" role="gridcell">{r.last_played ? ago(r.last_played) : ""}</span>}
                  </div>
                );
              })
            )}
          </div>
        </div>

        {showFilters && <FilterBar filters={filters} setFilters={setFilters} />}

        <div className="browser-bar">
          <button type="button" className="btn small" aria-expanded={showFilters} onClick={() => setShowFilters((v) => !v)}>{showFilters ? tr("serverBrowser:serverBrowser.hideFilters") : tr("serverBrowser:serverBrowser.changeFilters")}</button>
          <span className="muted small-note browser-count" role="status">
            {loading ? (tab === "lan" ? tr("serverBrowser:serverBrowser.lookingOnYourNetwork") : tr("serverBrowser:serverBrowser.askingTheServers")) : `${tr("serverBrowser:count", { count: shown.length })}${hidden ? tr("serverBrowser:hidden", { count: hidden }) : ""}`}
          </span>
          <div className="row browser-actions">
            {tab === "favorites" && <button type="button" className="btn small" onClick={() => setAdding(true)}>{tr("serverBrowser:addServer.addAServer")}</button>}
            {picked && (
              <BusyButton className="btn small" busy={busy("browser:favorite")} label={isFavorite ? tr("serverBrowser:serverBrowser.removeFromFavorites") : tr("serverBrowser:addServer.addToFavorites")} busyLabel={tr("serverBrowser:serverBrowser.saving")} onClick={() => favorite(picked, !isFavorite)} />
            )}
            <button type="button" className="btn small" disabled={!row} onClick={() => row && setDetails(row.address)}>{tr("serverBrowser:serverBrowser.serverInfo")}</button>
            <BusyButton className="btn small" busy={loading} label={tr("serverBrowser:serverBrowser.refreshAll")} busyLabel={tr("serverBrowser:serverInfo.refreshing")} onClick={() => refresh()} />
            <BusyButton className="btn primary small" busy={busy("browser:connect")} disabled={!row} label={tr("serverBrowser:serverBrowser.join")} busyLabel={tr("serverBrowser:serverInfo.joining")} onClick={() => row && join(row)} />
          </div>
        </div>
      </div>

      {details && (
        <ServerInfo
          address={details}
          row={rows.find((r) => r.address === details)}
          onClose={() => setDetails(null)}
          onConnect={connect}
          joining={busy("browser:connect")}
          // what it just said goes in the list too, so the two agree
          onFresh={(info, ping) => setLists((l) => ({ ...l, [tab]: (l[tab] ?? []).map((r) => (r.address === details ? { ...r, info, ping, answered: true } : r)) }))}
        />
      )}
      {adding && <AddServer onClose={() => setAdding(false)} onAdd={(a) => { setAdding(false); favorite(a, true); }} />}
    </div>
  );
}

function FilterBar({ filters, setFilters }: { filters: Filters; setFilters: (f: Filters) => void }) {
  const set = (p: Partial<Filters>) => setFilters({ ...filters, ...p });
  return (
    <div className="browser-filters">
      <label className="field">
        <span>{tr("serverBrowser:filterBar.game")}</span>
        <select value={filters.game} onChange={(e) => set({ game: e.target.value as Filters["game"] })}>
          <option value="">{tr("serverBrowser:filterBar.all")}</option>
          <option value="cstrike">{tr("serverBrowser:filterBar.counterStrike")}</option>
          <option value="czero">{tr("serverBrowser:filterBar.conditionZero")}</option>
        </select>
      </label>
      <label className="field">
        <span>{tr("serverBrowser:filterBar.map")}</span>
        <input className="search" value={filters.map} onChange={(e) => set({ map: e.target.value })} placeholder="de_dust2" spellCheck={false} />
      </label>
      <label className="field">
        <span>{tr("serverBrowser:filterBar.latency")}</span>
        <select value={filters.ping} onChange={(e) => set({ ping: Number(e.target.value) })}>
          {PINGS.map((p) => <option key={p} value={p}>{p ? tr("serverBrowser:filterBar.lessThanMs", { ping: p }) : tr("serverBrowser:filterBar.all")}</option>)}
        </select>
      </label>
      <div className="browser-checks">
        <label><input type="checkbox" checked={filters.people} onChange={(e) => set({ people: e.target.checked })} /> {tr("serverBrowser:filterBar.hasPeoplePlaying")}</label>
        <label><input type="checkbox" checked={filters.notFull} onChange={(e) => set({ notFull: e.target.checked })} /> {tr("serverBrowser:filterBar.serverNotFull")}</label>
        <label><input type="checkbox" checked={filters.noPassword} onChange={(e) => set({ noPassword: e.target.checked })} /> {tr("serverBrowser:filterBar.noPassword")}</label>
      </div>
    </div>
  );
}

/** Server info, like Steam's: the details and who's on, asked again on Refresh. */
function ServerInfo({ address, row, onClose, onConnect, joining, onFresh }: { address: string; row?: Row; onClose: () => void; onConnect: (r: Row, password?: string) => void; joining: boolean; onFresh: (info: Info, ping: number) => void }) {
  type Reply = { info?: Info; ping?: number; players?: Player[] | null; error?: string };
  const [d, setD] = useState<Reply | null>(null);
  const [password, setPassword] = useState("");
  const { run, busy } = useActions();
  const load = () =>
    run(`browser:info:${address}`, async () => {
      const r = await getJsonAt<Reply>(`/api/browser/server?address=${encodeURIComponent(address)}`, null).catch((): Reply => ({ error: tr("serverBrowser:serverInfo.couldntReachTheApp") }));
      setD(r);
      if (r.info && r.ping !== undefined) onFresh(r.info, r.ping);
    }, tr("serverBrowser:serverInfo.askingTheServer"));
  useEffect(() => {
    load();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [address]);
  const info = d?.info ?? row?.info ?? null;
  const time = (s: number) => (s >= 3600 ? `${Math.floor(s / 3600)}:${String(Math.floor((s % 3600) / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}` : `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`);
  return (
    <Sheet label={tr("serverBrowser:serverInfo.serverInfo", { server: info?.name ?? address })} onClose={onClose} className="sheet wide">
      <div className="sheet-body stack">
        <h2>{info?.name ?? address}</h2>
        {d?.error && <p className="err-text">{serverText(d)}</p>}
        <dl className="browser-facts">
          <div className="wide"><dt>{tr("serverBrowser:serverInfo.address")}</dt><dd className="scroll-x">{address}</dd></div>
          {info && <div><dt>{tr("serverBrowser:serverInfo.game")}</dt><dd>{GAMES()[info.game] ?? info.game}</dd></div>}
          {info && <div><dt>{tr("serverBrowser:serverInfo.map")}</dt><dd>{info.map}</dd></div>}
          {info && <div><dt>{tr("serverBrowser:serverInfo.players")}</dt><dd>{humans(info)} / {info.max_players}</dd></div>}
          {info && <div><dt>{tr("serverBrowser:serverInfo.bots")}</dt><dd>{info.bots}</dd></div>}
          {d?.ping !== undefined && <div><dt>{tr("serverBrowser:serverInfo.latency")}</dt><dd>{tr("serverBrowser:serverInfo.ms", { ping: d.ping })}</dd></div>}
          {info && <div><dt>{tr("serverBrowser:serverInfo.valveAntiCheat")}</dt><dd>{info.secure ? tr("serverBrowser:serverInfo.secure") : tr("serverBrowser:serverInfo.notSecure")}</dd></div>}
        </dl>
        {/* (a server that didn't answer has nobody to list: the error above says it, no empty table) */}
        {!(d?.error && !(d.players ?? []).length) && <div className="browser-table">
          <div className="browser-row head players-row" role="row">
            <span role="columnheader">{tr("serverBrowser:serverInfo.playerName")}</span><span role="columnheader">{tr("serverBrowser:serverInfo.score")}</span><span role="columnheader">{tr("serverBrowser:serverInfo.time")}</span>
          </div>
          <div className="browser-body short">
            {!d ? <div className="browser-note"><Skeleton rows={2} /></div> : (d.players ?? []).length === 0 ? (
              <p className="browser-note">{tr("serverBrowser:serverInfo.nobodysOnRightNow")}</p>
            ) : (
              d.players!.map((p, n) => (
                <div key={`${p.name}:${n}`} className="browser-row players-row" role="row">
                  <span role="gridcell"><bdi>{p.name}</bdi></span><span role="gridcell">{p.score}</span><span role="gridcell">{time(p.time)}</span>
                </div>
              ))
            )}
          </div>
        </div>}
        {info?.password && (
          <label className="field">
            <span>{tr("serverBrowser:serverInfo.password")}</span>
            <input className="search" type="password" value={password} onChange={(e) => setPassword(e.target.value)} autoComplete="off" spellCheck={false} />
          </label>
        )}
        <div className="row">
          <BusyButton className="btn primary" busy={joining} disabled={!info || (info.password && !password.trim())} label={tr("serverBrowser:serverInfo.join")} busyLabel={tr("serverBrowser:serverInfo.joining")} onClick={() => onConnect(row ?? { address, info, ping: d?.ping ?? null, answered: !!d?.info }, password)} />
          <BusyButton className="btn" busy={busy(`browser:info:${address}`)} label={tr("serverBrowser:serverInfo.refresh")} busyLabel={tr("serverBrowser:serverInfo.refreshing")} onClick={load} />
          <button type="button" className="btn" onClick={onClose}>{tr("serverBrowser:serverInfo.close")}</button>
        </div>
      </div>
    </Sheet>
  );
}

function AddServer({ onClose, onAdd }: { onClose: () => void; onAdd: (address: string) => void }) {
  const [text, setText] = useState("");
  const ok = /^[A-Za-z0-9.-]+(:\d{1,5})?$/.test(text.trim().replace(/^steam:\/\/connect\//, ""));
  return (
    <Sheet label={tr("serverBrowser:addServer.addAServer")} onClose={onClose}>
      <form className="sheet-body stack" onSubmit={(e) => { e.preventDefault(); if (ok) onAdd(text.trim()); }}>
        <h2>{tr("serverBrowser:addServer.addAServer")}</h2>
        <label className="field">
          <span>{tr("serverBrowser:addServer.serverAddress")}</span>
          <input className="search" autoFocus value={text} onChange={(e) => setText(e.target.value)} placeholder={tr("serverBrowser:addServer.playExampleComOr1")} spellCheck={false} autoComplete="off" />
          <small>{tr("serverBrowser:addServer.thePortIs27015Unless")}</small>
        </label>
        <div className="row">
          <button type="submit" className="btn primary" disabled={!ok}>{tr("serverBrowser:addServer.addToFavorites")}</button>
          <button type="button" className="btn" onClick={onClose}>{tr("serverBrowser:addServer.cancel")}</button>
        </div>
      </form>
    </Sheet>
  );
}

function Lock({ label }: { label?: string }) {
  return (
    <svg width="9" height="11" viewBox="0 0 9 11" role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : true}>
      <path d="M2 5V3.2a2.5 2.5 0 0 1 5 0V5h1v6H1V5zm1.2 0h2.6V3.2a1.3 1.3 0 0 0-2.6 0z" fill="currentColor" />
    </svg>
  );
}

function Shield({ label }: { label?: string }) {
  return (
    <svg width="10" height="11" viewBox="0 0 10 11" role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : true}>
      <path d="M5 0l5 1.8v3.4C10 8 7.8 10 5 11 2.2 10 0 8 0 5.2V1.8z" fill="currentColor" />
    </svg>
  );
}
