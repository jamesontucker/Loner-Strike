// The overlay window's panel (overlay.rs opens the app's page with ?overlay=1): OverlayPanel wired
// to the game, with the same commands the Play, Bots and Maps pages and the quick bar send. During a
// Career night (gm_scrim's lsc) it adds the Career tab from the career being played.
import { useEffect, useRef, useState } from "react";
import { getJson, getJsonAt, postJson, targetKey, useActions } from "../../api";
import { useNav } from "../../store";
import { useGameState, useMaps } from "../../queries";
import { botTarget, type Online } from "../../types";
import { BOT_STYLES } from "../../games";
import { modeName } from "../../gameText";
import { useModeGroups } from "../../modeGroups";
import { useCommand, useToast } from "../../ui";
import { useT, type T } from "../../i18n";
import { CallBox } from "../career/parts";
import { failed, type Fail, type Summary, type View } from "../career/types";
import { OverlayPanel, type OvCareer, type OvModel } from "./OverlayPanel";
import { useHalfView, type HalfView } from "../career/coachLive";
import { CoopOverlay } from "../career/coop/CoopOverlay";
import { useLive } from "../career/live/useLive";
import { goalText } from "../career/feel/types";

/** A night being played now: in your game, or a co-op night on the hidden server (career/coop/nights.rs) */
const tonight = (n: { state: string; how?: string }) => n.state === "playing" || (n.state === "simulating" && n.how === "coop");

/** The career being played tonight, while a Career night is on (asked every few seconds while
 *  the overlay shows: the list says which career has a night on, and only that one is read, R-064) */
function useCareerNight(on: boolean) {
  const [view, setView] = useState<View | null>(null);
  useEffect(() => {
    if (!on) return setView(null);
    let stop = false;
    const look = async () => {
      // (the overlay window hidden: nothing to show, so nothing read)
      if (document.hidden) return;
      try {
        const list = await getJson<{ careers: Summary[] } | Fail>("/api/career");
        if (failed(list) || stop) return;
        let saved = "";
        try {
          saved = localStorage.getItem("ls.career") ?? "";
        } catch {
          /* private window */
        }
        // the one open in the app first, then the others
        const ids = list.careers.filter((c) => c.tonight).map((c) => c.id).sort((a, b) => Number(b === saved) - Number(a === saved));
        for (const id of ids) {
          const v = await getJson<View | Fail>(`/api/career/${encodeURIComponent(id)}`);
          if (stop) return;
          if (!failed(v) && v.career.nights.some(tonight)) return setView(v);
        }
        setView(null);
      } catch {
        /* the app is away: try again */
      }
    };
    void look();
    const timer = setInterval(look, 3000);
    // (shown again: at once, not on the next tick)
    const shown = () => !document.hidden && void look();
    document.addEventListener("visibilitychange", shown);
    return () => {
      stop = true;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", shown);
    };
  }, [on]);
  return view;
}

/** Where the game is (overlay.rs GET /api/app/overlay/game): one of your servers it joined, from
 *  the game's own server list, its console, Steam or Join; or its own game (server null) */
type Where = { server: string | null; name?: string | null; steamid?: string | null; player?: string | null; game_open?: boolean; elsewhere?: boolean };

/** The overlay's Game tab follows the game into your own server (linuxfix2-120): it used to know
 *  only the game's own (listen) server, so in your dedicated server it said no game ran. Asked
 *  every few seconds while the overlay shows; the server it switched to is switched back from
 *  once the game leaves it, and a server picked in the full app is left alone. */
function useGameWhere() {
  const [where, setWhere] = useState<Where | null>(null);
  const auto = useRef<string | null>(null);
  useEffect(() => {
    let stop = false;
    const look = async () => {
      if (document.hidden) return;
      const w = await getJsonAt<Where>("/api/app/overlay/game", null).catch(() => null);
      if (stop || !w) return;
      setWhere(w);
      const nav = useNav.getState();
      if (w.server && nav.server !== w.server && (nav.server === null || nav.server === auto.current)) {
        auto.current = w.server;
        nav.restore(nav.section, w.server);
      } else if (!w.server && auto.current && nav.server === auto.current) {
        auto.current = null;
        nav.restore(nav.section, null);
      }
    };
    void look();
    const timer = setInterval(look, 3000);
    const shown = () => !document.hidden && void look();
    document.addEventListener("visibilitychange", shown);
    return () => {
      stop = true;
      clearInterval(timer);
      document.removeEventListener("visibilitychange", shown);
    };
  }, []);
  return where;
}

/** Tonight's game feel for the Career tab: viewers (when HLTV viewers are on tonight) and the
 *  coach's goals with his reason and the live count */
export function feelModel(v: View, samples: number[]): Pick<OvCareer, "hltv" | "goals"> {
  const f = v.feel?.tonight;
  const plan = f?.plan;
  if (!plan) return {};
  const live = f?.live;
  const hltvOn = (plan.features.hltv ?? "off") !== "off";
  const count = live?.hltv ?? plan.hltv.base;
  return {
    hltv: hltvOn && count > 0 ? { count, up: !!live?.hltv_up, samples: samples.length ? samples : f?.result?.hltv?.samples?.map((s) => s[1]) ?? [] } : null,
    goals: plan.contracts.map((g) => {
      const l = live?.contracts.find((x) => x.kind === g.kind);
      return { text: goalText(g, "text"), why: goalText(g, "why"), count: l?.count ?? 0, target: g.target, done: l?.done === 1 };
    }),
  };
}

/** What the Career tab shows, from a career's view */
export function careerModel(v: View, t: T, samples: number[] = [], callerDown = false): OvCareer | null {
  const c = v.career;
  const n = c.nights.find(tonight);
  if (!n) return null;
  const them = c.others.find((o) => o.id === n.vs) ?? { name: n.vs, tag: n.vs.toUpperCase() };
  const live = v.live;
  const caller = v.role?.caller && v.role.caller !== "you" ? c.players.find((p) => p.id === v.role!.caller)?.name ?? "" : "";
  const name = (id: string) => c.others.find((o) => o.id === id)?.name ?? id;
  const elsewhere = (c.league?.fixtures ?? [])
    .filter((f) => f.week === c.week && f.a !== c.clan.id && f.b !== c.clan.id && (f.score || (f.so_far?.length ?? 0) > 0))
    .map((f) => ({ a: name(f.a), b: name(f.b), score: f.score ?? (f.so_far ?? []).reduce<[number, number]>((s, r) => (r.w === 0 ? [s[0] + 1, s[1]] : r.w === 1 ? [s[0], s[1] + 1] : s), [0, 0]), bots: true }));
  return {
    us: c.clan,
    them,
    score: live?.score ?? [0, 0],
    round: (live?.round ?? 0) + 1,
    half: live?.overtime ? 3 : live?.half ?? 1,
    side: live?.side,
    caller,
    callerDown: !!caller && callerDown,
    plan: live?.plan?.replace(/^!/, ""),
    pos: v.role?.pos ? t(`lineup.pos.${v.role.pos}`) : "",
    part: live?.you || undefined,
    pauses: typeof live?.pauses === "number" ? live.pauses : null,
    elsewhere,
    waiting: v.waiting,
    map: n.map,
    ...feelModel(v, samples),
  };
}

/** The Career tab with the coach's half-time notes, when they're in */
const withHalf = (m: OvCareer | null, half: HalfView | null): OvCareer | null => (m ? { ...m, halfNotes: half } : null);

/** The viewer counts seen tonight (one per round), for the graph */
function useViewerSamples(view: View | null): number[] {
  const seen = useRef<{ id: string; round: number; list: number[] }>({ id: "", round: -1, list: [] });
  const live = view?.feel?.tonight?.live;
  if (live) {
    const s = seen.current;
    if (s.id !== live.id) seen.current = { id: live.id, round: -1, list: [] };
    if (live.round !== seen.current.round) {
      seen.current.round = live.round;
      seen.current.list = [...seen.current.list, live.hltv].slice(-40);
    }
  }
  return seen.current.list;
}

export default function LiveOverlay() {
  const { t } = useT("career");
  const toast = useToast();
  const where = useGameWhere();
  const { state, refresh } = useGameState();
  const online = state?.online ? (state as Online) : null;
  const maps = useMaps().data ?? [];
  const run = useCommand(refresh);
  const { run: once, busy } = useActions();
  const tk = targetKey();
  const st = online?.state;
  const modeGroups = useModeGroups();
  // (a co-op night runs on the hidden server: the game here is only a client of it, so look anyway)
  const view = useCareerNight(true);
  // (the coach's half-time notes for tonight, in his own words with AI Conversation: halftime.rs)
  const half = useHalfView(view?.career, view?.career.nights.find(tonight), !!view?.talk);
  const coopNight = !!view?.career.nights.some((n) => n.state === "simulating" && n.how === "coop");
  const samples = useViewerSamples(view);
  // (a bot caller dead this round, from the night's live feed by his career id: the panel and the
  // call box say his answer waits for the next round, as gm_tactics does in the game; UX-d P7)
  const nightNow = view?.career.nights.find(tonight);
  const callerId = view?.role?.caller && view.role.caller !== "you" ? view.role.caller : "";
  const { feed } = useLive(view?.career.id ?? "", nightNow && callerId ? { night: nightNow.id } : null, !!nightNow && !!callerId);
  const callerDown = !!callerId && feed?.phase === "live" && !!feed.players?.some((p) => p.id === callerId && !p.alive);
  const live = (cvar: string) => online?.settings.find((s) => s.cvar === cvar)?.value;
  const diff = live("bot_difficulty");
  const style = live("gm_botstyle");
  const key = (k: string) => (k === "map" ? `maps:${tk}:change` : `overlay:${tk}:${k}`);
  // (in your dedicated server nobody is the host: you're found by your SteamID, or on a LAN
  // server, where everyone's is STEAM_ID_LAN, by your name when only one person has it)
  const humans = (online?.players ?? []).filter((p) => !p.bot);
  const byName = where?.player ? humans.filter((p) => p.name === where.player) : [];
  const me = online?.players.find((p) => p.host) ?? online?.players.find((p) => p.uid === online.me?.uid)
    ?? (where?.steamid ? humans.find((p) => p.steamid?.toUpperCase() === where.steamid?.toUpperCase()) : undefined)
    ?? (byName.length === 1 ? byName[0] : undefined);

  const m: OvModel = {
    online: !!online,
    mode: st ? modeName(online!.modes.find((x) => x.id === st.mode) ?? { id: st.mode }) : "",
    modes: (online?.modes ?? []).map((x) => ({ id: x.id, name: modeName(x) })),
    // (the Switch menu in the mode lists' groups)
    modeGroups: modeGroups.ready ? modeGroups.group(online?.modes ?? [], (x) => x).map((g) => ({ label: g.label, modes: g.items.map((x) => ({ id: x.id, name: modeName(x) })) })) : undefined,
    map: st?.map ?? "",
    maps: maps.filter((x) => !x.hidden).map((x) => x.name),
    nextmap: st?.nextmap ?? "",
    difficulty: diff === undefined ? null : Number(diff),
    bots: st ? botTarget(st) : 0,
    maxBots: st ? Math.max(0, st.maxplayers - 1) : 0,
    style: style ?? null,
    styles: BOT_STYLES,
    botList: (online?.players ?? []).filter((p) => p.bot).map((p) => ({ uid: p.uid, name: p.name, kills: p.frags })),
    career: view && (st?.lsc || coopNight) ? withHalf(careerModel(view, t, samples, callerDown), half) : null,
    friendlyFire: live("mp_friendlyfire") === undefined ? null : live("mp_friendlyfire") === "1",
    timeLimit: live("mp_timelimit") === undefined ? null : Math.round(Number(live("mp_timelimit")) || 0),
  };
  const c = view?.career;

  return (
    <div className="ovwin">
      {!online && !coopNight && <p className="ovwin-off" data-testid="overlay-no-game">{t(where?.elsewhere ? "overlay2.panel.notYours" : "overlay2.panel.noGame")}</p>}
      {online && where?.server && where.name && <p className="ovwin-on muted small-note" data-testid="overlay-server">{t("overlay2.panel.onServer", { name: where.name })}</p>}
      <CoopOverlay />
      <OverlayPanel
        m={m}
        a={{
          busy: (k) => busy(key(k)),
          mode: (id) => once(key("mode"), () => run("gm_mode", [id]), t("overlay2.saving")),
          map: (name) => once(key("map"), () => run("gm_map", [name]), t("overlay2.saving")),
          difficulty: (d) => once(key("diff"), () => run("gm_set", ["bot_difficulty", String(d)]), t("overlay2.saving")),
          bots: (n) => once(key("bots"), () => run("gm_bots", ["count", String(n)]), t("overlay2.saving")),
          style: (v) => once(key("style"), () => run("gm_set", ["gm_botstyle", v]), t("overlay2.saving")),
          kick: (uid, name) =>
            once(key(`kick:${uid}`), async () => {
              const r = await postJson<{ ok?: boolean; error?: string }>("/api/admins/kick", { uid, reason: "" }).catch(() => ({ error: t("errors.unreachable") }));
              if (r.error) toast(r.error, true);
              else toast(t("overlay2.panel.kicked", { name }));
              refresh();
            }, t("overlay2.saving")),
          order: (o) =>
            once(key("order"), async () => {
              if (!me) return toast(t("overlay2.panel.noGame"), true);
              if (await run("gm_order", [String(me.uid), o], true)) toast(t("overlay2.panel.orderSent", { order: t(`overlay2.panel.orders.${o}`) }));
            }, t("overlay2.saving")),
          // (the round's rules: the same commands as the quick bar's Round menu and the Rules page)
          restartRound: () => once(key("restart"), () => run("gm_match", ["restart"]), t("overlay2.saving")),
          friendlyFire: (on) => once(key("ff"), () => run("gm_set", ["mp_friendlyfire", on ? "1" : "0"]), t("overlay2.saving")),
          timeLimit: (n) => once(key("time"), () => run("gm_set", ["mp_timelimit", String(n)]), t("overlay2.saving")),
          vote: () =>
            once(key("vote"), async () => {
              if (await run("gm_do", ["votemap"], true)) toast(t("overlay2.panel.voteStarted"));
            }, t("overlay2.saving")),
          timeout: () =>
            once(key("timeout"), async () => {
              const r = await postJson<{ ok?: boolean; error?: string }>("/api/scrim/action", { action: "timeout" }).catch(() => ({ error: t("errors.unreachable") }));
              if (r.error) toast(r.error, true);
              else toast(t("overlay2.panel.timeoutCalled"));
            }, t("overlay2.saving")),
        }}
        callBox={view && c ? () => <CallBox c={c} plans={view.knows?.plans ?? []} night={nightNow?.id} side={view.live?.side} caller={view.role?.caller ?? "you"} down={callerDown} /> : undefined}
      />
    </div>
  );
}
