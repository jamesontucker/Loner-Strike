// Bot people: who the bots are, edited with real controls instead of in people.ini.
// Every bot is someone, worked out from its name: a kind of person (picked by how common each
// kind is) fixes a few traits, the rest are rolled. Here: the kinds, how common each trait
// is, what never goes together, and the regulars' names (with who each name turns out to be).
// Unsaved work stays: the files are read once (not again when the window comes back), fresh data
// that arrives while there are edits waits behind a "changed since" note, and leaving asks first
// (useDirty, with Save and leave), from the sidebar and from the page's own links too.

import { SideNav } from "../../../SideNav";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { Banner, BusyButton, Info, LoadError, Segmented, SexPick, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { ActionBar } from "../common/ActionBar";
import { Empty, Loading, Row, Rows } from "../common";
import { errorText, useBusy } from "../common/api";
import { checkPeople, exportPeople, importPeople, NO_HOBBY_EDITS, peopleStatus, restorePeople, savePeople, sexOfPick, sexPickOf, shippedPeople, type Arch, type Catalog, type HobbyEdits, type NameEdits, type People as PeopleModel, type Problem, type Status, type Who } from "./peopleApi";
import { archLabel, cheatWord, groupLabel, HACKER_LEVEL, hobbyLabel, letterDesc, STYLE_NOTES, TRAIT_WORDS, word } from "./words";
import { hobbyList, hobbyWordProblems, Hobbies } from "./Hobbies";
import "./people.css";
import { PeopleFriends } from "../../botfriends/PeopleFriends";
import { RemembersYou } from "../../botmemory/Detail";
import { NamedBots, namedAge } from "./NamedBots";
import { Played } from "./Played";
import { takePeopleEdit } from "./editLink";
import { ageBand, useVoices, voiceFits } from "../../career/more/VoicePick";
import { fmtList, fmtNumber, fmtPercent, serverText, tr, Trans, type Vars } from "../../../i18n";
import { useDirty, useSaveOnQuit } from "../../../store";
import { useLeaveFor } from "../common/shell";
const tx = (k: string, v?: Vars) => tr(k, v, "people");

type Tab = "kinds" | "weights" | "hobbies" | "never" | "names" | "named" | "played" | "friends";
const PART_LABEL = { kinds: "tabKinds", weights: "tabWeights", hobbies: "tabHobbies", never: "tabNever" } as const;
const NO_EDITS: NameEdits = { renamed: [], removed: [], added: [] };
const PAGE = 200;

const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

/** A name problem the game would trip on (gm_pubserver's rules), or null. */
function nameProblem(n: string, names: string[]): string | null {
  if (!n.trim()) return tx("typeName");
  if (n.trim() !== n) return tx("noSpacesStartEnd");
  if (n.includes('"')) return tx("noQuotesGameCouldnt");
  if (/^[;#]/.test(n)) return tx("nameStartsBad");
  if (new TextEncoder().encode(n).length >= 32) return tx("keepUnder32Characters");
  if (/(^|\D)(19[5-9]\d|20[0-3]\d)(\D|$)/.test(n)) return tx("noYearsGameSkips");
  if (names.includes(n)) return tx("nameAlreadyList");
  return null;
}

function ProblemList({ list }: { list: Problem[] }) {
  if (!list.length) return null;
  return (
    <ul className="pp-problems">
      {list.map((p, i) => (
        <li key={i} className={p.error ? "pp-error" : "pp-warning"}>
          {tx(p.error ? "problemFix" : "problemNote", { text: serverText(p, "text") })}
        </li>
      ))}
    </ul>
  );
}

/** One kind of person's form. */
function KindForm({ arch, index, people, catalog, groups, problems, who, hobbyName, onChange }: {
  arch: Arch;
  index: number;
  people: PeopleModel;
  catalog: Catalog;
  groups: string[];
  problems: Problem[];
  who: Who[];
  hobbyName: (id: string) => string;
  onChange: (a: Arch) => void;
}) {
  const total = people.archetypes.reduce((n, a) => n + a.weight, 0) || 1;
  const share = (arch.weight / total) * 100;
  const fixed = (k: string) => arch.fixed.find((f) => f.key === k)?.value ?? "";
  const setFixed = (k: string, v: string) => {
    const has = arch.fixed.some((f) => f.key === k);
    const fixed = !v ? arch.fixed.filter((f) => f.key !== k) : has ? arch.fixed.map((f) => (f.key === k ? { key: k, value: v } : f)) : [...arch.fixed, { key: k, value: v }];
    onChange({ ...arch, fixed });
  };
  const [newGroup, setNewGroup] = useState(false);
  const examples = who.filter((w) => w.archIndex === index).slice(0, 8);
  return (
    <div className="pp-form">
      <ProblemList list={problems} />
      <Rows bare>
        <Row name={tx("chatsLike")} info={tx("chatsLikeInfo")}>
          <select value={arch.letter} aria-label={tx("chatsLike")} onChange={(e) => onChange({ ...arch, letter: e.target.value })}>
            {!catalog.letters.some((l) => l.letter === arch.letter) && <option value={arch.letter}>{tx("pickOne")}</option>}
            {catalog.letters.map((l) => (
              <option key={l.letter} value={l.letter}>
                {letterDesc(l)}
              </option>
            ))}
          </select>
        </Row>
        <Row name={TRAIT_WORDS().style.label} note={arch.style === "-" ? tx("randomStyleCommon") : STYLE_NOTES()[arch.style]} info={TRAIT_WORDS().style.info}>
          <select value={arch.style} aria-label={tx("playsLike")} onChange={(e) => onChange({ ...arch, style: e.target.value })}>
            <option value="-">{tx("anyRandom")}</option>
            {catalog.traits.find((t) => t.key === "style")?.values.map((v) => (
              <option key={v} value={v}>
                {word(v)}
              </option>
            ))}
          </select>
        </Row>
        <Row name={tx("weight")} info={tx("biggerMoreCommonKinds")} note={arch.weight === 0 ? tx("neverPickedNewBot") : tx("about100NewBots", { share: fmtNumber(share, { minimumFractionDigits: share < 1 ? 1 : 0, maximumFractionDigits: share < 1 ? 1 : 0 }) })}>
          <span className="pp-num">
            <input type="range" min={0} max={120} value={Math.min(arch.weight, 120)} aria-label={tx("weight")} onChange={(e) => onChange({ ...arch, weight: Number(e.target.value) })} />
            <NumBox className="nsl-fill pp-numbox" min={0} max={1000} bigStep={10} value={arch.weight} label={tx("weightNumber")} onChange={(weight) => onChange({ ...arch, weight })} />
          </span>
        </Row>
        <Row name={tx("name")} note={tx("lettersDigitsBotsRemember")}>
          <input className="search pp-name" value={arch.name} maxLength={31} aria-label={tx("name")} onChange={(e) => onChange({ ...arch, name: e.target.value.replace(/\s/g, "_") })} />
        </Row>
        <Row name={tx("group")} note={tx("groupListedUnderFile")}>
          {newGroup ? (
            <input className="search" autoFocus placeholder={tx("newGroupAlt")} aria-label={tx("newGroup")} onBlur={(e) => {
              setNewGroup(false);
              if (e.target.value.trim()) onChange({ ...arch, group: `; ---- ${e.target.value.trim()}` });
            }} onKeyDown={(e) => e.key === "Enter" && (e.target as HTMLInputElement).blur()} />
          ) : (
            <select value={arch.group} aria-label={tx("group")} onChange={(e) => (e.target.value === "\u0000new" ? setNewGroup(true) : onChange({ ...arch, group: e.target.value }))}>
              {groups.map((g) => (
                <option key={g} value={g}>
                  {groupLabel(g)}
                </option>
              ))}
              <option value={"\u0000new"}>{tx("newGroupNote")}</option>
            </select>
          )}
        </Row>
      </Rows>
      <h4 className="pp-sub">
        {tx("fixedTraits")} <Info text={tx("fixedTraitSameBot")} />
      </h4>
      <Rows bare>
        {catalog.traits
          .filter((t) => t.key !== "style")
          .map((t) => (
            <Row key={t.key} name={TRAIT_WORDS()[t.key]?.label ?? t.key} info={TRAIT_WORDS()[t.key]?.info}>
              {t.values.length > 5 ? (
                <select value={fixed(t.key)} aria-label={TRAIT_WORDS()[t.key]?.label ?? t.key} onChange={(e) => setFixed(t.key, e.target.value)}>
                  <option value="">{tx("random")}</option>
                  {t.values.map((v) => (
                    <option key={v} value={v}>
                      {word(v, t.key)}
                    </option>
                  ))}
                </select>
              ) : (
                <Segmented label={TRAIT_WORDS()[t.key]?.label ?? t.key} values={["-", ...t.values].join(" ")} labels={[tx("random"), ...t.values.map((v) => word(v, t.key))]} current={fixed(t.key) || "-"} onPick={(v) => setFixed(t.key, v === "-" ? "" : v)} />
              )}
            </Row>
          ))}
        <Row name={tx("hobby")} info={tx("hobbyInfo")}>
          <select value={fixed("hobby")} aria-label={tx("hobby")} onChange={(e) => setFixed("hobby", e.target.value)}>
            <option value="">{tx("random")}</option>
            {hobbyList(people, catalog).map((h) => (
              <option key={h.id} value={h.id}>
                {hobbyName(h.id)}
              </option>
            ))}
          </select>
        </Row>
      </Rows>
      {examples.length > 0 && (
        <p className="muted pp-examples">
          <Trans t={tx} k="regularsOfThisKind" vars={{ join: examples.map((w) => w.name).join(", "), more: examples.length === 8 ? "…" : "" }} />
        </p>
      )}
    </div>
  );
}

/** How common each value of a trait is when it's rolled. */
function WeightsTab({ people, catalog, problems, onChange }: { people: PeopleModel; catalog: Catalog; problems: Problem[]; onChange: (p: PeopleModel) => void }) {
  return (
    <div className="pp-weights">
      <p className="muted pp-hint">{tx("kindPersonDoesntFix")}</p>
      {catalog.traits.map((t) => {
        const w = people.weights.find((x) => x.trait === t.key);
        const vals = t.values.map((_, i) => w?.weights[i] ?? 0);
        const sum = vals.reduce((a, b) => a + b, 0) || 1;
        const set = (i: number, n: number) => {
          const next = vals.slice();
          next[i] = Math.max(0, Math.min(1000, Math.round(n) || 0));
          const weights = people.weights.some((x) => x.trait === t.key) ? people.weights.map((x) => (x.trait === t.key ? { ...x, weights: next } : x)) : [...people.weights, { trait: t.key, weights: next }];
          onChange({ ...people, weights });
        };
        return (
          <div className={`panel pp-weight${t.values.length > 16 ? " pp-weight-wide" : ""}`} key={t.key}>
            <h4>
              {TRAIT_WORDS()[t.key]?.label ?? t.key} <Info text={TRAIT_WORDS()[t.key]?.info ?? ""} />
            </h4>
            <ProblemList list={problems.filter((p) => p.where === `weight:${t.key}`)} />
            <div className="pp-bar" aria-hidden="true">
              {vals.map((v, i) => (
                <span key={i} style={{ flexGrow: v }} title={tx("valueShare", { word: word(t.values[i], t.key), percent: fmtPercent((v / sum) * 100, 0) })} />
              ))}
            </div>
            <div className="pp-weight-rows">
              {t.values.map((v, i) => (
                <label key={v} className="pp-weight-row">
                  <span className="pp-weight-name">{word(v, t.key)}</span>
                  <input type="range" min={0} max={100} value={Math.min(100, vals[i])} aria-label={tx("common", { word: word(v, t.key) })} onChange={(e) => set(i, Number(e.target.value))} />
                  {/* (the weight itself; the share beside it is what it comes to among the others) */}
                  <NumBox value={vals[i]} min={0} max={100} label={tx("common", { word: word(v, t.key) })} onChange={(n) => set(i, n)} />
                  <span className="muted pp-pct">{Math.round((vals[i] / sum) * 100)}%</span>
                </label>
              ))}
            </div>
          </div>
        );
      })}
    </div>
  );
}

/** Pairs that never go together. */
function NeverTab({ people, catalog, problems, hobbyName, onChange }: { people: PeopleModel; catalog: Catalog; problems: Problem[]; hobbyName: (id: string) => string; onChange: (p: PeopleModel) => void }) {
  const keys = [...catalog.traits.map((t) => t.key), "hobby"];
  const values = (k: string) => (k === "hobby" ? hobbyList(people, catalog).map((h) => h.id) : (catalog.traits.find((t) => t.key === k)?.values ?? []));
  const setAt = (i: number, side: "a" | "b", key: string, value: string) => onChange({ ...people, conflicts: people.conflicts.map((c, j) => (j === i ? { ...c, [side]: { key, value } } : c)) });
  const pick = (i: number, side: "a" | "b") => {
    const p = people.conflicts[i][side];
    return (
      <span className="pp-pair">
        <select value={p.key} aria-label={tx("trait")} onChange={(e) => setAt(i, side, e.target.value, values(e.target.value)[0] ?? "")}>
          {keys.map((k) => (
            <option key={k} value={k}>
              {k === "hobby" ? tx("hobby") : (TRAIT_WORDS()[k]?.label ?? k)}
            </option>
          ))}
        </select>
        <select value={p.value} aria-label={tx("value")} onChange={(e) => setAt(i, side, p.key, e.target.value)}>
          {values(p.key).map((v) => (
            <option key={v} value={v}>
              {p.key === "hobby" ? hobbyName(v) : word(v, p.key)}
            </option>
          ))}
        </select>
      </span>
    );
  };
  return (
    <div className="panel">
      <p className="muted pp-hint">{tx("botNeverBothPair")}</p>
      <ProblemList list={problems.filter((p) => p.where.startsWith("conflict:"))} />
      <div className="pp-never">
        {people.conflicts.map((_, i) => (
          <div className="pp-never-row" key={i}>
            {pick(i, "a")}
            <span className="muted">{tx("never")}</span>
            {pick(i, "b")}
            <button type="button" className="btn small" aria-label={tx("removePair")} onClick={() => onChange({ ...people, conflicts: people.conflicts.filter((__, j) => j !== i) })}>
              {tx("remove")}
            </button>
          </div>
        ))}
      </div>
      <button type="button" className="btn" onClick={() => onChange({ ...people, conflicts: [...people.conflicts, { a: { key: "age", value: "kid" }, b: { key: "skill", value: "pro" } }] })}>
        {tx("addPair")}
      </button>
    </div>
  );
}

export default function People() {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  // people.ini, the regulars' names and the hobby words (Hobbies.tsx) are read once: a window coming
  // back to the front doesn't read them again over unsaved edits. Saves here and in Bot chat refresh them.
  qc.setQueryDefaults(["tools", "people"], { staleTime: Infinity, refetchOnWindowFocus: false });
  const status = useQuery({ queryKey: ["tools", "people"], queryFn: ({ signal }) => peopleStatus(signal), staleTime: Infinity, refetchOnWindowFocus: false });
  const [people, setPeople] = useState<PeopleModel | null>(null);
  const [loaded, setLoaded] = useState<PeopleModel | null>(null);
  const [names, setNames] = useState<string[]>([]);
  const [edits, setEdits] = useState<NameEdits>(NO_EDITS);
  const [forget, setForget] = useState<string[]>([]);
  const [hobbyEdits, setHobbyEdits] = useState<HobbyEdits>(NO_HOBBY_EDITS);
  // (Play's "Manage friends" opens the Bot friends tab)
  const [tab, setTab] = useState<Tab>(() => {
    try {
      const want = sessionStorage.getItem("ls.people.tab");
      sessionStorage.removeItem("ls.people.tab");
      return want === "friends" ? "friends" : want === "named" ? "named" : want === "played" ? "played" : want === "hobbies" ? "hobbies" : "kinds";
    } catch {
      return "kinds";
    }
  });
  // (Edit in Bot people from another page: Played with, on that bot)
  const [wantEdit, setWantEdit] = useState<{ name: string; at: number } | null>(() => {
    const name = takePeopleEdit();
    return name ? { name, at: Date.now() } : null;
  });
  useEffect(() => {
    const edit = (e: Event) => {
      takePeopleEdit();
      setTab("played");
      setWantEdit({ name: (e as CustomEvent<string>).detail, at: Date.now() });
    };
    window.addEventListener("ls-people-edit", edit);
    return () => window.removeEventListener("ls-people-edit", edit);
  }, []);
  const [sel, setSel] = useState(0);
  const [q, setQ] = useState("");
  const [nameQ, setNameQ] = useState("");
  const [newName, setNewName] = useState("");
  const [renaming, setRenaming] = useState<{ from: string; to: string } | null>(null);
  const [problems, setProblems] = useState<Problem[]>([]);
  const [who, setWho] = useState<Who[]>([]);
  const { working, run } = useBusy();
  /** what the page's edits started from */
  const base = useRef<Status | null>(null);
  /** the next answer is this page's own save or put back (or Reset to default): taken as it is */
  const take = useRef(false);
  /** the files changed while there were edits here: shown, not loaded over them */
  const [onDisk, setOnDisk] = useState<Status | null>(null);
  /** the kinds here are Loner-Strike's, taken over the people.ini.new an update put beside the
   *  person's: saving writes them in that file's layout and takes the .new away (its note goes) */
  const [takingNew, setTakingNew] = useState(false);

  const reset = (s: Status) => {
    base.current = s;
    setPeople(clone(s.people));
    setLoaded(clone(s.people));
    setNames(s.names);
    setEdits(NO_EDITS);
    setForget([]);
    setHobbyEdits(NO_HOBBY_EDITS);
    setProblems(s.problems);
    setOnDisk(null);
    setTakingNew(false);
  };
  const peopleDirty = !!people && !!loaded && JSON.stringify(people) !== JSON.stringify(loaded);
  const namesDirty = edits.added.length + edits.removed.length + edits.renamed.length > 0;
  const hobbiesDirty = hobbyEdits.words.length + hobbyEdits.renamedHobbies.length + hobbyEdits.removedHobbies.length > 0;
  const dirty = peopleDirty || namesDirty || forget.length > 0 || hobbiesDirty || takingNew;
  // a fresh start when the game changes or nothing here is unsaved; otherwise the edits stay and a
  // note offers the new files
  useEffect(() => {
    const s = status.data;
    if (!s) return;
    const b = base.current;
    if (take.current || !b || b.game !== s.game || !dirty) {
      take.current = false;
      reset(s);
    } else if (JSON.stringify([s.people, s.names, s.hobbyWords]) !== JSON.stringify([b.people, b.names, b.hobbyWords])) setOnDisk(s);
  }, [status.dataUpdatedAt]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    const restored = () => (take.current = true);
    window.addEventListener("ls-files-restored", restored);
    return () => window.removeEventListener("ls-files-restored", restored);
  }, []);
  useDirty("people", dirty);
  const saveRef = useRef<() => Promise<boolean>>(async () => false);
  useSaveOnQuit("people", () => saveRef.current());
  // (a link to another page, here or in Hobbies: asks first about unsaved edits)
  const leaveFor = useLeaveFor();
  const leaveRef = useRef(leaveFor);
  leaveRef.current = leaveFor;
  useEffect(() => {
    const open = (e: Event) => void leaveRef.current((e as CustomEvent<string>).detail);
    window.addEventListener("ls-leave-for", open);
    return () => window.removeEventListener("ls-leave-for", open);
  }, []);

  const nameMatches = useMemo(() => {
    const n = nameQ.trim().toLowerCase();
    return (n ? names.filter((x) => x.toLowerCase().includes(n)) : names).slice(0, PAGE);
  }, [names, nameQ]);

  // checks and who-is-who, a moment after a change (the names on show, plus a sample for examples)
  useEffect(() => {
    if (!people) return;
    let live = true;
    const t = setTimeout(async () => {
      const sample = Array.from(new Set([...nameMatches, ...names.slice(0, 200)]));
      const r = await checkPeople(people, sample);
      if (!live || r.error) return;
      setProblems(r.problems ?? []);
      setWho(r.who ?? []);
    }, 300);
    return () => {
      live = false;
      clearTimeout(t);
    };
  }, [people, nameMatches, names]);

  const errors = [...problems.filter((p) => p.error), ...hobbyWordProblems(hobbyEdits)];

  // (the voice pack's cast: a kind's new age can leave its named bots' voices not fitting)
  const voices = useVoices().data;
  if (status.isPending) return <Loading text={tx("readingBots")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldntReadBotsPeople"))} onRetry={() => status.refetch()} />;
  const st = status.data;
  if (!st || !people) return <Empty title={tx("noBotPeople")} text={tx("couldntReadPeopleIni")} />;
  const catalog = st.catalog;

  const groups = Array.from(new Set(people.archetypes.map((a) => a.group)));
  const arch = people.archetypes[Math.min(sel, people.archetypes.length - 1)];
  const filtered = people.archetypes.map((a, i) => ({ a, i })).filter(({ a }) => !q.trim() || (a.name + " " + groupLabel(a.group)).toLowerCase().includes(q.trim().toLowerCase().replace(/ /g, "_")) || archLabel(a.name).toLowerCase().includes(q.trim().toLowerCase()));
  const setArch = (i: number, a: Arch) => {
    const archetypes = people.archetypes.map((x, j) => (j === i ? a : x));
    // (a kind's age changed: its named bots' voices that don't fit it any more go back to Automatic)
    const was = people.archetypes[i];
    const fixed = (people.fixed ?? []).map((f) => {
      if (!f.voice || f.arch.toLowerCase() !== was?.name.toLowerCase() || f.traits.some((t) => t.key === "age")) return f;
      return voiceFits(voices, f.voice, sexPickOf(f.sex), ageBand(`age=${namedAge(f, archetypes)}`, null)) ? f : { ...f, voice: "" };
    });
    const reset = fixed.filter((f, j) => f !== (people.fixed ?? [])[j]).length;
    if (reset) toast(tr("looks:named.voiceResetKind", { count: reset }));
    setPeople({ ...people, archetypes, ...(people.fixed ? { fixed } : {}) });
  };
  const uniqueName = (base: string) => {
    let n = 2;
    while (people.archetypes.some((a) => a.name === `${base}_${n}`)) n++;
    return `${base}_${n}`.slice(0, 31);
  };
  const add = () => {
    const a: Arch = { name: uniqueName("new_kind"), weight: 10, letter: "c", style: "-", fixed: [], group: arch?.group ?? "" };
    const at = sel + 1;
    setPeople({ ...people, archetypes: [...people.archetypes.slice(0, at), a, ...people.archetypes.slice(at)] });
    setSel(at);
  };
  const duplicate = () => {
    if (!arch) return;
    const a = { ...clone(arch), name: uniqueName(arch.name.replace(/_\d+$/, "")) };
    const at = sel + 1;
    setPeople({ ...people, archetypes: [...people.archetypes.slice(0, at), a, ...people.archetypes.slice(at)] });
    setSel(at);
  };
  const remove = async () => {
    if (!arch || !(await ask(tx("removeRegularsKindBecome", { archLabel: archLabel(arch.name) }), { ok: tx("remove"), danger: true }))) return;
    setPeople({ ...people, archetypes: people.archetypes.filter((_, j) => j !== sel) });
    setSel(Math.max(0, sel - 1));
  };

  // names: edits are kept as a list of changes, so the file's notes and order stay
  const addName = () => {
    const n = newName;
    if (nameProblem(n, names)) return;
    setNames([...names, n]);
    setEdits((e) => (e.removed.includes(n) ? { ...e, removed: e.removed.filter((x) => x !== n) } : { ...e, added: [...e.added, n] }));
    setNewName("");
  };
  const removeName = (n: string) => {
    // (its Man or woman goes with it)
    if ((people.sexes ?? []).some((x) => x.name === n)) setPeople({ ...people, sexes: people.sexes!.filter((x) => x.name !== n) });
    setNames(names.filter((x) => x !== n));
    setEdits((e) => (e.added.includes(n) ? { ...e, added: e.added.filter((x) => x !== n) } : { ...e, removed: [...e.removed, n] }));
  };
  // a BotProfile.db's names (Named bots): added to the regulars' names, or made the only ones
  const takeNames = (list: string[], only: boolean) => {
    const want = list.filter((n) => !nameProblem(n, []));
    const lower = new Set(want.map((n) => n.toLowerCase()));
    const gone = only ? names.filter((n) => !lower.has(n.toLowerCase())) : [];
    const have = new Set(names.map((n) => n.toLowerCase()));
    const fresh = want.filter((n, i) => !have.has(n.toLowerCase()) && want.findIndex((x) => x.toLowerCase() === n.toLowerCase()) === i);
    setNames([...names.filter((n) => !gone.includes(n)), ...fresh]);
    setEdits((e) => ({
      ...e,
      added: [...e.added.filter((n) => !gone.includes(n)), ...fresh.filter((n) => !e.removed.includes(n))],
      removed: [...e.removed.filter((n) => !fresh.includes(n)), ...gone.filter((n) => !e.added.includes(n))],
    }));
  };
  const renameName = (from: string, to: string) => {
    // (its Man or woman goes to the new name, and a named bot with that name stays the same person
    // under the new one: their kind, aim and the rest go with it)
    const sexes = (people.sexes ?? []).some((x) => x.name === from) ? people.sexes!.map((x) => (x.name === from ? { ...x, name: to } : x)) : people.sexes;
    const named = (people.fixed ?? []).some((f) => bareOf(f.name) === bareOf(from));
    const fixed = named ? people.fixed!.map((f) => (bareOf(f.name) === bareOf(from) ? { ...f, name: to } : f)) : people.fixed;
    if (sexes !== people.sexes || fixed !== people.fixed) setPeople({ ...people, ...(sexes ? { sexes } : {}), ...(fixed ? { fixed } : {}) });
    if (named) toast(tx("played.renameFollows", { from, to }));
    setNames(names.map((x) => (x === from ? to : x)));
    setEdits((e) => {
      if (e.added.includes(from)) return { ...e, added: e.added.map((x) => (x === from ? to : x)) };
      // renamed again: one rename from the name on disk
      const orig = e.renamed.find(([, b]) => b === from)?.[0] ?? from;
      return { ...e, renamed: [...e.renamed.filter(([, b]) => b !== from), [orig, to] as [string, string]].filter(([a, b]) => a !== b) };
    });
    setRenaming(null);
  };

  const after = async (r: { error?: string; message?: string; status?: Status }, fallback: string) => {
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    // the hobby words are read again first, so a word just saved shows as saved (not the old one
    // for a moment); Bot chat's copies (hobby names and words, renamed hobbies in your lines) too
    await qc.invalidateQueries({ queryKey: ["tools", "people", "hobby-words"] });
    void qc.invalidateQueries({ queryKey: ["tools", "botchat"] });
    // (Played with: who's a named bot now)
    void qc.invalidateQueries({ queryKey: ["botpeople", "played"] });
    take.current = true;
    if (r.status) qc.setQueryData(["tools", "people"], r.status);
    else void qc.invalidateQueries({ queryKey: ["tools", "people"] });
    toast(r.message ? serverText(r, "message") : fallback);
    return true;
  };
  const save = async () => (await run(tx("busy.saving"), async () => after(await savePeople(peopleDirty || takingNew ? people : null, edits, forget, hobbyEdits, takingNew), tx("saved")))) === true;
  saveRef.current = save;
  const loadInto = (r: { error?: string; people?: PeopleModel; cancelled?: boolean }, words: string, shipped = false) => {
    if (r.cancelled) return;
    if (r.error || !r.people) return toast(r.error ? serverText(r) : tx("couldntRead"), true);
    setPeople(r.people);
    setSel(0);
    // (Loner-Strike's over an update's people.ini.new: saving takes the .new; anything else loaded doesn't)
    setTakingNew(shipped && !!status.data?.newBeside);
    toast(words);
  };
  const fromShipped = async () => {
    if (peopleDirty && !(await ask(tx("startOverLonerStrikes"), { ok: tx("startOver") }))) return;
    await run(tx("loading"), async () => loadInto(await shippedPeople(), tx("lonerStrikesOwnKinds"), true));
  };
  const doImport = () => run(tx("opening"), async () => loadInto(await importPeople(), tx("readFileLookOver")));
  const doExport = () =>
    run(tx("exporting"), async () => {
      const r = await exportPeople(people);
      if (r.cancelled) return;
      if (r.error) toast(serverText(r), true);
      else toast(r.message ? serverText(r, "message") : tx("saved"));
    });
  const putBack = async () => {
    if (!(await ask(tx("putBackPeopleIni"), { ok: tx("putBack") }))) return;
    await run(tx("puttingBack"), async () => after(await restorePeople(), tx("putBackAlt")));
  };

  /** "Keep my edits" over files that changed: they're compared with (and saved over) the new ones */
  const keepMine = (s: Status) => {
    base.current = s;
    setLoaded(clone(s.people));
    const renamed = new Map(edits.renamed);
    const kept = s.names.filter((n) => !edits.removed.includes(n)).map((n) => renamed.get(n) ?? n);
    setNames([...kept, ...edits.added.filter((n) => !kept.includes(n))]);
    setOnDisk(null);
  };
  const whoOf = (n: string) => who.find((w) => w.name === n);
  // Man or woman for a name: a named bot's own (Named bots) when it is one, else people.ini [sex]
  const bareOf = (n: string) => n.replace(/^\s*[[({<|][^\])}>|]*[\])}>|]\s*/, "").trim().toLowerCase();
  const namedOf = (n: string) => (people.fixed ?? []).findIndex((f) => bareOf(f.name) === bareOf(n));
  const sexOf = (n: string) => {
    const i = namedOf(n);
    if (i >= 0) return sexPickOf(people.fixed![i].sex);
    return sexPickOf((people.sexes ?? []).filter((x) => bareOf(x.name) === bareOf(n)).pop()?.sex);
  };
  const setSex = (n: string, v: string) => {
    const i = namedOf(n);
    if (i >= 0) {
      // (a man's or a woman's voice: a change of Man or woman sets it back to Automatic)
      const f0 = people.fixed![i];
      if (f0.voice && sexOfPick(v) !== f0.sex) toast(tr("looks:named.voiceReset"));
      return setPeople({ ...people, fixed: people.fixed!.map((f, j) => (j === i ? { ...f, sex: sexOfPick(v), voice: f.voice && sexOfPick(v) !== f.sex ? "" : f.voice } : f)) });
    }
    const rest = (people.sexes ?? []).filter((x) => bareOf(x.name) !== bareOf(n));
    setPeople({ ...people, sexes: v ? [...rest, { name: n, sex: sexOfPick(v) }] : rest });
  };
  // (a hobby's name: what they call it in English chat, unsaved changes too, else Loner-Strike's name)
  const ownWords: Record<string, string> = { ...(st.hobbyWords ?? {}) };
  for (const w of hobbyEdits.words) if (w.lang === "en") ownWords[w.hobby] = w.word;
  const hobbyName = (id: string) => hobbyLabel(id, ownWords);
  const archProblems = (i: number) => problems.filter((p) => p.where === `arch:${i}`);

  return (
    <div className="pp tl-page">
      {st.newBeside && !takingNew && (
        <Banner action={<BusyButton className="btn" busy={working === tx("loading")} disabled={!!working} label={tx("startLonerStrikes")} busyLabel={tx("loading")} onClick={fromShipped} />}>{tx("updatePutNewerPeople")}</Banner>
      )}
      {onDisk && (
        <Banner
          action={
            <span className="row pp-ondisk">
              <button type="button" className="btn" onClick={() => reset(onDisk)}>
                {tx("onDisk.reload")}
              </button>
              <button type="button" className="btn" onClick={() => keepMine(onDisk)}>
                {tx("onDisk.keep")}
              </button>
            </span>
          }
        >
          {tx("onDisk.text")}
        </Banner>
      )}
      <div className="tl-head">

        <span className="muted"><Trans t={tx} k="for" vars={{ game: serverText(st, "game") }} /></span>
      </div>
      {/* its parts down the left: who the bots are, then their names and friends */}
      <SideNav className="people-nav" label={tx("part")} current={tab} onPick={(v) => setTab(v as Tab)} groups={[
        { id: "who", label: tx("groupWho"), items: (["kinds", "weights", "hobbies", "never"] as const).map((id) => ({ id, label: tx(PART_LABEL[id]) })) },
        { id: "names", label: tx("groupNames"), items: [{ id: "names", label: tx("tabNames") }, { id: "named", label: tx("tabNamed") }, { id: "played", label: tx("tabPlayed") }, { id: "friends", label: tr("botfriends:people.tab") }] },
      ]}>

      {tab === "kinds" && (
        <div className="pp-kinds-box">
          <div className="pp-kinds">
            <div className="panel pp-list">
              <input className="search" type="search" placeholder={tx("searchKinds")} aria-label={tx("searchKindsPeople")} value={q} onChange={(e) => setQ(e.target.value)} />
              <ul role="listbox" aria-label={tx("kindsPeople")}>
                {filtered.map(({ a, i }, k) => (
                  <li key={i}>
                    {(k === 0 || filtered[k - 1].a.group !== a.group) && <span className="pp-group">{groupLabel(a.group)}</span>}
                    <button type="button" role="option" aria-selected={i === sel} className={`pp-item${i === sel ? " on" : ""}`} onClick={() => setSel(i)}>
                      <span>{archLabel(a.name)}</span>
                      {archProblems(i).some((p) => p.error) ? <span className="pp-dot err" title={tx("somethingFix")} /> : <span className="muted pp-w">{a.weight}</span>}
                    </button>
                  </li>
                ))}
                {filtered.length === 0 && <li className="muted pp-none">{tx("noKindMatches")}</li>}
              </ul>
              <div className="row pp-list-actions">
                <button type="button" className="btn small" onClick={add}>
                  {tx("add")}
                </button>
                <button type="button" className="btn small" disabled={!arch} onClick={duplicate}>
                  {tx("duplicate")}
                </button>
                <button type="button" className="btn small danger" disabled={!arch || people.archetypes.length <= 1} onClick={remove}>
                  {tx("remove")}
                </button>
              </div>
            </div>
            <div className="panel">
              {arch ? (
                <>
                  <h3>{archLabel(arch.name)}</h3>
                  <KindForm arch={arch} index={sel} people={people} catalog={catalog} groups={groups} problems={archProblems(sel)} who={who} hobbyName={hobbyName} onChange={(a) => setArch(sel, a)} />
                </>
              ) : (
                <Empty plain title={tx("noKindsPeople")} text={tx("addOneStartLoner")} />
              )}
            </div>
          </div>
        </div>
      )}

      {tab === "weights" && <WeightsTab people={people} catalog={catalog} problems={problems} onChange={setPeople} />}
      {tab === "hobbies" && (
        <Hobbies
          people={people}
          catalog={catalog}
          problems={problems}
          saved={(loaded?.hobbies ?? catalog.builtinHobbies ?? []).map((h) => h.id)}
          ownWords={st.hobbyWords ?? {}}
          edits={hobbyEdits}
          onChange={(p, e) => {
            setPeople(p);
            setHobbyEdits(e);
          }}
        />
      )}
      {tab === "never" && <NeverTab people={people} catalog={catalog} problems={problems} hobbyName={hobbyName} onChange={setPeople} />}

      {tab === "names" && (
        <div className="pp-names-grid">
          <div className="panel">
            <h3>
              {tx("names")} <span className="muted pp-count">{names.length}</span>
            </h3>
            <p className="muted pp-hint">{tx("namesBotRegularsGet")}</p>
            <p className="muted pp-hint" data-names="sex-help">
              <b>{tr("common:sexPick.label")}:</b> {tr("common:sexPick.helpBots")}
            </p>
            <div className="row pp-add">
              <input className="search pp-newname" value={newName} placeholder={tx("addName")} aria-label={tx("addName")} maxLength={40} onChange={(e) => setNewName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && addName()} />
              <button type="button" className="btn" disabled={!!nameProblem(newName, names)} onClick={addName}>
                {tx("add")}
              </button>
              {newName && nameProblem(newName, names) && <span className="pp-warning">{nameProblem(newName, names)}</span>}
            </div>
            <input className="search" type="search" placeholder={tx("searchNames")} aria-label={tx("searchNames")} value={nameQ} onChange={(e) => setNameQ(e.target.value)} />
            <ul className="pp-names">
              {nameMatches.map((n) => {
                const w = whoOf(n);
                return (
                  <li key={n} className="pp-name-row">
                    {renaming?.from === n ? (
                      <span className="row">
                        <input className="search pp-newname" autoFocus value={renaming.to} aria-label={tx("newName", { n })} onChange={(e) => setRenaming({ from: n, to: e.target.value })} onKeyDown={(e) => {
                          if (e.key === "Escape") setRenaming(null);
                          if (e.key === "Enter" && !nameProblem(renaming.to, names.filter((x) => x !== n))) renameName(n, renaming.to);
                        }} />
                        <button type="button" className="btn small" disabled={!!nameProblem(renaming.to, names.filter((x) => x !== n))} onClick={() => renameName(n, renaming.to)}>
                          {tx("rename")}
                        </button>
                        {nameProblem(renaming.to, names.filter((x) => x !== n)) && <span className="pp-warning">{nameProblem(renaming.to, names.filter((x) => x !== n))}</span>}
                      </span>
                    ) : (
                      <>
                        <strong className="pp-name-text">{n}</strong>
                        <span className="muted pp-who">
                          {w?.arch ? (
                            <button type="button" className="pp-link" title={tx("openKind")} onClick={() => {
                              setSel(w.archIndex ?? 0);
                              setTab("kinds");
                            }}>
                              {archLabel(w.arch)}
                            </button>
                          ) : null}
                          {w?.named && <span className="tag pp-named-tag" title={tx("named.namedTagInfo")}>{tx("named.namedTag")}</span>}
                          {w?.traits && tx("traitsLine", { skill: word(w.traits.skill), style: word(w.traits.style), talk: word(w.traits.talk), region: word(w.traits.region, "region") })}
                          {w?.hacker && (
                            <span className="pp-hack" title={tx("hackersBlatantSetMixed")}>
                              <Trans t={tx} k="asAHacker" vars={{ level: HACKER_LEVEL()[w.hacker.level] ?? w.hacker.level, join: fmtList(w.hacker.cheats.map(cheatWord), "unit") }} />
                            </span>
                          )}
                        </span>
                        <SexPick className="pp-sex" label={tx("sexFor", { n })} testId={n} value={sexOf(n)} onChange={(v) => setSex(n, v)} />
                        <span className="pp-name-actions">
                          <button type="button" className="btn small" onClick={() => setRenaming({ from: n, to: n })}>
                            {tx("rename")}
                          </button>
                          <button type="button" className="btn small" aria-label={tx("removeAlt", { n })} onClick={() => removeName(n)}>
                            {tx("remove")}
                          </button>
                        </span>
                        {/* (a regular who remembers you: its memories, opened here) */}
                        <RemembersYou name={n} />
                      </>
                    )}
                  </li>
                );
              })}
            </ul>
            {names.length > 0 && nameMatches.length === PAGE && <p className="muted"><Trans t={tx} k="showingTheFirstSearchTo" vars={{ PAGE }} /></p>}
          </div>
          <div className="panel">
            <h3>{tx("whoHasWhichName")}</h3>
            <p className="muted pp-hint">{tx("botProfileKeepsName")}</p>
            {st.regulars.length === 0 ? (
              <p className="muted">{tx("noBotRegularName")}</p>
            ) : (
              <>
                <ul className="pp-regs">
                  {st.regulars.map((r) => {
                    const gone = forget.includes(r.profile);
                    return (
                      <li key={r.profile} className={gone ? "gone" : undefined}>
                        <span className="muted">{r.profile}</span>
                        <strong>{r.name}</strong>
                        <button type="button" className="btn small" onClick={() => setForget(gone ? forget.filter((x) => x !== r.profile) : [...forget, r.profile])}>
                          {gone ? tx("keep") : tx("freshName")}
                        </button>
                      </li>
                    );
                  })}
                </ul>
                <button type="button" className="btn" onClick={() => setForget(forget.length === st.regulars.length ? [] : st.regulars.map((r) => r.profile))}>
                  {forget.length === st.regulars.length ? tx("keepEveryones") : tx("freshNamesEveryone")}
                </button>
              </>
            )}
          </div>
        </div>
      )}

      {tab === "named" && <NamedBots people={people} catalog={catalog} names={names} problems={problems} onChange={setPeople} onNames={takeNames} />}

      {tab === "played" && <Played people={people} saved={loaded?.fixed ?? []} catalog={catalog} problems={problems} want={wantEdit} onChange={setPeople} onFriends={() => setTab("friends")} onSave={() => void save()} saving={working === tx("busy.saving")} />}

      {tab === "friends" && <PeopleFriends archetypes={people.archetypes.map((a) => a.name)} catalog={catalog} />}
      </SideNav>

      {tab !== "friends" && <ActionBar
        dirty={dirty}
        errors={errors.length}
        working={working}
        where={tx("fileFor", { game: serverText(st, "game") })}
        info={tx("savedInfo")}
        save={{ onClick: save }}
        undo={() => reset(st)}
        more={[
          { label: tx("import"), busyLabel: tx("opening"), onClick: doImport, note: tx("readPeopleIniFile") },
          { label: tx("export"), busyLabel: tx("exporting"), onClick: doExport, note: tx("savePeopleFile") },
          { label: tx("startLonerStrikes"), busyLabel: tx("loading"), onClick: fromShipped, hidden: st.newBeside, note: tx("loadShippedKindsPeople") },
          { label: tx("putBackPreviousFile"), busyLabel: tx("puttingBack"), onClick: putBack, hidden: !st.canRestore },
        ]}
        reset={{ tool: "people", match: ["addons/amxmodx/configs/gamemodes/people.ini", "addons/amxmodx/configs/gamemodes/regular_names.ini"] }}
      >
        {errors.length > 0 && <ProblemList list={errors.slice(0, 5)} />}
      </ActionBar>}
    </div>
  );
}
