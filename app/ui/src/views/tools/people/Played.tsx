// Bot people › Played with: the bot regulars you've played with (people/played.rs: who the game played
// them as, what the bots remember about you, who was in your last game, your bot friends), each with who
// they are now and how sure that is: exactly as you last played them (people_played.txt or your last
// game), or worked out from the name. Edit opens Named bots' editor on them, filled in with that, each
// field marked as played or set by you with its own Reset (and Reset all): the first change (or "Keep
// them as they are") makes them a named bot with exactly those values plus the change. Several at once:
// pick them, then keep them as they are, put named ones back as played, or stop naming them. Every change
// goes into the page's model and the page's Save writes it (its Undo toast puts the file back). Someone
// already named edits their named bot; a bot friend is their card (Bot friends); a Career player's name
// says Career keeps its own people.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { fmtDate, fmtList, tr, type Vars } from "../../../i18n";
import { BusyButton, Info, LoadError, useToast } from "../../../ui";
import { Empty, Loading } from "../common";
import { errorText } from "../common/api";
import { AS_PLAYED, levelOf, NamedForm, resetFields } from "./NamedBots";
import { playedList, type Catalog, type Fixed, type People, type PlayedRow, type Problem } from "./peopleApi";
import { archLabel, word } from "./words";

const tx = (k: string, v?: Vars) => tr(`played.${k}`, v, "people");
const PAGE = 100;
/** How many named bots people.ini may hold (people.rs MAX_PEOPLE) */
const MAX_NAMED = 440;
const bare = (n: string) => n.replace(/^\s*[[({<|][^\])}>|]*[\])}>|]\s*/, "").trim().toLowerCase();
const day = (at: number) => (at ? fmtDate(at * 1000, { year: "numeric", month: "short", day: "numeric" }) : "");
const SORTS = ["seen", "games", "name", "aim"] as const;
type Sort = (typeof SORTS)[number];
const SHOWS = ["all", "named", "notNamed", "friends", "career", "played", "name"] as const;
type Show = (typeof SHOWS)[number];

export function Played({ people, saved, catalog, problems, want, onChange, onFriends, onSave, saving }: {
  people: People;
  /** the named bots as saved (what Save would change is the difference) */
  saved: Fixed[];
  catalog: Catalog;
  problems: Problem[];
  /** a bot to open the editor on (Edit in Bot people), and when it was asked for */
  want: { name: string; at: number } | null;
  onChange: (p: People) => void;
  /** opens Bot friends (a friend's card is who they are) */
  onFriends: () => void;
  /** the page's Save, and whether it's saving now */
  onSave: () => void;
  saving: boolean;
}) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["botpeople", "played"], queryFn: ({ signal }) => playedList(signal), staleTime: 10_000 });
  const [find, setFind] = useState("");
  const [sort, setSort] = useState<Sort>("seen");
  const [show, setShow] = useState<Show>("all");
  const [open, setOpen] = useState<string | null>(null);
  const [shown, setShown] = useState(PAGE);
  const [picked, setPicked] = useState<Set<string>>(() => new Set());
  const fixed = people.fixed ?? [];
  const namedAt = (n: string) => fixed.findIndex((f) => bare(f.name) === bare(n));
  const rows = q.data?.bots ?? [];
  const list = useMemo(() => {
    const w = find.trim().toLowerCase();
    const named = (r: PlayedRow) => (people.fixed ?? []).some((f) => bare(f.name) === bare(r.name));
    const keep = (r: PlayedRow) =>
      show === "all" ||
      (show === "named" && named(r)) ||
      (show === "notNamed" && !named(r) && !r.friend) ||
      (show === "friends" && !!r.friend) ||
      (show === "career" && r.career.length > 0) ||
      (show === "played" && r.sure === "played") ||
      (show === "name" && r.sure === "name");
    const found = rows.filter((r) => keep(r) && (!w || r.name.toLowerCase().includes(w) || r.nickname.toLowerCase().includes(w) || archLabel(r.arch).toLowerCase().includes(w)));
    const by = (a: PlayedRow, b: PlayedRow) =>
      sort === "name" ? 0 : sort === "games" ? (b.games ?? b.days) - (a.games ?? a.days) : sort === "aim" ? b.aim - a.aim : b.lastSeen - a.lastSeen;
    return [...found].sort((a, b) => by(a, b) || a.name.localeCompare(b.name));
  }, [rows, find, sort, show, people.fixed]);
  // (Edit in Bot people from another page: that bot, found and opened; one not in the list yet
  // still opens, worked out from its name, once the list is here)
  const asked = useRef(0);
  useEffect(() => {
    if (!want || asked.current === want.at || !q.data) return;
    asked.current = want.at;
    const r = rows.find((x) => bare(x.name) === bare(want.name));
    setFind(r ? "" : want.name);
    setShow("all");
    setOpen(r ? r.name : want.name);
    setTimeout(() => document.querySelector(`[data-played="${CSS.escape(r?.name ?? want.name)}"]`)?.scrollIntoView({ block: "center" }), 0);
  }, [want, q.data]); // eslint-disable-line react-hooks/exhaustive-deps

  // what Save would change in the named bots (this tab's changes and any other's)
  const pending = useMemo(() => {
    const was = new Map(saved.map((f) => [bare(f.name), f]));
    const now = new Map((people.fixed ?? []).map((f) => [bare(f.name), f]));
    const out: { name: string; how: "named" | "changed" | "unnamed" }[] = [];
    for (const [k, f] of now) {
      const w = was.get(k);
      if (!w) out.push({ name: f.name, how: "named" });
      else if (JSON.stringify(w) !== JSON.stringify(f)) out.push({ name: f.name, how: "changed" });
    }
    for (const [k, f] of was) if (!now.has(k)) out.push({ name: f.name, how: "unnamed" });
    return out;
  }, [saved, people.fixed]);

  if (q.isPending) return <Loading text={tx("reading")} />;
  if (q.isError) return <LoadError text={errorText(q.error, tx("couldntRead"))} onRetry={() => q.refetch()} />;
  const v = q.data;
  // (asked for by name and not in the list: a row of its own, worked out from the name, edited the same way)
  const extra = open && !rows.some((r) => bare(r.name) === bare(open)) ? open : null;

  /** the named bot this row edits: theirs in the editor (unsaved changes too), else who they are now */
  const draftOf = (r: PlayedRow): { f: Fixed; i: number } => {
    const i = namedAt(r.name);
    return i >= 0 ? { f: fixed[i], i } : { f: r.fixed, i: -1 };
  };
  const put = (i: number, f: Fixed) => onChange({ ...people, fixed: i >= 0 ? fixed.map((x, j) => (j === i ? f : x)) : [...fixed, f] });
  const full = fixed.length >= MAX_NAMED;
  const sureText = (r: PlayedRow) => (r.sure === "played" ? (r.playedAt ? tx("surePlayed", { date: day(r.playedAt) }) : tx("surePlayedUndated")) : tx("sureName"));

  // ---- several at once ----
  const pickable = (r: PlayedRow) => !r.friend;
  const pickedRows = rows.filter((r) => picked.has(r.name) && pickable(r));
  const toKeep = pickedRows.filter((r) => namedAt(r.name) < 0);
  const toReset = pickedRows.filter((r) => namedAt(r.name) >= 0);
  const pick = (n: string, on: boolean) => setPicked((s) => {
    const x = new Set(s);
    if (on) x.add(n);
    else x.delete(n);
    return x;
  });
  const shownPickable = list.slice(0, shown).filter(pickable);
  const allShownPicked = shownPickable.length > 0 && shownPickable.every((r) => picked.has(r.name));
  const done = (count: number, k: string) => {
    setPicked(new Set());
    toast(tx(k, { n: count }));
  };
  const keepAll = () => {
    const room = Math.max(0, MAX_NAMED - fixed.length);
    const add = toKeep.slice(0, room).map((r) => r.asPlayed);
    onChange({ ...people, fixed: [...fixed, ...add] });
    if (add.length < toKeep.length) toast(tx("bulkNoRoom", { n: toKeep.length - add.length }), true);
    done(add.length, "bulkKept");
  };
  const resetAll = () => {
    const by = new Map(toReset.map((r) => [bare(r.name), r.asPlayed]));
    onChange({ ...people, fixed: fixed.map((f) => (by.has(bare(f.name)) ? resetFields(f, by.get(bare(f.name))!, AS_PLAYED) : f)) });
    done(toReset.length, "bulkReset");
  };
  const unnameAll = () => {
    const gone = new Set(toReset.map((r) => bare(r.name)));
    onChange({ ...people, fixed: fixed.filter((f) => !gone.has(bare(f.name))) });
    done(toReset.length, "bulkUnnamed");
  };

  /** `known`: who they are came with the list (not a name asked for that it doesn't have) */
  const row = (r: PlayedRow, known = true) => {
    const { f, i } = draftOf(r);
    const named = i >= 0;
    const isOpen = open !== null && bare(open) === bare(r.name);
    // (a named bot as the editor has them now, unsaved changes too)
    const arch = named && f.arch !== "-" ? f.arch : r.arch;
    const style = (named ? f.traits.find((t) => t.key === "style")?.value : undefined) ?? r.traits.style;
    const aim = named ? (f.aim ?? (known ? r.aim : null)) : known ? r.aim : null;
    const bits = [
      r.lastSeen ? tx("lastSeen", { date: day(r.lastSeen) }) : "",
      r.games != null ? tx("games", { n: r.games }) : r.days ? tx("days", { n: r.days }) : "",
      r.lastGame ? tx("lastGame", { kills: r.lastGame.kills, deaths: r.lastGame.deaths }) : "",
    ].filter(Boolean);
    const editId = `pp-played-edit-${r.name.replace(/[^\w-]/g, "_")}`;
    return (
      <li key={r.name} className={`pp-name-row pp-played-row${picked.has(r.name) ? " on" : ""}`} data-played={r.name}>
        {known && (
          <input type="checkbox" className="pp-played-pick" checked={picked.has(r.name)} disabled={!pickable(r)} title={r.friend ? tx("pickFriend") : undefined} aria-label={tx("pick", { name: r.name })} onChange={(e) => pick(r.name, e.target.checked)} />
        )}
        <strong className="pp-name-text">{r.name}</strong>
        <span className="muted pp-who">
          {named && <span className="tag pp-named-tag" title={tr("people:named.namedTagInfo")}>{tr("people:named.namedTag")}</span>}
          {r.friend && <span className="tag pp-named-tag">{tx("friendTag")}</span>}
          {r.career.length > 0 && <span className="tag dim pp-named-tag" title={tx("careerNote", { list: r.career.join(", ") })}>{tx("careerTag")}</span>}
          {[arch ? archLabel(arch) : "", style ? word(style) : "", aim != null ? tr("people:named.aimIs", { n: aim, level: tr(`people:named.level.${levelOf(aim)}`) }) : ""].filter(Boolean).join(" · ")}
          {known && (
            <span className={`pp-played-sure${r.sure === "played" ? " exact" : ""}`} data-sure={r.sure}>
              <span className="pp-sure-dot" aria-hidden="true" />
              {sureText(r)}
            </span>
          )}
          {bits.length > 0 && <span className="pp-played-seen">{bits.join(" · ")}</span>}
        </span>
        <span className="pp-name-actions">
          {r.friend ? (
            <button type="button" className="btn small" onClick={onFriends}>{tx("friendCard")}</button>
          ) : (
            <button type="button" className="btn small" aria-expanded={isOpen} aria-controls={isOpen ? editId : undefined} aria-label={tx("editIt", { name: r.name })} onClick={() => setOpen(isOpen ? null : r.name)}>
              {isOpen ? tr("people:named.close") : tr("people:named.edit")}
            </button>
          )}
        </span>
        {isOpen && !r.friend && (
          <div
            id={editId}
            className="pp-played-edit"
            role="group"
            aria-label={tx("editIt", { name: r.name })}
            onKeyDown={(e) => {
              // (Escape closes the editor, back on its Edit button)
              if (e.key !== "Escape" || (e.target as HTMLElement).tagName === "SELECT") return;
              e.stopPropagation();
              setOpen(null);
              setTimeout(() => (document.querySelector(`[data-played="${CSS.escape(r.name)}"] .pp-name-actions button`) as HTMLElement | null)?.focus(), 0);
            }}
          >
            <p className="muted pp-hint">
              {named ? tx("editNamed", { name: r.name }) : tx(known && r.sure === "played" ? (r.from === "game" ? "fromGame" : "fromPlayed") : "fromName", { name: r.name })}
              {!named && <> {tx("becomesNamed", { name: r.name })}</>}
            </p>
            {r.career.length > 0 && <p className="pp-warning pp-hint" role="note">{tx("careerNote", { list: r.career.join(", ") })}</p>}
            <NamedForm f={f} archetypes={people.archetypes.map((a) => a.name)} kinds={people.archetypes} catalog={catalog} problems={named ? problems.filter((p) => p.where === `fixed:${i}`) : []} onChange={(x) => put(i, x)} base={r.asPlayed} baseSure={known ? r.sure : "name"} />
            {!named && (
              <div className="row pp-add">
                <button type="button" className="btn" disabled={full} onClick={() => put(-1, f)}>{tx("keepAsTheyAre")}</button>
                <Info text={tx("keepAsTheyAreInfo")} />
                {full && <span className="pp-warning">{tx("full")}</span>}
              </div>
            )}
          </div>
        )}
      </li>
    );
  };

  // (someone asked for by name the list doesn't have: worked out from the name, as /played/edit does)
  const extraRow = (name: string): PlayedRow => {
    const i = namedAt(name);
    const base: Fixed = i >= 0 ? fixed[i] : { name, arch: "-", traits: [], aim: null, reflexes: null, aggression: null, teamwork: null, sex: "", other: [] };
    return { name, arch: base.arch === "-" ? "" : base.arch, traits: {}, hobbies: [], aim: base.aim ?? 50, reflexes: base.reflexes ?? 50, aggression: base.aggression ?? 50, teamwork: base.teamwork ?? 50, from: "name", sure: "name", playedAt: 0, lastSeen: 0, days: 0, games: null, killedYou: 0, youKilled: 0, feeling: null, nickname: "", lastGame: null, named: i >= 0, friend: null, career: [], fixed: base, asPlayed: base };
  };

  const exact = rows.filter((r) => r.sure === "played").length;
  const pendingText = (() => {
    if (!pending.length) return "";
    const word1 = (p: (typeof pending)[number]) => tx(`pending.${p.how}`, { name: p.name });
    const first = pending.slice(0, 4).map(word1);
    return fmtList(pending.length > 4 ? [...first, tx("pending.more", { n: pending.length - 4 })] : first);
  })();

  return (
    <div className="pp-named pp-played">
      <div className="panel">
        <h3>{tx("title")} <span className="muted pp-count">{rows.length}</span></h3>
        <p className="muted pp-hint">{tx("intro")}</p>
        {v && !v.game && <p className="muted pp-hint">{tx("noGame")}</p>}
        {v && v.game && !v.memoryOn && <p className="muted pp-hint">{tx("memoryOff")}</p>}
        {rows.length > 0 && <p className="muted pp-hint" data-exact>{exact === rows.length ? tx("allExact") : tx("someExact", { n: exact, total: rows.length })}</p>}
        {pending.length > 0 && (
          <div className="pp-played-pending" role="status">
            <p className="pp-hint">
              <strong>{tx("pending.title")}</strong> {pendingText}
            </p>
            <p className="muted pp-hint">{tx("pending.what")}</p>
            <div className="row">
              <BusyButton className="btn primary small" busy={saving} label={tx("pending.save")} busyLabel={tr("people:busy.saving")} onClick={onSave} />
            </div>
          </div>
        )}
        {rows.length === 0 && !extra ? (
          <Empty plain title={tx("none")} text={tx("noneText")} />
        ) : (
          <>
            <div className="row pp-played-tools">
              <input className="search" type="search" placeholder={tx("search")} aria-label={tx("search")} value={find} onChange={(e) => (setFind(e.target.value), setShown(PAGE))} />
              <label className="pp-played-pickone">
                <span>{tx("sortBy")}</span>
                <select value={sort} aria-label={tx("sortBy")} onChange={(e) => setSort(e.target.value as Sort)}>
                  {SORTS.map((k) => (
                    <option key={k} value={k}>{tx(`sort.${k}`)}</option>
                  ))}
                </select>
              </label>
              <label className="pp-played-pickone">
                <span>{tx("showLabel")}</span>
                <select value={show} aria-label={tx("showLabel")} onChange={(e) => (setShow(e.target.value as Show), setShown(PAGE))}>
                  {SHOWS.map((k) => (
                    <option key={k} value={k}>{tx(`show.${k}`)}</option>
                  ))}
                </select>
              </label>
            </div>
            <div className="row pp-played-bulk" role="toolbar" aria-label={tx("bulkLabel")}>
              <label className="pp-played-all">
                <input type="checkbox" checked={allShownPicked} disabled={!shownPickable.length} onChange={(e) => setPicked(e.target.checked ? new Set([...picked, ...shownPickable.map((r) => r.name)]) : new Set([...picked].filter((n) => !shownPickable.some((r) => r.name === n))))} />
                <span>{picked.size ? tx("pickedN", { n: pickedRows.length }) : tx("pickShown")}</span>
              </label>
              {picked.size > 0 && (
                <>
                  <button type="button" className="btn small" disabled={!toKeep.length || full} title={tx("bulkKeepInfo")} onClick={keepAll}>{tx("bulkKeep", { n: toKeep.length })}</button>
                  <button type="button" className="btn small" disabled={!toReset.length} title={tx("bulkResetInfo")} onClick={resetAll}>{tx("bulkResetBtn", { n: toReset.length })}</button>
                  <button type="button" className="btn small" disabled={!toReset.length} title={tx("bulkUnnameInfo")} onClick={unnameAll}>{tx("bulkUnname", { n: toReset.length })}</button>
                  <button type="button" className="btn small quiet" onClick={() => setPicked(new Set())}>{tx("pickNone")}</button>
                </>
              )}
            </div>
            <ul className="pp-names pp-named-list pp-played-list" aria-label={tx("title")}>
              {extra && row(extraRow(extra), false)}
              {list.slice(0, shown).map((r) => row(r))}
            </ul>
            {list.length === 0 && !extra && <p className="muted">{tx(find.trim() || show === "all" ? "noMatch" : `showNone.${show}`)}</p>}
            {list.length > shown && (
              <button type="button" className="btn" onClick={() => setShown(shown + PAGE)}>{tx("showMore", { n: list.length - shown })}</button>
            )}
          </>
        )}
      </div>
    </div>
  );
}
