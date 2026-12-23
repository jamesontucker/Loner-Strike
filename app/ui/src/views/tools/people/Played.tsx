// Bot people › Played with: the bot regulars you've played with (people/played.rs: what the bots
// remember about you, who was in your last game, your bot friends), each with who they are now. Edit
// opens Named bots' editor on them, filled in with who they are now: the first change (or "Keep them
// as they are") makes them a named bot with exactly those values plus the change, saved with the
// page's Save. Someone already named edits their named bot; a bot friend is their card (Bot friends);
// a Career player's name says Career keeps its own people.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { fmtDate, tr, type Vars } from "../../../i18n";
import { Info, LoadError } from "../../../ui";
import { Empty, Loading } from "../common";
import { errorText } from "../common/api";
import { levelOf, NamedForm } from "./NamedBots";
import { playedList, type Catalog, type Fixed, type People, type PlayedRow, type Problem } from "./peopleApi";
import { archLabel, word } from "./words";

const tx = (k: string, v?: Vars) => tr(`played.${k}`, v, "people");
const PAGE = 100;
/** How many named bots people.ini may hold (people.rs MAX_PEOPLE) */
const MAX_NAMED = 440;
const bare = (n: string) => n.replace(/^\s*[[({<|][^\])}>|]*[\])}>|]\s*/, "").trim().toLowerCase();
const day = (at: number) => (at ? fmtDate(at * 1000, { year: "numeric", month: "short", day: "numeric" }) : "");

export function Played({ people, catalog, problems, want, onChange, onFriends }: {
  people: People;
  catalog: Catalog;
  problems: Problem[];
  /** a bot to open the editor on (Edit in Bot people), and when it was asked for */
  want: { name: string; at: number } | null;
  onChange: (p: People) => void;
  /** opens Bot friends (a friend's card is who they are) */
  onFriends: () => void;
}) {
  const q = useQuery({ queryKey: ["botpeople", "played"], queryFn: ({ signal }) => playedList(signal), staleTime: 10_000 });
  const [find, setFind] = useState("");
  const [open, setOpen] = useState<string | null>(null);
  const [shown, setShown] = useState(PAGE);
  const fixed = people.fixed ?? [];
  const namedAt = (n: string) => fixed.findIndex((f) => bare(f.name) === bare(n));
  const rows = q.data?.bots ?? [];
  const list = useMemo(() => {
    const w = find.trim().toLowerCase();
    return w ? rows.filter((r) => r.name.toLowerCase().includes(w) || r.nickname.toLowerCase().includes(w) || archLabel(r.arch).toLowerCase().includes(w)) : rows;
  }, [rows, find]);
  // (Edit in Bot people from another page: that bot, found and opened; one not in the list yet
  // still opens, worked out from its name, once the list is here)
  const asked = useRef(0);
  useEffect(() => {
    if (!want || asked.current === want.at || !q.data) return;
    asked.current = want.at;
    const r = rows.find((x) => bare(x.name) === bare(want.name));
    setFind(r ? "" : want.name);
    setOpen(r ? r.name : want.name);
    setTimeout(() => document.querySelector(`[data-played="${CSS.escape(r?.name ?? want.name)}"]`)?.scrollIntoView({ block: "center" }), 0);
  }, [want, q.data]); // eslint-disable-line react-hooks/exhaustive-deps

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
    return (
      <li key={r.name} className="pp-name-row pp-played-row" data-played={r.name}>
        <strong className="pp-name-text">{r.name}</strong>
        <span className="muted pp-who">
          {named && <span className="tag pp-named-tag" title={tr("people:named.namedTagInfo")}>{tr("people:named.namedTag")}</span>}
          {r.friend && <span className="tag pp-named-tag">{tx("friendTag")}</span>}
          {r.career.length > 0 && <span className="tag dim pp-named-tag" title={tx("careerNote", { list: r.career.join(", ") })}>{tx("careerTag")}</span>}
          {[arch ? archLabel(arch) : "", style ? word(style) : "", aim != null ? tr("people:named.aimIs", { n: aim, level: tr(`people:named.level.${levelOf(aim)}`) }) : ""].filter(Boolean).join(" · ")}
          {bits.length > 0 && <span className="pp-played-seen">{bits.join(" · ")}</span>}
        </span>
        <span className="pp-name-actions">
          {r.friend ? (
            <button type="button" className="btn small" onClick={onFriends}>{tx("friendCard")}</button>
          ) : (
            <button type="button" className="btn small" aria-expanded={isOpen} aria-label={tx("editIt", { name: r.name })} onClick={() => setOpen(isOpen ? null : r.name)}>
              {isOpen ? tr("people:named.close") : tr("people:named.edit")}
            </button>
          )}
        </span>
        {isOpen && !r.friend && (
          <div className="pp-played-edit">
            <p className="muted pp-hint">
              {named ? tx("editNamed", { name: r.name }) : tx(r.from === "game" ? "fromGame" : "fromName", { name: r.name })}
              {!named && <> {tx("becomesNamed", { name: r.name })}</>}
            </p>
            {r.career.length > 0 && <p className="pp-warning pp-hint" role="note">{tx("careerNote", { list: r.career.join(", ") })}</p>}
            <NamedForm f={f} archetypes={people.archetypes.map((a) => a.name)} kinds={people.archetypes} catalog={catalog} problems={named ? problems.filter((p) => p.where === `fixed:${i}`) : []} onChange={(x) => put(i, x)} />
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
    return { name, arch: base.arch === "-" ? "" : base.arch, traits: {}, hobbies: [], aim: base.aim ?? 50, reflexes: base.reflexes ?? 50, aggression: base.aggression ?? 50, teamwork: base.teamwork ?? 50, from: "name", lastSeen: 0, days: 0, games: null, killedYou: 0, youKilled: 0, feeling: null, nickname: "", lastGame: null, named: i >= 0, friend: null, career: [], fixed: base };
  };

  return (
    <div className="pp-named">
      <div className="panel">
        <h3>{tx("title")} <span className="muted pp-count">{rows.length}</span></h3>
        <p className="muted pp-hint">{tx("intro")}</p>
        {v && !v.game && <p className="muted pp-hint">{tx("noGame")}</p>}
        {v && v.game && !v.memoryOn && <p className="muted pp-hint">{tx("memoryOff")}</p>}
        {rows.length === 0 && !extra ? (
          <Empty plain title={tx("none")} text={tx("noneText")} />
        ) : (
          <>
            <input className="search" type="search" placeholder={tx("search")} aria-label={tx("search")} value={find} onChange={(e) => (setFind(e.target.value), setShown(PAGE))} />
            <ul className="pp-names pp-named-list pp-played-list">
              {extra && row(extraRow(extra), false)}
              {list.slice(0, shown).map((r) => row(r))}
            </ul>
            {list.length === 0 && !extra && <p className="muted">{tx("noMatch")}</p>}
            {list.length > shown && (
              <button type="button" className="btn" onClick={() => setShown(shown + PAGE)}>{tx("showMore", { n: list.length - shown })}</button>
            )}
          </>
        )}
      </div>
    </div>
  );
}
