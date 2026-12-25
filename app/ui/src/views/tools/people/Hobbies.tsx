// Bot people › Hobbies: what bots can be into (people.ini [hobbies]). Each bot has two, from its
// name, and brings them up in chat now and then ({hobby}); a kind of person can fix one. Add, rename
// and take out hobbies, set how common each is, and what bots call each one in chat in every language
// they type in (the person's botchat-user.ini [_hobby]). Loner-Strike's are grouped by kind (words.ts
// HOBBY_GROUPS), a host's own last. Taking one out first shows what names it.

import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { BusyButton, Info } from "../../../ui";
import { sectionLabel } from "../botchat/chatWords";
import { errorText } from "../common/api";
import { fmtLanguage, fmtList, fmtNumber, serverText, tr, useLang, type Vars } from "../../../i18n";
import { NumInput } from "../../../numInput";
import { hobbyUses, hobbyWords, type Catalog, type Hobby, type HobbyEdits, type HobbyUses, type People, type Problem } from "./peopleApi";
import { archLabel, HOBBY_GROUPS, hobbyGroup, hobbyGroupLabel, hobbyId, hobbyLabel, hobbyModsText, TRAIT_WORDS, word } from "./words";
const tx = (k: string, v?: Vars) => tr(`hobbies.${k}`, v, "people");

export const MAX_HOBBIES = 160;

/** The hobby list the page edits: the file's, or Loner-Strike's 16 for a file without one */
export const hobbyList = (people: People, catalog: Catalog): Hobby[] => people.hobbies ?? catalog.builtinHobbies ?? catalog.hobbies.map((id) => ({ id, weight: 10 }));

/** The model with a hobby taken out, and everything that named it: kinds roll theirs instead, pairs
 *  with it go, named bots lose it */
export function withoutHobby(people: People, list: Hobby[], id: string): People {
  const is = (p: { key: string; value: string }) => p.key === "hobby" && p.value.toLowerCase() === id;
  return {
    ...people,
    hobbies: list.filter((h) => h.id !== id),
    archetypes: people.archetypes.map((a) => (a.fixed.some(is) ? { ...a, fixed: a.fixed.filter((f) => !is(f)) } : a)),
    conflicts: people.conflicts.filter((c) => !is(c.a) && !is(c.b)),
    fixed: people.fixed?.map((f) => (f.traits.some(is) ? { ...f, traits: f.traits.filter((t) => !is(t)) } : f)),
  };
}

/** ... with a hobby's id changed, and everything that named it following */
export function renameHobby(people: People, list: Hobby[], from: string, to: string): People {
  const move = <T extends { key: string; value: string }>(p: T): T => (p.key === "hobby" && p.value.toLowerCase() === from ? { ...p, value: to } : p);
  return {
    ...people,
    hobbies: list.map((h) => (h.id === from ? { ...h, id: to } : h)),
    archetypes: people.archetypes.map((a) => ({ ...a, fixed: a.fixed.map(move) })),
    conflicts: people.conflicts.map((c) => ({ a: move(c.a), b: move(c.b) })),
    fixed: people.fixed?.map((f) => ({ ...f, traits: f.traits.map(move) })),
  };
}

/** Loner-Strike's 16 (catalog.shippedHobbies has all it ships; an older app answer only these) */
const BUILTIN = ["wc3", "wow", "halo", "school", "work", "cars", "music", "lan", "cz", "source", "awp", "sleep", "food", "girlfriend", "footy", "metal"];

/** The most a hobby's word can be, in bytes (gm_botchat's buffer; botchat.rs MAX_WORD) */
export const MAX_WORD_BYTES = 40;

/** What's wrong with a word for a hobby in a bot language, as the save would refuse it (botchat.rs
 *  word_problem), or null. Empty is fine: Loner-Strike's word, or the English name, is used. */
export function wordProblem(lang: string, word: string): string | null {
  const w = word.trim();
  if (!w) return null;
  // eslint-disable-next-line no-control-regex
  if (/[\u0000-\u001f\u007f-\u009f]/.test(w)) return tx("wordControl");
  if (/[|{}>]/.test(w)) return tx("wordMarks");
  if (lang === "en" && /[^\x20-\x7e]/.test(w)) return tx("wordPlainEnglish");
  const n = new TextEncoder().encode(w).length;
  if (n > MAX_WORD_BYTES) return tx("wordLong", { n, max: MAX_WORD_BYTES });
  return null;
}

/** The unsaved hobby words the save would refuse, as problems (Bot people turns Save off while any shows) */
export function hobbyWordProblems(edits: HobbyEdits): Problem[] {
  const own: Record<string, string> = {};
  for (const w of edits.words) if (w.lang === "en" && w.word.trim()) own[w.hobby] = w.word.trim();
  const out: Problem[] = [];
  for (const w of edits.words) {
    const why = wordProblem(w.lang, w.word);
    if (why) out.push({ where: `hobby-word:${w.lang}:${w.hobby}`, text: tx("wordProblemFor", { name: hobbyLabel(w.hobby, own), lang: fmtLanguage(w.lang), why }), error: true });
  }
  return out;
}

export function Hobbies({ people, catalog, problems, saved, ownWords, edits, onChange }: {
  people: People;
  catalog: Catalog;
  problems: Problem[];
  /** the ids in the saved file (a rename of one of these is sent with the save) */
  saved: string[];
  /** what the person calls them in English chat, as saved */
  ownWords: Record<string, string>;
  edits: HobbyEdits;
  onChange: (people: People, edits: HobbyEdits) => void;
}) {
  const appLang = useLang((s) => s.lang);
  const list = hobbyList(people, catalog);
  const [lang, setLang] = useState<string | null>(null);
  // (the app's language when bots type in it, else English)
  const en = useQuery({ queryKey: ["tools", "people", "hobby-words", "en"], queryFn: ({ signal }) => hobbyWords("en", signal) });
  const langs = en.data?.langs ?? [];
  const pick = lang ?? (langs.some((l) => l.code === appLang && l.shipped) ? appLang : "en");
  const words = useQuery({ queryKey: ["tools", "people", "hobby-words", pick], queryFn: ({ signal }) => hobbyWords(pick, signal), enabled: !!en.data, retry: false });
  const shown = words.data && words.data.lang === pick ? words.data : null;
  const [newName, setNewName] = useState("");
  const [find, setFind] = useState("");
  const [renaming, setRenaming] = useState<{ id: string; to: string } | null>(null);
  const [removing, setRemoving] = useState<{ id: string; uses: HobbyUses | null; error?: string } | null>(null);

  const total = list.reduce((n, h) => n + h.weight, 0) || 1;
  /** Loner-Strike's own: its chat lines name them, so a rename keeps the id */
  const shipped = catalog.shippedHobbies ?? BUILTIN;
  /** what the person calls it in English, with what's not saved yet */
  const ownEn = (id: string) => {
    const e = [...edits.words].reverse().find((w) => w.lang === "en" && w.hobby === id);
    return e ? e.word : ownWords[id];
  };
  const label = (id: string) => hobbyLabel(id, { [id]: ownEn(id) ?? "" });
  /** what bots type for it in English chat: the person's word, else the id */
  const says = (id: string) => ownEn(id) || id;
  // (by kind: Loner-Strike's in their groups, a host's own last, the list's order inside each; Find: by its
  // name, what bots type or the group it's in)
  const q = find.trim().toLowerCase();
  const fits = (h: Hobby) => !q || [label(h.id), says(h.id), h.id, hobbyGroupLabel(hobbyGroup(h.id))].some((t) => t.toLowerCase().includes(q));
  const groups = [...Object.keys(HOBBY_GROUPS), "own"].map((g) => ({ g, rows: list.filter((h) => hobbyGroup(h.id) === g && fits(h)) })).filter((x) => x.rows.length);
  const wordIn = (id: string) => {
    const e = [...edits.words].reverse().find((w) => w.lang === pick && w.hobby === id);
    return e ? e.word : (shown?.mine[id] ?? "");
  };
  const setWord = (l: string, id: string, w: string, base: HobbyEdits = edits) => ({ ...base, words: [...base.words.filter((x) => !(x.lang === l && x.hobby === id)), { lang: l, hobby: id, word: w }] });
  const setHobby = (id: string, h: Partial<Hobby>) => onChange({ ...people, hobbies: list.map((x) => (x.id === id ? { ...x, ...h } : x)) }, edits);
  /** whether an id is the file's own hobby still (not one renamed away or taken out, whose id a new one took) */
  const inFile = (id: string) => saved.includes(id) && !edits.renamedHobbies.some(([from]) => from === id) && !edits.removedHobbies.includes(id);
  const taken = list.map((h) => h.id);
  // (the add and rename boxes are a hobby's English name, whatever language the words are shown in: plain
  // letters, or the save would refuse it; another language's word goes in that language's box)
  const nameProblem = (n: string, except?: string): string | null => {
    const t = n.trim();
    if (!t) return tx("typeName");
    if (/[^\x20-\x7e]/.test(t)) return pick === "en" ? tx("plainName") : tx("plainNameLang", { lang: fmtLanguage(pick) });
    if (/[|{}>]/.test(t)) return tx("plainName");
    if (t.length > MAX_WORD_BYTES) return tx("shortName");
    if (list.some((h) => h.id !== except && label(h.id).toLowerCase() === t.toLowerCase())) return tx("haveIt");
    return null;
  };

  const add = () => {
    const n = newName.trim();
    if (nameProblem(n) || list.length >= MAX_HOBBIES) return;
    const id = hobbyId(n, taken);
    const next: HobbyEdits = id === n ? edits : setWord("en", id, n);
    onChange({ ...people, hobbies: [...list, { id, weight: 10 }] }, next);
    setNewName("");
  };
  const rename = (id: string, to: string) => {
    const n = to.trim();
    if (nameProblem(n, id)) return;
    setRenaming(null);
    // (Loner-Strike's own keep their ids: its lines name them; only what bots call it changes)
    if (shipped.includes(id)) return onChange(people, setWord("en", id, n === id ? "" : n));
    const nid = hobbyId(n, taken.filter((x) => x !== id));
    let e: HobbyEdits = { ...edits, words: edits.words.map((w) => (w.hobby === id ? { ...w, hobby: nid } : w)) };
    // (renamed again before a save: still one rename, from the id in the file, so the chat lines follow)
    const pending = e.renamedHobbies.find(([, to]) => to === id);
    if (pending) {
      const rest = e.renamedHobbies.filter((r) => r !== pending);
      e = { ...e, renamedHobbies: pending[0] === nid ? rest : [...rest, [pending[0], nid]] };
    } else if (nid !== id && inFile(id)) e = { ...e, renamedHobbies: [...e.renamedHobbies, [id, nid]] };
    e = setWord("en", nid, nid === n ? "" : n, e);
    onChange(nid === id ? people : renameHobby(people, list, id, nid), e);
  };
  const askRemove = async (id: string) => {
    setRemoving({ id, uses: null });
    const r = await hobbyUses(id, { ...people, hobbies: list });
    if (r.error) return setRemoving({ id, uses: null, error: errorText(r.error, tx("couldntCheck")) });
    setRemoving({ id, uses: r });
  };
  const remove = (id: string) => {
    setRemoving(null);
    // (one renamed before the save goes by its id in the file)
    const pending = edits.renamedHobbies.find(([, to]) => to === id);
    const origin = pending ? pending[0] : inFile(id) ? id : null;
    const e: HobbyEdits = {
      ...edits,
      words: edits.words.filter((w) => w.hobby !== id),
      renamedHobbies: edits.renamedHobbies.filter((r) => r !== pending),
      removedHobbies: origin ? [...edits.removedHobbies, origin] : edits.removedHobbies,
    };
    onChange(withoutHobby(people, list, id), e);
  };

  const listProblems = problems.filter((p) => p.where === "hobbies" || p.where.startsWith("hobby:"));
  const langChoices = useMemo(() => langs.filter((l) => l.shipped || l.code === "en"), [langs]);

  return (
    <div className="panel pp-hobbies">
      <p className="muted pp-hint">{tx("intro")}</p>
      {!people.hobbies && <p className="muted pp-hint">{tx("noList")}</p>}
      {listProblems.length > 0 && (
        <ul className="pp-problems">
          {listProblems.map((p, i) => (
            <li key={i} className={p.error ? "pp-error" : "pp-warning"}>
              {tr(p.error ? "problemFix" : "problemNote", { text: serverText(p, "text") }, "people")}
            </li>
          ))}
        </ul>
      )}
      <div className="row pp-hob-lang">
        <label className="pp-hob-langpick">
          <span>{tx("wordsIn")}</span>
          <select value={pick} aria-label={tx("wordsIn")} onChange={(e) => setLang(e.target.value)}>
            {(langChoices.length ? langChoices : [{ code: "en", shipped: true }]).map((l) => (
              <option key={l.code} value={l.code}>
                {fmtLanguage(l.code)}
              </option>
            ))}
          </select>
        </label>
        <Info text={tx("wordsInfo")} />
        {words.isError && <span className="pp-warning">{errorText(words.error, tx("couldntReadWords"))}</span>}
        <input type="search" className="search pp-hob-find" value={find} placeholder={tx("find")} aria-label={tx("find")} onChange={(e) => setFind(e.target.value)} />
      </div>
      {q && !groups.length && <p className="muted pp-hint">{tx("noMatch", { q: find.trim() })}</p>}
      <ul className={`pp-hob-list${pick !== "en" ? " has-word" : ""}`} aria-label={tx("listLabel")}>
        {groups.flatMap(({ g, rows }) => [
          <li key={`group-${g}`} className="pp-hob-group">
            <h3>{hobbyGroupLabel(g)}</h3>
            <span className="muted pp-hob-colhead" aria-hidden="true">{tx("howCommon")}</span>
            {pick !== "en" && <span className="muted pp-hob-colhead pp-hob-colword" aria-hidden="true">{tx("callIt", { lang: fmtLanguage(pick) })}</span>}
          </li>,
          ...rows.map((h) => {
            const share = Math.min(100, (2 * h.weight * 100) / total);
            const builtin = shipped.includes(h.id);
            const u = removing?.id === h.id ? removing : null;
            return (
              <li key={h.id} className="pp-hob-row">
                <div className="pp-hob-name">
                  {renaming?.id === h.id ? (
                    <span className="row pp-hob-rename">
                      <input className="search" autoFocus value={renaming.to} maxLength={40} aria-label={tx("newNameFor", { name: label(h.id) })} onChange={(e) => setRenaming({ id: h.id, to: e.target.value })} onKeyDown={(e) => {
                        if (e.key === "Escape") setRenaming(null);
                        if (e.key === "Enter") rename(h.id, renaming.to);
                      }} />
                      <button type="button" className="btn small" disabled={!!nameProblem(renaming.to, h.id)} onClick={() => rename(h.id, renaming.to)}>
                        {tx("rename")}
                      </button>
                      <button type="button" className="btn small" onClick={() => setRenaming(null)}>
                        {tx("cancel")}
                      </button>
                      {nameProblem(renaming.to, h.id) && <span className="pp-warning">{nameProblem(renaming.to, h.id)}</span>}
                      {builtin && <span className="muted pp-hob-note">{tx("builtinRename", { id: h.id })}</span>}
                    </span>
                  ) : (
                    <>
                      <strong>{label(h.id)}</strong>
                      <span className="muted pp-hob-id" title={tx("idInfo", { id: h.id })}>{tx("botsSay", { word: says(h.id) })}</span>
                    {hobbyModsText(h.mods).length > 0 && (
                      <span className="muted pp-hob-mods" title={tx("modsInfo")}>
                        {tx("modsFor", { list: hobbyModsText(h.mods).join(", ") })}
                      </span>
                    )}
                    </>
                  )}
                </div>
                <label className="pp-hob-common">
                  <span className="muted pp-hob-commonlabel">{tx("howCommon")}</span>
                  <span className="pp-num">
                    <input type="range" min={0} max={100} value={h.weight} aria-label={tx("howCommonFor", { name: label(h.id) })} onChange={(e) => setHobby(h.id, { weight: Number(e.target.value) })} />
                    <NumInput className="search pp-numbox" min={0} max={100} whole value={h.weight} aria-label={tx("howCommonNumber", { name: label(h.id) })} onChange={(weight) => setHobby(h.id, { weight })} />
                  </span>
                  <span className="muted pp-hob-share">{h.weight === 0 ? tx("onlyFixed") : tx("aboutIn100", { n: fmtNumber(share, { maximumFractionDigits: share < 1 ? 1 : 0 }) })}</span>
                </label>
                {pick !== "en" && (
                  <label className="pp-hob-word">
                    <span className="muted pp-hob-wordlabel">{tx("callIt", { lang: fmtLanguage(pick) })}</span>
                    <input className="search" value={wordIn(h.id)} maxLength={80} placeholder={shown?.shipped[h.id] ?? label(h.id)} aria-label={tx("callItFor", { name: label(h.id), lang: fmtLanguage(pick) })} aria-invalid={!!wordProblem(pick, wordIn(h.id))} onChange={(e) => onChange(people, setWord(pick, h.id, e.target.value))} />
                    {wordProblem(pick, wordIn(h.id)) && <span className="pp-warning pp-hob-wordwarn">{wordProblem(pick, wordIn(h.id))}</span>}
                  </label>
                )}
                <span className="pp-hob-actions">
                  <button type="button" className="btn small" onClick={() => setRenaming({ id: h.id, to: builtin ? says(h.id) : label(h.id) })}>
                    {tx("rename")}
                  </button>
                  <BusyButton className="btn small danger" busy={!!u && !u.uses && !u.error} busyLabel={tx("checking")} label={tx("remove")} disabled={list.length <= 2} onClick={() => askRemove(h.id)} />
                </span>
                {u && (u.uses || u.error) && (
                  <div className="pp-hob-remove" role="group" aria-label={tx("removeTitle", { name: label(h.id) })}>
                    {u.error ? <p className="pp-warning">{u.error}</p> : <RemoveSheet name={label(h.id)} uses={u.uses!} />}
                    <span className="row pp-hob-remove-actions">
                      <button type="button" className="btn danger" onClick={() => remove(h.id)}>
                        {tx("removeIt", { name: label(h.id) })}
                      </button>
                      <button type="button" className="btn" onClick={() => setRemoving(null)}>
                        {tx("keepIt")}
                      </button>
                    </span>
                  </div>
                )}
              </li>
            );
          }),
        ])}
      </ul>
      <div className="row pp-add">
        <input className="search pp-newname" value={newName} maxLength={40} placeholder={tx("newHobbyShort")} aria-label={tx("newHobby")} onChange={(e) => setNewName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} />
        <button type="button" className="btn" disabled={!!nameProblem(newName) || list.length >= MAX_HOBBIES} onClick={add}>
          {tx("add")}
        </button>
        {newName && nameProblem(newName) && <span className="pp-warning">{nameProblem(newName)}</span>}
        {list.length >= MAX_HOBBIES && <span className="pp-warning">{tx("full", { n: MAX_HOBBIES })}</span>}
      </div>
      {pick !== "en" && <p className="muted pp-hint">{tx("addEnglishHint", { lang: fmtLanguage(pick) })}</p>}
      <p className="muted pp-hint">
        {tx("keepTheirs")}{" "}
        <button type="button" className="pp-link" onClick={() => window.dispatchEvent(new CustomEvent("ls-leave-for", { detail: "botchat" }))}>
          {tx("openChat")}
        </button>
      </p>
    </div>
  );
}

/** What taking a hobby out does, in plain words */
function RemoveSheet({ name, uses }: { name: string; uses: HobbyUses }) {
  const shipped = Object.entries(uses.chat.shipped);
  const career = uses.career ?? [];
  const friends = uses.friends ?? [];
  const nothing = !uses.kinds.length && !uses.pairs.length && !uses.named.length && !shipped.length && !uses.chat.mine.length && !uses.chat.words.length && !career.length && !friends.length;
  /** a long list of names: the first few, then how many more */
  const some = (names: string[]) => (names.length > 6 ? tx("namesAndMore", { list: fmtList(names.slice(0, 6)), n: names.length - 6 }) : fmtList(names));
  const pair = (p: { key: string; value: string }) => (p.key === "hobby" ? hobbyLabel(p.value) : `${TRAIT_WORDS()[p.key]?.label ?? p.key}: ${word(p.value, p.key)}`);
  return (
    <div className="pp-hob-uses">
      <strong>{tx("removeTitle", { name })}</strong>
      {nothing ? (
        <p className="muted">{tx("usedByNothing")}</p>
      ) : (
        <ul>
          {uses.kinds.length > 0 && <li>{tx("usedByKinds", { count: uses.kinds.length, list: fmtList(uses.kinds.map(archLabel)) })}</li>}
          {uses.pairs.length > 0 && <li>{tx("usedByPairs", { count: uses.pairs.length, list: fmtList(uses.pairs.map((p) => `${pair(p.a)} + ${pair(p.b)}`)) })}</li>}
          {uses.named.length > 0 && <li>{tx("usedByNamed", { count: uses.named.length, list: fmtList(uses.named) })}</li>}
          {shipped.length > 0 && <li>{tx(uses.builtin && (career.length > 0 || friends.length > 0) ? "usedByShippedKept" : "usedByShipped", { list: fmtList(shipped.map(([l, n]) => tx("linesIn", { count: n, lang: fmtLanguage(l) }))) })}</li>}
          {uses.chat.mine.length > 0 && (
            <li>
              {tx("usedByMine", { count: uses.chat.mine.length })}
              <ul className="pp-hob-mine">
                {uses.chat.mine.slice(0, 5).map((m, i) => (
                  <li key={i}>
                    <q>{m.text}</q> <span className="muted">({fmtLanguage(m.lang)}, {sectionLabel(m.section)})</span>
                  </li>
                ))}
              </ul>
            </li>
          )}
          {uses.chat.words.length > 0 && <li>{tx("usedByWords", { list: fmtList(uses.chat.words.map((w) => `${fmtLanguage(w.lang)}: ${w.word}`)) })}</li>}
          {career.length > 0 && <li>{tx("usedByCareer", { count: career.length, list: some(career) })}</li>}
          {friends.length > 0 && <li>{tx("usedByFriends", { count: friends.length, list: some(friends) })}</li>}
          {(career.length > 0 || friends.length > 0) && <li className="muted">{uses.builtin ? tx("elsewhereKeep") : tx("elsewhereLose")}</li>}
        </ul>
      )}
    </div>
  );
}
