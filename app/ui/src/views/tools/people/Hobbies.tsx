// Bot people › Hobbies: what bots can be into (people.ini [hobbies]). Each bot has two, from its
// name, and brings them up in chat now and then ({hobby}); a kind of person can fix one. Add, rename
// and take out hobbies, set how common each is and whether only men or women are into it, and what
// bots call each one in chat in every language they type in (the person's botchat-user.ini [_hobby]).
// Taking one out first shows what names it.

import { useQuery } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import { BusyButton, Info } from "../../../ui";
import { sectionLabel } from "../botchat/chatWords";
import { errorText } from "../common/api";
import { fmtLanguage, fmtList, fmtNumber, tr, useLang, type Vars } from "../../../i18n";
import { NumInput } from "../../../numInput";
import { hobbyUses, hobbyWords, type Catalog, type Hobby, type HobbyEdits, type HobbyUses, type People, type Problem } from "./peopleApi";
import { archLabel, hobbyId, hobbyLabel, TRAIT_WORDS, word } from "./words";
const tx = (k: string, v?: Vars) => tr(`hobbies.${k}`, v, "people");

export const MAX_HOBBIES = 64;

/** The hobby list the page edits: the file's, or Loner-Strike's 16 for a file without one */
export const hobbyList = (people: People, catalog: Catalog): Hobby[] => people.hobbies ?? catalog.builtinHobbies ?? catalog.hobbies.map((id) => ({ id, weight: 10, sex: id === "girlfriend" ? "man" : "" }));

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

const BUILTIN = ["wc3", "wow", "halo", "school", "work", "cars", "music", "lan", "cz", "source", "awp", "sleep", "food", "girlfriend", "footy", "metal"];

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
  const [renaming, setRenaming] = useState<{ id: string; to: string } | null>(null);
  const [removing, setRemoving] = useState<{ id: string; uses: HobbyUses | null; error?: string } | null>(null);

  const total = list.reduce((n, h) => n + h.weight, 0) || 1;
  /** what the person calls it in English, with what's not saved yet */
  const ownEn = (id: string) => {
    const e = [...edits.words].reverse().find((w) => w.lang === "en" && w.hobby === id);
    return e ? e.word : ownWords[id];
  };
  const label = (id: string) => hobbyLabel(id, { [id]: ownEn(id) ?? "" });
  /** what bots type for it in English chat: the person's word, else the id */
  const says = (id: string) => ownEn(id) || id;
  const wordIn = (id: string) => {
    const e = [...edits.words].reverse().find((w) => w.lang === pick && w.hobby === id);
    return e ? e.word : (shown?.mine[id] ?? "");
  };
  const setWord = (l: string, id: string, w: string, base: HobbyEdits = edits) => ({ ...base, words: [...base.words.filter((x) => !(x.lang === l && x.hobby === id)), { lang: l, hobby: id, word: w }] });
  const setHobby = (id: string, h: Partial<Hobby>) => onChange({ ...people, hobbies: list.map((x) => (x.id === id ? { ...x, ...h } : x)) }, edits);
  const taken = list.map((h) => h.id);
  const nameProblem = (n: string, except?: string): string | null => {
    const t = n.trim();
    if (!t) return tx("typeName");
    if (/[|{}>]/.test(t) || (pick === "en" && /[^\x20-\x7e]/.test(t))) return tx("plainName");
    if (t.length > 40) return tx("shortName");
    if (list.some((h) => h.id !== except && label(h.id).toLowerCase() === t.toLowerCase())) return tx("haveIt");
    return null;
  };

  const add = () => {
    const n = newName.trim();
    if (nameProblem(n) || list.length >= MAX_HOBBIES) return;
    const id = hobbyId(n, taken);
    const next: HobbyEdits = id === n ? edits : setWord("en", id, n);
    onChange({ ...people, hobbies: [...list, { id, weight: 10, sex: "" }] }, next);
    setNewName("");
  };
  const rename = (id: string, to: string) => {
    const n = to.trim();
    if (nameProblem(n, id)) return;
    setRenaming(null);
    // (Loner-Strike's own keep their ids: its lines name them; only what bots call it changes)
    if (BUILTIN.includes(id)) return onChange(people, setWord("en", id, n === id ? "" : n));
    const nid = hobbyId(n, taken.filter((x) => x !== id));
    let e: HobbyEdits = { ...edits, words: edits.words.map((w) => (w.hobby === id ? { ...w, hobby: nid } : w)) };
    if (nid !== id && saved.includes(id)) e = { ...e, renamedHobbies: [...e.renamedHobbies, [id, nid]] };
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
    const e: HobbyEdits = { ...edits, words: edits.words.filter((w) => w.hobby !== id), removedHobbies: saved.includes(id) ? [...edits.removedHobbies, id] : edits.removedHobbies };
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
              {tr(p.error ? "problemFix" : "problemNote", { text: p.text }, "people")}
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
      </div>
      <ul className="pp-hob-list" aria-label={tx("listLabel")}>
        {list.map((h) => {
          const share = Math.min(100, (2 * h.weight * 100) / total);
          const builtin = BUILTIN.includes(h.id);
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
                  </>
                )}
              </div>
              <label className="pp-hob-common">
                <span className="muted">{tx("howCommon")}</span>
                <span className="pp-num">
                  <input type="range" min={0} max={100} value={h.weight} aria-label={tx("howCommonFor", { name: label(h.id) })} onChange={(e) => setHobby(h.id, { weight: Number(e.target.value) })} />
                  <NumInput className="search pp-numbox" min={0} max={100} whole value={h.weight} aria-label={tx("howCommonNumber", { name: label(h.id) })} onChange={(weight) => setHobby(h.id, { weight })} />
                </span>
                <span className="muted pp-hob-share">{h.weight === 0 ? tx("onlyFixed") : tx("aboutIn100", { n: fmtNumber(share, { maximumFractionDigits: share < 1 ? 1 : 0 }) })}</span>
              </label>
              <label className="pp-hob-who">
                <span className="muted">{tx("whosInto")}</span>
                <select value={h.sex} aria-label={tx("whosIntoFor", { name: label(h.id) })} onChange={(e) => setHobby(h.id, { sex: e.target.value })}>
                  <option value="">{tx("anyone")}</option>
                  <option value="man">{tx("onlyMen")}</option>
                  <option value="woman">{tx("onlyWomen")}</option>
                </select>
              </label>
              {pick !== "en" && (
                <label className="pp-hob-word">
                  <span className="muted">{tx("callIt", { lang: fmtLanguage(pick) })}</span>
                  <input className="search" value={wordIn(h.id)} maxLength={40} placeholder={shown?.shipped[h.id] ?? label(h.id)} aria-label={tx("callItFor", { name: label(h.id), lang: fmtLanguage(pick) })} onChange={(e) => onChange(people, setWord(pick, h.id, e.target.value))} />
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
        })}
      </ul>
      <div className="row pp-add">
        <input className="search pp-newname" value={newName} maxLength={40} placeholder={tx("newHobby")} aria-label={tx("newHobby")} onChange={(e) => setNewName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && add()} />
        <button type="button" className="btn" disabled={!!nameProblem(newName) || list.length >= MAX_HOBBIES} onClick={add}>
          {tx("add")}
        </button>
        {newName && nameProblem(newName) && <span className="pp-warning">{nameProblem(newName)}</span>}
        {list.length >= MAX_HOBBIES && <span className="pp-warning">{tx("full", { n: MAX_HOBBIES })}</span>}
      </div>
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
  const nothing = !uses.kinds.length && !uses.pairs.length && !uses.named.length && !shipped.length && !uses.chat.mine.length && !uses.chat.words.length;
  const pair = (p: { key: string; value: string }) => (p.key === "hobby" ? hobbyLabel(p.value) : `${TRAIT_WORDS()[p.key]?.label ?? p.key}: ${word(p.value)}`);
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
          {shipped.length > 0 && <li>{tx("usedByShipped", { list: fmtList(shipped.map(([l, n]) => tx("linesIn", { count: n, lang: fmtLanguage(l) }))) })}</li>}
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
        </ul>
      )}
    </div>
  );
}
