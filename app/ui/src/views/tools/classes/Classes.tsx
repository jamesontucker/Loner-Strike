// Class Studio (Beta): player classes for gm_classes (docs/CLASSES.md), made with real controls
// instead of in classes.ini. Built like Weapon Studio: the list on the far left, the class on show
// (its player model per team with the model check, the stat comparison, the ability timeline)
// and its traits beside it; the Modes tab says which classes each mode offers and how players get
// one. "Try it" makes the host that class on the running map.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useMemo, useState, type KeyboardEvent } from "react";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { DOCS_URL } from "../../DocsLink";
import { BusyButton, Info, LoadError, Segmented, useAskText, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { ActionBar } from "../common/ActionBar";
import { GameSteps, NewSheet, Starters } from "../common/StudioKit";
import { keepInGraph } from "../common/modeGraph";
import { modeName } from "../../../gameText";
import { errorText, useBusy } from "../common/api";
import { DraftBanner, discardDraft, draftText, mayLeave, useDraft } from "../common/drafts";
import { matches, searchWords } from "../common/search";
import { useToolCrumbs } from "../common/shell";
import { checkClasses, classStatus, liveStatus, modelCheck, modelPath, modesStatus, plain, remixClass, saveClasses, saveModeClasses, STOCK_CT, STOCK_T, tryInGame, vizClass, type Checked, type Class, type Problem, type Status, type Viz } from "./classesApi";
import { ClassForm } from "./ClassForm";
import { AbilityTimeline, StatCompare } from "./ClassCharts";
import { ModesTab } from "./ModesTab";
import { SendClasses } from "./SendClasses";
import "../creatures/creatures.css";
import "../weapons/weapons.css";
import "./classes.css";
import { hasText, serverText, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const ClassPreview = lazy(() => import("./ClassPreview"));

type Tab = "classes" | "modes";
type View = "model" | "stats" | "abilities";
type Team = "any" | "t" | "ct";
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

/** The model the game puts on a player of this class for a team (its own, else the team's stock). */
function shownModel(c: Class, team: Team): { name: string; stock: boolean } {
  const own = team === "t" ? c.model_t || c.model : team === "ct" ? c.model_ct || c.model : c.model;
  if (own) return { name: own, stock: false };
  return { name: team === "ct" ? STOCK_CT : STOCK_T, stock: true };
}

/** The player-model check for one model: hit groups (errors) and animations (notes). */
function ModelChecks({ name }: { name: string }) {
  const q = useQuery({ queryKey: ["tools", "classes", "model-check", name], queryFn: () => modelCheck(name), staleTime: 30_000, retry: false });
  if (q.isPending || q.isFetching)
    return (
      <p className="muted cl-check" role="status">
        <span className="spinner" aria-hidden="true" /> {tx("checkingModel")}
      </p>
    );
  if (q.isError) return <p className="cs-error">{errorText(q.error, tx("couldntCheckModel"))}</p>;
  const r = q.data as typeof q.data & { error?: string };
  if (r.error) return <p className="cs-error">{serverText(r)}</p>;
  const errors = r.problems.filter((p) => p.error);
  const notes = r.problems.filter((p) => !p.error);
  return (
    <div className="cl-check" data-testid="cl-model-check">
      {r.found && !r.problems.length && <p className="cs-note cl-ok">{tx("modelOk", { path: r.path ?? "", count: r.sequences ?? 0 })}</p>}
      {r.found && (r.missingGroups?.length ?? 0) === 0 && r.problems.length > 0 && <p className="cs-note">{tx("modelHitboxesOk")}</p>}
      {(errors.length > 0 || notes.length > 0) && (
        <ul className="cs-problems">
          {errors.map((p, i) => (
            <li key={"e" + i} className="cs-error">
              {p.text}
            </li>
          ))}
          {notes.map((p, i) => (
            <li key={"n" + i} className="cs-warning">
              {p.text}
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}

export default function Classes() {
  const toast = useToast();
  const ask = useConfirm();
  const askText = useAskText();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const status = useQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal) });
  const live = useQuery({ queryKey: ["tools", "classes", "live"], queryFn: ({ signal }) => liveStatus(signal), refetchOnWindowFocus: true, staleTime: 5_000, retry: false });
  const [tab, setTab] = useState<Tab>("classes");
  const [view, setView] = useState<View>("model");
  const [team, setTeam] = useState<Team>("any");
  const [list, setList] = useState<Class[] | null>(null);
  const [saved, setSaved] = useState<Class[] | null>(null);
  const [sel, setSel] = useState(0);
  const [inst, setInst] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [checked, setChecked] = useState<Checked | null>(null);
  const [checkError, setCheckError] = useState<string | null>(null);
  const [viz, setViz] = useState<Viz | null>(null);
  const [vizError, setVizError] = useState<string | null>(null);
  const [sending, setSending] = useState(false);
  const [making, setMaking] = useState(false);
  // which modes offer it: without one, players never see it
  const modes = useQuery({ queryKey: ["tools", "classes", "modes"], queryFn: ({ signal }) => modesStatus(signal) });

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

  // problems and summaries from the server (its rules are the game's)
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

  // the visualizer's numbers for the class on show, as it is now
  const shownKey = shown ? JSON.stringify(plain(shown)) : "";
  useEffect(() => {
    if (!shown || (view !== "stats" && view !== "abilities") || numberProblems([shown]).length) return;
    let on = true;
    const id = setTimeout(async () => {
      const r = await vizClass(plain(shown));
      if (!on) return;
      if (r.error) {
        setVizError(serverText(r));
        setViz(null);
      } else {
        setVizError(null);
        setViz(r);
      }
    }, 250);
    return () => {
      on = false;
      clearTimeout(id);
    };
  }, [shownKey, view]); // eslint-disable-line react-hooks/exhaustive-deps

  const dirty = !!list && !!saved && JSON.stringify(list) !== JSON.stringify(saved);
  useDirty("classes", dirty);
  // Save on the way out (QuitGuard), and a recovery copy while it's unsaved (common/drafts.tsx)
  const draftGame = status.data?.game ?? "";
  useSaveOnQuit(
    "classes",
    async () => {
      if (!list) return true;
      if (numberProblems(list).length) {
        toast(tx("typeNumber"), true);
        return false;
      }
      const r = await saveClasses(list);
      if (r.error) {
        toast(serverText(r), true);
        return false;
      }
      if (r.status) {
        qc.setQueryData(["tools", "classes"], r.status);
        reset(r.status);
      } else setSaved(clone(list));
      return true;
    },
    () => void discardDraft("classes"),
  );
  useDraft("classes", dirty, () => (list && !numberProblems(list).length ? { name: draftText("yourClasses"), data: { game: draftGame, list } } : null));
  useToolCrumbs("classes", tab === "modes" ? [{ label: tx("tab.modes") }] : installed ? [{ label: installed.display || installed.name }] : c ? [{ label: c.display || c.name }] : null);

  const filtered = useMemo(() => {
    const words = searchWords(q);
    return (list ?? []).map((x, i) => ({ x, i })).filter(({ x }) => matches(words, x.name, x.display, x.desc));
  }, [list, q]);

  if (status.isPending) return <Loading text={tx("reading")} />;
  if (status.isError) return <LoadError text={errorText(status.error, tx("couldntRead"))} onRetry={() => status.refetch()} />;
  const st = status.data;
  if (!list) return null;
  const savedNames = (saved ?? []).map((x) => x.name);
  const blanks = numberProblems(list);
  const problems = [...blanks, ...(checked?.problems ?? st.problems).filter((p) => !blanks.some((b) => b.at === p.at && b.field === p.field))];
  const errors = problems.filter((p) => p.error);
  const summaryOf = (name: string) => checked?.classes.find((x) => x.name === name)?.summary ?? st.classes.find((x) => x.name === name)?.summary ?? "";
  const taken = (n: string) => list.some((x) => x.name === n) || st.installed.some((x) => x.name === n);
  const weaponNames = st.weapons.map((w) => w.name);

  const cleanName = (typed: string, fallback: string) =>
    (typed.trim() || fallback)
      .toLowerCase()
      .replace(/[^a-z0-9_]+/g, "_")
      .replace(/_+/g, "_")
      .replace(/^_+|_+$/g, "")
      .slice(0, st.limits.maxName);
  const addFrom = async (from: Class | null) => {
    let n = 2;
    const stem = (from ? `my_${from.name}` : "my_class").replace(/_\d+$/, "").slice(0, st.limits.maxName - 3);
    let suggested = stem;
    while (taken(suggested)) suggested = `${stem}_${n++}`;
    const typed = await askText(
      from ? tx("nameNew", { from: from.display || from.name }) : tx("nameBlank"),
      { label: tx("className"), placeholder: from ? tx("mySuggested", { name: from.display || from.name }) : tx("myClass"), max: st.limits.maxDisplay },
      { ok: tx("make"), check: (v) => (/[";%[\]=|]/.test(v) ? tx("nameChars") : null) },
    );
    if (typed === null) return;
    const display = typed.trim() || (from ? tx("mySuggested", { name: from.display || from.name }) : tx("myClass"));
    // (the name files and commands use: its letters and digits, with a number if it's taken)
    const want = typed.trim() ? cleanName(typed, "") || suggested : suggested;
    let name = want;
    for (let k = 2; taken(name); k++) name = `${want.slice(0, st.limits.maxName - 3)}_${k}`;
    const nc: Class = { ...(from ? clone(plain(from)) : blank(name)), name, display: display.slice(0, st.limits.maxDisplay) };
    setMaking(false);
    setList([...list, nc]);
    setInst(null);
    setQ("");
    setSel(list.length);
  };
  const remove = async () => {
    if (!c) return;
    if (!(await ask(tx("removeAsk", { name: c.display || c.name }), { ok: tx("remove"), danger: true }))) return;
    setList(list.filter((x) => x.name !== c.name));
    setSel(Math.max(0, sel - 1));
  };
  const save = () =>
    act(tx("busy.saving"), async () => {
      const r = await saveClasses(list);
      if (r.error) return toast(serverText(r), true);
      toast(r.message ? serverText(r, "message") : tx("saved"));
      if (r.status) {
        qc.setQueryData(["tools", "classes"], r.status);
        reset(r.status);
      } else {
        const fresh = await qc.fetchQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal) });
        reset(fresh);
      }
      void qc.invalidateQueries({ queryKey: ["tools", "classes", "modes"] });
    });
  const remixIt = (name: string) =>
    act(tx("busy.remixing"), async () => {
      const r = await remixClass(name);
      if (r.error) return toast(serverText(r), true);
      toast(r.message ? serverText(r, "message") : tx("remixed"));
      const fresh = await qc.fetchQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal) });
      reset(fresh);
      setInst(null);
      const i = fresh.classes.findIndex((x) => x.name === r.name);
      if (i >= 0) setSel(i);
    });
  const tryIt = () =>
    act(tx("busy.trying"), async () => {
      if (!c) return;
      const r = await tryInGame(c.name);
      if (r.error) toast(serverText(r), true);
      else toast(r.message ? serverText(r, "message") : tx("tried", { name: c.display || c.name }));
    });

  const liveText = live.isError ? errorText(live.error, tx("checkingGame")) : live.data ? (!live.data.running ? (live.data.message ? serverText(live.data, "message") : tx("gameNotRunning")) : !live.data.plugin ? tx("gameNoPlugin") : tx("gameRunning")) : tx("checkingGame");
  const loaded = !!c && !!live.data?.classes?.includes(c.name);
  const canTry = !!c && !!live.data?.plugin && !dirty && savedNames.includes(c.name) && loaded;
  const tryWhy = !c ? "" : !live.data?.plugin ? liveText : dirty || !savedNames.includes(c.name) ? tx("saveFirst") : !loaded ? tx("changeMapFirst") : "";

  const listKeys = (e: KeyboardEvent<HTMLUListElement>) => {
    const at = filtered.findIndex(({ i }) => i === sel);
    const to = e.key === "ArrowDown" ? at + 1 : e.key === "ArrowUp" ? at - 1 : e.key === "Home" ? 0 : e.key === "End" ? filtered.length - 1 : null;
    if (to === null || !filtered.length) return;
    e.preventDefault();
    const next = filtered[Math.max(0, Math.min(filtered.length - 1, to))].i;
    setInst(null);
    setSel(next);
    const ul = e.currentTarget;
    requestAnimationFrame(() => ul.querySelector<HTMLButtonElement>(`[data-i="${next}"]`)?.focus());
  };
  const starters = [{ cards: [...st.templates.map((x) => ({ id: x.name, title: x.display || x.name, text: hasText(`starter.${x.name}`, "classes") ? tx(`starter.${x.name}`) : x.desc })), { id: "_blank", title: tx("blankClass"), text: tx("blankNote") }] }];
  const pickStarter = (id: string) => void addFrom(id === "_blank" ? null : (st.templates.find((x) => x.name === id) ?? null));
  const ownLook = !!shown && !!(shown.model_t || shown.model_ct);
  const model = shown ? shownModel(shown, ownLook ? team : shown.team === "ct" || shown.team === "t" ? shown.team : "any") : null;
  // the modes that offer it (its own "only in these modes" counts), and the others
  const modeList = (modes.data?.modes ?? []).map((m) => ({ ...m, name: modeName({ id: m.id, name: m.name }) }));
  const only = (c?.modes ?? "").split(/[\s,]+/).filter(Boolean);
  const inMode = (m: (typeof modeList)[number]) => !!c && m.classes.some((x) => x.class === c.name) && (!only.length || only.includes(m.id));
  const onIn = modeList.filter(inMode);
  const isSaved = !!c && savedNames.includes(c.name) && !dirty;
  const turnOn = (id: string) =>
    act(tx("busy.turningOn"), async () => {
      const m = modes.data?.modes.find((x) => x.id === id);
      if (!m || !c) return;
      const next = { pick: m.pick, when: m.when, change: m.change, classes: [...m.classes.filter((x) => x.class !== c.name), { class: c.name, team: c.team || "any" }] };
      const r = await saveModeClasses({ mode: id, ...next });
      if (r.error) return toast(serverText(r), true);
      const kept = await keepInGraph(id, { classes: next });
      if (kept) toast(kept, true);
      else toast(tx("steps.turnedOn", { name: c.display || c.name, mode: modeName({ id: m.id, name: m.name }) }));
      if (r.status) qc.setQueryData(["tools", "classes", "modes"], r.status);
      else await modes.refetch();
    });

  return (
    <div className="cs ws cl tl-page">
      <DraftBanner<{ game?: string; list?: Class[] }>
        tool="classes"
        hidden={dirty}
        onRecover={(d) => {
          // (another game's list saved here would take this one's place)
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          // (back with its changes unsaved: Save keeps them)
          if (Array.isArray(d.list)) setList(clone(d.list));
        }}
      />
      <div className="tl-head cs-head-row">
        <Segmented label={tx("part")} values="classes modes" labels={[tx("tab.classes"), tx("tab.modes")].join("|")} current={tab} onPick={(v) => void mayLeave("class-modes", ask).then((ok) => ok && setTab(v as Tab))} />
        <p className="cs-target" role="note">
          {tx("whatIsIt")} {tx("betaShort")} {st.server && <Trans t={tx} k="editingServer" vars={{ game: st.game }} components={{ b: <strong /> }} />}{" "}
          <a href={`${DOCS_URL}#classes-how`} target="_blank" rel="noreferrer">
            {tx("howItWorks")}
          </a>{" "}
          <Info text={tx("limitsInfo")} />
        </p>
      </div>

      {tab === "modes" && <ModesTab game={st.game} />}

      {tab === "classes" && (
        <div className="ws-grid">
          <aside className="panel cs-list" aria-label={tx("classes")}>
            <button type="button" className="btn primary cs-new" onClick={() => setMaking(true)}>
              {tx("newClass")}
            </button>
            <input className="search" type="search" placeholder={tx("search")} aria-label={tx("searchClasses")} value={q} onChange={(e) => setQ(e.target.value)} />
            <ul role="listbox" aria-label={tx("classes")} onKeyDown={listKeys}>
              {filtered.map(({ x, i }) => {
                const err = problems.some((p) => p.error && p.at === x.name);
                const abilities = x.abilities.filter((a) => a.behaviors.trim()).length;
                return (
                  <li key={x.name + i}>
                    <button type="button" role="option" data-i={i} tabIndex={i === sel ? 0 : -1} aria-selected={!inst && i === sel} className={`cs-item${!inst && i === sel ? " on" : ""}`} onClick={() => (setInst(null), setSel(i))}>
                      <span className="cs-item-name">
                        <strong>{x.display || x.name}</strong>
                        <span className="muted">
                          {x.name} · {tx("abilitiesCount", { count: abilities })}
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
            <div className="cs-list-actions">
              <button type="button" className="btn small" disabled={!c} onClick={() => c && void addFrom(c)}>
                {tx("duplicate")}
              </button>
              <button type="button" className="btn small danger" disabled={!c} onClick={remove}>
                {tx("remove")}
              </button>
              {c && !st.server && (
                <button type="button" className="btn small" disabled={dirty || !savedNames.includes(c.name)} title={dirty || !savedNames.includes(c.name) ? tx("saveFirst") : tx("shareNote")} onClick={() => useNav.getState().go("tools", `community:publish:class:${c.name}`)}>
                  {tx("share")}
                </button>
              )}
              {!st.server && (
                <button type="button" className="btn small" disabled={dirty || !savedNames.length} title={dirty ? tx("saveFirst") : !savedNames.length ? tx("makeOneFirst") : tx("sendNote")} onClick={() => setSending(true)}>
                  {tx("sendServers")}
                </button>
              )}
            </div>
            {making && <NewSheet title={tx("newFrom")} groups={starters} onPick={pickStarter} onClose={() => setMaking(false)} />}
            {sending && <SendClasses own={savedNames} start={c?.name} onClose={() => setSending(false)} />}
            <p className="cs-note">
              {tx("countOfMax", { count: list.length + st.installed.length, max: st.limits.maxClasses })} <Info text={tx("countInfo")} />
            </p>
            {checkError && <p className="cs-error">{checkError}</p>}
            {st.installed.length > 0 && (
              <div className="cs-placed cs-installed" role="group" aria-label={tx("community")}>
                <h4>
                  {tx("community")} <Info text={tx("communityInfo")} />
                </h4>
                <ul role="listbox" aria-label={tx("community")}>
                  {st.installed.map((x) => (
                    <li key={x.name}>
                      <button type="button" role="option" aria-selected={inst === x.name} className={`cs-item${inst === x.name ? " on" : ""}`} onClick={() => setInst(x.name)}>
                        <span className="cs-item-name">
                          <strong>{x.display || x.name}</strong>
                          <span className="muted">{x.name}</span>
                        </span>
                        <span className="cs-tag">{tx("tagCommunity")}</span>
                      </button>
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </aside>

          {shown && model ? (
            <>
              <section className="panel ws-show" aria-label={tx("preview")}>
                <h3>{shown.display || shown.name}</h3>
                <p className="cs-summary">{installed ? installed.summary : summaryOf(shown.name)}</p>
                {c && (
                  <GameSteps
                    steps={[
                      {
                        title: tx("steps.save"),
                        done: isSaved,
                        children: isSaved ? null : (
                          <button type="button" className="btn small" disabled={!!working || errors.length > 0} title={errors[0]?.text} onClick={save}>
                            {tx("steps.saveNow")}
                          </button>
                        ),
                      },
                      {
                        title: tx("steps.mode"),
                        done: onIn.length > 0,
                        children: (
                          <>
                            <p>{!modes.data?.modes ? "…" : onIn.length ? onIn.map((m) => m.name).join(", ") : tx("steps.modeNone")}</p>
                            {modeList.length > onIn.length && (
                              <select value="" disabled={!isSaved || !!working} title={isSaved ? undefined : tx("saveFirst")} aria-label={tx("steps.turnOn")} onChange={(e) => e.target.value && void turnOn(e.target.value)}>
                                <option value="">{working === tx("busy.turningOn") ? working : tx("steps.turnOn")}</option>
                                {modeList.filter((m) => !inMode(m) && (!only.length || only.includes(m.id))).map((m) => (
                                  <option key={m.id} value={m.id}>
                                    {m.name}
                                  </option>
                                ))}
                              </select>
                            )}
                          </>
                        ),
                      },
                      {
                        title: tx("steps.play"),
                        done: false,
                        children: (
                          <>
                            <BusyButton className="btn small" busy={working === tx("busy.trying")} disabled={!!working || !canTry} label={tx("becomeIt")} busyLabel={tx("busy.trying")} onClick={tryIt} />
                            <p>{canTry ? tx("steps.playNote") : tryWhy || liveText}</p>
                          </>
                        ),
                      },
                    ]}
                  />
                )}
                <Segmented label={tx("viewLabel")} values="model stats abilities" labels={[tx("view.model"), tx("view.stats"), tx("view.abilities")].join("|")} current={view} onPick={(v) => setView(v as View)} />
                {view === "model" && (
                  <>
                    {ownLook && <Segmented label={tx("teamLabel")} values="any t ct" labels={[tx("teamView.any"), tx("teamView.t"), tx("teamView.ct")].join("|")} current={team} onPick={(v) => setTeam(v as Team)} />}
                    <div className="cl-view">
                      <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>}>
                        <ClassPreview path={modelPath(model.name)} c={shown} />
                      </Suspense>
                    </div>
                    <p className="cs-note">{model.stock ? tx("stockModel", { model: model.name }) : tx("ownModel", { model: model.name })}</p>
                    {!model.stock && <ModelChecks name={model.name} />}
                  </>
                )}
                {(view === "stats" || view === "abilities") &&
                  (vizError ? (
                    <p className="cs-error">{vizError}</p>
                  ) : !viz || viz.stats.name !== shown.name ? (
                    <p className="muted" role="status">
                      <span className="spinner" aria-hidden="true" /> {tx("vizWorking")}
                    </p>
                  ) : view === "stats" ? (
                    <StatCompare viz={viz} />
                  ) : (
                    <AbilityTimeline viz={viz} />
                  ))}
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
                <ClassForm key={(installed ? "i:" : "c:") + shown.name + sel} c={shown} limits={st.limits} weapons={weaponNames} modes={modeList} problems={problems.filter((p) => p.at === shown.name)} readOnly={!!installed} onChange={(n) => setList(list.map((x, j) => (j === sel ? n : x)))} />
              </section>
            </>
          ) : (
            <section className="panel ws-empty">
              <div className="sk-start">
                <h3>{tx("startTitle")}</h3>
                <p>{tx("startText")}</p>
                <Starters groups={starters} onPick={pickStarter} />
              </div>
            </section>
          )}
        </div>
      )}

      {tab === "classes" && (
        <ActionBar
          dirty={dirty}
          errors={errors.length}
          working={working}
          where={errors.length > 0 && errors[0] ? `${errors[0].at ? errors[0].at + ": " : ""}${errors[0].text}` : tx("fileFor", { game: st.game })}
          save={{ onClick: save, busyLabel: tx("busy.saving") }}
          undo={() => reset(st)}
          reset={{ tool: "classes", match: ["addons/amxmodx/configs/gamemodes/classes.ini"] }}
        />
      )}
    </div>
  );
}
