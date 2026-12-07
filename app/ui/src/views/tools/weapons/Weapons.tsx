// Weapon Studio (Beta): custom weapons for gm_customweapons, made with real controls instead of
// in weapons.ini. The list on the far left, the weapon on show (its model, Test fire) and its
// traits beside it; the Modes tab says which weapons each mode offers, at what price and to whom.
// "Try in game" puts the weapon in the player's hands on their running map.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useMemo, useState, type KeyboardEvent } from "react";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { DOCS_URL } from "../../DocsLink";
import { BusyButton, Info, LoadError, Segmented, useAskText, useConfirm, useToast } from "../../../ui";
import { Empty, Loading } from "../common";
import { ActionBar } from "../common/ActionBar";
import { errorText, useBusy } from "../common/api";
import { DraftBanner, discardDraft, draftText, useDraft } from "../common/drafts";
import { matches, searchWords } from "../common/search";
import { useToolCrumbs } from "../common/shell";
import { checkWeapons, giveInGame, liveStatus, plain, saveWeapons, weaponStatus, type Checked, type Problem, type Status, type Weapon, type WeaponRow } from "./weaponsApi";
import { WeaponForm } from "./WeaponForm";
import { LayerForm } from "./LayerForm";
import { LogicGraph, logicId } from "./LogicGraph";
import { newUid, type Graph } from "../studio/schema";
import { saveGraph } from "../studio/studioApi";
import { remixWeapon } from "../community/communityApi";
import { ModesTab } from "./ModesTab";
import { SendWeapons } from "./SendWeapons";
import "../creatures/creatures.css";
import "./weapons.css";
import { serverText, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

const WeaponPreview = lazy(() => import("./WeaponPreview"));

type Tab = "weapons" | "modes";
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
  const askText = useAskText();
  const qc = useQueryClient();
  const { working, run } = useBusy();
  const status = useQuery({ queryKey: ["tools", "weapons"], queryFn: ({ signal }) => weaponStatus(signal) });
  const live = useQuery({ queryKey: ["tools", "weapons", "live"], queryFn: ({ signal }) => liveStatus(signal), refetchOnWindowFocus: true, staleTime: 5_000 });
  const [tab, setTab] = useState<Tab>("weapons");
  const [list, setList] = useState<Weapon[] | null>(null);
  const [saved, setSaved] = useState<Weapon[] | null>(null);
  const [sel, setSel] = useState(0);
  const [inst, setInst] = useState<string | null>(null);
  const [q, setQ] = useState("");
  const [checked, setChecked] = useState<Checked | null>(null);
  const [sending, setSending] = useState(false);

  const reset = (st: Status) => {
    const l = st.weapons.map(plain);
    setList(clone(l));
    setSaved(clone(l));
  };
  useEffect(() => {
    if (status.data && !list) reset(status.data);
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

  const w = inst ? null : (list?.[Math.min(sel, (list?.length ?? 1) - 1)] ?? null);
  const installed = status.data?.installed.find((x) => x.name === inst) ?? null;
  const dirty = !!list && !!saved && JSON.stringify(list) !== JSON.stringify(saved);
  useDirty("weapons", dirty);
  // Save on the way out (QuitGuard), and a recovery copy while it's unsaved (common/drafts.tsx)
  const draftGame = status.data?.game ?? "";
  useSaveOnQuit(
    "weapons",
    async () => {
      if (!list) return true;
      if (numberProblems(list).length) {
        toast(tx("typeNumber"), true);
        return false;
      }
      const r = await saveWeapons(list);
      if (r.error) {
        toast(serverText(r), true);
        return false;
      }
      if (r.status) {
        qc.setQueryData(["tools", "weapons"], r.status);
        reset(r.status);
      } else setSaved(clone(list));
      return true;
    },
    () => void discardDraft("weapons"),
  );
  useDraft("weapons", dirty, () => (list && !numberProblems(list).length ? { name: draftText("yourWeapons"), data: { game: draftGame, list } } : null));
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
  const summaryOf = (name: string) => checked?.weapons.find((x) => x.name === name)?.summary ?? st.weapons.find((x) => x.name === name)?.summary ?? "";
  const taken = (n: string) => list.some((x) => x.name === n) || st.installed.some((x) => x.name === n) || st.bases.some((b) => b.name === n);

  const cleanName = (typed: string, fallback: string) =>
    (typed.trim() || fallback)
      .toLowerCase()
      .replace(/[^a-z0-9_]+/g, "_")
      .replace(/_+/g, "_")
      .replace(/^_+|_+$/g, "")
      .slice(0, st.limits.maxName);
  const addFrom = async (from: Weapon) => {
    let n = 2;
    const stem = `my_${from.name}`.replace(/_\d+$/, "").slice(0, st.limits.maxName - 3);
    let suggested = stem;
    while (taken(suggested)) suggested = `${stem}_${n++}`;
    const typed = await askText(
      tx("nameNew", { from: from.display || from.name, suggested }),
      { label: tx("weaponName"), placeholder: suggested, max: st.limits.maxName },
      { ok: tx("make"), check: (v) => (!cleanName(v, suggested) ? tx("useALetter") : taken(cleanName(v, suggested)) ? tx("nameTaken", { name: cleanName(v, suggested) }) : null) },
    );
    if (typed === null) return;
    const name = cleanName(typed, suggested);
    if (!name || taken(name)) return;
    if (typed.trim() && name !== typed.trim()) toast(tx("namedSmall", { name }));
    const nw: Weapon = { ...clone(plain(from)), name };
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
    setSel(list.length);
    // the example with a logic graph: its graph, for this weapon, in your Game Mode Studio folder
    const logic = (from as WeaponRow & { logic?: Graph }).logic;
    if (logic) {
      const g: Graph = clone(logic);
      g.mode = { ...g.mode, id: logicId(name), weapon: name, uid: newUid() };
      g.nodes = g.nodes.map((n) => (n.type.startsWith("wpn.on_") ? { ...n, params: { ...n.params, name } } : n));
      const r = await saveGraph(g).catch((e) => ({ error: errorText(e) }));
      if ((r as { error?: string }).error) toast((r as { error?: string }).error ?? "", true);
      else toast(tx("logic.madeWith", { name }));
    }
  };
  const remove = async () => {
    if (!w) return;
    if (!(await ask(tx("removeAsk", { weapon: w.display || w.name }), { ok: tx("remove"), danger: true }))) return;
    setList(list.filter((x) => x.name !== w.name));
    setSel(Math.max(0, sel - 1));
  };
  const save = () =>
    run(tx("busy.saving"), async () => {
      const r = await saveWeapons(list);
      if (r.error) return toast(serverText(r), true);
      toast(r.message ? serverText(r, "message") : tx("saved"));
      if (r.status) {
        qc.setQueryData(["tools", "weapons"], r.status);
        reset(r.status);
      }
      void qc.invalidateQueries({ queryKey: ["tools", "weapons", "modes"] });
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
  const tryIt = () =>
    run(tx("busy.giving"), async () => {
      if (!w) return;
      const r = await giveInGame(w.name);
      if (r.error) toast(serverText(r), true);
      else toast(r.message ? serverText(r, "message") : tx("given"));
    });

  const liveText = live.data ? (!live.data.running ? tx("gameNotRunning") : !live.data.plugin ? tx("gameNoPlugin") : tx("gameRunning")) : tx("checkingGame");
  const loaded = !!w && !!live.data?.weapons?.includes(w.name);
  const canTry = !!w && !!live.data?.plugin && !dirty && savedNames.includes(w.name) && loaded;
  const tryWhy = !w ? "" : !live.data?.plugin ? liveText : dirty || !savedNames.includes(w.name) ? tx("saveFirst") : !loaded ? tx("changeMapFirst") : "";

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

  const shown = installed ?? w;
  const shownPicked = installed ? installed.picked : w ? pickedOf(w.name) : undefined;

  return (
    <div className="cs ws tl-page">
      <DraftBanner<{ game?: string; list?: Weapon[] }>
        tool="weapons"
        hidden={dirty}
        onRecover={(d) => {
          // (another game's list saved here would take this one's place)
          if (d.game !== st.game) return toast(draftText("otherGame", { game: d.game ?? "" }), true);
          // (back with its changes unsaved: Save keeps them)
          if (Array.isArray(d.list)) setList(clone(d.list));
        }}
      />
      <div className="tl-head cs-head-row">
        <Segmented label={tx("part")} values="weapons modes" labels={[tx("tab.weaponsItems"), tx("tab.modes")].join("|")} current={tab} onPick={(v) => setTab(v as Tab)} />
        <p className="cs-target" role="note">
          {st.server ? <Trans t={tx} k="editingServer" vars={{ game: st.game }} components={{ b: <strong /> }} /> : <Trans t={tx} k="editingHost" vars={{ game: st.game }} components={{ b: <strong /> }} />} {tx("loadWithMap")} {tx("betaShort")}{" "}
          <a href={`${DOCS_URL}#weapons-how`} target="_blank" rel="noreferrer">
            {tx("howItWorks")}
          </a>
        </p>
      </div>

      {tab === "modes" && <ModesTab game={st.game} />}

      {tab === "weapons" && (
        <div className="ws-grid">
          <aside className="panel cs-list" aria-label={tx("weapons")}>
            <input className="search" type="search" placeholder={tx("search")} aria-label={tx("searchWeapons")} value={q} onChange={(e) => setQ(e.target.value)} />
            <ul role="listbox" aria-label={tx("weapons")} onKeyDown={listKeys}>
              {filtered.map(({ x, i }) => {
                const err = problems.some((p) => p.error && p.at === x.name);
                return (
                  <li key={x.name + i}>
                    <button type="button" role="option" data-i={i} tabIndex={i === sel ? 0 : -1} aria-selected={!inst && i === sel} className={`cs-item${!inst && i === sel ? " on" : ""}`} onClick={() => (setInst(null), setSel(i))}>
                      <span className="cs-item-name">
                        <strong>{x.display || x.name}</strong>
                        <span className="muted">
                          {x.name} · {x.more?.kind === "item" ? tx("layer.word.item") : x.more?.part === "1" ? tx("partTag") : tx(`class.${x.class}`)}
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
            <select
              className="cs-new"
              value=""
              aria-label={tx("newFrom")}
              onChange={(e) => {
                const t = st.templates.find((x) => x.name === e.target.value);
                if (t) void addFrom(t);
              }}
            >
              <option value="">{tx("newFromAlt")}</option>
              {st.templates.map((x) => (
                <option key={x.name} value={x.name}>
                  {tx(`template.${x.name}`)}
                </option>
              ))}
            </select>
            <div className="cs-list-actions">
              <button type="button" className="btn small" disabled={!w} onClick={() => w && void addFrom(w)}>
                {tx("duplicate")}
              </button>
              <button type="button" className="btn small danger" disabled={!w} onClick={remove}>
                {tx("remove")}
              </button>
              {w && !st.server && (
                <button type="button" className="btn small" disabled={dirty || !savedNames.includes(w.name)} title={dirty || !savedNames.includes(w.name) ? tx("saveFirst") : tx("shareNote")} onClick={() => useNav.getState().go("tools", `community:publish:weapon:${w.name}`)}>
                  {tx("share")}
                </button>
              )}
              {!st.server && (
                <button type="button" className="btn small" disabled={dirty || !savedNames.length} title={dirty ? tx("saveFirst") : !savedNames.length ? tx("makeOneFirst") : tx("sendNote")} onClick={() => setSending(true)}>
                  {tx("sendServers")}
                </button>
              )}
            </div>
            {sending && <SendWeapons own={savedNames} start={w?.name} onClose={() => setSending(false)} />}
            <p className="cs-note">
              {tx("countOfMax", { count: list.length + st.installed.length, max: st.limits.maxWeapons })} <Info text={tx("countInfo")} />
            </p>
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
          </aside>

          {shown ? (
            <>
              <section className="panel ws-show" aria-label={tx("preview")}>
                <h3>{shown.display || shown.name}</h3>
                <p className="cs-summary">{installed ? installed.summary : summaryOf(shown.name)}</p>
                <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>}>
                  <WeaponPreview w={shown} baseName={shownPicked?.base ?? "ak47"} all={installed ? st.installed : list} />
                </Suspense>
                {!installed && (
                  <div className="cs-try">
                    <h4>{tx("tryGame")}</h4>
                    <p className="cs-note">{liveText}</p>
                    <BusyButton className="btn" busy={working === tx("busy.giving")} disabled={!!working || !canTry} label={tx("putInHands")} busyLabel={tx("busy.giving")} onClick={tryIt} />
                    {tryWhy && tryWhy !== liveText && <p className="cs-note">{tryWhy}</p>}
                  </div>
                )}
                {!installed && <LogicGraph name={shown.name} display={shown.display || shown.name} saved={!!st.weapons.some((x) => x.name === shown.name)} />}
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
                <WeaponForm
                  key={(installed ? "i:" : "w:") + shown.name + sel}
                  w={shown}
                  limits={st.limits}
                  bases={st.bases}
                  picked={shownPicked}
                  problems={problems.filter((p) => p.at === shown.name)}
                  readOnly={!!installed}
                  onChange={(c) => setList(list.map((x, j) => (j === sel ? c : x)))}
                />
                {st.limits.layer && (
                  <LayerForm
                    key={"l:" + (installed ? "i:" : "w:") + shown.name + sel}
                    w={shown}
                    schema={st.limits.layer}
                    weapons={(installed ? st.installed : list).map((x) => x.name)}
                    problems={problems.filter((p) => p.at === shown.name)}
                    readOnly={!!installed}
                    onChange={(c) => setList(list.map((x, j) => (j === sel ? c : x)))}
                  />
                )}
              </section>
            </>
          ) : (
            <section className="panel ws-empty">
              <Empty plain title={tx("noneYet")} text={tx("makeOneFrom")} />
            </section>
          )}
        </div>
      )}

      {tab === "weapons" && (
        <ActionBar
          dirty={dirty}
          errors={errors.length}
          working={working}
          where={errors.length > 0 && errors[0] ? `${errors[0].at ? errors[0].at + ": " : ""}${errors[0].text}` : tx("fileFor", { game: st.game })}
          save={{ onClick: save, busyLabel: tx("busy.saving") }}
          undo={() => reset(st)}
          reset={{ tool: "weapons", match: ["addons/amxmodx/configs/gamemodes/weapons.ini"] }}
        />
      )}
    </div>
  );
}
