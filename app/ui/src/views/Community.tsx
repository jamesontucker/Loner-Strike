import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { sharedRole } from "../queries";
import { MatchMode, NeedsSetup } from "./MatchMode";
import { getJson, isAbort, isSharedId, ON_THIS_COMPUTER, postJson, targetKey, useActions, useQueuedSave } from "../api";
import { queryClient } from "../queries";
import type { AppInfo } from "../types";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, Switch, useConfirm, useToast } from "../ui";
import { useDirty } from "../store";
import { ck, failed, OFFLINE, STEAMID, MuteControl, type Data, type Err, type FilterMode, type Settings, type Gag } from "./MuteControl";
import { ShareList } from "./ShareList";
import { BanList, PlayerHistory } from "./Admins";
import { takeSub, TabLink } from "./goto";
import { ShareButton } from "../share/ShareButton";
import { card } from "../share/cards";
import { tr, Trans, serverText, fmtDate, fmtNumber, fmtFixed, fmtPercent } from "../i18n";

type StatRow = {
  pos: number;
  rank: number;
  name: string;
  auth: string;
  steam: boolean;
  k: number;
  d: number;
  kd: number;
  hs: number;
  hs_pct: number;
  acc: number;
  shots: number;
  hits: number;
  dmg: number;
  tk: number;
  time: number;
  body: { head: number; chest: number; stomach: number; arms: number; legs: number };
  bomb: { planted: number; exploded: number; defused: number; defusing: number };
};
type Stats = { players: StatRow[]; bots_hidden: number; updated: number; reset_pending: boolean; csx: boolean; rank_by: number; online: boolean; has_file: boolean };
type ChatLine = { t: number; id: string; name: string; team: string; scope: string; status: string; text: string };
type Report = { t: number; from_id: string; from: string; about_id: string; about: string; map: string; reason: string; done: boolean };
/** Common English swearing, for a quick start. The host can change it. */
const STARTER = ["fuck", "fucking", "shit", "bitch", "cunt", "asshole", "bastard", "motherfucker", "retard", "faggot", "nigger", "whore", "slut"];

type Tab = "stats" | "matches" | "chat" | "reports" | "mod" | "bans" | "history";
const MOD_TABS = (): [Tab, string][] => ([["reports", tr("moderation:modTabs.reports")], ["chat", tr("moderation:modTabs.chatLog")], ["mod", tr("moderation:modTabs.mutesFilter")], ["bans", tr("moderation:modTabs.bans")], ["history", tr("moderation:modTabs.playerHistory")]]);
const STAT_TABS = (): [Tab, string][] => ([["stats", tr("moderation:statsTab.statsRanks")], ["matches", tr("moderation:statsTab.matches")]]);
/** Which part of the page: a server's Moderation or Stats tab, or both (your own game). */
export type CommunityPart = "moderation" | "stats" | "all";
const HEAD = (): Record<CommunityPart, [string, string]> => ({
  moderation: [tr("moderation:head.moderation"), tr("moderation:head.playerReportsTheChatLog")],
  stats: [tr("moderation:head.stats"), tr("moderation:head.playerStatsAndRanksAnd")],
  all: [tr("moderation:head.moderation"), tr("moderation:head.playerReportsTheChatLog2")],
});

function clockTime(t: number) {
  const d = new Date(t * 1000);
  const today = new Date();
  const time = fmtDate(d, { hour: "2-digit", minute: "2-digit" });
  return d.toDateString() === today.toDateString() ? time : `${fmtDate(d, { day: "numeric", month: "short" })} ${time}`;
}

function played(s: number) {
  if (!s) return "-";
  if (s < 3600) return tr("common:units.min", { n: Math.max(1, Math.round(s / 60)) });
  const h = Math.floor(s / 3600);
  return h < 100 ? tr("common:units.hMin", { h, min: Math.round((s % 3600) / 60) }) : tr("common:units.h", { n: h });
}

/** The game's clock now (seconds): its time when the data came in, counted on locally.
 *  Re-renders every 30 seconds so "time left" counts down. */
function useGameNow(d: Data) {
  const [, tick] = useState(0);
  const at = useMemo(() => Date.now(), [d.now]);
  useEffect(() => {
    const t = setInterval(() => tick((n) => n + 1), 30000);
    return () => clearInterval(t);
  }, []);
  return d.now + (Date.now() - at) / 1000;
}
/** Mutes that haven't run out yet. */
const activeGags = (d: Data, now: number) => d.gags.filter((g) => !g.until || g.until > now);

function left(until: number, now: number) {
  if (!until) return tr("moderation:left.untilRemoved");
  const m = Math.max(1, Math.ceil((until - now) / 60));
  if (m < 60) return tr("moderation:timeLeft.min", { minutes: m });
  if (m < 1440 * 2) return tr("moderation:timeLeft.hMin", { hours: Math.floor(m / 60), minutes: m % 60 });
  return tr("moderation:timeLeft.days", { count: Math.round(m / 1440) });
}

const settingKey = (s: Partial<Settings>) => ck(`settings:${Object.keys(s).join(",")}`);
const SAVING = (): Record<keyof Settings, string> => ({
  filter: tr("moderation:saving.savingTheSwearFilter"),
  words: tr("moderation:saving.savingTheWordList"),
  chatlog: tr("moderation:saving.savingTheChatLogSetting"),
  reports: tr("moderation:saving.savingTheReportsSetting"),
  stats_bots: tr("moderation:saving.savingTheStatsSetting"),
});

const teamClass = (t: string) => (t === "T" ? "t" : t === "CT" ? "ct" : "");

/** Moderation (reports, the chat log, mutes and the swear filter, bans, player history) and
 *  stats (ranks, 5v5 matches), for the game or server being managed. */
export function Community({ target, part = "all" }: { target: string; part?: CommunityPart }) {
  const ask = useConfirm();
  const [d, setD] = useState<Data | null>(null);
  // unsaved changes on the open tab (the swear filter's word list)
  const dirty = useRef(false);
  const [anyDirty, setAnyDirty] = useState(false);
  const markDirty = useCallback((v: boolean) => {
    dirty.current = v;
    setAnyDirty(v);
  }, []);
  // a server's tab bar asks too
  useDirty("community", anyDirty);
  const [error, setError] = useState("");
  const [chatQuery, setChatQuery] = useState("");
  // 5v5 matches isn't a Moderator's
  const tabs = (part === "moderation" ? MOD_TABS() : part === "stats" ? STAT_TABS() : [...MOD_TABS(), ...STAT_TABS()]).filter(([id]) => id !== "matches" || sharedRole() !== "moderator");
  const [tab, setTabRaw] = useState<Tab>(() => {
    // opened from a link elsewhere (Bans, say)
    const asked = takeSub(tabs.map(([id]) => id));
    if (asked && tabs.some(([id]) => id === asked)) return asked;
    try {
      const t = localStorage.getItem(`ls.communityTab.${part}`) as Tab;
      return tabs.some(([id]) => id === t) ? t : tabs[0][0];
    } catch {
      return tabs[0][0];
    }
  });
  const setTab = async (t: Tab) => {
    if (t === tab) return;
    if (dirty.current && !(await ask(tr("moderation:community.leaveWithoutSavingYourChanges"), { ok: tr("moderation:community.leave") }))) return;
    dirty.current = false;
    setTabRaw(t);
    try {
      localStorage.setItem(`ls.communityTab.${part}`, t);
    } catch {
      /* private window */
    }
  };

  const reload = useCallback(() => {
    getJson<Data | Err>("/api/community")
      .then((r) => (failed(r) ? setError(serverText(r)) : (setD(r), setError(""))))
      .catch((e) => !isAbort(e) && setError(tr("moderation:get.couldntReachTheApp")));
  }, []);

  useEffect(() => {
    setD(null);
    setError("");
    reload();
    // mutes run out: check again every minute
    const every = setInterval(() => !document.hidden && reload(), 60000);
    return () => clearInterval(every);
  }, [target, reload]);

  // a failed reload keeps the page; the error only replaces it before anything loaded
  const head = <SectionHead docs="moderation" title={HEAD()[part][0]} note={HEAD()[part][1]} />;
  if (!d)
    return (
      <div className="stack narrow community">
        {head}
        {error ? <LoadError text={error} onRetry={() => (setError(""), reload())} /> : <Skeleton rows={6} />}
      </div>
    );
  const gagCount = activeGags(d, d.now).length;

  const showChat = (q: string) => {
    setChatQuery(q);
    setTab("chat");
  };

  return (
    <div className="stack narrow community">
      {head}
      {!d.plugin && (
        <NeedsSetup text={tr("moderation:community.thisGameIsMissingThe")} after={tr("moderation:savedUntilThen")} />
      )}
      {/* (one section, as a Moderator's Stats: no tab bar of one) */}
      {tabs.length > 1 && <div className="chips admin-tabs" role="tablist" aria-label={tr("moderation:sectionsOf", { area: HEAD()[part][0] })}>
        {tabs.map(([id, label]) => (
          <button key={id} role="tab" className="chip" aria-selected={tab === id} onClick={() => setTab(id)}>
            {label}
            {id === "reports" && d.open_reports > 0 && <i className="tab-n">{d.open_reports}</i>}
            {id === "mod" && gagCount > 0 && <i className="tab-n">{gagCount}</i>}
          </button>
        ))}
      </div>}
      {tab === "stats" && <StatsTab key={`stats-${target}`} d={d} setD={setD} />}
      {tab === "matches" && <MatchMode key={`match-${target}`} target={target} />}
      {tab === "chat" && <ChatTab key={`chat-${target}`} d={d} setD={setD} initial={chatQuery} />}
      {tab === "reports" && <ReportsTab key={`rep-${target}`} d={d} setD={setD} reload={reload} showChat={showChat} />}
      {tab === "mod" && <ModTab key={`mod-${target}`} d={d} setD={setD} reload={reload} onDirty={markDirty} />}
      {tab === "bans" && <BanList key={`bans-${target}`} />}
      {tab === "history" && <PlayerHistory key={`seen-${target}`} />}
    </div>
  );
}

type SetData = (d: Data) => void;

/** For pages that refresh by themselves: an error is shown once, not on every refresh. */
function usePollError() {
  const toast = useToast();
  const last = useRef<string | null>(null);
  return useCallback(
    (error: string | null) => {
      if (error && error !== last.current) toast(error, true);
      last.current = error;
    },
    [toast],
  );
}

/** Saves a change of settings; the reply is the new state. */
function useSettings(d: Data, setD: SetData) {
  const toast = useToast();
  const queue = useQueuedSave<Settings>();
  const { run } = useActions();
  return async (s: Partial<Settings>, done?: string) => {
    let ok = false;
    await run(settingKey(s), async () => {
      const r = await queue(d.settings, (cur) => ({ ...cur, ...s }), (full) => postJson<Data | Err>("/api/community/settings", full).catch(() => OFFLINE));
      if (failed(r)) return toast(serverText({ ...r }), true);
      setD(r);
      if (done) toast(done);
      ok = true;
    }, SAVING()[Object.keys(s)[0] as keyof Settings] ?? tr("moderation:modTab.saving"));
    return ok;
  };
}

/** Bans for good (asks first); a Moderator's for a week. */
function useBan() {
  const ask = useConfirm();
  const toast = useToast();
  const { run } = useActions();
  return async (id: string, name: string) => {
    if (!STEAMID.test(id)) return toast(tr("moderation:useBan.onlyPlayersWithASteamid"), true);
    const mod = sharedRole() === "moderator";
    const lift = isSharedId(targetKey()) ? tr("moderation:useBan.anAdminOrTheOwner") : tr("moderation:useBan.youCanLiftItUnder");
    if (!(await ask(tr(mod ? "moderation:useBan.banWeek" : "moderation:useBan.banGood", { player: name || id, note: mod ? tr("moderation:useBan.aTimedBanAlsoEnds") : lift }), { ok: tr("moderation:useBan.ban"), danger: true }))) return;
    await run(ck(`ban:${id}`), async () => {
      const r = await postJson<{ error?: string }>("/api/admins/ban", { id, minutes: mod ? 10080 : 0 }).catch(() => OFFLINE);
      if (failed(r)) toast(serverText({ ...r }), true);
      else toast(tr("moderation:useBan.isBanned", { player: name || id }));
    }, tr("moderation:useBan.banning", { player: name || id }));
  };
}

/** A Ban button for one player, busy while that ban is sent. */
function BanButton({ id, name, label = tr("moderation:banButton.ban") }: { id: string; name: string; label?: string }) {
  const ban = useBan();
  const { busy } = useActions();
  return <BusyButton className="btn danger" busy={busy(ck(`ban:${id}`))} label={label} busyLabel={tr("moderation:banButton.banning")} onClick={() => ban(id, name)} />;
}

// ---- stats ------------------------------------------------------------------------------

type Sort = "rank" | "k" | "kd" | "hs_pct" | "acc" | "time";
const SORTS = (): [Sort, string][] => ([["rank", tr("moderation:sorts.rank")], ["k", tr("moderation:sorts.kills")], ["kd", "K/D"], ["hs_pct", tr("moderation:sorts.headshots")], ["acc", tr("moderation:sorts.accuracy")], ["time", tr("moderation:sorts.timePlayed")]]);
const PAGE = 100;
/** How long a stats dump counts as fresh: opening Stats again within it just reads the file. */
const DUMP_EVERY_MS = 60_000;
/** The last stats answer, per game or server, and when the game was last asked to write them. */
type CachedStats = { stats: Stats; dumpedAt: number };
// your own game is one of two (CS 1.6 or Condition Zero), each with its own stats
const statsKey = () => ["communityStats", targetKey(), targetKey() === "local" ? (queryClient.getQueryData<AppInfo>(["app", null])?.game?.id ?? "") : ""];

function StatsTab({ d, setD }: { d: Data; setD: SetData }) {
  const toast = useToast();
  const ask = useConfirm();
  const save = useSettings(d, setD);
  const { run, busy: isBusy } = useActions();
  // what this game or server answered last time the page was open
  const [cached] = useState(() => queryClient.getQueryData<CachedStats>(statsKey()));
  const [s, setS] = useState<Stats | null>(cached?.stats ?? null);
  const [error, setError] = useState("");
  const loaded = useRef(!!cached);
  const followUp = useRef(0);
  const [busy, setBusy] = useState(false);
  const [q, setQ] = useState("");
  const [sort, setSort] = useState<Sort>("rank");
  const [open, setOpen] = useState<string | null>(null);
  const [shown, setShown] = useState(PAGE);

  const load = useCallback(async (refresh: boolean) => {
    setBusy(true);
    let r: Stats | Err;
    try {
      r = await getJson<Stats | Err>(`/api/community/stats${refresh ? "?refresh=1" : ""}`);
    } catch (e) {
      if (isAbort(e)) return;
      r = OFFLINE;
    } finally {
      setBusy(false);
    }
    // before the first answer the error takes the list's place; after it, the old list stays
    if (failed(r)) return loaded.current ? toast(serverText({ ...r }), true) : setError(serverText(r));
    loaded.current = true;
    setError("");
    setS(r);
    const asked = refresh && r.online;
    queryClient.setQueryData<CachedStats>(statsKey(), (old) => ({ stats: r, dumpedAt: asked ? Date.now() : old?.dumpedAt ?? 0 }));
    // the game writes the new file over a few frames after it's asked (it can hold
    // thousands of ranks): read it again once that's had time to finish
    if (asked) {
      clearTimeout(followUp.current);
      followUp.current = window.setTimeout(() => load(false), 2500);
    }
  }, [toast]);

  useEffect(() => {
    // asking the game for a dump makes it write every rank: not again within a minute
    load(!cached || Date.now() - cached.dumpedAt > DUMP_EVERY_MS);
    return () => clearTimeout(followUp.current);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [load]);

  const rows = useMemo(() => {
    if (!s) return [];
    const words = q.trim().toLowerCase().split(/\s+/).filter(Boolean);
    const list = s.players.filter((p) => words.every((w) => `${p.name} ${p.auth}`.toLowerCase().includes(w)));
    return sort === "rank" ? list : [...list].sort((a, b) => b[sort] - a[sort] || a.pos - b.pos);
  }, [s, q, sort]);

  const reset = async () => {
    if (!(await ask(tr("moderation:statsTab.resetEveryonesStatsAndRanks"), { ok: tr("moderation:statsTab.resetStats"), danger: true }))) return;
    await run(ck("stats:reset"), async () => {
      const r = await postJson<{ ok?: boolean; message?: string; error?: string }>("/api/community/stats/reset").catch(() => OFFLINE);
      if (failed(r)) return toast(serverText({ ...r }), true);
      toast(r.message ? serverText(r, "message") : tr("moderation:statsTab.statsReset"));
      load(false);
    }, tr("moderation:statsTab.resettingStats"));
  };

  return (
    <section>
      <SectionHead title={tr("moderation:statsTab.statsRanks")} note={tr("moderation:statsTab.everyoneWhoHasPlayedHere")}>
        <BusyButton busy={busy} label={tr("moderation:statsTab.refresh")} busyLabel={tr("moderation:statsTab.refreshing")} onClick={() => load(true)} />
        {s && s.players.length > 0 && <ShareButton card={() => ranksCard(s)} />}
      </SectionHead>
      {!s ? (
        error ? <LoadError text={error} onRetry={() => (setError(""), load(true))} /> : <Skeleton rows={5} />
      ) : (
        <>
          {s.reset_pending && <p className="panel cm-note">{tr("moderation:statsTab.statsClearWhenTheMap")}</p>}
          {!s.csx && <NeedsSetup className="panel cm-note" text={tr("moderation:statsTab.statsNeedAmxModXs")} />}
          <input className="search full" type="search" placeholder={tr("moderation:statsTab.searchNamesOrSteamids")} value={q} onChange={(e) => (setQ(e.target.value), setShown(PAGE))} aria-label={tr("moderation:statsTab.searchPlayers")} />
          <div className="row cm-sort">
            <span className="muted">{tr("moderation:statsTab.sortBy")}<Info text={tr("moderation:statsTab.rankIsTheOrderRank")} /></span>
            <div className="seg" role="group" aria-label={tr("moderation:statsTab.sortBy")}>
              {SORTS().map(([id, l]) => (
                <button key={id} type="button" aria-pressed={sort === id} onClick={() => setSort(id)}>{l}</button>
              ))}
            </div>
          </div>
          {rows.length === 0 ? (
            <p className="empty">
              {s.players.length
                ? tr("moderation:statsTab.nobodyMatchesThat")
                : s.has_file
                  ? tr("moderation:statsTab.noRankedPlayersYetStats")
                  : tr("moderation:statsTab.noStatsYetTheyShow")}
            </p>
          ) : (
            <ol className="cm-stats" aria-label={tr("moderation:statsTab.playersByRank")}>
              <li className="cm-stat head" aria-hidden="true">
                <span className="cm-pos">#</span>
                <span className="cm-name">{tr("moderation:statsTab.player")}</span>
                <span>{tr("moderation:statsTab.kills")}</span>
                <span>{tr("moderation:statsTab.deaths")}</span>
                <span>{tr("moderation:statsTab.kD")}</span>
                <span>{tr("moderation:statsTab.hs")}</span>
                <span>{tr("moderation:statsTab.acc")}</span>
                <span>{tr("moderation:statsTab.played")}</span>
              </li>
              {rows.slice(0, shown).map((p) => {
                const key = `${p.rank}-${p.auth}-${p.name}`;
                return (
                  <li key={key} className="cm-stat-item">
                    <button className="cm-stat" aria-expanded={open === key} onClick={() => setOpen(open === key ? null : key)}>
                      <span className="cm-pos">{p.pos}</span>
                      <span className="cm-name" title={p.name}><bdi>{p.name}</bdi></span>
                      <span data-label={tr("moderation:statsTab.kills")}>{p.k}</span>
                      <span data-label={tr("moderation:statsTab.deaths")}>{p.d}</span>
                      <span data-label={tr("moderation:statsTab.kD")}>{fmtFixed(p.kd, 2)}</span>
                      <span data-label={tr("moderation:statsTab.hs")}>{fmtPercent(p.hs_pct)}</span>
                      <span data-label={tr("moderation:statsTab.acc")}>{p.shots ? fmtPercent(p.acc) : "-"}</span>
                      <span data-label={tr("moderation:statsTab.played")}>{played(p.time)}</span>
                    </button>
                    {open === key && <StatDetail p={p} d={d} setD={setD} />}
                  </li>
                );
              })}
            </ol>
          )}
          {rows.length > shown && (
            <div className="row center">
              <button className="btn" onClick={() => setShown(shown + PAGE)}>{tr("moderation:statsTab.showMoreLeft", { count: rows.length - shown })}</button>
            </div>
          )}
          <p className="muted small-note">
            {s.updated ? tr("moderation:statsTab.updated", { time: clockTime(s.updated) }) : ""}
            {tr("moderation:statsTab.players", { count: s.players.length })}
            {s.bots_hidden ? tr("moderation:statsTab.botsLeftOut", { count: s.bots_hidden }) : ""}.
            {s.rank_by === 0 ? tr("moderation:statsTab.ranksGoByPlayerName") : ""}
          </p>
        </>
      )}
      {sharedRole() !== "moderator" && <div className="settings cm-settings">
        <Toggle
          label={tr("moderation:statsTab.countGamesAgainstBots")}
          note={tr("moderation:statsTab.killsAndDeathsAgainstBots")}
          on={d.settings.stats_bots}
          busy={isBusy(settingKey({ stats_bots: true }))}
          set={(v) => save({ stats_bots: v })}
        />
        <div className="setting">
          <span className="name"><Trans t={tr} k="moderation:statsTab.startOverClearsEveryPlayers" components={{ span: <span className="note" /> }} /></span>
          <div><BusyButton className="btn danger" busy={isBusy(ck("stats:reset"))} label={tr("moderation:statsTab.resetStats")} busyLabel={tr("moderation:statsTab.resetting")} onClick={reset} /></div>
        </div>
      </div>}
    </section>
  );
}

function StatDetail({ p, d, setD }: { p: StatRow; d: Data; setD: SetData }) {
  const hits = p.body.head + p.body.chest + p.body.stomach + p.body.arms + p.body.legs;
  const parts: [string, number][] = [[tr("moderation:statDetail.head"), p.body.head], [tr("moderation:statDetail.chest"), p.body.chest], [tr("moderation:statDetail.stomach"), p.body.stomach], [tr("moderation:statDetail.arms"), p.body.arms], [tr("moderation:statDetail.legs"), p.body.legs]];
  const now = useGameNow(d);
  const muted = activeGags(d, now).find((g) => g.id === p.auth);
  return (
    <div className="cm-detail">
      <dl className="cm-facts">
        <div><dt>{tr("moderation:statDetail.serverRank")}</dt><dd>{p.rank}</dd></div>
        <div><dt>{tr("moderation:statDetail.headshots")}</dt><dd>{p.hs}</dd></div>
        <div><dt>{tr("moderation:statDetail.damage")}</dt><dd>{fmtNumber(p.dmg)}</dd></div>
        <div><dt>{tr("moderation:statDetail.shotsHits")}</dt><dd>{fmtNumber(p.shots)} / {fmtNumber(p.hits)}</dd></div>
        <div><dt>{tr("moderation:statDetail.teamKills")}</dt><dd>{p.tk}</dd></div>
        <div><dt>{tr("moderation:statDetail.bombs")}</dt><dd>{tr("moderation:statDetail.plantedWentOffDefused", { planted: p.bomb.planted, exploded: p.bomb.exploded, defused: p.bomb.defused })}</dd></div>
      </dl>
      {hits > 0 && (
        <div className="cm-body" aria-label={tr("moderation:statDetail.whereTheirShotsHit")}>
          {parts.map(([label, n]) => (
            <div key={label} className="cm-bar">
              <span>{label}</span>
              <span className="cm-bar-track"><i style={{ width: `${Math.round((n / hits) * 100)}%` }} /></span>
              <span className="cm-bar-n">{fmtPercent((n / hits) * 100, 0)}</span>
            </div>
          ))}
        </div>
      )}
      <p className="muted small-note">
        <span className="mono">{p.auth}</span>
        {muted ? tr("moderation:chatTab.muted", { left: left(muted.until, now) }) : ""}
      </p>
      {p.steam && (
        <div className="row">
          <MuteControl steamid={p.auth} name={p.name} onDone={setD} />
          <BanButton id={p.auth} name={p.name} />
        </div>
      )}
      <div className="row">
        <ShareButton card={() => statsCard(p)} />
      </div>
    </div>
  );
}

/** A ranks card: the top of the table (rank, name, kills, K/D; never Steam IDs or the moderation
 *  controls a picture of the page would show). */
function ranksCard(s: Stats) {
  const top = [...s.players].sort((a, b) => a.rank - b.rank).slice(0, 8);
  return card("stats", {
    kicker: tr("share:stats.kicker"),
    title: tr("moderation:statsTab.statsRanks"),
    stats: [[tr("share:stats.players"), s.players.length], [tr("share:stats.kills"), fmtNumber(s.players.reduce((n, p) => n + p.k, 0))]],
    rows: top.map((p) => ({ label: `#${p.rank}  ${p.name}`, value: `${fmtNumber(p.k)} · ${p.kd.toFixed(2)} K/D`, hi: p.rank === 1 })),
  });
}

/** A stats card for one player's row (what the table shows; never their Steam ID). */
function statsCard(p: StatRow) {
  return card("stats", {
    kicker: tr("share:stats.kicker"),
    title: p.name,
    you: { kills: p.k, deaths: p.d, kd: p.kd.toFixed(2), hs_pct: Math.round(p.hs_pct) },
    rows: [
      { label: tr("share:stats.rank"), value: `#${p.rank}`, hi: p.rank <= 3 },
      { label: tr("share:stats.accuracy"), value: p.shots ? fmtPercent(p.acc) : "-" },
      { label: tr("share:stats.damage"), value: fmtNumber(p.dmg) },
      { label: tr("share:stats.timePlayed"), value: played(p.time) },
    ],
  });
}

// ---- chat log ---------------------------------------------------------------------------

const STATUS = (): Record<string, string> => ({ muted: tr("moderation:status.mutedNotSent"), filtered: tr("moderation:status.wordsStarredOut"), blocked: tr("moderation:status.notSentSwearing"), report: tr("moderation:status.report") });

function ChatTab({ d, setD, initial }: { d: Data; setD: SetData; initial: string }) {
  const save = useSettings(d, setD);
  const { busy } = useActions();
  const [q, setQ] = useState(initial);
  const [lines, setLines] = useState<ChatLine[] | null>(null);
  const [more, setMore] = useState(false);
  const [limit, setLimit] = useState(200);
  const [open, setOpen] = useState<string | null>(null);
  const [error, setError] = useState("");
  const now = useGameNow(d);

  const pollError = usePollError();
  const got = useRef(false);
  const latest = useRef(0);
  const load = useCallback(async () => {
    const mine = ++latest.current;
    const r = await getJson<{ lines: ChatLine[]; more: boolean; error?: string } | Err>(`/api/community/chat?q=${encodeURIComponent(q.trim())}&limit=${limit}`).catch((e) => (isAbort(e) ? null : OFFLINE));
    if (!r || mine !== latest.current) return;
    // before the first lines the error takes the list's place; after that it's a toast
    // the remote server couldn't be reached: say so in place of the list
    if (failed(r) && "lines" in r) {
      got.current = true;
      setLines(null);
      return setError(serverText(r));
    }
    if (failed(r)) return got.current ? pollError(serverText(r)) : setError(serverText(r));
    got.current = true;
    pollError(null);
    setError("");
    setLines(r.lines);
    setMore(r.more);
  }, [q, limit, pollError]);

  useEffect(() => {
    const t = setTimeout(load, 250);
    // new lines come in while the page is open
    const every = setInterval(() => !document.hidden && load(), 10000);
    return () => {
      clearTimeout(t);
      clearInterval(every);
    };
  }, [load]);

  // keyed on what was said, not the position: new lines come in on top every 10 seconds, and
  // an open line (with the mute length picked in it) has to stay open
  const keys = useMemo(() => {
    const seen = new Map<string, number>();
    return (lines ?? []).map((c) => {
      const base = `${c.t}-${c.id}-${c.text}`;
      const n = seen.get(base) ?? 0;
      seen.set(base, n + 1);
      return n ? `${base}-${n}` : base;
    });
  }, [lines]);

  return (
    <section>
      <SectionHead title={tr("moderation:chatTab.chatLog")} note={tr("moderation:chatTab.whatPeopleSaidNewestFirst")} />
      <div className="settings cm-settings top">
        <Toggle label={tr("moderation:chatTab.keepAChatLog")} note={tr("moderation:chatTab.everyChatLineIsKept")} on={d.settings.chatlog} busy={busy(settingKey({ chatlog: true }))} set={(v) => save({ chatlog: v })} />
      </div>
      <input className="search full" type="search" placeholder={tr("moderation:chatTab.searchNamesSteamidsOrWords")} value={q} onChange={(e) => (setQ(e.target.value), setLimit(200))} aria-label={tr("moderation:chatTab.searchTheChatLog")} />
      {!lines ? (
        error ? <LoadError text={error} onRetry={() => (setError(""), load())} /> : <Skeleton rows={6} />
      ) : lines.length === 0 ? (
        <p className="empty">{q.trim() ? tr("moderation:chatTab.nothingMatchesThat") : tr("moderation:chatTab.nothingSaidYetChatShows")}</p>
      ) : (
        <ul className="cm-chat" aria-label={tr("moderation:chatTab.chatLines")}>
          {lines.map((c, i) => {
            const key = keys[i];
            const muted = activeGags(d, now).find((g) => g.id === c.id);
            return (
              <li key={key}>
                <button className="cm-line" aria-expanded={open === key} onClick={() => setOpen(open === key ? null : key)}>
                  <time>{clockTime(c.t)}</time>
                  <span className="cm-said">
                    <b className={teamClass(c.team)}>{c.name}</b>
                    {c.scope === "team" && <span className="quiet"> {tr("moderation:chatTab.team")}</span>}
                    {c.status && <i className={`cm-status ${c.status}`}>{STATUS()[c.status] ?? c.status}</i>}
                    <span className="cm-text">{c.text}</span>
                  </span>
                </button>
                {open === key && (
                  <div className="cm-line-actions">
                    <p className="muted small-note">
                      <span className="mono">{c.id}</span>
                      {muted ? tr("moderation:chatTab.muted", { left: left(muted.until, now) }) : ""}
                    </p>
                    {STEAMID.test(c.id) ? (
                      <div className="row">
                        <MuteControl steamid={c.id} name={c.name} onDone={setD} />
                        <BanButton id={c.id} name={c.name} />
                        <button className="btn" onClick={() => setQ(c.id)}>{tr("moderation:chatTab.everythingTheySaid")}</button>
                      </div>
                    ) : (
                      <p className="muted small-note">{tr("moderation:chatTab.noSteamidALanPlayer")}</p>
                    )}
                  </div>
                )}
              </li>
            );
          })}
        </ul>
      )}
      {more && (
        <div className="row center">
          <button className="btn" onClick={() => setLimit(Math.min(1000, limit + 200))} disabled={limit >= 1000}>{tr("moderation:chatTab.showOlderLines")}</button>
        </div>
      )}
    </section>
  );
}

// ---- reports ------------------------------------------------------------------------------

function ReportsTab({ d, setD, reload, showChat }: { d: Data; setD: SetData; reload: () => void; showChat: (q: string) => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const save = useSettings(d, setD);
  const { run, busy } = useActions();
  const [list, setList] = useState<Report[] | null>(null);
  const [open, setOpen] = useState<string | null>(null);
  const [error, setError] = useState("");

  const pollError = usePollError();
  const got = useRef(false);
  const load = useCallback(async () => {
    const r = await getJson<{ reports: Report[] } | Err>("/api/community/reports").catch((e) => (isAbort(e) ? null : OFFLINE));
    if (!r) return;
    if (failed(r)) return got.current ? pollError(serverText(r)) : setError(serverText(r));
    got.current = true;
    pollError(null);
    setError("");
    setList(r.reports);
  }, [pollError]);

  useEffect(() => {
    load();
    const every = setInterval(() => !document.hidden && load(), 15000);
    return () => clearInterval(every);
  }, [load]);

  const reportKey = (r?: Report) => ck(r ? `report:${r.t}-${r.from_id}-${r.about}` : "reports:clear");
  const act = (action: string, r?: Report) => run(reportKey(r), async () => {
    const res = await postJson<{ reports: Report[] } | Err>("/api/community/reports", { action, t: r?.t ?? 0, from_id: r?.from_id ?? "", about: r?.about ?? "" }).catch(() => OFFLINE);
    if (failed(res)) return toast(serverText({ ...res }), true);
    setList(res.reports);
    reload();
  }, action === "clear_done" ? tr("moderation:reportsTab.removingHandledReports") : action === "done" ? tr("moderation:reportsTab.markingTheReportHandled") : tr("moderation:reportsTab.reopeningTheReport"));

  const handled = list?.filter((r) => r.done).length ?? 0;

  return (
    <section>
      <SectionHead title={tr("moderation:reportsTab.reports")} note={tr("moderation:reportsTab.playersReportSomeoneWithReport")} />
      <div className="settings cm-settings top">
        <Toggle label={tr("moderation:reportsTab.letPlayersReport")} note={tr("moderation:reportsTab.sayReportInTheGame")} on={d.settings.reports} busy={busy(settingKey({ reports: true }))} set={(v) => save({ reports: v })} />
      </div>
      {!list ? (
        error ? <LoadError text={error} onRetry={() => (setError(""), load())} /> : <Skeleton rows={4} />
      ) : list.length === 0 ? (
        <p className="empty">{tr("moderation:reportsTab.noReports")}</p>
      ) : (
        <ul className="people cm-reports">
          {list.map((r) => {
            const key = `${r.t}-${r.from_id}-${r.about}`;
            return (
              <li key={key} className={r.done ? "done" : ""}>
                <div className="person">
                  <span className="person-name">
                    {tr("moderation:reportsTab.reported", { from: r.from, about: r.about })}
                    {r.done && <i className="role-badge">{tr("moderation:reportsTab.handled")}</i>}
                  </span>
                  <span className="cm-reason">{r.reason || tr("moderation:reportsTab.noReasonGiven")}</span>
                  <span className="person-sub">
                    {clockTime(r.t)}
                    {r.map ? ` · ${r.map}` : ""}
                    {" · "}
                    <span className="mono">{r.about_id}</span>
                  </span>
                  {open === key && STEAMID.test(r.about_id) && (
                    <div className="row cm-report-actions">
                      <MuteControl steamid={r.about_id} name={r.about} onDone={setD} />
                      <BanButton id={r.about_id} name={r.about} label={tr("moderation:labels.banPlayer", { player: r.about })} />
                    </div>
                  )}
                </div>
                <div className="row cm-report-buttons">
                  <button className="btn" onClick={() => showChat(STEAMID.test(r.about_id) ? r.about_id : r.about)}>{tr("moderation:reportsTab.theirChat")}</button>
                  {STEAMID.test(r.about_id) && <button className="btn" aria-expanded={open === key} onClick={() => setOpen(open === key ? null : key)}>{tr("moderation:reportsTab.muteOrBan")}</button>}
                  <BusyButton busy={busy(reportKey(r))} label={r.done ? tr("moderation:reportsTab.reopen") : tr("moderation:reportsTab.markHandled")} busyLabel={tr("moderation:modTab.saving")} onClick={() => act(r.done ? "open" : "done", r)} />
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {handled > 0 && (
        <div className="row">
          <BusyButton
            busy={busy(reportKey())}
            label={tr("moderation:reportsTab.removeHandledReports")}
            busyLabel={tr("moderation:reportsTab.removing")}
            onClick={async () => (await ask(tr("moderation:reportsTab.removeHandled", { count: handled }), { ok: tr("moderation:reportsTab.remove") })) && act("clear_done")}
          />
        </div>
      )}
    </section>
  );
}

// ---- gags and the swear filter ---------------------------------------------------------------

function ModTab({ d, setD, reload, onDirty }: { d: Data; setD: SetData; reload: () => void; onDirty: (dirty: boolean) => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const save = useSettings(d, setD);
  const { run, busy } = useActions();
  const [id, setId] = useState("");
  const [draft, setDraft] = useState<string[] | null>(null);
  const [word, setWord] = useState("");
  const words = draft ?? d.settings.words;
  const dirty = draft !== null && draft.join("\n") !== d.settings.words.join("\n");
  const now = useGameNow(d);
  const gags = activeGags(d, now);
  // the page asks before another tab throws the unsaved list away
  useEffect(() => onDirty(dirty), [dirty, onDirty]);
  useEffect(() => () => onDirty(false), [onDirty]);

  const unmute = async (g: Gag) => {
    if (!(await ask(tr("moderation:modTab.unmute", { player: g.name || g.id }), { ok: tr("moderation:modTab.unmute2") }))) return;
    await run(ck(`unmute:${g.id}`), async () => {
      const r = await postJson<Data | Err>("/api/community/ungag", { id: g.id }).catch(() => OFFLINE);
      if (failed(r)) return toast(serverText({ ...r }), true);
      setD(r);
      toast(tr("moderation:modTab.canTalkAgain", { player: g.name || g.id }));
    }, tr("moderation:modTab.unmuting", { player: g.name || g.id }));
  };
  const addWord = () => {
    const parts = word.toLowerCase().split(/[\s,]+/).filter(Boolean);
    if (!parts.length) return;
    const bad = parts.find((w) => w.length < 2 || w.length > 31);
    if (bad) return toast(tr("moderation:modTab.isTooShortOrToo", { word: bad }), true);
    setDraft([...new Set([...words, ...parts])].sort());
    setWord("");
  };
  const saveWords = async () => {
    if (await save({ words }, tr("moderation:modTab.wordListSaved"))) setDraft(null);
  };

  return (
    <>
      <section>
        <SectionHead title={tr("moderation:modTab.mutedPlayers")} note={tr("moderation:modTab.aMutedPlayerCantUse")} />
        {d.gags_error && <p className="err-text">{d.gags_error}</p>}
        <ul className="people">
          {gags.map((g) => (
            <li key={g.id}>
              <div className="person">
                <span className="person-name">{g.name || <span className="mono">{g.id}</span>}</span>
                <span className="person-sub">
                  {g.chat && g.voice ? tr("moderation:modTab.chatAndVoice") : g.chat ? tr("moderation:modTab.chat") : tr("moderation:modTab.voice")} · {left(g.until, now)}
                  {g.name ? <> · <span className="mono">{g.id}</span></> : null}
                </span>
              </div>
              {sharedRole() === "moderator" ? <span className="muted small-note">{tr("moderation:modTab.anAdminOrTheOwner")}</span> : <BusyButton busy={busy(ck(`unmute:${g.id}`))} label={tr("moderation:modTab.unmute2")} busyLabel={tr("moderation:modTab.unmutingBusy")} onClick={() => unmute(g)} />}
            </li>
          ))}
          {!gags.length && <li className="empty">{tr("moderation:modTab.nobodyIsMuted")}</li>}
        </ul>
        <div className="panel stack-tight">
          <label className="field">
            <span>{tr("moderation:modTab.muteBySteamid")}<Info text={tr("moderation:modTab.mutesThemForEveryoneOn")} /></span>
            <input className="search" placeholder={tr("moderation:modTab.steamidLikeSteam01")} value={id} onChange={(e) => setId(e.target.value)} spellCheck={false} />
            <small><Trans t={tr} k="moderation:modTab.orSelectSomeoneOnThe" components={{ TabLink: <TabLink tab="players">{""}</TabLink> }} /></small>
          </label>
          {STEAMID.test(id.trim()) ? (
            <MuteControl steamid={id.trim()} name="" onDone={(r) => (setD(r), setId(""))} />
          ) : (
            id.trim() && <p className="err-text">{tr("moderation:modTab.thatIsntASteamidYet")}</p>
          )}
        </div>
        <p className="muted small-note">
          <Trans t={tr} k="moderation:modTab.adminsAndModeratorsInThe" components={{ span: <span className="mono" />, span2: <span className="mono" /> }} />
        </p>
      </section>

      <section>
        <SectionHead title={tr("moderation:modTab.swearFilter")} note={tr("moderation:modTab.wordsThatGetStarredOut")} />
        <ShareList list="filter" onShared={() => { setDraft(null); reload(); }} />
        <div className="settings">
          <div className="setting">
            <span className="name">{tr("moderation:modTab.whenSomeoneSwears")}<Info text={tr("moderation:modTab.starItOutStillSends")} /><span className="note">{words.length ? tr("moderation:modTab.onList", { count: words.length }) : tr("moderation:modTab.addWordsBelowFirst")}{sharedRole() === "moderator" && ` ${OWNER_ONLY()}`}</span></span>
            <div className="seg" role="group" aria-label={tr("moderation:modTab.whenSomeoneSwears")}>
              {([["off", tr("moderation:modTab.nothing")], ["replace", tr("moderation:modTab.starItOut")], ["block", tr("moderation:modTab.dontSendIt")]] as [FilterMode, string][]).map(([m, l]) => (
                <button key={m} type="button" aria-pressed={d.settings.filter === m} disabled={busy(settingKey({ filter: m })) || sharedRole() === "moderator"} onClick={() => save({ filter: m })}>{l}</button>
              ))}
            </div>
          </div>
        </div>
        <div className="panel stack-tight">
          {sharedRole() !== "moderator" && <div className="row">
            <input
              className="search grow"
              placeholder={tr("moderation:modTab.addAWord")}
              value={word}
              onChange={(e) => setWord(e.target.value)}
              onKeyDown={(e) => e.key === "Enter" && addWord()}
              spellCheck={false}
              aria-label={tr("moderation:modTab.wordToAdd")}
            />
            <button className="btn" disabled={!word.trim()} onClick={addWord}>{tr("moderation:modTab.add")}</button>
          </div>}
          {words.length ? (
            <div className="chips cm-words" aria-label={tr("moderation:modTab.filteredWords")}>
              {words.map((w) => (
                sharedRole() === "moderator" ? <span key={w} className="chip">{w}</span> : (
                <button key={w} className="chip" aria-label={tr("moderation:labels.removeWord", { word: w })} onClick={() => setDraft(words.filter((x) => x !== w))}>
                  {w}
                  <Glyph d="M6 6l12 12M18 6L6 18" />
                </button>)
              ))}
            </div>
          ) : (
            <div className="row">
              <span className="muted">{tr("moderation:modTab.theListIsEmpty")}</span>
              {sharedRole() !== "moderator" && <button className="btn" onClick={() => setDraft(STARTER)}>{tr("moderation:modTab.useAStarterList")}</button>}
            </div>
          )}
          {sharedRole() !== "moderator" && <>
          <div className="row">
            <BusyButton className="btn primary" busy={busy(settingKey({ words }))} disabled={!dirty} label={tr("moderation:modTab.saveWordList")} busyLabel={tr("moderation:modTab.saving")} onClick={saveWords} />
            {dirty && <button className="btn" onClick={() => setDraft(null)}>{tr("moderation:modTab.undoChanges")}</button>}
            {words.length > 0 && <button className="btn danger push" onClick={() => setDraft([])}>{tr("moderation:modTab.removeAll")}</button>}
          </div>
          <p className="muted small-note">{tr(ON_THIS_COMPUTER ? "moderation:modTab.clickAWordToRemove" : "moderation:modTab.tapAWordToRemove")}</p>
          </>}
        </div>
      </section>
    </>
  );
}

// ---- small pieces ---------------------------------------------------------------------------

function Glyph({ d }: { d: string }) {
  return (
    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={2.4} strokeLinecap="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}

const OWNER_ONLY = () => (tr("moderation:ownerOnly.onlyTheServersOwnerAnd"));

function Toggle({ label, note, on, set, busy }: { label: string; note: ReactNode; on: boolean; set: (v: boolean) => void; busy?: boolean }) {
  return (
    <div className="setting">
      {/* a Moderator sees the settings; the owner and Admins change them */}
      <span className="name">{label}<span className="note">{note}{sharedRole() === "moderator" && ` ${OWNER_ONLY()}`}</span></span>
      <Switch on={on} onChange={set} label={label} disabled={busy || sharedRole() === "moderator"} />
    </div>
  );
}
