// Weapon Studio: custom weapons for gm_customweapons, made with real controls instead of
// in weapons.ini. The list on the far left, the weapon on show (its model, Test fire) and its
// traits beside it; the Modes tab says which weapons each mode offers, at what price and to whom.
// "Try in game" puts the weapon in the player's hands on their running map.

import { StudioPlayAction } from "../../../stores/studioPlay";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { DOCS_URL } from "../../DocsLink";
import { BusyButton, Info, LoadError, Segmented, Sheet, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { ActionBar } from "../common/ActionBar";
import { AddToModes, ItemRow, ModesChip, ModesLine, NewSheet, PreviewBoundary, Starters, StudioHead, type StarterGroup } from "../common/StudioKit";
import { modeName } from "../../../gameText";
import { parseBehaviors } from "../range/rules";
import { STOCK } from "./stock";
import { pickBase } from "./pickBase";
import { safeWeapon } from "./safeWeapon";
import { fromStock } from "./fromStock";
import { errorText, post, useBusy } from "../common/api";
import { PlaySheet } from "../common/PlaySheet";
import { isZombieMode, withZombie, zombieWeaponHow } from "../common/zombieModes";
import { DraftBanner, discardDraft, draftText, useDraft } from "../common/drafts";
import { keepInGraph } from "../common/modeGraph";
import { matches, searchWords } from "../common/search";
import { useReportAddress } from "../common/address";
import { useToolCrumbs, useToolSteps } from "../common/shell";
import { checkWeapons, giveInGame, liveStatus, modesStatus, plain, saveModeOffers, saveWeapons, weaponStatus, type Checked, type Offer, type Problem, type Status, type Weapon, type WeaponRow } from "./weaponsApi";
import { forgetOpen, openNext, WeaponForm } from "./WeaponForm";
import { inBasics, setInAdvanced, ShowSection, type Detail } from "./detail";
import { useKept } from "../range/kept";
import { LayerForm } from "./LayerForm";
import { findLogic, LogicGraph, logicId } from "./LogicGraph";
import { newUid, type Graph } from "../studio/schema";
import { listGraphs, saveGraph } from "../studio/studioApi";
import { remixWeapon } from "../community/communityApi";
import { ModesTab } from "./ModesTab";
import { WeaponModes } from "./WeaponModes";
import { SendWeapons } from "./SendWeapons";
import { ExportSheet } from "../common/ExportSheet";
import "../creatures/creatures.css";
import "./weapons.css";
import { gameLanguage, hasText, serverText, tr, Trans, type Vars } from "../../../i18n";
import { ShareButton } from "../../../share/ShareButton";
import { weaponCard } from "../../../share/creations";
import { LeftOutNotice } from "../../LeftOut";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

const WeaponPreview = lazy(() => import("./WeaponPreview"));

type Tab = "weapons" | "modes";
/** the Modes tab's address (no weapon's name has a /) */
const MODES = "/modes";
const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));

/** Number fields left empty or not a number: "Type a number." under each. */
function numberProblems(list: Weapon[]): Problem[] {
  const out: Problem[] = [];
  for (const w of list) for (const [k, v] of Object.entries(w)) if (typeof v === "number" && !Number.isFinite(v)) out.push({ at: w.name, field: k, text: tx("typeNumber"), error: true });
  return out;
}

export default function Weapons() {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const status = useQuery({ queryKey: ["tools", "weapons"], queryFn: ({ signal }) => weaponStatus(signal) });
  const live = useQuery({ queryKey: ["tools", "weapons", "live"], queryFn: ({ signal }) => liveStatus(signal), refetchOnWindowFocus: true, staleTime: 5_000 });
  const [list, setList] = useState<Weapon[] | null>(null);
  const [saved, setSaved] = useState<Weapon[] | null>(null);
  const [sel, setSel] = useState(0);
  // "weapons:<name>" opens that weapon (Game Mode Studio's way back from its logic)
  const arg = useToolArg();
  // (the Modes tab is a step of its own, so Back and the crumbs go between the two; the edits stay)
  const [tab, setTab] = useState<Tab>(arg === MODES ? "modes" : "weapons");
  useReportAddress("weapons", tab === "modes" ? `weapons:${MODES}` : null);
  useToolSteps("weapons", (to) => (to === "" || to === MODES) && (setTab(to ? "modes" : "weapons"), true));
  const [inst, setInst] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [checked, setChecked] = useState<Checked | null>(null);
  const [sending, setSending] = useState(false);
  const [exporting, setExporting] = useState(false);
  const [making, setMaking] = useState(false);
  const [choosing, setChoosing] = useState(false);
  /** the weapons in a sheet (a narrow window) */
  const [listing, setListing] = useState(false);
  /** one just made here (its name): the name is ready to be typed */
  const [fresh, setFresh] = useState("");
  /** made here with a logic graph, which goes by their names */
  const hasLogic = useRef(new Set<string>());
  const [detail, setDetail] = useKept<Detail>("weaponDetail", "basics", (v) => v === "basics" || v === "advanced");
  /** a section gone to from its line in Basics (drawn afresh, open) */
  const [gone, setGone] = useState({ id: "", n: 0 });
  useEffect(() => {
    if (gone.id) document.querySelector(`[data-section="${gone.id}"]`)?.scrollIntoView({ block: "nearest" });
  }, [gone]);
  const graphs = useQuery({ queryKey: ["tools", "studio", "graphs"], queryFn: () => listGraphs(), staleTime: 30_000, retry: false });
  const [playing, setPlaying] = useState(false);
  /** saved since the running game read its weapons: it has them as they were */
  const stale = useRef(false);
  /** the modes' weapon lists changed here, by mode: like the weapons, they wait for Save (as in Class Studio) */
  const [edits, setEdits] = useState<Record<string, Offer[]>>({});
  const modes = useQuery({ queryKey: ["tools", "weapons", "modes"], queryFn: ({ signal }) => modesStatus(signal) });

  const reset = (st: Status) => {
    const l = st.weapons.map(plain);
    setList(clone(l));
    setSaved(clone(l));
  };
  useEffect(() => {
    if (!status.data || list) return;
    reset(status.data);
    const i = arg ? status.data.weapons.findIndex((x) => x.name === arg) : -1;
    if (i >= 0) setSel(i);
  }, [status.data]); // eslint-disable-line react-hooks/exhaustive-deps

  // problems, summaries and the base picked, from the server (its rules are the game's)
  useEffect(() => {
    if (!list || numberProblems(list).length) return;
    let on = true;
    const id = setTimeout(async () => {
      const r = await checkWeapons(list);
      if (on && !r.error) setChecked(r);
    }, 300);
    return () => {
      on = false;
      clearTimeout(id);
    };
  }, [list]);

  // (R-025: the selection inside the list: Undo changes, Recover or a removal can leave it past the end)
  const at = Math.max(0, Math.min(sel, (list?.length ?? 1) - 1));
  useEffect(() => {
    if (list && sel !== at) setSel(at);
  }, [list, sel, at]);
  const w = inst ? null : (list?.[at] ?? null);
  const installed = status.data?.installed.find((x) => x.name === inst) ?? null;
  const changedModes = (e: Record<string, Offer[]>) => (modes.data?.modes ?? []).filter((m) => e[m.id] && JSON.stringify(e[m.id]) !== JSON.stringify(m.offers));
  const changed = changedModes(edits).map((m) => m.id);
  const dirty = (!!list && !!saved && JSON.stringify(list) !== JSON.stringify(saved)) || changed.length > 0;
  useDirty("weapons", dirty);
  // Save on the way out (QuitGuard), and a recovery copy while it's unsaved (common/drafts.tsx)
  const draftGame = status.data?.game ?? "";
  /** Saves everything: the weapons, then the modes' lists. Says what went wrong; what wasn't saved is still
   *  here, unsaved. */
  const put = async (l: Weapon[], quiet = false, e = edits): Promise<boolean> => {
    if (numberProblems(l).length) {
      toast(tx("typeNumber"), true);
      return false;
    }
    let said = "";
    const before = (saved ?? []).map((x) => x.name);
    if (JSON.stringify(l) !== JSON.stringify(saved)) {
      const r = await saveWeapons(l);
      if (r.error) {
        toast(serverText(r), true);
        return false;
      }
      if (live.data?.running) stale.current = true;
      if (r.message) said = serverText(r, "message");
      if (r.status) {
        qc.setQueryData(["tools", "weapons"], r.status);
        reset(r.status);
      } else setSaved(clone(l));
    }
    const came: Offer[] = [];
    // (the modes something came into: the zombie modes say their own way)
    const cameTo: { id: string; name: string }[] = [];
    for (const m of changedModes(e)) {
      const offers = e[m.id];
      const here = offers.filter((o) => o.give !== "off" && !m.offers.some((x) => x.weapon === o.weapon && x.give !== "off"));
      came.push(...here);
      if (here.length) cameTo.push({ id: m.id, name: modeName({ id: m.id, name: m.name }) });
      const r = await saveModeOffers(m.id, offers, !offers.length).catch((x) => ({ error: errorText(x) }) as Awaited<ReturnType<typeof saveModeOffers>>);
      if (r.error) {
        toast(tx("where.failed", { mode: modeName({ id: m.id, name: m.name }), why: serverText(r) }), true);
        return false;
      }
      // (a mode made in Game Mode Studio: its graph has the list too)
      const kept = await keepInGraph(m.id, { weapons: offers.length ? offers : null });
      if (kept) toast(kept, true);
      if (r.status) qc.setQueryData(["tools", "weapons", "modes"], r.status);
    }
    setEdits({});
    // (one that just went into a mode: how players get it there)
    const names = [...new Set(came.map((o) => o.weapon))].map((n) => [...l, ...(status.data?.installed ?? [])].find((x) => x.name === n)?.display || n);
    // (a new one that's in no mode: the way there)
    const offer = (m: { id: string; offers: Offer[] }) => e[m.id] ?? m.offers;
    const fresh = l.filter((x) => !before.includes(x.name) && x.more?.part !== "1" && modes.data?.modes && !modes.data.modes.some((m) => offer(m).some((o) => o.weapon === x.name && o.give !== "off")));
    const one = fresh.find((x) => x.name === w?.name) ?? fresh[0];
    if (!quiet && one && !names.length)
      toast(tr("toolsCommon:kit.savedOff", { name: one.display || one.name }), false, { label: tr("toolsCommon:kit.turnOn"), run: () => (setTab("weapons"), setInst(null), setSel(l.indexOf(one)), setChoosing(true)) }, 10_000);
    else if (!quiet && names.length === 1 && cameTo.length && cameTo.every((m) => isZombieMode(m.id))) toast(tr("toolsCommon:zp.inSaved", { name: names[0], how: zombieWeaponHow(cameTo) }));
    else if (!quiet) toast(names.length ? tx(came.every((o) => o.give === "spawn") ? "where.savedSpawn" : names.length > 1 ? "where.savedMany" : "where.saved", { name: names.join(", "), count: names.length }) : said || tx("saved"));
    await qc.invalidateQueries({ queryKey: ["tools", "weapons", "modes"] });
    return true;
  };
  useSaveOnQuit("weapons", async () => !list || put(list, true), () => void discardDraft("weapons"));
  useDraft("weapons", dirty, () => (list && !numberProblems(list).length ? { name: draftText("yourWeapons"), data: { game: draftGame, list, modes: edits } } : null));
  useToolCrumbs("weapons", tab === "modes" ? [{ label: tx("tab.modes") }] : installed ? [{ label: installed.display }] : w ? [{ label: w.display || w.name }] : null);

  const filtered = useMemo(() => {
    const words = searchWords(q);
    return (list ?? []).map((x, i) => ({ x, i })).filter(({ x }) => matches(words, x.name, x.display, x.class, tx(`class.${x.class}`)));
  }, [list, q]);

  if (status.isPending) return <Loading text={tx("reading")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldntRead"))} onRetry={() => status.refetch()} />;
  const st = status.data;
  if (!list) return null;
  const savedNames = (saved ?? []).map((x) => x.name);
  const blanks = numberProblems(list);
  const problems = [...blanks, ...(checked?.problems ?? st.problems).filter((p) => !blanks.some((b) => b.at === p.at && b.field === p.field))];
  const errors = problems.filter((p) => p.error);
  const pickedOf = (name: string) => checked?.weapons.find((x) => x.name === name)?.picked ?? st.weapons.find((x) => x.name === name)?.picked;
  const taken = (n: string) => list.some((x) => x.name === n) || st.installed.some((x) => x.name === n) || st.bases.some((b) => b.name === n);

  /** The name files and commands use, from the one players see: its letters and digits, with a number if
   *  it's taken. */
  const idFor = (display: string, fallback: string, but?: string) => {
    const want =
      display
        .toLowerCase()
        .replace(/[^a-z0-9_]+/g, "_")
        .replace(/_+/g, "_")
        .replace(/^_+|_+$/g, "")
        .slice(0, st.limits.maxName) || fallback;
    let name = want;
    for (let k = 2; name !== but && taken(name); k++) name = `${want.slice(0, st.limits.maxName - 3)}_${k}`;
    return name;
  };
  /** Made at once, its name ready to be typed. `copy`: of one of your own, as it is (a new one's "Works like"
   *  is Automatic, so it follows its kind) */
  const addFrom = async (from: Weapon, copy = false) => {
    const base = from.display || from.name, mine = tx("mySuggested", { name: "" }).trim();
    const stem = base === tx("blankName") ? base : tx("mySuggested", { name: base.startsWith(`${mine} `) ? base.slice(mine.length + 1) : base });
    let display = stem.slice(0, st.limits.maxDisplay);
    for (let k = 2; list.some((x) => x.display === display); k++) display = `${stem.slice(0, st.limits.maxDisplay - 3)} ${k}`;
    const name = idFor(from.name.startsWith("my_") ? from.name : `my_${from.name}`, "my_weapon");
    setMaking(false);
    const nw: Weapon = { ...clone(plain(from)), name, display };
    // (a template's own gun, or a stock one, stays where Automatic would pick another)
    if (!copy && pickBase({ ...nw, base: "auto" }, st.bases)?.base === nw.base) nw.base = "auto";
    // a new one starts simple: only its name and kind open
    forgetOpen();
    setDetail("basics");
    // an example's split child comes along (a cluster grenade's bomblet), under a free name
    const added: Weapon[] = [nw];
    const child = nw.more?.proj_split;
    const tmpl = child ? st.templates.find((x) => x.name === child) : undefined;
    if (child && tmpl && !list.some((x) => x.name === child)) {
      let cn = child;
      for (let k = 2; taken(cn) || cn === name; k++) cn = `${child}_${k}`.slice(0, st.limits.maxName);
      added.push({ ...clone(plain(tmpl)), name: cn });
      nw.more = { ...(nw.more ?? {}), proj_split: cn };
    }
    setList([...list, ...added]);
    setInst(null);
    setQ("");
    setSel(list.length);
    setFresh(name);
    // the example with a logic graph: its graph, for this weapon, in your Game Mode Studio folder
    const logic = (from as WeaponRow & { logic?: Graph }).logic;
    if (logic) {
      hasLogic.current.add(name);
      const g: Graph = clone(logic);
      g.mode = { ...g.mode, id: logicId(name), weapon: name, uid: newUid() };
      g.nodes = g.nodes.map((n) => (n.type.startsWith("wpn.on_") ? { ...n, params: { ...n.params, name } } : n));
      // (never over one that's there already)
      const r = await findLogic(name).then((x) => (x === "none" ? saveGraph(g) : { error: tx("logic.kept") })).catch((e) => ({ error: errorText(e) }));
      if ((r as { error?: string }).error) toast(serverText(r as object), true);
      else toast(tx("logic.madeWith", { name }));
    }
  };
  const edit = (c: Weapon) => {
    const was = list[at];
    if (!was) return;
    // (until it's first saved, the name in files follows the one typed; not once something goes by it: an
    // example's logic graph, another weapon)
    const follows = !savedNames.includes(was.name) && c.display !== was.display && !hasLogic.current.has(was.name) && !list.some((x) => x !== was && Object.entries(x.more ?? {}).some(([k, v]) => (k === "proj_split" ? v === was.name : k.startsWith("on_") && parseBehaviors(v).some((b) => ["spawn", "mode"].includes(b.kind) && b.word === was.name))));
    const name = follows ? idFor(c.display, was.name, was.name) : c.name;
    setList(list.map((x, j) => (j === at ? { ...c, name } : x)));
    if (name !== was.name) for (const m of modeList) if (m.offers.some((o) => o.weapon === was.name)) editMode(m.id, m.offers.map((o) => (o.weapon === was.name ? { ...o, weapon: name } : o)));
  };
  const remove = async () => {
    if (!w) return;
    // (like every change it waits for Save: Undo changes brings back what was saved, and only that)
    const kept = savedNames.includes(w.name), name = w.display || w.name;
    if (!(await ask(tr(kept ? "classes:removeSavedAsk" : "classes:removeNewAsk", { name }), { ok: tx("remove"), danger: true }))) return;
    setList(list.filter((x) => x.name !== w.name));
    for (const m of modeList) if (m.offers.some((o) => o.weapon === w.name)) editMode(m.id, m.offers.filter((o) => o.weapon !== w.name));
    setSel(Math.max(0, at - 1));
    if (kept) toast(tr("classes:removedNote", { name }));
  };
  const save = () => run(tx("busy.saving"), () => put(list).catch((e) => toast(errorText(e), true)));
  /** Saved first if need be, then on. */
  const onceSaved = (next: () => void) =>
    run(tx("busy.saving"), async () => {
      if (errors.length) return toast(serverText(errors[0], "text"), true);
      if (!dirty || (await put(list, true).catch((e) => (toast(errorText(e), true), false)))) next();
    });
  // an installed (community) weapon copied into your own (credited), then opened
  const remixIt = (name: string) =>
    run(tx("busy.remixing"), async () => {
      const r = await remixWeapon(name);
      if (r.error) return toast(serverText(r), true);
      toast(r.message ? serverText(r, "message") : tx("remixed"));
      const fresh = await qc.fetchQuery({ queryKey: ["tools", "weapons"], queryFn: ({ signal }) => weaponStatus(signal) });
      reset(fresh);
      setInst(null);
      const i = fresh.weapons.findIndex((x) => x.name === r.name);
      if (i >= 0) setSel(i);
    });
  const give = async () => {
    const it = installed ?? w;
    if (!it) return;
    const r = await giveInGame(it.name).catch((e) => ({ error: errorText(e) }) as Awaited<ReturnType<typeof giveInGame>>);
    toast(r.error ? serverText(r) : r.message ? serverText(r, "message") : tx("given"), !!r.error);
    if (!r.error) setPlaying(false);
  };

  const shown = installed ?? w;
  const loaded = !!shown && !!live.data?.weapons?.includes(shown.name);

  // (a form of its own for each; one that isn't saved is the same one while its name changes)
  const formKey = installed ? `i:${installed.name}:${gone.n}` : `w:${at}:${w && savedNames.includes(w.name) ? w.name : "new"}:${gone.n}`;

  const listKeys = (e: KeyboardEvent<HTMLUListElement>) => {
    const pos = filtered.findIndex(({ i }) => i === sel);
    const to = e.key === "ArrowDown" ? pos + 1 : e.key === "ArrowUp" ? pos - 1 : e.key === "Home" ? 0 : e.key === "End" ? filtered.length - 1 : null;
    if (to === null || !filtered.length) return;
    e.preventDefault();
    const next = filtered[Math.max(0, Math.min(filtered.length - 1, to))].i;
    setInst(null);
    setSel(next);
    const ul = e.currentTarget;
    requestAnimationFrame(() => ul.querySelector<HTMLButtonElement>(`[data-i="${next}"]`)?.focus());
  };

  // (the preview gets numbers it can draw, whatever is being typed)
  const drawn = shown && safeWeapon(shown, st.limits);
  const drawnAll = (installed ? st.installed : list).map((x) => (x === shown ? drawn! : safeWeapon(x, st.limits)));
  // ready-made ones to copy, by what they are
  const kindOf = (x: Weapon) => (x.more?.kind === "item" ? "items" : x.more?.role === "movement" || x.more?.role === "utility" ? "gadgets" : x.projectile !== "none" ? "launchers" : "guns");
  const starters: StarterGroup[] = [{
    cards: ["guns", "launchers", "gadgets", "items"].flatMap((g) => st.templates.filter((x) => x.more?.part !== "1" && kindOf(x) === g)).map((x) => ({ id: x.name, title: x.display || x.name, text: hasText(`starter.${x.name}`, "weapons") ? tx(`starter.${x.name}`) : "" })).concat(st.templates.length ? [{ id: "_blank", title: tx("blank"), text: tx("blankNote") }] : []),
  }];
  const pickStarter = (id: string) => {
    const t = st.templates.find((x) => x.name === id);
    if (t) void addFrom(t);
    else if (id === "_blank") void addFrom({ ...fromStock("ak47", st.templates[0]), name: "my_weapon", display: tx("blankName") });
  };
  const copyStock = st.templates[0] && (
    <label className="sk-copy">
      {tx("copyStock")}
      <select value="" onChange={(e) => e.target.value && void addFrom(fromStock(e.target.value, st.templates[0]))}>
        <option value="">{tx("pickGun")}</option>
        {STOCK.map((x) => (
          <option key={x.id} value={x.id}>
            {x.label}
          </option>
        ))}
      </select>
    </label>
  );
  // the modes it's on in, once it's saved: those whose list has it, and no others
  const modeList = (modes.data?.modes ?? []).map((m) => ({ ...m, offers: edits[m.id] ?? m.offers, name: modeName({ id: m.id, name: m.name }) }));
  const editMode = (id: string, offers: Offer[]) => setEdits((e) => ({ ...e, [id]: offers }));
  // (one from Community goes in modes like your own)
  const it = shown;
  const part = it?.more?.part === "1";
  const inMode = (m: (typeof modeList)[number]) => !!it && m.offers.some((o) => o.weapon === it.name && o.give !== "off");
  const onIn = modeList.filter(inMode);
  const offerFor = (list: Offer[]) => JSON.stringify(list.find((o) => o.weapon === it?.name));
  /** its modes aren't what's saved */
  const pending = !!it && ((onIn.length > 0 && !installed && !savedNames.includes(it.name)) || (modes.data?.modes ?? []).some((m) => changed.includes(m.id) && offerFor(m.offers) !== offerFor(edits[m.id])));
  const play = () =>
    run(tx("busy.saving"), async () => {
      if (!it) return;
      if (errors.length) return toast(serverText(errors[0], "text"), true);
      if (dirty && !(await put(list, true).catch((e) => (toast(errorText(e), true), false)))) return;
      const now = (await live.refetch()).data;
      if (!now?.running) stale.current = false;
      if (now?.plugin && now.weapons?.includes(it.name) && !stale.current) return give();
      // (a server's started and its map changed on its own page)
      if (st.server) return toast(!now?.running ? tx("gameNotRunning") : !now.plugin ? tx("gameNoPlugin") : tx("changeMapFirst"), true);
      setPlaying(true);
    });
  const start = (mode: string, restart: boolean) =>
    run(tr("classes:busy.starting"), async () => {
      const m = modes.data?.modes.find((x) => x.id === mode);
      try {
        if (it && !part && m && !onIn.some((x) => x.id === mode)) {
          // (turned on there, and saved: the game's about to read it)
          const next = { ...edits, [mode]: [...(edits[mode] ?? m.offers).filter((o) => o.weapon !== it.name), { weapon: it.name, price: null, team: null, give: "buy" }] };
          setEdits(next);
          if (!(await put(list, true, next))) return;
        }
        const res = await post<{ ok?: boolean; error?: string }>("/api/app/launch", { mode, lang: gameLanguage(), ...(restart ? { restart: true } : {}) });
        if (res.error) return toast(serverText(res), true);
      } catch (e) {
        return toast(errorText(e), true);
      }
      stale.current = false;
      toast(isZombieMode(mode) ? tr("toolsCommon:zp.startingWeapon") : tx(byNow === "howSpawn" ? "startingSpawn" : "starting"));
      setPlaying(false);
    });
  /** how players get it in the game */
  const byNow = !onIn.length || onIn.some((m) => m.offers.some((o) => o.weapon === it?.name && o.give === "buy")) ? "howBuy" : "howSpawn";
  const shownPicked = installed ? installed.picked : w ? (pickBase(safeWeapon(w, st.limits), st.bases) ?? pickedOf(w.name)) : undefined;

  // (the Advanced sections something is set in)
  const alsoSet = shown ? setInAdvanced(shown, st.limits.layer, problems.filter((p) => p.at === shown.name), !installed && (Array.isArray(graphs.data?.graphs) ? graphs.data.graphs : []).some((g) => g.weapon === shown.name)) : [];
  const weaponList = (
    <>
            <button type="button" className="btn cs-new" onClick={() => (setListing(false), setMaking(true))}>
              {tx("newWeapon")}
            </button>
            {(list.length > 8 || q) && <input className="search" type="search" placeholder={tx("search")} aria-label={tx("searchWeapons")} value={q} onChange={(e) => setQ(e.target.value)} />}
            <ul role="listbox" aria-label={tx("weapons")} onKeyDown={listKeys}>
              {filtered.map(({ x, i }) => {
                const err = problems.some((p) => p.error && p.at === x.name);
                return (
                  <li key={x.name + i}>
                    <button type="button" role="option" data-i={i} title={x.name} tabIndex={i === sel ? 0 : -1} aria-selected={!inst && i === sel} className={`cs-item${!inst && i === sel ? " on" : ""}`} onClick={() => (setInst(null), setSel(i), setListing(false))}>
                      <span className="cs-item-name">
                        <strong>{x.display || x.name}</strong>
                        <span className="muted">
                          {x.more?.kind === "item" ? tx("layer.word.item") : x.more?.part === "1" ? tx("partTag") : tx(`class.${x.class}`)}
                        </span>
                      </span>
                      {err ? <span className="cs-dot err" title={tx("somethingToFix")} /> : !savedNames.includes(x.name) ? <span className="cs-tag own">{tx("tagNew")}</span> : null}
                    </button>
                  </li>
                );
              })}
              {list.length === 0 && <li className="muted cs-none">{tx("noneYet")}</li>}
              {list.length > 0 && filtered.length === 0 && <li className="muted cs-none">{tx("noMatch")}</li>}
            </ul>
            {list.length + st.installed.length > st.limits.maxWeapons * 0.75 && (
              <p className="cs-note">
                {tx("countOfMax", { count: list.length + st.installed.length, max: st.limits.maxWeapons })} <Info text={tx("countInfo", { max: st.limits.maxWeapons })} />
              </p>
            )}
            {st.installed.length > 0 && (
              <div className="cs-placed cs-installed" role="group" aria-label={tx("community")}>
                <h4>
                  {tx("community")} <Info text={tx("communityInfo")} />
                </h4>
                <ul role="listbox" aria-label={tx("community")}>
                  {st.installed.map((x) => (
                    <li key={x.name}>
                      <button type="button" role="option" aria-selected={inst === x.name} className={`cs-item${inst === x.name ? " on" : ""}`} onClick={() => (setInst(x.name), setListing(false))}>
                        <span className="cs-item-name">
                          <strong>{x.display}</strong>
                          <span className="muted">{x.name}</span>
                        </span>
                        <span className="cs-tag">{tx("tagCommunity")}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            )}
    </>
  );

  // Playtest (the header's button, this studio's one way to play): saves what's left, then
  // gives it to you in the running game or starts a mode with it turned on (the Play sheet)
  const playAction = shown
      ? { run: () => void play(), busy: !!working && !playing && working !== tx("busy.remixing"), busyLabel: working ?? undefined, info: tr(dirty ? "classes:play.savesFirst" : "toolsCommon:kit.playHint") }
      : { run: () => undefined, reason: tr("nav:crossLink.testInPlayNoWeapon") };

  return (
    <div className="cs ws tl-page">
      <StudioPlayAction tool="weapons" play={playAction} />
      {/* E5: a weapon's model or sound the game left out on the last map */}
      <LeftOutNotice own only="weapons" open />
      <DraftBanner<{ game?: string; list?: Weapon[]; modes?: Record<string, Offer[]> }>
        tool="weapons"
        hidden={dirty}
        onRecover={(d) => {
          // (another game's list saved here would take this one's place)
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          // (back with its changes unsaved: Save keeps them)
          if (Array.isArray(d.list)) setList(clone(d.list));
          if (d.modes && typeof d.modes === "object") setEdits(clone(d.modes));
        }}
      />
      {/* (a mode's list kept by an earlier version) */}
      <DraftBanner<{ game?: string; mode?: string; list?: Offer[] }>
        tool="weapon-modes"
        hidden={dirty}
        onRecover={(d) => {
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          if (d.mode && Array.isArray(d.list)) editMode(d.mode, clone(d.list));
        }}
      />
      <div className="tl-head cs-head-row">
        <Segmented label={tx("part")} values="weapons modes" labels={[tx("tab.weaponsItems"), tx("tab.modes")].join("|")} current={tab} onPick={(v) => setTab(v as Tab)} />
        <p className="cs-target" role="note">
          {tx("whatIsIt")} {st.server && <Trans t={tx} k="editingServer" vars={{ game: serverText(st, "game") }} components={{ b: <strong /> }} />}{" "}
          <a href={`${DOCS_URL}#first-weapon`} target="_blank" rel="noreferrer">
            {tx("howItWorks")}
          </a>
        </p>
      </div>

      {tab === "modes" && (modes.isPending ? <Loading text={tx("modes.reading")} /> : modes.isError ? <LoadError text={errorText(modes.error, tx("couldntRead"))} onRetry={() => modes.refetch()} /> : <ModesTab modes={modeList} weapons={[...list, ...st.installed].map((x) => ({ name: x.name, display: x.display || x.name, cost: x.cost }))} changed={changed} onChange={editMode} />)}

      {tab === "weapons" && (
        <div className="ws-grid">
          <aside className="panel cs-list" aria-label={tx("weapons")}>
            {weaponList}
          </aside>

          {shown ? (
            <>
              <div className="ws-head">
                <StudioHead
                  before={
                    <>
                      <button type="button" className="btn ws-switch" aria-haspopup="dialog" onClick={() => setListing(true)}>
                        <strong>{shown.display || shown.name}</strong>
                        <span aria-hidden="true">▾</span>
                        <span className="sr-only">{tx("otherWeapons")}</span>
                      </button>
                      <button type="button" className="btn ws-switch" onClick={() => setMaking(true)}>
                        {tr("classes:newShort")}
                      </button>
                    </>
                  }
                  name={shown.display || shown.name}
                  state={
                    part ? (
                      <span className="sk-state on">
                        <i className="sk-dot" aria-hidden="true" />
                        {tr("toolsCommon:kit.partOnly")}
                      </span>
                    ) : (
                      modes.data?.modes && <ModesChip modes={modeList} onIn={onIn} pending={pending} onClick={() => setChoosing(true)} />
                    )
                  }
                  action={
                    <>
                      {!part && modes.data?.modes && <AddToModes on={onIn.length > 0} busy={!!working} onClick={() => setChoosing(true)} />}
                      <button type="button" className="btn" title={tr("skins:changeLookHelp")} onClick={() => useNav.getState().go("tools", `skins:custom:${shown.name}`)}>
                        {tr("skins:changeLook")}
                      </button>
                    </>
                  }
                />
                <ItemRow name={shown.display || shown.name} busy={!!working} onDuplicate={installed ? undefined : () => w && void addFrom(w, true)} onRemove={installed ? undefined : () => void remove()}>
                  {!part && modes.data?.modes && <ModesLine on={onIn.length > 0} how={withZombie(tx(byNow), zombieWeaponHow(onIn), onIn.length > 0 && onIn.every((m) => isZombieMode(m.id)))} />}
                  <ShareButton label={tr("toolsCommon:studio.pictureCard")} card={() => weaponCard(shown, document.querySelector(".ws-show"))} />
                </ItemRow>
              </div>
              <section className="panel ws-show" aria-label={tx("preview")}>
                <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>}>
                  <PreviewBoundary reset={JSON.stringify(shown)}>
                    <WeaponPreview w={drawn!} baseName={shownPicked?.base ?? "ak47"} all={drawnAll} />
                  </PreviewBoundary>
                </Suspense>
              </section>
              <section className="panel cs-main ws-traits" aria-label={tx("traits")}>
                {installed && (
                  <div className="banner cs-placed-how">
                    <p>
                      <Trans t={tx} k="fromCommunity" vars={{ from: installed.from ?? "" }} components={{ strong: <strong /> }} />
                    </p>
                    <BusyButton className="btn small" busy={working === tx("busy.remixing")} disabled={!!working || dirty} title={dirty ? tx("saveFirst") : undefined} label={tx("remix")} busyLabel={tx("busy.remixing")} onClick={() => remixIt(installed.name)} />
                  </div>
                )}
                <Segmented label={tx("detail.label")} values="basics advanced" labels={[tx("detail.basics"), tx("detail.advanced")].join("|")} current={detail} onPick={(v) => setDetail(v as Detail)} />
                <ShowSection.Provider value={(id) => inBasics(id, shown) === (detail === "basics")}>
                <WeaponForm
                  key={formKey}
                  fresh={!!w && fresh === w.name && !savedNames.includes(w.name)}
                  w={shown}
                  limits={st.limits}
                  bases={st.bases}
                  picked={shownPicked}
                  problems={problems.filter((p) => p.at === shown.name)}
                  readOnly={!!installed}
                  onChange={edit}
                />
                {st.limits.layer && (
                  <LayerForm
                    key={"l:" + formKey}
                    w={shown}
                    schema={st.limits.layer}
                    weapons={(installed ? st.installed : list).map((x) => x.name)}
                    problems={problems.filter((p) => p.at === shown.name)}
                    readOnly={!!installed}
                    onChange={edit}
                  />
                )}
                {!installed && <LogicGraph key={"g:" + formKey} name={shown.name} display={shown.display || shown.name} saved={!!st.weapons.some((x) => x.name === shown.name)} />}
                </ShowSection.Provider>
                {detail === "basics" && alsoSet.length > 0 && (
                  <ul className="ws-also" aria-label={tx("detail.also")}>
                    {alsoSet.map((x) => (
                      <li key={x.id}>
                        <button type="button" onClick={() => (openNext(x.id), setDetail("advanced"), setGone((g) => ({ id: x.id, n: g.n + 1 })))}>
                          <span>{x.id === "logic" ? tx("logic.title") : tx(`section.${x.id}`)}</span>
                          {x.error ? <span className="cs-dot err" title={tx("somethingToFix")} /> : <span className="muted">{x.id === "logic" || x.id === "spread" ? tx("detail.changed") : tx("setCount", { count: x.count })}</span>}
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            </>
          ) : (
            <section className="panel ws-empty">
              <div className="sk-start">
                <h3>{tx("startTitle")}</h3>
                <p>{tx("startText")}</p>
                {copyStock}
                <Starters groups={starters} onPick={pickStarter} />
              </div>
            </section>
          )}
        </div>
      )}

      {playing && it && <PlaySheet name={it.display || it.name} how={(mode) => (isZombieMode(mode) ? zombieWeaponHow(modeList.filter((m) => m.id === mode)) : tx(byNow))} modes={modeList} on={(part ? modeList : onIn).map((m) => m.id)} running={!!live.data?.running} loaded={loaded} working={working} onStart={start} onSwitch={() => void run(tx("busy.giving"), give)} onClose={() => setPlaying(false)} />}
      {making && <NewSheet title={tx("newFrom")} groups={starters} extra={copyStock} onPick={pickStarter} onClose={() => setMaking(false)} />}
      {choosing && it && <WeaponModes w={it} modes={modeList} onChange={editMode} onClose={() => setChoosing(false)} />}
      {listing && (
        <Sheet label={tx("weapons")} onClose={() => setListing(false)}>
          <div className="sheet-body cs-list ws-listing">
            <h2>{tx("weapons")}</h2>
            {weaponList}
            <div className="row">
              <button type="button" className="btn" onClick={() => setListing(false)}>
                {tr("classes:close")}
              </button>
            </div>
          </div>
        </Sheet>
      )}
      {sending && <SendWeapons own={savedNames} start={w?.name} shown={(n) => (saved ?? []).find((x) => x.name === n)?.display || n} onClose={() => setSending(false)} />}
      {exporting && w && <ExportSheet kind="weapon" name={w.name} onClose={() => setExporting(false)} />}
      <ActionBar
        saveKey
        dirty={dirty}
        errors={errors.length}
        working={working}
        where={errors.length > 0 && errors[0] ? `${errors[0].at ? errors[0].at + ": " : ""}${serverText(errors[0], "text")}` : tx("fileFor", { game: serverText(st, "game") })}
        save={{ onClick: save, busyLabel: tx("busy.saving") }}
        undo={() => (reset(st), setEdits({}))}
        publish={{
          disabled: !w || !!st.server || tab === "modes",
          title: st.server ? tr("toolsCommon:studio.noServerFile") : installed ? tr("toolsCommon:studio.fromCommunity") : !w || tab === "modes" ? tr("toolsCommon:studio.pickFirst") : undefined,
          onClick: () => w && onceSaved(() => setTimeout(() => useNav.getState().go("tools", `community:publish:weapon:${w.name}`))),
        }}
        send={{ disabled: !!st.server || !list.length, title: st.server ? tr("toolsCommon:studio.noServerFile") : !list.length ? tx("makeOneFirst") : tx("sendNote"), onClick: () => onceSaved(() => setSending(true)) }}
        more={[
          { label: tr("toolsCommon:export.menu"), hidden: !w || st.server || tab === "modes", note: tr("toolsCommon:export.menuNote"), onClick: () => w && onceSaved(() => setExporting(true)) },
        ]}
        reset={{ tool: "weapons", match: ["addons/amxmodx/configs/gamemodes/weapons.ini"] }}
      />
    </div>
  );
}
