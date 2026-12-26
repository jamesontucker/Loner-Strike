// Creature Studio: the creature types the bot brain's Creature Framework plays (zombies,
// aliens, wildlife, turrets, bosses), edited with real controls instead of in creatures.ini;
// the wave mixes modes use; and "apply to game" / "spawn one" on the player's running map.

import { StudioPlayAction } from "../../../stores/studioPlay";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { useDirty, useDirtyStore, useNav, useSaveOnQuit } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { DraftBanner, discardDraft, draftText, useDraft } from "../common/drafts"; // 1.2
import { remixCreature } from "../community/communityApi"; // CP-kind
import { DOCS_URL } from "../../DocsLink";
import { BusyButton, Info, LoadError, Segmented, useAskText, useConfirm, useToast } from "../../../ui";
import { Empty, Loading } from "../common";
import { ActionBar } from "../common/ActionBar";
import { errorText, post, useBusy } from "../common/api";
import { matches, searchWords } from "../common/search";
import { useReportAddress } from "../common/address";
import { useLeaveFor, useToolCrumbs, useToolSteps } from "../common/shell";
import { applyLive, checkTypes, creatureStatus, LOOKS, liveStatus, lookModel, saveTypes, spawnOne, usedBy, withFlierKeys, type TypeUser, type Checked, type Creature, type Placed, type Problem, type Status, type TypeRow } from "./creaturesApi";
import { SendToServers } from "./SendToServers";
import { ExportSheet } from "../common/ExportSheet";
import { ItemRow, NewSheet, type StarterGroup } from "../common/StudioKit";
import { TypeForm } from "./TypeForm";
import { WavesTab } from "./WavesTab";
import { CATEGORY_WORDS, KIND_WORDS, TEMPLATE_WORDS, typeSummary } from "./words";
import { shownAs } from "../../../gameText";
import "./creatures.css";
import { gameLanguage, serverText, tr, Trans, type Vars } from "../../../i18n";
import { ShareButton } from "../../../share/ShareButton";
import { creatureCard } from "../../../share/creations";
const tx = (k: string, v?: Vars) => tr(k, v, "creatures");

const CreaturePreview = lazy(() => import("./CreaturePreview"));

type Tab = "types" | "waves";
/** the Waves tab's address */
const WAVES = "/waves";
const clone = <T,>(v: T): T => JSON.parse(JSON.stringify(v));
/** Number fields left empty or not a number (they'd be sent as null): "Type a number." under each. */
export function numberProblems(list: Creature[]): Problem[] {
  const out: Problem[] = [];
  for (const c of list)
    for (const [k, v] of Object.entries(c)) if (typeof v === "number" && !Number.isFinite(v)) out.push({ at: c.name, field: k, text: tx("typeNumber"), error: true });
  return out;
}
/** the fields a Creature has (what's saved), from a row that also has builtin/inFile/... */
// (with the flier keys filled in as the game's defaults when a list lacks them: a server's app from before
// fliers, or an older answer, would otherwise leave hover_range/flock undefined and the form would fail)
const plain = (r: TypeRow | Creature): Creature => {
  const { builtin: _b, inFile: _i, set: _s, skipped: _k, summary: _m, ...c } = r as TypeRow;
  return withFlierKeys(c);
};

export default function Creatures() {
  const toast = useToast();
  const ask = useConfirm();
  const askText = useAskText();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const status = useQuery({ queryKey: ["tools", "creatures"], queryFn: ({ signal }) => creatureStatus(signal) });
  const live = useQuery({ queryKey: ["tools", "creatures", "live"], queryFn: ({ signal }) => liveStatus(signal), refetchOnWindowFocus: true, staleTime: 5_000 });
  // (Playtest starts a mode or map that uses the open type: the same list as "Used by")
  const users = useQuery({ queryKey: ["tools", "creatures", "used-by"], queryFn: ({ signal }) => usedBy(signal), staleTime: 30_000 });
  const leaveFor = useLeaveFor();
  const [tab, setTab] = useState<Tab>(useToolArg() === WAVES ? "waves" : "types");
  const [types, setTypes] = useState<Creature[] | null>(null);
  const [saved, setSaved] = useState<Creature[] | null>(null);
  const [sel, setSel] = useState(0);
  const [q, setQ] = useState("");
  const [checked, setChecked] = useState<Checked | null>(null);
  const [calm, setCalm] = useState(true);
  /** a "Placed by mappers" entry shown instead of a type (its id) */
  const [placedId, setPlacedId] = useState<string | null>(null);
  const [sending, setSending] = useState(false);
  const [exporting, setExporting] = useState(false);
  /** the "Start from…" sheet (New type…) */
  const [making, setMaking] = useState(false);
  /** an installed (community) type shown instead, read only (its name) */
  const [instName, setInstName] = useState<string | null>(null);
  /** the preview as tier 1, 2, 3 or enraged */
  const [as, setAs] = useState<"1" | "2" | "3" | "rage">("1");

  /** the game or server the types on show were read from (its recovery copy is for that one) */
  const typesGame = useRef("");
  const reset = (st: Status) => {
    const list = st.types.filter((t) => !t.skipped).map(plain);
    setTypes(clone(list));
    setSaved(clone(list));
    typesGame.current = st.game;
  };
  useEffect(() => {
    if (status.data && !types) reset(status.data);
  }, [status.data]); // eslint-disable-line react-hooks/exhaustive-deps

  // (the selection inside the list, as Weapon Studio's (R-025): Undo changes or Recover can leave it
  // past the end, and an edit then went nowhere)
  const at = Math.max(0, Math.min(sel, (types?.length ?? 1) - 1));
  useEffect(() => {
    if (types && sel !== at) setSel(at);
  }, [types, sel, at]);
  const t = types?.[at] ?? null;
  const placed = status.data?.placed?.find((x) => x.id === placedId) ?? null;
  const inst = status.data?.installed?.find((x) => x.name === instName) ?? null;
  // a placed turret plays as its type (the user's edits included)
  const placedType = placed?.type ? (types?.find((x) => x.name === placed.type) ?? null) : null;
  const shown = inst ? { model: inst.model, anim: [] as string[], ranged: false } : placed ? { model: placedType?.model ?? placed.model, anim: placedType?.anim ?? [], ranged: placedType?.attack === "ranged" } : t ? { model: t.model, anim: t.anim, ranged: t.attack === "ranged" } : null;
  const look = useQuery({
    queryKey: ["tools", "creatures", "look", shown?.model, shown?.anim.join(","), shown?.ranged],
    queryFn: ({ signal }) => lookModel(shown!.model, shown!.anim, shown!.ranged, signal),
    enabled: !!shown?.model.trim(),
    staleTime: 30_000,
  });
  // the preview keeps the last look while the next type's is fetched (so its 3D view stays up,
  // dimmed, instead of closing and opening again on every quick switch)
  const lastLook = useRef(look.data);
  if (look.data) lastLook.current = look.data;
  const previewLook = look.data ?? (look.isFetching ? lastLook.current : undefined);
  // problems, a summary and the model/sound report, from the server (its rules are the game's)
  useEffect(() => {
    if (!types || numberProblems(types).length) return;
    let live = true;
    const id = setTimeout(async () => {
      const r = await checkTypes(types, t?.name);
      if (live && !r.error) setChecked(r);
    }, 300);
    return () => {
      live = false;
      clearTimeout(id);
    };
  }, [types, t?.name]);

  const dirty = !!types && !!saved && JSON.stringify(types) !== JSON.stringify(saved);
  useDirty("creatures", dirty);
  // 1.2: Save on the way out (QuitGuard), and a recovery copy while it's unsaved
  useSaveOnQuit(
    "creatures",
    async () => {
      if (!types) return true;
      const r = await saveTypes(types);
      if (r.error) {
        toast(serverText(r), true);
        return false;
      }
      if (r.status) {
        qc.setQueryData(["tools", "creatures"], r.status);
        reset(r.status);
      }
      return true;
    },
    () => void discardDraft("creatures"),
  );
  useDraft("creatures", dirty, () => (types ? { name: tx("draftName"), data: { game: typesGame.current, types } } : null));
  // (Waves is a step of its own for Back and the crumbs; waves not saved yet would be lost, so those ask)
  useReportAddress("creatures", tab === "waves" ? `creatures:${WAVES}` : null);
  useToolSteps("creatures", (to) => (to === "" || to === WAVES) && !useDirtyStore.getState().dirty["creatures-waves"] && (setTab(to ? "waves" : "types"), true));
  useToolCrumbs("creatures", tab === "waves" ? [{ label: tx("waves") }] : inst ? [{ label: inst.label ? serverText(inst, "label") : inst.name }] : placed ? [{ label: placed.title }] : t ? [{ label: t.display || t.name }] : null);

  const filtered = useMemo(() => {
    const w = searchWords(q);
    return (types ?? []).map((x, i) => ({ x, i })).filter(({ x }) => matches(w, x.name, x.display, x.category, CATEGORY_WORDS()[x.category] ?? ""));
  }, [types, q]);

  if (status.isPending) return <Loading text={tx("readingCreatureTypes")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldntReadCreatureTypes"))} onRetry={() => status.refetch()} />;
  const st = status.data;
  if (!types) return null;
  const builtinNames = st.templates.map((x) => x.name);
  const savedNames = (saved ?? []).map((x) => x.name);
  // your own saved types (not the built-ins you changed): what "Send to servers…" can send
  const ownNames = savedNames.filter((n) => !builtinNames.includes(n));
  const blanks = numberProblems(types);
  const problems = [...blanks, ...(checked?.problems ?? st.problems).filter((p) => !blanks.some((b) => b.at === p.at && b.field === p.field))];
  const errors = problems.filter((p) => p.error);
  const rowOf = (name: string) => st.types.find((x) => x.name === name);
  const isBuiltin = (name: string) => builtinNames.includes(name);
  const changedFromShipped = (c: Creature) => {
    const b = st.templates.find((x) => x.name === c.name);
    return !!b && JSON.stringify(plain(b)) !== JSON.stringify({ ...c, base: b.base });
  };

  const uniqueName = (base: string) => {
    const stem = base.replace(/_\d+$/, "").slice(0, 27);
    let n = 2;
    while (types.some((x) => x.name === `${stem}_${n}`)) n++;
    return `${stem}_${n}`;
  };
  /** a new type as a copy of `template` (blank: the plain zombie under a name of its own) */
  const addFrom = async (template: string, blank = false) => {
    const from = types.find((x) => x.name === template) ?? st.templates.find((x) => x.name === template);
    if (!from) return;
    const suggested = uniqueName(blank ? "my_creature" : `my_${template}`);
    const cleanName = (typed: string) =>
      (typed.trim() || suggested)
        .toLowerCase()
        .replace(/[^a-z0-9_]+/g, "_")
        .replace(/_+/g, "_")
        .replace(/^_+|_+$/g, "")
        .slice(0, 31);
    // (the dialog stays open, with what was typed, while the name can't be used)
    const typed = await askText(
      tx("nameNewTypeSmall", { from: from.display || from.name, suggested }),
      { label: tx("typeName"), placeholder: suggested, max: 31 },
      { ok: tx("make"), check: (v) => (!cleanName(v) ? tx("useLeastOneLetter") : types.some((x) => x.name === cleanName(v)) ? tx("theresAlreadyTypeCalled", { cleanName: cleanName(v) }) : null) },
    );
    if (typed === null) return;
    const clean = cleanName(typed);
    if (!clean || types.some((x) => x.name === clean)) return;
    if (typed.trim() && clean !== typed.trim()) toast(tx("namedSmallLettersDigits", { clean }));
    // copies are numbered, so the list doesn't hold look-alikes
    const shownBase = blank ? tx("blankName") : (from.display || from.name).replace(/ \(copy( \d+)?\)$/, "");
    let display = blank ? shownBase : tx("copy", { shownBase });
    for (let n = 2; types.some((x) => x.display === display); n++) display = blank ? `${shownBase} ${n}` : tx("copyAlt", { shownBase, n });
    const c: Creature = { ...clone(plain(from)), name: clean, display, base: isBuiltin(from.name) ? from.name : from.base };
    setTypes([...types, c]);
    setSel(types.length);
  };
  // "New type…": the game's types to start from, as cards (the same sheet as Weapon and Class Studio)
  const starters: StarterGroup[] = [{
    cards: st.templates
      .map((x) => {
        // ("Runner: fast, fragile, hunts": the name is the card's title already)
        const words = (TEMPLATE_WORDS()[x.name] ?? "").replace(/^[^:：]{1,24}[:：]\s*/, "");
        return { id: x.name, title: x.display || x.name, text: words.charAt(0).toLocaleUpperCase() + words.slice(1) };
      })
      .concat(st.templates.length ? [{ id: "\u0000blank", title: tx("blank"), text: tx("blankNote") }] : []),
  }];
  const pickStarter = (id: string) => {
    setMaking(false);
    if (id === "\u0000blank") void addFrom(st.templates.find((x) => x.name === "zombie")?.name ?? st.templates[0].name, true);
    else void addFrom(id);
  };
  // CP-kind: an installed type copied into your own (credited), then opened
  const remixInstalled = (name: string) =>
    run(tx("busy.remixing"), async () => {
      const r = await remixCreature(name);
      if (r.error) return toast(serverText(r), true);
      toast(r.message ? serverText(r, "message") : tx("remixed"));
      const fresh = await qc.fetchQuery({ queryKey: ["tools", "creatures"], queryFn: ({ signal }) => creatureStatus(signal) });
      reset(fresh);
      setInstName(null);
      const i = fresh.types.filter((x) => !x.skipped).findIndex((x) => x.name === r.name);
      if (i >= 0) setSel(i);
    });
  const remove = async () => {
    if (!t) return;
    if (isBuiltin(t.name)) {
      if (!(await ask(tx("putBackGameChanges", { type: t.display || t.name }), { ok: tx("putBack") }))) return;
      const b = st.templates.find((x) => x.name === t.name)!;
      setTypes(types.map((x) => (x.name === t.name ? clone(plain(b)) : x)));
      return;
    }
    if (!(await ask(tx("removeModesMapsSpawn", { type: t.display || t.name, name: t.name }), { ok: tx("remove"), danger: true }))) return;
    setTypes(types.filter((x) => x.name !== t.name));
    setSel(Math.max(0, at - 1));
  };
  const putTypes = async () => {
    const r = await saveTypes(types);
    if (r.error) {
      toast(serverText(r), true);
      return false;
    }
    toast(r.message ? serverText(r, "message") : tx("saved"));
    if (r.status) {
      qc.setQueryData(["tools", "creatures"], r.status);
      reset(r.status);
    }
    return true;
  };
  const save = () => run(tx("busy.saving"), async () => void (await putTypes()));
  /** saved first (as Weapon and Class Studio do), then `next`: Publish…, Send to servers…, Export */
  const onceSaved = (next: () => void) =>
    run(tx("busy.saving"), async () => {
      if (errors.length) return toast(serverText(errors[0], "text"), true);
      if (!dirty || (await putTypes())) next();
    });
  /** Playtest (the header's button, this studio's one way to play): with creatures in the
   *  running game, saves what's left, applies it and puts one in front of you; otherwise starts a
   *  mode (or map) that uses it, saved first (the game restarts if it's open, after asking). */
  const playName = t?.name ?? inst?.name ?? placedType?.name ?? "";
  const playUsers = users.data?.usedBy?.[playName] ?? users.data?.usedBy?.[playName.toLowerCase()] ?? [];
  const playIn = playUsers.find((u) => u.kind === "mode" || u.kind === "waves") ?? playUsers.find((u) => u.kind === "map");
  const testInPlay = () =>
    run(tx("applying"), async () => {
      if (dirty) {
        const r = await saveTypes(types ?? []);
        if (r.error) return toast(serverText(r), true);
        if (r.status) {
          qc.setQueryData(["tools", "creatures"], r.status);
          reset(r.status);
        }
      }
      const now = (await live.refetch()).data;
      if (now?.creatures) {
        const r = await applyLive();
        if (r.error) return toast(serverText(r), true);
        if (t) {
          const s2 = await spawnOne(t.name, calm);
          if (s2.error) return toast(serverText(s2), true);
          toast(s2.message ? serverText(s2, "message") : tx("spawned"));
        } else toast(r.message ? serverText(r, "message") : tx("applied"));
        void live.refetch();
        return;
      }
      if (!playIn) return;
      if (now?.running && !(await ask(tr("classes:play.restartNote"), { ok: tr("classes:play.restart") }))) return;
      const r = await post<{ ok?: boolean }>("/api/app/launch", { ...(playIn.kind === "map" ? { map: playIn.id } : { mode: playIn.id }), lang: gameLanguage(), ...(now?.running ? { restart: true } : {}) });
      if (r.error) return toast(serverText(r), true);
      toast(tx("playStarting", { name: playIn.name }));
    });
  const spawn = () =>
    run(tx("spawning"), async () => {
      if (!t) return;
      const r = await spawnOne(t.name, calm);
      if (r.error) toast(serverText(r), true);
      else toast(r.message ? serverText(r, "message") : tx("spawned"));
      void live.refetch();
    });

  const liveText = live.data
    ? !live.data.running
      ? tx("gameIsntRunningMap")
      : !live.data.creatures
        ? tx("runningGameNoCreatures")
        : tx("gameRunning", { part: live.data.alive ? tx("creaturesAbout", { count: live.data.alive }) : "" })
    : tx("checkingGame");
  const liveType = t && live.data?.types?.find((x) => x.name === t.name);
  const canSpawn = !!t && !!live.data?.creatures && !dirty && savedNames.includes(t.name);
  const spawnWhy = !live.data?.creatures ? liveText : dirty ? tx("saveApplyFirst") : !t || !savedNames.includes(t.name) ? tx("saveFirstAlt") : liveType && !liveType.precached ? tx("mapDidntLoadType") : "";

  const report = placed || inst ? look.data?.report : (checked?.models ?? look.data?.report);
  const pick = (i: number) => {
    setPlacedId(null);
    setInstName(null);
    setSel(i);
  };
  const first = report?.candidates[report.picked ?? 0];
  // the list is one Tab stop; Up/Down/Home/End move through it (like the Demos table)
  const current = filtered.some(({ i }) => i === sel) ? sel : (filtered[0]?.i ?? -1);
  const listKeys = (e: KeyboardEvent<HTMLUListElement>) => {
    const at = filtered.findIndex(({ i }) => i === current);
    const to = e.key === "ArrowDown" ? at + 1 : e.key === "ArrowUp" ? at - 1 : e.key === "Home" ? 0 : e.key === "End" ? filtered.length - 1 : null;
    if (to === null || !filtered.length) return;
    e.preventDefault();
    const next = filtered[Math.max(0, Math.min(filtered.length - 1, to))].i;
    pick(next);
    const ul = e.currentTarget;
    requestAnimationFrame(() => ul.querySelector<HTMLButtonElement>(`[data-i="${next}"]`)?.focus());
  };

  const playReason = !playName
    ? tr("nav:crossLink.testInPlayNoCreature")
    : errors.length
      ? serverText(errors[0], "text")
      : live.data?.creatures
        ? undefined
        : playIn
          ? undefined
          : users.isPending
            ? tx("looking")
            : tx("playNoUser", { name: playName });
  const playAction = { run: () => void testInPlay(), reason: playReason, busy: working === tx("applying"), busyLabel: tx("applying"), info: live.data?.creatures ? tx("playLive") : playIn ? tx("playIn", { name: playIn.name }) : undefined };

  return (
    <div className="cs tl-page">
      <StudioPlayAction tool="creatures" play={playAction} />
      <DraftBanner<{ game?: string; types?: Creature[] }>
        tool="creatures"
        hidden={dirty}
        onRecover={(d) => {
          // (another game's list saved here would take this one's place)
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          // (back with its changes unsaved: Save keeps them)
          if (Array.isArray(d.types) && d.types.length) setTypes(clone(d.types).map(withFlierKeys));
        }}
      />
      {/* what it edits, in one line beside the tabs (like Weapon and Class Studio); the rest is in How it works */}
      <div className="tl-head cs-head-row">
        <Segmented label={tx("part")} values="types waves" labels={[tx("partTypes"), tx("partWaves")].join("|")} current={tab} onPick={(v) => setTab(v as Tab)} />
        <p className="cs-target" role="note">
          <Trans t={tx} k={st.server ? "targetServer" : "targetHost"} vars={{ game: serverText(st, "game") }} components={{ b: <strong /> }} />{" "}
          <a href={`${DOCS_URL}#creatures-how`} target="_blank" rel="noreferrer">
            {tx("works")}
          </a>
        </p>
      </div>

      {tab === "waves" && <WavesTab game={st.game} />}

      {tab === "types" && (
        <div className="cs-grid">
          <aside className="panel cs-list" aria-label={tx("creatureTypes")}>
            <button type="button" className="btn cs-new" aria-haspopup="dialog" onClick={() => setMaking(true)}>
              {tx("newType")}
            </button>
            <input className="search" type="search" placeholder={tx("searchTypes")} aria-label={tx("searchCreatureTypes")} value={q} onChange={(e) => setQ(e.target.value)} />
            <ul role="listbox" aria-label={tx("creatureTypes")} onKeyDown={listKeys}>
              {filtered.map(({ x, i }) => {
                const err = problems.some((p) => p.error && p.at === x.name);
                const row = rowOf(x.name);
                return (
                  <li key={x.name + i}>
                    <button type="button" role="option" data-i={i} tabIndex={i === current ? 0 : -1} aria-selected={!placed && i === sel} className={`cs-item${!placed && i === sel ? " on" : ""}`} onClick={() => pick(i)}>
                      <span className="cs-item-name">
                        <strong>{x.display || x.name}</strong>
                        <span className="muted">
                          {x.name} · {CATEGORY_WORDS()[x.category] ?? x.category}
                          {x.movement === "fly" ? ` · ${tx("fly.flies")}` : ""}
                        </span>
                      </span>
                      {err ? <span className="cs-dot err" title={tx("somethingFix")} /> : isBuiltin(x.name) ? <span className="cs-tag">{row?.inFile || changedFromShipped(x) ? tx("tagChanged") : tx("built")}</span> : <span className="cs-tag own">{tx("tagYours")}</span>}
                    </button>
                  </li>
                );
              })}
              {filtered.length === 0 && <li className="muted cs-none">{tx("noTypeMatches")}</li>}
            </ul>
            {sending && <SendToServers own={ownNames} start={t?.name} onClose={() => setSending(false)} />}
            {making && <NewSheet title={tr("weapons:newFrom")} groups={starters} onPick={pickStarter} onClose={() => setMaking(false)} />}
            {exporting && t && <ExportSheet kind="creature" name={t.name} onClose={() => setExporting(false)} />}
            <p className="cs-note">
              {tx("typesOfMax", { count: types.length, max: st.limits.maxTypes })} <Info text={tx("gameAlwaysBuiltTypes", { builtinNamesCount: builtinNames.length, maxTypes: st.limits.maxTypes })} />
            </p>
            {/* (someone after a character to talk to is in the wrong studio: where to go instead) */}
            <p className="cs-npc-hint cs-note">
              <Trans
                t={tx}
                k="npcHint"
                components={{
                  editor: <button type="button" className="link inline" onClick={() => void leaveFor("editor")} />,
                  studio: <button type="button" className="link inline" onClick={() => void leaveFor("studio")} />,
                }}
              />
            </p>
            {(st.installed?.length ?? 0) > 0 && (
              <div className="cs-placed cs-installed" role="group" aria-label={tx("community")}>
                <h4>
                  {tx("community")} <Info text={tx("typesCameMapsModes")} />
                </h4>
                <ul role="listbox" aria-label={tx("community")}>
                  {st.installed!.map((x) => (
                    <li key={x.name}>
                      <button type="button" role="option" aria-selected={instName === x.name} className={`cs-item${instName === x.name ? " on" : ""}`} onClick={() => (setPlacedId(null), setInstName(x.name))}>
                        <span className="cs-item-name">
                          <strong>{x.label ? serverText(x, "label") : x.name}</strong>
                          {x.display && <span className="muted">{x.display}</span>}
                        </span>
                        <span className="cs-tag">{tx("communityAlt")}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            )}
            {(st.placed?.length ?? 0) > 0 && (
              <div className="cs-placed" role="group" aria-label={tx("placedMappers")}>
                <h4>
                  {tx("placedMappers")} <Info text={tx("hazardsDefensesMapPuts")} />
                </h4>
                <ul role="listbox" aria-label={tx("placedMappers")}>
                  {st.placed!.map((x) => (
                    <li key={x.id}>
                      <button type="button" role="option" aria-selected={placedId === x.id} className={`cs-item${placedId === x.id ? " on" : ""}`} onClick={() => (setInstName(null), setPlacedId(x.id))}>
                        <span className="cs-item-name">
                          <strong>{x.title}</strong>
                          <span className="muted">{x.type ? `${x.entity} · ${x.type}` : x.entity}</span>
                        </span>
                        <span className="cs-tag">{tx("tagMap")}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </aside>

          <section className="panel cs-main" aria-label={inst ? tx("community") : placed ? tx("placedMappers") : tx("editType")}>
            {inst ? (
              <InstalledView t={inst} onRemix={remixInstalled} />
            ) : placed ? (
              <PlacedView p={placed} tpl={st.templates.find((x) => x.name === placed.type)} onEditType={placedType ? () => pick(types.indexOf(placedType)) : undefined} />
            ) : t ? (
              <>
                <h3>{t.display || t.name}</h3>
                <ItemRow
                  name={t.display || t.name}
                  busy={!!working}
                  onDuplicate={() => void addFrom(t.name)}
                  onRemove={() => void remove()}
                  removeAs={isBuiltin(t.name) ? { label: tx("putBack"), danger: false, disabled: !changedFromShipped(t) && !rowOf(t.name)?.inFile, title: !changedFromShipped(t) && !rowOf(t.name)?.inFile ? tx("cameAppNothingPut") : tx("putBack") } : undefined}
                >
                  <ShareButton label={tr("toolsCommon:studio.pictureCard")} card={() => creatureCard(t, document.querySelector(".cs-side"))} />
                </ItemRow>
                <p className="cs-summary">{typeSummary(t)}</p>
                <UsedBy name={t.name} />
                <TypeForm
                  key={t.name + at}
                  t={t}
                  isNew={!savedNames.includes(t.name)}
                  builtin={isBuiltin(t.name)}
                  limits={st.limits}
                  problems={problems.filter((p) => p.at === t.name)}
                  checked={checked}
                  look={look.data}
                  onChange={(c) => setTypes(types.map((x, j) => (j === at ? c : x)))}
                />
              </>
            ) : (
              <Empty plain title={tx("noCreatureTypes")} text={tx("makeOneTemplate")} />
            )}
          </section>

          <aside className="panel cs-side" aria-label={tx("preview")}>
            {(placed || inst || t) && previewLook?.model ? (
              <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3dView")}</p>}>
                {inst ? (
                  <CreaturePreview key={`inst:${inst.name}`} look={previewLook} waiting={!look.data} skin={0} glow={[0, 0, 0]} fallbackGlow={[0, 0, 0]} scale={1} />
                ) : placed ? (
                  <CreaturePreview key={placed.id} look={previewLook} waiting={!look.data} skin={placedType?.skin ?? 0} glow={placedType?.glow ?? [0, 0, 0]} fallbackGlow={placedType?.fallback_glow ?? [0, 0, 0]} scale={placedType?.scale ?? 1} />
                ) : (
                  <>
                    <CreaturePreview
                      look={previewLook}
                      waiting={!look.data}
                      skin={as === "2" && t!.tier2_skin >= 0 ? t!.tier2_skin : as === "3" && t!.tier3_skin >= 0 ? t!.tier3_skin : t!.skin}
                      glow={t!.glow}
                      fallbackGlow={t!.fallback_glow}
                      scale={t!.scale * (as === "3" ? LOOKS.tier3.scale : 1)}
                      shellOver={as === "2" ? LOOKS.tier2 : as === "3" ? LOOKS.tier3 : as === "rage" ? LOOKS.enraged : null}
                      animScale={as === "rage" ? t!.enrage_anim : 1}
                      flies={t!.movement === "fly"}
                    />
                    <Segmented label={tx("show")} values="1 2 3 rage" labels={[tx("tier", { tier: 1 }), tx("tier", { tier: 2 }), tx("tier", { tier: 3 }), t!.enrage_below > 0 ? tx("enraged") : tx("enragedOff")]} current={as} onPick={(v) => setAs(v as typeof as)} />
                  </>
                )}
              </Suspense>
            ) : look.isFetching ? (
              <p className="muted"><span className="spinner" aria-hidden="true" /> {tx("lookingModel")}</p>
            ) : (
              <p className="muted cs-nomodel">{look.data?.modelError ?? tx("noneModelsGameTheres")}</p>
            )}
            {first && (
              <p className="cs-note">
                <span className={`cs-kind ${first.kind}`}>{KIND_WORDS()[first.kind]}</span> {first.path.replace(/^models\//, "")}
              </p>
            )}
            {!placed && !inst && <div className="cs-try">
              <h4>{tx("tryGame")}</h4>
              <p className="cs-note">{liveText}</p>
              <BusyButton className="btn" busy={working === tx("spawning")} disabled={!!working || !canSpawn} label={tx("spawnOneFrontMe")} busyLabel={tx("spawning")} onClick={spawn} />
              <label className="tl-check" title={tx("standsStillLookStill")}>
                <input type="checkbox" checked={calm} onChange={(e) => setCalm(e.target.checked)} /> {tx("standingStill")}
              </label>
              {spawnWhy && spawnWhy !== liveText && <p className="cs-note">{spawnWhy}</p>}
            </div>}
          </aside>
        </div>
      )}

      {tab === "types" && (
        <ActionBar
        saveKey
          dirty={dirty}
          errors={errors.length}
          working={working}
          where={errors.length > 0 && errors[0] ? `${errors[0].at ? errors[0].at + ": " : ""}${serverText(errors[0], "text")}` : tx("fileFor", { game: serverText(st, "game") })}
          save={{ onClick: save }}
          undo={() => reset(st)}
          publish={{
            disabled: !t || isBuiltin(t.name) || !!st.server || !!placed || !!inst,
            title: st.server ? tr("toolsCommon:studio.noServerFile") : inst ? tr("toolsCommon:studio.fromCommunity") : placed ? tr("toolsCommon:studio.placedOnMap") : t && isBuiltin(t.name) ? tr("toolsCommon:studio.builtIn") : !t ? tr("toolsCommon:studio.pickFirst") : tx("shareCommunityPackedUnder"),
            onClick: () => t && onceSaved(() => setTimeout(() => useNav.getState().go("tools", `community:publish:creature:${t.name}`))),
          }}
          send={{ disabled: !!st.server || !ownNames.length, title: st.server ? tr("toolsCommon:studio.noServerFile") : !ownNames.length ? tx("makeTypeOwnFirst") : tx("putTypesServersModels"), onClick: () => onceSaved(() => setSending(true)) }}
          more={[
            { label: tr("toolsCommon:export.menu"), hidden: !t || st.server || !!placed || !!inst, disabled: !t, note: tr("toolsCommon:export.menuNote"), onClick: () => onceSaved(() => setExporting(true)) },
          ]}
          reset={{ tool: "creatures", match: ["addons/amxmodx/configs/gamemodes/creatures.ini"] }}
        >
          {errors.length > 1 && (
            <ul className="cs-problems">
              {errors.slice(1, 4).map((p, i) => (
                <li key={i} className="cs-error">
                  {p.at && <strong>{p.at}: </strong>}
                  {serverText(p, "text")}
                </li>
              ))}
            </ul>
          )}
        </ActionBar>
      )}
    </div>
  );
}

/** A placed creature: what it does, where to add it, and its map settings (from the FGD). */
function PlacedView({ p, tpl, onEditType }: { p: Placed; tpl?: Creature; onEditType?: () => void }) {
  return (
    <>
      <h3>{p.title}</h3>
      <p className="cs-summary">{tpl ? typeSummary(tpl) : shownAs("creatures:placed.barnacleAbout", p.about)}</p>
      <p className="banner cs-placed-how">
        <strong>{tx("addedMapEditorNot")}</strong> {p.entity === "ls_creature" && p.type ? tx("placed.creatureHow", { display: p.title, name: p.type }) : shownAs("creatures:placed.barnacleHow", p.how)}
      </p>
      {onEditType && (
        <p className="cs-note">
          <Trans t={tx} k="playsAsType" vars={{ type: p.type }} components={{ b: <strong /> }} />{" "}
          <button type="button" className="btn small" onClick={onEditType}>
            {tx("editType")}
          </button>
        </p>
      )}
      <h4 className="cs-placed-keys-title"><Trans t={tx} k="settingsOnTheEntity" vars={{ entity: p.entity }} /></h4>
      <div className="cs-fields">
        {p.keys.map((k) => {
          const def = k.choices?.find((c) => c.value === (k.default ?? ""))?.label ?? (k.default || tx("typesOwn"));
          return (
            <div key={k.name} className="cs-field">
              <span className="cs-label">
                <span className="cs-label-name">{k.label || k.name}</span>
                <span className="cs-label-note mono">{k.name}</span>
              </span>
              <span className="cs-ctl">
                <span>
                  {tx("default")} <strong>{def}</strong>
                  {k.choices && k.choices.length > 0 && <span className="muted"> ({k.choices.map((c) => c.label).join(", ")})</span>}
                </span>
                {k.help && <span className="cs-label-note">{k.help}</span>}
              </span>
            </div>
          );
        })}
      </div>
    </>
  );
}

const USER_KIND: Record<TypeUser["kind"], string> = { map: "userMap", mode: "mode", waves: "waves", weapon: "userWeapon" };

/** Which of your maps, modes and waves use this type (also through another type's base). */
function UsedBy({ name }: { name: string }) {
  const q = useQuery({ queryKey: ["tools", "creatures", "used-by"], queryFn: ({ signal }) => usedBy(signal), staleTime: 30_000 });
  const list = q.data?.usedBy?.[name] ?? [];
  return (
    <p className="cs-note cs-usedby" aria-label={tx("used")}>
      <strong>{tx("usedAlt")}</strong>{" "}
      {q.isPending ? (
        <span className="muted">
          <span className="spinner" aria-hidden="true" /> {tx("looking")}
        </span>
      ) : q.isError ? (
        <span className="muted">{tx("couldntLook")}</span>
      ) : list.length === 0 ? (
        <span className="muted">{tx("noneMapsModesWaves")}</span>
      ) : (
        list.map((u, i) => (
          <span key={`${u.kind}:${u.id}`} className="cs-usedby-item">
            {i > 0 && " · "}
            <span className="muted">{tx(USER_KIND[u.kind])}</span> {u.name}
          </span>
        ))
      )}
    </p>
  );
}

/** A type a community item installed: what it is and where from. Read only; "Remix…" (a copy
 *  under your name) goes here once the creature remix lands (CP fork, `onRemix`). */
export function InstalledView({ t, onRemix }: { t: { name: string; label?: string; display: string; base: string; summary: string; from: string[]; type?: Creature }; onRemix?: (name: string) => void }) {
  return (
    <>
      <h3>{t.label ? serverText(t, "label") : t.name}</h3>
      <p className="cs-summary">{t.type ? typeSummary(t.type) : t.summary}</p>
      <p className="banner cs-placed-how">
        <Trans t={tx} k="fromCommunityReadOnly" vars={{ count: t.from.length, base: t.base ? tx("starts", { base: t.base }) : "" }} components={{ strong: <strong /> }} />
      </p>
      <UsedBy name={t.name} />
      {onRemix && (
        <button type="button" className="btn" onClick={() => onRemix(t.name)}>
          {tx("remix")}
        </button>
      )}
    </>
  );
}
