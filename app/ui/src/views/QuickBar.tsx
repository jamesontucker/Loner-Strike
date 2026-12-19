import { useEffect, useRef, useState } from "react";
import { postJson, targetKey, useActions } from "../api";
import { useNav } from "../store";
import { sharedRole } from "../queries";
import { botsNote, botTarget, type MapInfo, type Online } from "../types";
import { Menu, type MenuItem } from "../menu";
import { BOT_STYLE_NOTE, BOT_STYLES } from "../games";
import { useCommand, useToast } from "../ui";
import { serverText, tr } from "../i18n";

type Item = MenuItem;

/** One-click actions while a game is live, under the top bar, grouped so they fit. */
export function QuickBar({ data, maps, refresh, reloadMaps }: { data: Online; maps: MapInfo[]; refresh: () => void; reloadMaps: () => void }) {
  const run = useCommand(refresh);
  const { run: once, busy } = useActions();
  const toast = useToast();
  const go = useNav((s) => s.go);
  const onServer = useNav((s) => s.server !== null);
  const [announcing, setAnnouncing] = useState(false);
  // the phone: the controls fold under one button, so the page starts near the top (r5 V-005)
  const [unfolded, setUnfolded] = useState(false);
  // a Moderator's map picker (they have no Maps page)
  const [picking, setPicking] = useState(false);
  const [pick, setPick] = useState("");
  const announceButton = useRef<HTMLButtonElement>(null);
  const mapMenu = useRef<HTMLSpanElement>(null);
  const [text, setText] = useState("");
  const st = data.state;
  const me = data.players.find((p) => p.host);
  // CZ's Tour of Duty, or a Loner-Strike Career night: the map, the round and the bots are the night's
  const night = !!st.lsc;
  const career = !!st.career || night;
  const here = maps.find((m) => m.name.toLowerCase() === st.map.toLowerCase());

  const randomMap = () => {
    const pool = maps.filter((m) => !m.hidden && m.name.toLowerCase() !== st.map.toLowerCase());
    if (!pool.length) return;
    const name = pool[Math.floor(Math.random() * pool.length)].name;
    // same key as the Maps page, so a map change is only sent once
    once(`maps:${targetKey()}:change`, () => run("gm_map", [name]), tr("misc:quick.changingMap", { map: name }));
  };
  const favourite = async () => {
    const r = await postJson<{ error?: string }>("/api/mapflag", { flag: "fav", map: st.map, on: !here?.fav }).catch(() => ({ error: tr("misc:quick.saveFailed") }));
    if (r.error) return toast(serverText(r), true);
    toast(here?.fav ? tr("misc:quick.favRemoved") : tr("misc:quick.favAdded"));
    reloadMaps();
  };
  // the bot count asked for (the saved target, not the bots playing right now)
  const target = botTarget(st);
  const note = botsNote(st);
  // the bot count just asked for, shown until the game reports it (or a few seconds pass)
  const [want, setWant] = useState<{ n: number; at: number } | null>(null);
  useEffect(() => {
    if (!want) return;
    if (want.n === target) return setWant(null);
    const t = setTimeout(() => setWant(null), Math.max(0, 3000 - (Date.now() - want.at)));
    return () => clearTimeout(t);
  }, [want, target]);
  const botCount = want?.n ?? target;
  const botsKey = `quick:${targetKey()}:bots`;
  const botsBusy = busy(botsKey);
  const setBots = (n: number) => once(botsKey, async () => {
    setWant({ n, at: Date.now() });
    if (!(await run("gm_bots", ["count", String(n)]))) setWant(null);
  }, n > botCount ? tr("misc:quick.addingBot") : tr("misc:quick.removingBot"));
  const closeAnnounce = () => {
    setAnnouncing(false);
    announceButton.current?.focus();
  };
  const closePicking = () => {
    setPicking(false);
    mapMenu.current?.querySelector("button")?.focus();
  };
  const announce = async () => {
    if (text.trim() && (await run("gm_announce", [text.trim()]))) {
      setText("");
      setAnnouncing(false);
    }
  };

  const round: Item[] = [
    { label: tr("misc:quick.restartRound"), on: () => run("gm_match", ["restart"]) },
    { label: tr("misc:quick.endRound"), on: () => run("gm_do", ["endround"]) },
    { label: tr("misc:quick.addTime"), on: () => run("gm_do", ["addtime"]), show: st.timelimit > 0 },
    {
      label: tr("misc:quick.modeVote"),
      on: () => once(`quick:${targetKey()}:modevote`, () => run("gm_votemode"), tr("misc:quick.startingVote")),
      show: data.settings.some((s) => s.cvar === "gm_modevote"),
      title: tr("misc:quick.modeVoteInfo"),
    },
  ];
  const botMenu: Item[] = [
    { label: tr("misc:quick.peaceful"), on: () => run("gm_set", ["bot_zombie", st.peaceful ? "0" : "1"]), pressed: !!st.peaceful, title: tr("misc:quick.peacefulInfo") },
    // (on a server's page its own Bots tab has them; this would leave the server)
    ...(onServer ? [] : [{ label: tr("misc:quick.allBots"), on: () => go("bots") }]),
  ];
  // the live game's bot difficulty and style (hidden if the game doesn't list them)
  const live = (cvar: string) => data.settings.find((s) => s.cvar === cvar)?.value;
  const difficulty = live("bot_difficulty");
  const style = live("gm_botstyle");
  const setBot = (cvar: string, value: string, label: string) => once(`quick:${targetKey()}:${cvar}`, () => run("gm_set", [cvar, value]), tr("misc:quick.changing", { what: label }));
  const difficultyMenu: Item[] = difficulty === undefined ? [] : ["0", "1", "2", "3"].map((d) => tr(`misc:quick.difficulty.${d}`)).map((l, i) => (
    { label: l, on: () => setBot("bot_difficulty", String(i), tr("misc:quick.theDifficulty")), pressed: difficulty === String(i), title: tr("misc:quick.readds") }
  ));
  const styleMenu: Item[] = style === undefined ? [] : BOT_STYLES.map(([v, l]) => (
    { label: l, on: () => setBot("gm_botstyle", v, tr("misc:quick.theStyle")), pressed: style === v, title: BOT_STYLE_NOTE[v] }
  ));
  const map: Item[] = [
    { label: tr("misc:quick.restartMap"), on: () => once(`quick:${targetKey()}:restartmap`, () => run("gm_restartmap"), tr("misc:quick.restartingMap")) },
    { label: tr("misc:quick.randomMap"), on: randomMap },
    { label: tr("misc:quick.changeMap"), on: () => setPicking(true), show: sharedRole() === "moderator" },
    { label: here?.fav ? tr("misc:quick.favMap") : tr("misc:quick.favThis"), on: favourite, pressed: !!here?.fav, show: !!here && sharedRole() !== "moderator" },
  ];
  const you: Item[] = me
    ? [
        { label: tr("misc:quick.god"), on: () => run("gm_player", [String(me.uid), "god"]), pressed: !!me.god, title: tr("misc:quick.godInfo") },
        { label: tr("misc:quick.noclip"), on: () => run("gm_player", [String(me.uid), "noclip"]), pressed: !!me.noclip, title: tr("misc:quick.noclipInfo") },
        { label: tr("misc:quick.respawn"), on: () => run("gm_player", [String(me.uid), "respawn"]) },
        { label: tr("misc:quick.heal"), on: () => run("gm_do", ["heal"]), show: !!me.alive },
        { label: tr("misc:quick.money"), on: () => run("gm_do", ["money"]), show: !career },
        { label: tr("misc:quick.savePos"), on: () => run("gm_pos", ["save"]) },
        { label: tr("misc:quick.loadPos"), on: () => run("gm_pos", ["load"]), disabled: !data.me?.haspos, title: data.me?.haspos ? undefined : tr("misc:quick.savePosFirst") },
      ]
    : [];

  // a Moderator on a shared server: change or restart the map, and Announce
  const mod = sharedRole() === "moderator";
  return (
    <div className={`quick${unfolded ? " unfolded" : ""}`} aria-label={tr("misc:quick.actions")}>
      <div className="quick-fold">
        <button type="button" className="qb qb-toggle" aria-expanded={unfolded} aria-controls="quick-inner" onClick={() => setUnfolded((v) => !v)}>
          {tr("misc:quick.controls")}
          <span className="caret" aria-hidden="true">{unfolded ? "▴" : "▾"}</span>
        </button>
      </div>
      <div className="quick-inner" id="quick-inner">
        {/* toggles: a double click would undo itself, so one at a time */}
        {night && <span className="qb-note">{tr("career:quickLocked")}</span>}
        {!mod && !night && <button className="qb" aria-pressed={!!st.paused} disabled={busy(`quick:${targetKey()}:pause`)} onClick={() => once(`quick:${targetKey()}:pause`, () => run("gm_pause"), st.paused ? tr("misc:quick.resuming") : tr("misc:quick.pausing"))}>{st.paused ? tr("misc:quick.resume") : tr("misc:quick.pause")}</button>}
        {!career && !mod && <Menu label={tr("misc:quick.round")} items={round} />}
        {!career && <span ref={mapMenu} className="contents"><Menu label={tr("misc:quick.map")} items={map} /></span>}
        {!career && !mod && (
          <div className="qstep" role="group" aria-label={tr("misc:quick.bots")}>
            <button className="qb" aria-label={tr("misc:quick.fewer")} disabled={botsBusy || botCount <= 0} aria-busy={botsBusy || undefined} onClick={() => setBots(Math.max(0, botCount - 1))}>−</button>
            <Menu
              label={tr("misc:quick.botCount", { count: botCount })}
              ariaLabel={note && !want ? (st.humans === 0 && st.bots === 0 ? tr("misc:quick.botOptionsWaiting", { count: botCount }) : tr("misc:quick.botOptionsPlaying", { count: botCount, bots: st.bots, target: botTarget(st) })) : tr("misc:quick.botOptions", { count: botCount })}
              groups={[
                { items: botMenu, note: note && !want ? note : undefined },
                { title: tr("misc:quick.difficultyTitle"), items: difficultyMenu, note: difficultyMenu.length ? tr("misc:quick.readds") : undefined },
                { title: tr("misc:quick.styleTitle"), items: styleMenu },
              ]}
              wide
              active={!!st.peaceful}
            />
            <button className="qb" aria-label={tr("misc:quick.more")} disabled={botsBusy || botCount >= st.maxplayers - 1} aria-busy={botsBusy || undefined} onClick={() => setBots(Math.min(st.maxplayers - 1, botCount + 1))}>+</button>
          </div>
        )}
        {!mod && !night && <Menu label={tr("misc:quick.you")} items={you} active={!!me?.god || !!me?.noclip} />}
        <button ref={announceButton} className="qb qb-full" aria-pressed={announcing} onClick={() => setAnnouncing((a) => !a)}>{tr("misc:quick.announce")}</button>
        {/* records your own game: a server has none (its HLTV records it) */}
        {targetKey() === "local" && (
          <button className="qb qb-full" aria-pressed={!!st.recording} title={tr("misc:quick.recordInfo")} disabled={busy(`quick:${targetKey()}:demo`)} onClick={() => once(`quick:${targetKey()}:demo`, () => run("gm_do", ["demo"]), st.recording ? tr("misc:quick.stoppingRec") : tr("misc:quick.startingRec"))}>{st.recording ? tr("misc:quick.stopRec") : tr("misc:quick.record")}</button>
        )}
        {/* a narrow window: the last ones in a More menu instead of off the edge (QA4-CORE UX 3) */}
        <span className="qb-more">
          <Menu
            label={tr("misc:quick.more2")}
            items={[
              { label: tr("misc:quick.announce"), on: () => setAnnouncing((x) => !x), pressed: announcing },
              {
                label: st.recording ? tr("misc:quick.stopRecPlain") : tr("misc:quick.record"),
                on: () => once(`quick:${targetKey()}:demo`, () => run("gm_do", ["demo"]), st.recording ? tr("misc:quick.stoppingRec") : tr("misc:quick.startingRec")),
                show: targetKey() === "local",
                pressed: !!st.recording,
              },
            ]}
            active={announcing || !!st.recording}
          />
        </span>
      </div>
      {picking && (
        <form className="quick-announce" onSubmit={(e) => { e.preventDefault(); if (pick) { once(`maps:${targetKey()}:change`, () => run("gm_map", [pick]), tr("misc:quick.changingMap", { map: pick })); setPicking(false); } }} onKeyDown={(e) => e.key === "Escape" && closePicking()}>
          <select className="grow" autoFocus value={pick} onChange={(e) => setPick(e.target.value)} aria-label={tr("misc:quick.map")}>
            <option value="">{tr("misc:quick.chooseMap")}</option>
            {maps.filter((m) => !m.hidden).map((m) => <option key={m.name} value={m.name}>{m.name}</option>)}
          </select>
          <button className="btn primary" type="submit" disabled={!pick}>{tr("misc:quick.changeMapBtn")}</button>
          <button className="btn" type="button" onClick={closePicking}>{tr("misc:quick.cancel")}</button>
        </form>
      )}
      {announcing && (
        <form className="quick-announce" onSubmit={(e) => { e.preventDefault(); announce(); }} onKeyDown={(e) => e.key === "Escape" && closeAnnounce()}>
          <input className="search grow" autoFocus maxLength={120} placeholder={tr("misc:quick.announcePlaceholder")} value={text} onChange={(e) => setText(e.target.value)} />
          <button className="btn primary" type="submit" disabled={!text.trim()}>{tr("misc:quick.send")}</button>
          <button className="btn" type="button" onClick={closeAnnounce}>{tr("misc:quick.cancel")}</button>
        </form>
      )}
    </div>
  );
}
