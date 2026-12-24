// Class Studio: player classes for gm_classes (docs/CLASSES.md), made like a character in a
// game (docs/notes/CLASS-STUDIO.md): your classes on the left, the one being made big in the middle
// (ClassStage), and its five steps beside it (Editor). "Play it" does whatever is left to do: saves,
// turns it on in a mode, starts the game or makes you that class in the one that's running.

import { StudioPlayAction } from "../../../stores/studioPlay";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useCallback, useEffect, useRef, useState } from "react";
import { useToolArg } from "../../../stores/tools";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { DOCS_URL } from "../../DocsLink";
import { BusyButton, LoadError, Segmented, Sheet, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { ActionBar } from "../common/ActionBar";
import { keepInGraph } from "../common/modeGraph";
import { modeName } from "../../../gameText";
import { errorText, post, useBusy } from "../common/api";
import { DraftBanner, discardDraft, draftText, useDraft } from "../common/drafts";
import { AddToModes, ItemRow, ModesChip, ModesLine } from "../common/StudioKit";
import { useReportAddress } from "../common/address";
import { useToolCrumbs, useToolSteps } from "../common/shell";
import { checkClasses, classStatus, liveStatus, listsOf, modesStatus, plain, remixClass, saveClasses, saveModeClasses, tryInGame, type Checked, type Class, type ModeLists, type Problem, type Status } from "./classesApi";
import { ClassList, Face } from "./ClassList";
import { ClassStage, type MenuRow, type StageHandle } from "./ClassStage";
import { Editor } from "./Editor";
import { ClassModes, type Tuned } from "./ClassModes";
import { ModesTab } from "./ModesTab";
import { Gallery } from "./parts";
import { PlaySheet } from "../common/PlaySheet";
import { isZombieMode, withZombie, zombieClassHow } from "../common/zombieModes";
import { SendClasses } from "./SendClasses";
import { ExportSheet } from "../common/ExportSheet";
import { StartCards } from "./StartCards";
import { tabOf, type TabId } from "./tabs";
import { weaponLabel } from "./WeaponsTab";
import { WhereTab, type ModeRow } from "./WhereTab";
import "../creatures/creatures.css";
import "../weapons/weapons.css";
import "./classes.css";
import { gameLanguage, serverText, tr, Trans, type Vars } from "../../../i18n";
import { LeftOutNotice } from "../../LeftOut";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const kit = (k: string, v?: Vars) => tr(`kit.${k}`, v, "toolsCommon");

/** the Modes tab's address */
const MODES = "/modes";
const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

/** Number fields left empty or not a number: "Type a number." under each. */
function numberProblems(list: Class[]): Problem[] {
  const out: Problem[] = [];
  for (const c of list) {
    for (const [k, v] of Object.entries(c)) if (typeof v === "number" && !Number.isFinite(v)) out.push({ at: c.name, field: k, text: tx("typeNumber"), error: true });
    c.abilities.forEach((a, i) => {
      if (!Number.isFinite(a.cd)) out.push({ at: c.name, field: `ability${i + 1}_cd`, text: tx("typeNumber"), error: true });
      if (!Number.isFinite(a.uses)) out.push({ at: c.name, field: `ability${i + 1}_uses`, text: tx("typeNumber"), error: true });
    });
  }
  return out;
}

/** A blank class: the plugin's defaults. */
function blank(name: string): Class {
  const slot = (key: string) => ({ behaviors: "", name: "", key, cd: 10, uses: 0, snd: "", fx: "", bot: "fight" });
  return {
    name, display: name, desc: "", model: "", model_t: "", model_ct: "", team: "any", side: "any", role: "any", health: 100, armor: 0, helmet: 0, speed: 1, gravity: 1, jump: 1, knockback: 1,
    weapons: "", strip: 0, allow: "", forbid: "", abilities: [slot("flashlight"), slot("nightvision"), slot("spray")], low_health: 30, timer: 10, limit: 0, bot: "assault", modes: "", snd_pick: "", triggers: {},
  };
}

/** How tall the page's own part can be without scrolling: what's over it (the app's bars, the tool's
 *  title) and the save bar under it differ from window to window. */
function useRoom() {
  return useCallback((el: HTMLDivElement | null) => {
    let sc = el?.parentElement ?? null;
    while (sc && !/(auto|scroll)/.test(getComputedStyle(sc).overflowY)) sc = sc.parentElement;
    if (!el || !sc || typeof ResizeObserver === "undefined") return;
    const scroller = sc;
    const measure = () => {
      if (!el.isConnected) return see.disconnect();
      const bar = el.parentElement?.querySelector<HTMLElement>(".tl-actionbar")?.offsetHeight ?? 0;
      const top = el.getBoundingClientRect().top - scroller.getBoundingClientRect().top + scroller.scrollTop;
      el.style.setProperty("--cl-room", `${Math.max(340, Math.round(scroller.clientHeight - top - bar - 20))}px`);
    };
    const see = new ResizeObserver(measure);
    see.observe(scroller);
    // (a banner over it comes and goes)
    if (el.parentElement) see.observe(el.parentElement);
    measure();
  }, []);
}

export default function Classes() {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const status = useQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal) });
  const live = useQuery({ queryKey: ["tools", "classes", "live"], queryFn: ({ signal }) => liveStatus(signal), refetchOnWindowFocus: true, staleTime: 5_000, retry: false });
  // which modes have it: without one, players never see it
  const modes = useQuery({ queryKey: ["tools", "classes", "modes"], queryFn: ({ signal }) => modesStatus(signal) });
  const [tab, setTab] = useState<TabId>("look");
  // (the Modes tab is a step of its own, so Back and the crumbs go between the two; the edits stay)
  const [part, setPart] = useState<"classes" | "modes">(useToolArg() === MODES ? "modes" : "classes");
  useReportAddress("classes", part === "modes" ? `classes:${MODES}` : null);
  useToolSteps("classes", (to) => (to === "" || to === MODES) && (setPart(to ? "modes" : "classes"), true));
  const [list, setList] = useState<Class[] | null>(null);
  const [saved, setSaved] = useState<Class[] | null>(null);
  const [sel, setSel] = useState(0);
  const [inst, setInst] = useState<string | null>(null);
  /** one just made here: its name is ready to be typed */
  const [fresh, setFresh] = useState(false);
  const [checked, setChecked] = useState<Checked | null>(null);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [sheet, setSheet] = useState<"" | "new" | "send" | "play" | "list" | "modes" | "export">("");
  /** the modes' class lists changed here, by mode: like the classes, they wait for Save */
  const [edits, setEdits] = useState<Record<string, ModeLists>>({});
  /** the mode whose pick menu is on show (the last one it was put in) */
  const [menuMode, setMenuMode] = useState("");
  const [flat, setFlat] = useState(false);
  const stage = useRef<StageHandle>(null);
  /** saved since the running game read its classes: it has them as they were */
  const stale = useRef(false);

  // a slow action: its label on the button, and a toast with what went wrong (nothing silent)
  const act = (label: string, fn: () => Promise<unknown>) => run(label, () => fn().catch((e) => toast(errorText(e), true)));

  const reset = (st: Status) => {
    const l = st.classes.map(plain);
    setList(clone(l));
    setSaved(clone(l));
  };
  useEffect(() => {
    if (status.data && !list) reset(status.data);
  }, [status.data]); // eslint-disable-line react-hooks/exhaustive-deps

  // problems from the server (its rules are the game's)
  useEffect(() => {
    if (!list || numberProblems(list).length) return;
    let on = true;
    const id = setTimeout(async () => {
      const r = await checkClasses(list);
      if (!on) return;
      if (r.error) setCheckError(serverText(r));
      else {
        setCheckError(null);
        setChecked(r);
      }
    }, 300);
    return () => {
      on = false;
      clearTimeout(id);
    };
  }, [list]);

  const c = inst ? null : (list?.[Math.min(sel, (list?.length ?? 1) - 1)] ?? null);
  const installed = status.data?.installed.find((x) => x.name === inst) ?? null;
  const shown: Class | null = installed ?? c;

  const classesDirty = !!list && !!saved && JSON.stringify(list) !== JSON.stringify(saved);
  const changedModes = (e: Record<string, ModeLists>) => (modes.data?.modes ?? []).filter((m) => e[m.id] && JSON.stringify(e[m.id]) !== JSON.stringify(listsOf(m)));
  const modesDirty = changedModes(edits).length > 0;
  const dirty = classesDirty || modesDirty;
  useDirty("classes", dirty);
  // Save on the way out (QuitGuard), and a recovery copy while it's unsaved (common/drafts.tsx)
  const draftGame = status.data?.game ?? "";
  /** Saves everything: the classes (or `l`), then the modes' lists (or `e`), which only take classes that are
   *  saved. Says what went wrong; what wasn't saved is still here, unsaved. */
  const put = async (l: Class[], quiet = false, e = edits): Promise<boolean> => {
    if (numberProblems(l).length) {
      toast(tx("typeNumber"), true);
      return false;
    }
    let said = "";
    const before = (saved ?? []).map((x) => x.name);
    if (JSON.stringify(l) !== JSON.stringify(saved)) {
      const r = await saveClasses(l);
      if (r.error) {
        toast(serverText(r), true);
        return false;
      }
      if (live.data?.running) stale.current = true;
      if (r.message) said = serverText(r, "message");
      if (r.status) {
        qc.setQueryData(["tools", "classes"], r.status);
        reset(r.status);
      } else reset(await qc.fetchQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal) }));
    }
    const have = new Set([...l, ...(status.data?.installed ?? [])].map((x) => x.name));
    const came = new Set<string>();
    let picked = false;
    // (the modes something came into: the zombie modes say their own way)
    const cameTo: { id: string; name: string }[] = [];
    for (const m of changedModes(e)) {
      for (const x of e[m.id].classes)
        if (!m.classes.some((y) => y.class === x.class)) {
          came.add(x.class);
          picked ||= e[m.id].pick === "menu";
          if (!cameTo.some((y) => y.id === m.id)) cameTo.push({ id: m.id, name: modeName({ id: m.id, name: m.name }) });
        }
      // (a class that's gone can't be in a list)
      const lists = { ...e[m.id], classes: e[m.id].classes.filter((x) => have.has(x.class)) };
      const r = await saveModeClasses({ mode: m.id, ...lists });
      if (r.error) {
        setEdits(e);
        toast(`${modeName({ id: m.id, name: m.name })}: ${serverText(r)}`, true);
        return false;
      }
      // (a mode made in Game Mode Studio: its graph has the list too)
      const kept = await keepInGraph(m.id, { classes: lists.classes.length ? lists : null });
      if (kept) toast(kept, true);
      if (r.status) qc.setQueryData(["tools", "classes", "modes"], r.status);
    }
    setEdits({});
    // (a new one that's in no mode: the way there)
    const fresh = l.filter((x) => !before.includes(x.name) && modes.data?.modes && !modes.data.modes.some((m) => (e[m.id] ?? m).classes.some((y) => y.class === x.name)));
    const one = fresh.find((x) => x.name === c?.name) ?? fresh[0];
    if (!quiet && one) toast(kit("savedOff", { name: one.display || one.name }), false, { label: kit("turnOn"), run: () => (setPart("classes"), setInst(null), setSel(l.indexOf(one)), setSheet("modes")) }, 10_000);
    // (one that just went into a mode: how players get it there)
    else if (!quiet && came.size === 1 && cameTo.length && cameTo.every((m) => isZombieMode(m.id))) {
      const n = [...came][0];
      const x = [...l, ...(status.data?.installed ?? [])].find((y) => y.name === n);
      toast(tr("toolsCommon:zp.inSaved", { name: x?.display || n, how: zombieClassHow(x?.side ?? "any", cameTo) }));
    } else if (!quiet) toast(came.size ? tx(picked ? "in.pick" : "in.given", { count: came.size, name: [...came].map((n) => [...l, ...(status.data?.installed ?? [])].find((x) => x.name === n)?.display || n).join(", ") }) : said || tx("saved"));
    await qc.invalidateQueries({ queryKey: ["tools", "classes", "modes"] });
    return true;
  };
  const box = useRoom();
  useSaveOnQuit("classes", async () => !list || put(list, true), () => void discardDraft("classes"));
  useDraft("classes", dirty, () => (list && !numberProblems(list).length ? { name: draftText("yourClasses"), data: { game: draftGame, list, modes: edits } } : null));
  useToolCrumbs("classes", part === "modes" ? [{ label: tx("part.modes") }] : shown ? [{ label: shown.display || shown.name }] : null);

  if (status.isPending) return <Loading text={tx("reading")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldntRead"))} onRetry={() => status.refetch()} />;
  const st = status.data;
  if (!list) return null;
  const savedNames = (saved ?? []).map((x) => x.name);
  const blanks = numberProblems(list);
  const problems = [...blanks, ...(checked?.problems ?? st.problems).filter((p) => !blanks.some((b) => b.at === p.at && b.field === p.field))];
  const errors = problems.filter((p) => p.error);
  const taken = (n: string, but?: string) => (n !== but && list.some((x) => x.name === n)) || st.installed.some((x) => x.name === n);
  const nameOf = (x: Class) => x.display || x.name;

  /** The name files and commands use, from the one players see: its letters and digits, with a
   *  number if it's taken. */
  const idFor = (display: string, fallback: string, but?: string) => {
    const want =
      display
        .toLowerCase()
        .replace(/[^a-z0-9_]+/g, "_")
        .replace(/_+/g, "_")
        .replace(/^_+|_+$/g, "")
        .slice(0, st.limits.maxName) || fallback;
    let name = want;
    for (let k = 2; taken(name, but); k++) name = `${want.slice(0, st.limits.maxName - 3)}_${k}`;
    return name;
  };
  // ---- the modes -------------------------------------------------------------------------------
  // as they'll be once it's saved
  const modeList: ModeRow[] | null = modes.data?.modes ? modes.data.modes.map((m) => ({ ...m, ...edits[m.id], name: modeName({ id: m.id, name: m.name }) })) : null;
  const editMode = (id: string, change: (l: ModeLists) => ModeLists) => {
    const m = modes.data?.modes.find((x) => x.id === id);
    if (m) setEdits((e) => ({ ...e, [id]: change(e[id] ?? listsOf(m)) }));
  };
  const only = (shown?.modes ?? "").split(/[\s,]+/).filter(Boolean);
  const inIds = (modeList ?? []).filter((m) => shown && m.classes.some((x) => x.class === shown.name)).map((m) => m.id);
  const onIn = (modeList ?? []).filter((m) => inIds.includes(m.id) && (!only.length || only.includes(m.id)));
  /** The modes this class is in: exactly these. */
  const setModes = (to: Record<string, Tuned>) => {
    if (!shown) return;
    const ids = Object.keys(to);
    const came = ids.filter((id) => !inIds.includes(id));
    for (const id of ids) editMode(id, (l) => ({ ...l, pick: to[id].pick, classes: came.includes(id) ? [...l.classes, { class: shown.name, team: to[id].team }] : l.classes.map((x) => (x.class === shown.name ? { ...x, team: to[id].team } : x)) }));
    for (const id of inIds) if (!ids.includes(id)) editMode(id, (l) => ({ ...l, classes: l.classes.filter((x) => x.class !== shown.name) }));
    // (its own "only in these modes" mustn't keep it out)
    const more = only.length ? came.filter((id) => !only.includes(id)) : [];
    if (c && more.length) setList(list.map((x) => (x === c ? { ...x, modes: [...only, ...more].join(" ") } : x)));
    if (came.length) setMenuMode(came[0]);
  };
  /** A mode's whole list (the Modes tab). */
  const setLists = (id: string, l: ModeLists) => {
    const came = l.classes.map((x) => x.class).filter((n) => !modeList?.find((m) => m.id === id)?.classes.some((x) => x.class === n));
    editMode(id, () => l);
    // (as in setModes: one's own "only in these modes" mustn't keep it out of one it's put in)
    const kept = (x: Class) => came.includes(x.name) && x.modes.trim() !== "" && !x.modes.split(/[\s,]+/).includes(id);
    if (list.some(kept)) setList(list.map((x) => (kept(x) ? { ...x, modes: `${x.modes.trim()} ${id}` } : x)));
  };
  const everyone = () => {
    if (c && c.team !== "any") setList(list.map((x) => (x === c ? { ...x, team: "any" } : x)));
    for (const id of inIds) editMode(id, (l) => ({ ...l, classes: l.classes.map((x) => (x.class === shown?.name ? { ...x, team: "any" } : x)) }));
  };
  /** Saved first if need be, then on. */
  const onceSaved = (next: () => void) =>
    act(tx("busy.saving"), async () => {
      if (errors.length) return toast(serverText(errors[0], "text"), true), showError();
      if (!dirty || (await put(list, true))) next();
    });

  const pick = (i: number) => {
    setInst(null);
    setSel(i);
    setFresh(false);
    setSheet("");
  };
  const add = (from: Class | null) => {
    const stem = from ? tx("mySuggested", { name: nameOf(from).replace(new RegExp(`^${tx("mySuggested", { name: "" }).trim()} `), "") }) : tx("myClass");
    let display = stem.slice(0, st.limits.maxDisplay);
    for (let k = 2; list.some((x) => x.display === display); k++) display = `${stem.slice(0, st.limits.maxDisplay - 3)} ${k}`;
    const name = idFor(display, "my_class");
    setList([...list, { ...(from ? clone(plain(from)) : blank(name)), name, display }]);
    pick(list.length);
    setTab("look");
    setFresh(true);
  };
  const remove = async () => {
    if (!c) return;
    // (like every change it waits for Save: Undo changes brings back what was saved, and only that)
    const kept = savedNames.includes(c.name);
    if (!(await ask(tx(kept ? "removeSavedAsk" : "removeNewAsk", { name: nameOf(c) }), { ok: tx("remove"), danger: true }))) return;
    setList(list.filter((x) => x.name !== c.name));
    for (const m of modeList ?? []) if (m.classes.some((x) => x.class === c.name)) editMode(m.id, (l) => ({ ...l, classes: l.classes.filter((x) => x.class !== c.name) }));
    setSel(Math.max(0, sel - 1));
    if (kept) toast(tx("removedNote", { name: nameOf(c) }));
  };
  const edit = (n: Class) => {
    if (!c) return;
    // (until it's first saved, the name in files follows the one typed)
    const name = !savedNames.includes(c.name) && n.display !== c.display ? idFor(n.display, c.name, c.name) : n.name;
    setList(list.map((x) => (x === c ? { ...n, name } : x)));
    // (the modes it's about to be in follow its name; choosing who can pick it is for all of them)
    const all = n.team !== c.team;
    if (name !== c.name || all)
      for (const m of modeList ?? []) if (m.classes.some((x) => x.class === c.name)) editMode(m.id, (l) => ({ ...l, classes: l.classes.map((x) => (x.class === c.name ? { class: name, team: all ? "any" : x.team } : x)) }));
  };
  const save = () => act(tx("busy.saving"), () => put(list));
  const showError = () => {
    const e = errors[0];
    const i = list.findIndex((x) => x.name === e?.at);
    if (i >= 0) pick(i);
    setPart("classes");
    if (e) setTab(tabOf(e.field));
  };
  const remixIt = (name: string) =>
    act(tx("busy.remixing"), async () => {
      const r = await remixClass(name);
      if (r.error) return toast(serverText(r), true);
      toast(r.message ? serverText(r, "message") : tx("remixed"));
      const now = await qc.fetchQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal) });
      reset(now);
      const i = now.classes.findIndex((x) => x.name === r.name);
      if (i < 0) return setInst(null);
      // (told apart from the one it's a copy of, and ready to be renamed)
      setList(now.classes.map(plain).map((x, j) => (j === i ? { ...x, display: tx("mySuggested", { name: x.display || x.name }).slice(0, st.limits.maxDisplay) } : x)));
      pick(i);
      setTab("look");
      setFresh(true);
    });

  // ---- playing it --------------------------------------------------------------------------------
  const loaded = !!shown && !!live.data?.plugin && !!live.data.classes?.includes(shown.name);
  const become = () =>
    act(tx("busy.trying"), async () => {
      if (!shown) return;
      const r = await tryInGame(shown.name);
      if (r.error) return toast(serverText(r), true);
      toast(tx("tried", { name: nameOf(shown) }));
      setSheet("");
    });
  const play = () =>
    act(tx("busy.saving"), async () => {
      if (!shown) return;
      if (errors.length) return toast(serverText(errors[0], "text"), true), showError();
      if (dirty && !(await put(list, true))) return;
      const now = (await live.refetch()).data;
      if (!now?.running) stale.current = false;
      const there = !!now?.plugin && !!now.classes?.includes(shown.name);
      if (there && !stale.current) {
        const r = await tryInGame(shown.name);
        return r.error ? toast(serverText(r), true) : toast(tx("tried", { name: nameOf(shown) }));
      }
      // (a server's started and its map changed on its own page)
      if (st.server) return toast(!now?.running ? (now?.message ? serverText(now, "message") : tx("serverOff")) : !now.plugin ? tx("gameNoPlugin") : tx("changeMapFirst"), true);
      setSheet("play");
    });
  const start = (mode: string, restart: boolean) =>
    act(tx("busy.starting"), async () => {
      const m = modes.data?.modes.find((x) => x.id === mode);
      if (shown && m && !onIn.some((x) => x.id === mode)) {
        // (turned on there, and saved: the game's about to read it)
        const now = edits[mode] ?? listsOf(m);
        const next = { ...edits, [mode]: { ...now, classes: [...now.classes.filter((x) => x.class !== shown.name), { class: shown.name, team: "any" }] } };
        const l = c && only.length && !only.includes(mode) ? list.map((x) => (x === c ? { ...x, modes: [...only, mode].join(" ") } : x)) : list;
        setEdits(next);
        if (!(await put(l, true, next))) return;
      }
      const r = await post<{ ok?: boolean; error?: string }>("/api/app/launch", { mode, lang: gameLanguage(), ...(restart ? { restart: true } : {}) });
      if (r.error) return toast(serverText(r), true);
      stale.current = false;
      toast(isZombieMode(mode) ? tr("toolsCommon:zp.startingClass") : tx("play.starting"));
      setSheet("");
    });

  const was = (modes.data?.modes ?? []).filter((m) => m.classes.some((x) => x.class === shown?.name)).map((m) => m.id);
  /** the modes it's in, or who can pick it, aren't what's saved */
  const pending = !!shown && (JSON.stringify(was) !== JSON.stringify(inIds) || (!!c && (!savedNames.includes(c.name) || saved?.find((x) => x.name === c.name)?.team !== c.team)) || changedModes(edits).some((m) => inIds.includes(m.id)));
  const isNew = !!c && !savedNames.includes(c.name);
  const all: Class[] = [...list, ...st.installed];
  const gameLine = (x: Class) => [tx("menuStats", { hp: x.health, speed: (x.speed || 0).toFixed(2), jump: (x.jump || 0).toFixed(1) }), x.abilities.filter((a) => a.behaviors.trim()).map((a) => `${a.name || a.behaviors.split(" ")[0]} (${tx(`abKeyShort.${a.key}`)})`).join(", ")].filter(Boolean).join(" | ");
  const menuOf = (m?: ModeRow) => {
    const rows = m ? m.classes.map((x) => all.find((y) => y.name === x.class)).filter((x): x is Class => !!x) : shown ? [shown] : [];
    return { given: !!m && m.pick !== "menu", title: !m ? tx("menuNone") : m.pick === "menu" ? tx("menuIn", { mode: m.name }) : tx(`menuGiven.${m.pick}`, { mode: m.name }), rows: rows.map((x): MenuRow => ({ name: nameOf(x), desc: x.desc, line: gameLine(x), me: x.name === shown?.name })) };
  };
  // (a class's weapons by the names players know)
  const given = (shown?.weapons ?? "").split(/\s+/).filter(Boolean);
  const spawnsWith = given.length ? tx("spawnsWith", { list: given.map((w) => weaponLabel(w, st.weapons)).join(", ") }) : "";
  const classList = (
    <ClassList
      own={list} installed={st.installed} saved={savedNames} problems={problems} sel={Math.min(sel, list.length - 1)} inst={inst} max={st.limits.maxClasses}
      onPick={pick}
      onInstalled={(n) => (setInst(n), setFresh(false), setSheet(""))}
      onNew={() => setSheet("new")}
    />
  );
  const about = (
    <p className="cl-about">
      <a href={`${DOCS_URL}#classes-how`} target="_blank" rel="noreferrer">
        {tx("howItWorks")}
      </a>
    </p>
  );

  // Playtest (the header's button, this studio's one way to play): saves what's left, then
  // tries it in the running game or starts a mode with it (the Play sheet)
  const playAction = shown
      ? { run: () => void play(), busy: !!working && sheet !== "play", busyLabel: working ?? undefined, info: tr(dirty ? "classes:play.savesFirst" : "toolsCommon:kit.playHint") }
      : { run: () => undefined, reason: tr("nav:crossLink.testInPlayNoClass") };

  return (
    <div className="cs ws cl tl-page">
      <StudioPlayAction tool="classes" play={playAction} />
      {/* E5: a class's model or sound the game left out on the last map */}
      <LeftOutNotice own only="classes" open />
      <DraftBanner<{ game?: string; list?: Class[]; modes?: Record<string, ModeLists> }>
        tool="classes"
        hidden={dirty}
        onRecover={(d) => {
          // (another game's list saved here would take this one's place)
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          // (back with its changes unsaved: Save keeps them)
          if (Array.isArray(d.list)) setList(clone(d.list));
          if (d.modes && typeof d.modes === "object") setEdits(clone(d.modes));
        }}
      />
      {/* (a mode's list from before they were kept with the classes) */}
      <DraftBanner<{ game?: string; mode?: string; list?: ModeLists }>
        tool="class-modes"
        hidden={dirty}
        onRecover={(d) => {
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          const { mode, list: kept } = d;
          if (mode && kept) setEdits((e) => ({ ...e, [mode]: kept }));
        }}
      />
      {st.server && (
        <p className="cs-target" role="note">
          <Trans t={tx} k="editingServer" vars={{ game: serverText(st, "game") }} components={{ b: <strong /> }} />
        </p>
      )}
      {checkError && <p className="cs-error">{checkError}</p>}

      <div className="tl-head cs-head-row">
        <Segmented label={tx("part.label")} values="classes modes" labels={[tx("part.classes"), tx("part.modes")].join("|")} current={part} onPick={(v) => setPart(v as "classes" | "modes")} />
        <p className="cs-target" role="note">
          {tx("whatIsIt")}
        </p>
      </div>

      {part === "modes" && (modes.isError ? <LoadError text={errorText(modes.error, tx("couldntRead"))} onRetry={() => modes.refetch()} /> : !modeList || !modes.data ? <Loading text={tx("modes.reading")} /> : <ModesTab modes={modeList} classes={all} choices={modes.data} changed={changedModes(edits).map((m) => m.id)} start={menuMode} onPick={setMenuMode} onChange={setLists} />)}

      {part === "classes" && <div className="cl-box" ref={box}>
        {!shown && !st.installed.length ? (
          <section className="panel cl-first">
            <h3>{tx("startTitle")}</h3>
            <p>{tx("startText")}</p>
            <StartCards templates={st.templates} onPick={add} />
            {about}
          </section>
        ) : (
          <div className="cl-grid">
            <aside className="panel cl-side" aria-label={tx("classes")}>
              {classList}
              {about}
            </aside>
            {!shown ? (
              <section className="panel cl-first">
                <h3>{tx("startTitle")}</h3>
                <p>{tx("startText")}</p>
                <StartCards templates={st.templates} onPick={add} />
              </section>
            ) : (
              <>
                <header className="cl-head">
                  <button type="button" className="btn cl-switch" aria-haspopup="dialog" onClick={() => setSheet("list")}>
                    <Face c={shown} />
                    <strong>{nameOf(shown)}</strong>
                    <span aria-hidden="true">▾</span>
                    <span className="sr-only">{tx("otherClasses")}</span>
                  </button>
                  <button type="button" className="btn cl-new-too" disabled={all.length >= st.limits.maxClasses} onClick={() => setSheet("new")}>
                    {tx("newShort")}
                  </button>
                  <h3 title={nameOf(shown)}>{nameOf(shown)}</h3>
                  {modeList && <ModesChip className="cl-state" modes={modeList} onIn={onIn} pending={onIn.length > 0 && pending} onClick={() => setSheet("modes")} />}
                  <div className="cl-acts">
                    {modeList && <AddToModes className="btn cl-addto" on={onIn.length > 0} busy={!!working} onClick={() => setSheet("modes")} />}
                  </div>
                  <ItemRow name={nameOf(shown)} busy={!!working} full={all.length >= st.limits.maxClasses} onDuplicate={c ? () => add(c) : undefined} onRemove={c ? () => void remove() : undefined}>
                    {modeList && <ModesLine on={onIn.length > 0} how={withZombie(tx(onIn.some((m) => m.pick === "menu") ? "howPick" : "howGiven"), zombieClassHow(shown.side, onIn), onIn.length > 0 && onIn.every((m) => isZombieMode(m.id)))} />}
                  </ItemRow>
                </header>
                <ClassStage ref={stage} c={shown} tab={tab} caption={spawnsWith} menu={menuOf(onIn.find((m) => m.id === menuMode) ?? onIn[0])} onFlat={() => setFlat(true)} />
                <Editor
                  key={installed ? "i:" + installed.name : "c:" + sel}
                  c={shown} limits={st.limits} problems={problems.filter((p) => p.at === shown.name)} readOnly={!!installed} tab={tab} fresh={fresh} weapons={st.weapons.map((w) => w.name)} canPlay={!flat}
                  onTab={(t) => (setTab(t), setFresh(false))}
                  onPlay={(a) => stage.current?.play(a)}
                  onChange={edit}
                  top={
                    installed && (
                      <div className="banner cl-copy">
                        <p>{tx("fromCommunity")}</p>
                        <BusyButton className="btn small" busy={working === tx("busy.remixing")} disabled={!!working || dirty} title={dirty ? tx("saveFirst") : undefined} label={tx("remix")} busyLabel={tx("busy.remixing")} onClick={() => remixIt(installed.name)} />
                      </div>
                    )
                  }
                  where={(t) => (
                    <WhereTab
                      {...t}
                      modes={modeList} busy={!!working} unsaved={!!c && (dirty || isNew)} loadsNext={!!live.data?.running && (!loaded || stale.current)}
                      onAdd={() => setSheet("modes")}
                      pending={pending}
                      onEveryone={everyone}
                      onSave={save}
                      onMode={(id) => (id && setMenuMode(id), setPart("modes"))}
                      onServers={c && !st.server ? () => onceSaved(() => setSheet("send")) : undefined}
                    />
                  )}
                />
              </>
            )}
          </div>
        )}
      </div>}

      {sheet === "new" && (
        <Gallery title={tx("newFrom")} onClose={() => setSheet("")}>
          <StartCards templates={st.templates} onPick={add} />
        </Gallery>
      )}
      {sheet === "list" && (
        <Sheet label={tx("classes")} onClose={() => setSheet("")}>
          <div className="sheet-body cl">
            <h2>{tx("classes")}</h2>
            {classList}
            <div className="row">
              <button type="button" className="btn" onClick={() => setSheet("")}>
                {tx("close")}
              </button>
            </div>
          </div>
        </Sheet>
      )}
      {sheet === "send" && <SendClasses own={savedNames} start={c?.name} shown={(n) => (saved ?? []).find((x) => x.name === n)?.display || n} onClose={() => setSheet("")} />}
      {sheet === "export" && c && <ExportSheet kind="class" name={c.name} onClose={() => setSheet("")} />}
      {sheet === "play" && shown && modeList && <PlaySheet name={nameOf(shown)} how={(mode) => (isZombieMode(mode) ? zombieClassHow(shown?.side ?? "any", (modeList ?? []).filter((m) => m.id === mode)) : tx("play.how"))} modes={modeList} on={onIn.map((m) => m.id)} running={!!live.data?.running} loaded={loaded} working={working} onStart={start} onSwitch={become} onClose={() => setSheet("")} />}
      {sheet === "modes" && shown && modeList && modes.data && <ClassModes c={shown} own={!installed} modes={modeList} picks={modes.data.picks} start={inIds} onSave={setModes} onClose={() => setSheet("")} />}

      <ActionBar
        saveKey
        dirty={dirty}
        errors={errors.length}
        working={working}
        where={
          errors.length > 0 ? (
            <button type="button" className="link inline" onClick={showError}>
              {serverText(errors[0], "text")}
            </button>
          ) : (
            tx("fileFor", { game: serverText(st, "game") })
          )
        }
        save={{ onClick: save, busyLabel: tx("busy.saving") }}
        undo={() => (reset(st), setEdits({}))}
        publish={{
          disabled: !c || !!st.server || part === "modes",
          title: st.server ? tr("toolsCommon:studio.noServerFile") : installed ? tr("toolsCommon:studio.fromCommunity") : !c || part === "modes" ? tr("toolsCommon:studio.pickFirst") : undefined,
          onClick: () => c && onceSaved(() => setTimeout(() => useNav.getState().go("tools", `community:publish:class:${c.name}`))),
        }}
        send={{ disabled: !!st.server || !list.length, title: st.server ? tr("toolsCommon:studio.noServerFile") : list.length ? tx("sendNote") : tx("makeOneFirst"), onClick: () => onceSaved(() => setSheet("send")) }}
        more={[
          { label: tr("toolsCommon:export.menu"), hidden: !c || st.server || part === "modes", note: tr("toolsCommon:export.menuNote"), onClick: () => c && onceSaved(() => setSheet("export")) },
        ]}
        reset={{ tool: "classes", match: ["addons/amxmodx/configs/gamemodes/classes.ini"] }}
      />
    </div>
  );
}
