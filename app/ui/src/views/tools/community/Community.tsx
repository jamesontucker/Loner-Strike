// Community creations: maps, game modes, prefabs, sprays and textures made with Loner-Strike.
// Browse finds them (GameBanana pages tagged for Loner-Strike, plus the Loner-Strike index's
// extras), Try it installs one with the app's own safe installer and starts a game with bots,
// Installed lists what came from Community (update, remove, remix a Studio mode), Publish
// packages your map or Studio mode for GameBanana, Yours lists what you published.
//
// Addresses (go("tools", ...)): "community", "community:installed", "community:publish",
// "community:publish:<map>" (the editor or nav fixer handing over a map),
// "community:publish:mode:<id>" (the Game Mode Studio handing over a mode), "community:yours",
// "community:mod:<id>" / "community:spray:<id>" (one creation).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { getJson } from "../../../api";
import { useToolArg } from "../../../stores/tools";
import { useNav } from "../../../store";
import type { GbJob } from "../../../types";
import type { BrainNeeds, DrillFacts, NeedLink, Needs, WeaponAsk, WeaponNeed } from "./communityApi";
import { Banner, BusyButton, LoadError, Segmented, useToast } from "../../../ui";
import { errorText, useBusy } from "../common/api";
import { useReportAddress } from "../common/address";
import { useToolCrumbs, type Crumb } from "../common/shell";
import { Empty, Loading } from "../common";
import type { ToolProps } from "../registry";
import {
  BADGE_LABEL, KIND_LABEL, NOTE_MAX, REPORT_REASONS, ago, browse, details, launch, remixCreature, remixMap, report, riskName, riskQuestion, sizeText, startModes, trustConfirm, trustLabel, trustNote, tryIt,
  type Details, type Entry, type Model, type ReportReason, type Trust,
} from "./communityApi";
import Publish from "./Publish";
import Yours from "./Yours";
import InstalledList, { InstalledActions } from "./Installed";
import "./community.css";
import { BOT_NOTE, BOT_RATING_INFO } from "../../../games";
import { DiscordButton } from "../../DiscordButton";
import { fmtList, fmtNumber, serverText, tr, Trans, type Vars } from "../../../i18n";
import { modeName, modeNameOf } from "../../../gameText";
const tx = (k: string, v?: Vars) => tr(k, v, "community");

type Tab = "browse" | "installed" | "publish" | "yours";

/** Tools reopens a tool where it was left, even from an earlier session. Community always starts
 *  on Browse the first time it's opened in a session: a bare tab address (installed, yours,
 *  publish without a map) only counts once you've been here. Links to a creation or a map to
 *  publish are always followed. */
let openedThisSession = false;

function fromArg(arg: string | null): { tab: Tab; map?: string; open?: { model: Model; id: number }; kind?: string } {
  const first = !openedThisSession;
  if (!arg) return { tab: "browse" };
  if (first && (arg === "installed" || arg === "yours" || arg === "publish")) return { tab: "browse" };
  const [a, b] = [arg.split(":")[0], arg.split(":").slice(1).join(":")];
  if (a === "publish") return { tab: "publish", map: b || undefined };
  if (a === "browse") return { tab: "browse", kind: ["map", "mode", "prefab", "spray", "texture", "creature", "weapon", "class", "skin", "drill"].includes(b) ? b : "all" };
  if (a === "yours") return { tab: "yours" };
  if (a === "installed") return { tab: "installed" };
  if ((a === "mod" || a === "spray") && /^\d+$/.test(b)) return { tab: "browse", open: { model: a === "mod" ? "Mod" : "Spray", id: Number(b) } };
  return { tab: "browse" };
}

export default function Community({ maps }: ToolProps) {
  const arg = useToolArg();
  const [start] = useState(() => fromArg(arg));
  const [tab, setTab] = useState<Tab>(start.tab);
  const [publishMap, setPublishMap] = useState<string | undefined>(start.map);
  const [open, setOpen] = useState<{ model: Model; id: number } | null>(start.open ?? null);
  const [kind, setKind] = useState(start.kind ?? "all");
  const firstArg = useRef(true);
  useEffect(() => {
    openedThisSession = true;
  }, []);
  useEffect(() => {
    // (the first address was read above)
    if (firstArg.current) {
      firstArg.current = false;
      return;
    }
    const s = fromArg(arg);
    setTab(s.tab);
    if (s.map) setPublishMap(s.map);
    if (s.open) setOpen(s.open);
    if (s.kind) {
      setKind(s.kind);
      setOpen(null);
    }
  }, [arg]);
  // each tab and creation has its own address, so Back and the crumbs step between them
  const shown = tab === "browse" && open ? open : null;
  const item = useQuery({ queryKey: ["tools", "community", "item", shown?.model, shown?.id], queryFn: ({ signal }) => details(shown!.model, shown!.id, signal), retry: false, enabled: !!shown });
  const tabCrumb: Record<Tab, Crumb> = { browse: { label: tx("browse"), address: "community" }, installed: { label: tx("installedNote"), address: "community:installed" }, publish: { label: tx("publishAlt"), address: "community:publish" }, yours: { label: tx("yours"), address: "community:yours" } };
  useReportAddress(
    "community",
    shown ? `community:${shown.model === "Mod" ? "mod" : "spray"}:${shown.id}` : tab === "publish" ? `community:publish${publishMap ? `:${publishMap}` : ""}` : tab === "yours" ? "community:yours" : tab === "installed" ? "community:installed" : null,
  );
  useToolCrumbs(
    "community",
    shown ? [tabCrumb.browse, { label: item.data?.name ?? tx("creation") }] : tab === "publish" && publishMap ? [tabCrumb.publish, { label: publishMap.replace(/^(mode|prefab):(mine:)?/, "") }] : [tabCrumb[tab]],
  );

  return (
    <div className="cm stack-tight">
      <div className="cm-tabs">
        <Segmented label={tx("communityAlt")} values="browse installed publish yours" labels={[tx("tabBrowse"), tx("tabInstalled"), tx("tabPublish"), tx("tabYours")].join("|")} current={tab} onPick={(v) => setTab(v as Tab)} />
      </div>
      {tab === "browse" && !open && <DiscordButton note={tx("showOffMadeFind")} />}
      {tab === "browse" && (open ? <CreationPage model={open.model} id={open.id} onBack={() => setOpen(null)} /> : <BrowseList kind={kind} setKind={setKind} onOpen={(e) => setOpen({ model: e.model, id: e.id })} />)}
      {tab === "installed" && <InstalledList onOpen={(m, id) => { setOpen({ model: m, id }); setTab("browse"); }} onBrowse={() => setTab("browse")} />}
      {tab === "publish" && <Publish maps={maps} map={publishMap} onMap={setPublishMap} onDone={() => setTab("yours")} />}
      {tab === "yours" && <Yours onPublish={() => setTab("publish")} />}
    </div>
  );
}

// ---- browse --------------------------------------------------------------------------------

function BrowseList({ onOpen, kind, setKind }: { onOpen: (e: Entry) => void; kind: string; setKind: (k: string) => void }) {
  const [sort, setSort] = useState("new");
  // bot support (game modes): any, or at least so good
  const [botsAt, setBotsAt] = useState("any");
  // only creations in the Loner-Strike list (their package passed the automatic checks)
  const [checkedOnly, setCheckedOnly] = useState(false);
  const [text, setText] = useState("");
  const [q, setQ] = useState("");
  // weapon skins: for one weapon only ("" any)
  const [weapon, setWeapon] = useState("");
  useEffect(() => {
    if (kind !== "skin") setWeapon("");
  }, [kind]);
  useEffect(() => {
    const t = setTimeout(() => setQ(text.trim()), 300);
    return () => clearTimeout(t);
  }, [text]);
  const refresh = useRef(false);
  const list = useQuery({
    queryKey: ["tools", "community", kind, q, sort, kind === "skin" ? weapon : ""],
    queryFn: ({ signal }) => {
      const r = refresh.current;
      refresh.current = false;
      return browse(kind === "all" ? "" : kind, q, sort, r, signal, kind === "skin" ? weapon : "");
    },
    retry: false,
    staleTime: 60_000,
  });
  const again = () => {
    refresh.current = true;
    list.refetch();
  };
  const filtered = checkedOnly || botsAt !== "any" || (kind === "skin" && !!weapon);
  // (the last list's weapons stay while the next one loads)
  const lastWeapons = useRef<NonNullable<typeof list.data>["skinWeapons"]>([]);
  if (list.data?.skinWeapons) lastWeapons.current = list.data.skinWeapons;
  const weapons = lastWeapons.current ?? [];
  // (the one picked stays a choice while a search finds none of it)
  const weaponChoices = weapon && !weapons.some((w) => w.weapon === weapon) ? [...weapons, { weapon, label: weaponLabel(weapon), count: 0 }] : weapons;
  const shown = (list.data?.items ?? []).filter((e) => (!checkedOnly || e.listed) && (botsAt === "any" || (e.kind === "mode" && (botsAt === "ok" ? e.bots === "great" || e.bots === "ok" : e.bots === botsAt))));

  return (
    <>
      <p className="muted measure">
        {tx("mapsGameModesMore")}
      </p>
      <div className="toolbar cm-toolbar">
        <input className="search" type="search" aria-label={tx("searchCreations")} placeholder={tx("searchNamesAuthorsModes")} value={text} onChange={(e) => setText(e.target.value)} />
        <Segmented label={tx("kind")} values="all map mode prefab spray texture creature weapon class skin drill" labels={[tx("kindAll"), tx("kindMaps"), tx("kindModes"), tx("kindPrefabs"), tx("kindSprays"), tx("kindTextures"), tx("kindCreatures"), tx("kindWeapons"), tx("kindClasses"), tx("kindSkins"), tx("kindDrills")].join("|")} current={kind} onPick={setKind} />
        <label className="cm-sort">
          <span className="muted small-note">{tx("sort")}</span>
          <select value={sort} onChange={(e) => setSort(e.target.value)} aria-label={tx("sort")}>
            <option value="new">{tx("newest")}</option>
            <option value="liked">{tx("mostLiked")}</option>
            <option value="name">{tx("name")}</option>
          </select>
        </label>
        {kind === "skin" && (
          <label className="cm-sort">
            <span className="muted small-note">{tx("weapon")}</span>
            <select value={weapon} onChange={(e) => setWeapon(e.target.value)} aria-label={tx("skinsForWeapon")} data-testid="cm-weapon">
              <option value="">{tx("anyWeapon")}</option>
              {weaponChoices.map((w) => (
                <option key={w.weapon} value={w.weapon}>{tx("weaponCount", { label: serverText(w, "label"), count: w.count })}</option>
              ))}
            </select>
          </label>
        )}
        {(kind === "all" || kind === "mode") && (
          <label className="cm-sort">
            <span className="muted small-note">{tx("bots")}</span>
            <select value={botsAt} onChange={(e) => setBotsAt(e.target.value)} aria-label={tx("botSupport")}>
              <option value="any">{tx("any")}</option>
              <option value="great">{BOT_NOTE.great}</option>
              <option value="ok"><Trans t={tx} k="orBetter" vars={{ ok: BOT_NOTE.ok }} /></option>
              <option value="weak">{BOT_NOTE.weak}</option>
              <option value="none">{BOT_NOTE.none}</option>
            </select>
          </label>
        )}
        <label className="cm-checkonly">
          <input type="checkbox" checked={checkedOnly} onChange={(e) => setCheckedOnly(e.target.checked)} />
          <span title={CHECKED_HELP()}>{tx("checkedOnly")}</span>
        </label>
        <BusyButton className="btn" busy={list.isFetching} label={tx("refresh")} busyLabel={tx("loading")} onClick={again} />
      </div>
      {list.data && <SourceNote data={list.data} />}
      {list.isPending ? (
        <Loading text={tx("findingCreations")} />
      ) : list.isError ? (
        <LoadError text={errorText(list.error, tx("couldntLoadCommunityList"))} onRetry={again} />
      ) : shown.length === 0 ? (
        <Empty
          title={q || kind !== "all" || filtered ? tx("nothingMatches") : tx("nothingYet")}
          text={
            filtered && list.data.items.length > 0
              ? tx("nothingPassesFiltersTurn")
              : q || kind !== "all"
              ? tx("tryOtherWordsAll")
              : <><Trans t={tx} k="nobodyHasPublishedWithLoner" components={{ code: <code /> }} /></>
          }
        />
      ) : (
        <ul className="cm-grid" aria-label={tx("creations")}>
          {shown.map((e) => (
            <li key={e.key}>
              <Card e={e} onOpen={() => onOpen(e)} />
            </li>
          ))}
        </ul>
      )}
    </>
  );
}

function SourceNote({ data }: { data: { index: string; gamebanana: string } }) {
  if (data.gamebanana === "offline" && data.index === "none")
    return <Banner>{tx("couldntReachGamebananaLoner")}</Banner>;
  if (data.gamebanana === "offline") return <Banner>{tx("gamebananaDidntAnswerLoner")}</Banner>;
  if (data.index === "newer") return <Banner><Trans t={tx} k="updateLonerStrikeToSee" vars={{ ending: data.gamebanana === "offline" ? "." : tx("badgesMayMissingEarlier") }} /></Banner>;
  if (data.index === "none") return <p className="muted small-note">{tx("lonerStrikeListCouldnt")}</p>;
  if (data.index === "cached") return <p className="muted small-note">{tx("showingLonerStrikeList")}</p>;
  return null;
}

const needsSomething = (b: BrainNeeds) => b.componentsPlugin || b.components.length > 0 || b.creatures.length > 0 || b.features.length > 0;

/** What a mode needs beyond the game: Loner-Strike's components, creatures and bot-brain features,
 *  each marked "You have it" or "Update Loner-Strike" (the app's setup brings the newer brain; QA4-G F6). */
function BrainNeedsList({ b }: { b: BrainNeeds }) {
  if (!needsSomething(b)) return null;
  const mark = (have: boolean | undefined) =>
    have ? <span className="tag cm-badge-bots">{tx("youHaveIt")}</span> : <span className="tag cm-trust-unreviewed" title={tx("newerLonerStrikeBrings")}>{b.here ? tx("updateLonerStrike") : tx("needsGameSet")}</span>;
  return (
    <>
      <h4>{tx("needs")}</h4>
      <ul data-testid="cm-brain-needs">
        {(b.componentsPlugin || b.components.length > 0) && (
          <li>
            <Trans t={tx} k="lonerStrikeSComponentsThey" vars={{ components: b.components.length ? `: ${b.components.join(", ")}` : "" }} components={{ mark: mark(true), span: <span className="muted small-note" /> }} />
          </li>
        )}
        {b.creatures.length > 0 && (
          <li>
            <Trans t={tx} k="creatures" vars={{ types: b.creatures.includes("all") ? tx("waveSpawnersTypes") : b.creatures.join(", ") }} components={{ mark: mark(b.creaturesHave) }} />
          </li>
        )}
        {b.features.map((f) => (
          <li key={f.id}>
            {f.name} <span className="muted small-note"><Trans t={tx} k={f.brain === "creature" ? "creatureBrainVersionOrNewer" : "botBrainVersionOrNewer"} vars={{ version: f.ver }} /></span> {mark(f.have)}
          </li>
        ))}
      </ul>
    </>
  );
}

/** A mode's "Plays on" and "Needs", each with whether you have it. */
function ModeNeeds({ needs }: { needs: Needs }) {
  const mark = (have: boolean) => <span className={`tag ${have ? "cm-badge-bots" : "cm-trust-unreviewed"}`}>{have ? tx("youHaveIt") : tx("missing")}</span>;
  return (
    <div className="cm-needs">
      {needs.maps.length > 0 && (
        <>
          <h4>{tx("plays")}</h4>
          <ul>
            {needs.maps.map((m) => (
              <li key={m.name}>
                {m.name}
                {m.name === needs.defaultMap ? tx("default") : ""} {mark(m.have)} {!m.have && !m.item && <span className="muted small-note">{tx("notSharedCommunityList")}</span>}
              </li>
            ))}
          </ul>
        </>
      )}
      {needs.brain && <BrainNeedsList b={needs.brain} />}
      {needs.content.length > 0 && (
        <>
          <h4>{needs.brain && needsSomething(needs.brain) ? tx("alsoNeeds") : tx("needs")}</h4>
          <ul>
            {needs.content.map((c) => (
              <li key={c.path}>
                <code>{c.path}</code> {mark(c.have)} {c.link && <span className="muted small-note">{tx("fromLink", { name: c.link.name || tx("pageNumber", { id: c.link.id }) })}</span>}
              </li>
            ))}
          </ul>
        </>
      )}
    </div>
  );
}

/** The shared custom weapons a creation uses (Weapon Studio): each with whether this game has it
 *  and the Community weapon Get fetches it from (asked first). */
function WeaponNeeds({ list, brings }: { list: WeaponNeed[]; brings: string[] }) {
  return (
    <div className="cm-needs" data-testid="cm-needs-weapons">
      <h4>{tx("customWeapons")}</h4>
      <ul>
        {brings.map((n) => (
          <li key={n}>{n} <span className="muted small-note">{tx("weaponComesWithIt")}</span></li>
        ))}
        {list.map((w) => (
          <li key={w.name}>
            {w.name} <span className={`tag ${w.have ? "cm-badge-bots" : "cm-trust-unreviewed"}`}>{w.have ? tx("youHaveIt") : tx("missing")}</span>{" "}
            {!w.have && (w.item ? <span className="muted small-note">{tx("weaponFrom", { name: w.item.name || tx("pageNumber", { id: w.item.id }), author: w.item.author ?? "" })}</span> : <span className="muted small-note">{tx("weaponNotOnCommunity")}</span>)}
          </li>
        ))}
      </ul>
    </div>
  );
}

const CHECKED_HELP = () => tx("checkedHelp");

function Badges({ list, trust, listed }: { list: Entry["badges"]; trust?: Trust; listed?: boolean }) {
  return (
    <span className="cm-badges">
      {listed && <span className="tag cm-badge cm-badge-listed" data-testid="cm-checked" title={CHECKED_HELP()}>{tx("checked")}</span>}
      {list.map((b) => (
        <span key={b} className={`tag cm-badge cm-badge-${b}`} title={BADGE_LABEL()[b].help}>{BADGE_LABEL()[b].label}</span>
      ))}
      {/* (no negative tag on a page that's only tagged on GameBanana: only the positive Checked) */}
      {trust && (trust.level === "reviewed" || trust.level === "verified" || (trust.level === "unreviewed" && listed)) && (
        <span className={`tag cm-trust cm-trust-${trust.level}`} title={trustNote(trust)}>{trustLabel(trust)}</span>
      )}
      {(trust?.riskCodes ?? []).map((c, i) => (
        <span key={c} className="tag cm-risk" title={tx("modeMoreOwnGame")}>
          {riskName(c, trust?.risks?.[i])}
        </span>
      ))}
    </span>
  );
}

/** a weapon skins filter value by name, before the list names it (Weapon Studio's all together) */
function weaponLabel(w: string) {
  return w === "custom" ? tx("weaponStudioWeapons") : w;
}

/** Practice: "Prefire · de_dust2 · 7 spots" */
function drillLine(f: DrillFacts) {
  return [tr(`practice:kind.${f.kind}`), f.map === "*" ? tr("practice:anyMap") : f.map, ...(f.spots ? [tx("drillSpots", { count: f.spots })] : [])].join(" · ");
}

/** Practice opened on Build a drill (where drills from Community are listed) */
function openPractice() {
  try {
    localStorage.setItem("ls.practice.mode", "build");
  } catch {
    /* (private window: Practice opens on its first tab) */
  }
  useNav.getState().go("practice");
}

function Card({ e, onOpen }: { e: Entry; onOpen: () => void }) {
  return (
    <button className="cm-card" onClick={onOpen} title={e.summary || e.name}>
      <span className="cm-thumb">{e.image ? <img src={e.image} alt="" loading="lazy" referrerPolicy="no-referrer" /> : <span className="cm-noimg">{KIND_LABEL()[e.kind]}</span>}</span>
      <span className="cm-card-body">
        <span className="cm-card-title">{e.name}</span>
        <span className="muted small-note">
          {KIND_LABEL()[e.kind]}
          {e.author ? ` · ${e.author}` : ""}
          {e.updated || e.added ? ` · ${ago(e.updated || e.added)}` : ""}
          {e.have ? tx("game") : ""}
        </span>
        {e.modes.length > 0 && <span className="muted small-note"><Trans t={tx} k="modes" vars={{ join: fmtList(e.modes.map(modeNameOf)) }} /></span>}
        {(e.creatures ?? 0) > 0 && (
          <span className="muted small-note" data-testid="cm-card-creatures" title={tx("customCreaturesComeGo")}>
            <Trans t={tx} k="includesCreature" vars={{ count: e.creatures }} />
          </span>
        )}
        {e.kind === "mode" && e.bots && <span className={`bots-note ${e.bots}`} title={BOT_RATING_INFO}>{BOT_NOTE[e.bots]}</span>}
        {e.kind === "drill" && e.drill && <span className="muted small-note" data-testid="cm-card-drill">{drillLine(e.drill)}</span>}
        {e.kind === "skin" && e.skin && <span className="muted small-note" data-testid="cm-card-skin">{tx("skinFor", { weapon: e.skin.label })}</span>}
        {e.otherGame && <span className="tag cm-risk" title={tx("madeOtherGameMay")}><Trans t={tx} k="for" vars={{ game: (e.games ?? []).includes("czero") ? tx("conditionZero") : tx("counterStrike") }} /></span>}
        <Badges list={e.badges} trust={e.trust} listed={e.listed} />
      </span>
    </button>
  );
}

// ---- one creation ----------------------------------------------------------------------------

type Stage = { state: "idle" } | { state: "asking" } | { state: "askingWeapons"; list: WeaponAsk[]; question: string } | { state: "installing"; job: string; got?: number; size?: number; message?: string } | { state: "done"; map: string | null; prefabs?: string[]; mode?: string; creatures?: string[]; weapons?: string[]; classes?: string[]; skin?: string; drill?: string; message?: string } | { state: "failed"; message: string };

function CreationPage({ model, id, onBack }: { model: Model; id: number; onBack: () => void }) {
  const q = useQuery({ queryKey: ["tools", "community", "item", model, id], queryFn: ({ signal }) => details(model, id, signal), retry: false });
  const [reporting, setReporting] = useState(false);
  const head = (
    <>
    <div className="tl-head">
      <div className="tl-head-title">
        <h3>{q.data?.name ?? tx("creation")}</h3>
        {q.data && <span className="muted">{KIND_LABEL()[q.data.kind]}{q.data.author ? tx("byAuthorSuffix", { author: q.data.author }) : ""}</span>}
      </div>
      <div className="tl-head-actions">
        <button className="btn" onClick={onBack}>{tx("backList")}</button>
        {q.data && <a className="btn" href={q.data.url} target="_blank" rel="noreferrer">{tx("openGamebanana")}</a>}
        <button className="btn" aria-expanded={reporting} onClick={() => setReporting((v) => !v)}>{tx("report")}</button>
      </div>
    </div>
    {reporting && <ReportForm model={model} id={id} name={q.data?.name} onClose={() => setReporting(false)} />}
    </>
  );
  if (q.isPending) return <div className="panel">{head}<Loading text={tx("opening")} /></div>;
  if (q.isError) return <div className="panel">{head}<LoadError text={errorText(q.error, tx("couldntOpenOne"))} onRetry={() => q.refetch()} /></div>;
  return <div className="panel">{head}<Creation d={q.data} /></div>;
}

function Creation({ d }: { d: Details }) {
  const toast = useToast();
  const qc = useQueryClient();
  const [stage, setStage] = useState<Stage>({ state: "idle" });
  // (the question the app asked after reading the mode itself; the list's own is d.trust.confirm)
  const [ask, setAsk] = useState<string | null>(null);
  // (the risk codes that question named: sent back with the yes)
  const [askCodes, setAskCodes] = useState<string[] | null>(null);
  const [pic, setPic] = useState(0);
  // "Get everything": what the mode needs that isn't here (and has an item to get it from)
  const missingNeeds: NeedLink[] = [
    ...(d.needs?.maps ?? []).filter((m) => !m.have && m.item).map((m) => m.item!),
    ...(d.needs?.content ?? []).filter((c) => !c.have && c.link).map((c) => c.link!),
  ].filter((x, i, all) => all.findIndex((y) => y.model === x.model && y.id === x.id) === i);
  const [getting, setGetting] = useState<string | null>(null);
  const [getNotes, setGetNotes] = useState<string[]>([]);
  const getEverything = async () => {
    const notes: string[] = [];
    for (const it of missingNeeds) {
      setGetting(tx("gettingItem", { name: it.name || tx("itemNumber", { id: it.id }) }));
      const r = await tryIt(it.model, it.id, false);
      if (r.error) {
        notes.push(tx("itemNote", { name: it.name || tx("itemNumberCap", { id: it.id }), note: serverText(r) }));
        continue;
      }
      if (r.job) {
        // each through its own installer: one at a time
        for (;;) {
          await new Promise((res) => setTimeout(res, 1000));
          const list = await getJson<GbJob[]>("/api/gb/jobs").catch(() => [] as GbJob[]);
          const j = Array.isArray(list) ? list.find((x) => x.id === r.job) : undefined;
          if (!j || j.state === "done") break;
          if (j.state === "error") {
            notes.push(tx("itemNote", { name: it.name || tx("itemNumberCap", { id: it.id }), note: j.message ? serverText(j, "message") : tx("couldntInstallIt") }));
            break;
          }
        }
      }
    }
    setGetNotes(notes);
    setGetting(null);
    qc.invalidateQueries({ queryKey: ["tools", "community"] });
    // then the mode itself (asked first when it does more than its own game)
    await go(false);
  };
  const modes = useQuery({ queryKey: ["tools", "community", "modes"], queryFn: () => startModes(), staleTime: 60_000 });
  const map = d.item?.map?.name ?? null;
  const wanted = d.item?.map?.modes ?? [];
  const playable = useMemo(() => (modes.data?.modes ?? []).filter((m) => wanted.includes(m.id)), [modes.data, wanted]);

  // follow the install job
  useEffect(() => {
    if (stage.state !== "installing") return;
    let gone = false;
    const tick = async () => {
      const list = await getJson<GbJob[]>("/api/gb/jobs").catch(() => [] as GbJob[]);
      const j = Array.isArray(list) ? list.find((x) => x.id === stage.job) : undefined;
      if (gone || !j) return;
      if (j.state === "done") {
        setStage({ state: "done", map: map ?? j.maps?.[0] ?? null });
        // (the library notes it a moment after the job ends)
        setTimeout(() => qc.invalidateQueries({ queryKey: ["tools", "community"] }), 1500);
      }
      else if (j.state === "error") setStage({ state: "failed", message: serverText(j, "message") || tx("couldntInstall") });
      else setStage({ state: "installing", job: stage.job, got: j.got, size: j.size, message: j.message ? serverText(j, "message") : undefined });
    };
    const t = setInterval(tick, 1000);
    tick();
    return () => {
      gone = true;
      clearInterval(t);
    };
  }, [stage.state === "installing" ? stage.job : null]); // eslint-disable-line react-hooks/exhaustive-deps

  // the answer to "get its custom weapons too?" (undefined: not asked yet)
  const [withWeapons, setWithWeapons] = useState<boolean | undefined>(undefined);
  // (the weapons question comes after the trust one: its answer keeps that one's)
  const confirmedRef = useRef(false);
  const go = async (confirmed: boolean, weapons: boolean | undefined = withWeapons) => {
    if (d.trust.confirm && !confirmed) return setStage({ state: "asking" });
    confirmedRef.current = confirmed;
    setWithWeapons(weapons);
    setStage({ state: "installing", job: "", message: weapons ? tx("gettingItsWeapons") : undefined });
    // exactly the risks the question showed (none when nothing was asked)
    const codes = confirmed ? (askCodes ?? d.trust.riskCodes ?? []) : [];
    const r = await tryIt(d.model, d.id, confirmed, undefined, codes, weapons);
    // it uses shared custom weapons this game doesn't have: asked before anything installs
    if (!r.error && r.askWeapons?.length) return setStage({ state: "askingWeapons", list: r.askWeapons, question: serverText(r, "question") });
    if (!r.error && (r.weaponsAdded?.length || r.missingWeapons?.length)) qc.invalidateQueries({ queryKey: ["tools", "weapons"] });
    // the mode's own graph does more than what was shown: asked again before anything installs
    if (!r.error && r.needsConfirm) {
      setAsk(r.riskCodes?.length && !r.creatures?.length ? riskQuestion(r.riskCodes, !!r.differs, !!r.logic) : serverText(r, "needsConfirm"));
      setAskCodes(r.riskCodes ?? []);
      return setStage({ state: "asking" });
    }
    if (!r.error && r.kind === "prefab") {
      // prefabs go straight into the map editor's library (no install job)
      setStage({ state: "done", map: null, prefabs: r.prefabs ?? [] });
      qc.invalidateQueries({ queryKey: ["tools", "community", "library"] });
      return;
    }
    if (!r.error && r.kind === "creature") {
      // CP-kind: a creature goes into creatures.ini as its own block (no install job)
      setStage({ state: "done", map: null, creatures: r.types ?? [], message: serverText(r, "message") });
      qc.invalidateQueries({ queryKey: ["tools", "community", "library"] });
      qc.invalidateQueries({ queryKey: ["tools", "creatures"] });
      return;
    }
    if (!r.error && r.kind === "weapon") {
      // Weapon Studio: a weapon goes into weapons.ini as its own block (no install job)
      setStage({ state: "done", map: null, weapons: r.types ?? [], message: serverText(r, "message") });
      qc.invalidateQueries({ queryKey: ["tools", "community", "library"] });
      qc.invalidateQueries({ queryKey: ["tools", "weapons"] });
      return;
    }
    if (!r.error && r.kind === "skin") {
      // Skin Studio: a skin goes in with your skins (no install job); you apply it there
      setStage({ state: "done", map: null, skin: r.skin ?? "", message: serverText(r, "message") });
      qc.invalidateQueries({ queryKey: ["tools", "community", "library"] });
      qc.invalidateQueries({ queryKey: ["skins", "list"] });
      return;
    }
    if (!r.error && r.kind === "drill") {
      // Practice: a drill goes in with your drills (no install job); you start it in Practice
      setStage({ state: "done", map: null, drill: r.drill ?? "", message: serverText(r, "message") });
      qc.invalidateQueries({ queryKey: ["tools", "community", "library"] });
      qc.invalidateQueries({ queryKey: ["practice"] });
      return;
    }
    if (!r.error && r.kind === "class") {
      // Class Studio: a class goes into classes.ini as its own block (no install job)
      setStage({ state: "done", map: null, classes: r.types ?? [], message: serverText(r, "message") });
      qc.invalidateQueries({ queryKey: ["tools", "community", "library"] });
      qc.invalidateQueries({ queryKey: ["tools", "classes"] });
      qc.invalidateQueries({ queryKey: ["tools", "weapons"] });
      return;
    }
    if (!r.error && r.kind === "mode") {
      // a Game Mode Studio mode, built on this computer (no install job)
      setStage({ state: "done", map: null, mode: r.mode, message: r.message ? serverText(r, "message") : undefined });
      qc.invalidateQueries({ queryKey: ["tools", "community"] });
      return;
    }
    if (r.error || !r.job) {
      setStage({ state: "failed", message: serverText(r) || tx("couldntStartInstall") });
      return;
    }
    setStage({ state: "installing", job: r.job });
  };

  const play = async (mode?: string) => {
    const m = stage.state === "done" ? stage.map : map;
    // (a mode on its own starts on the first map it's made for, else the map you played last)
    if (!m && !mode) return;
    // (a mode starts on its default map, else the first it's made for)
    const r = await launch(m ?? d.needs?.defaultMap ?? d.item?.mode?.maps?.[0] ?? null, mode);
    if (r.error) toast(serverText(r), true);
    else toast(tx("startingGame"));
  };

  const already = d.have && d.kind === "map";
  const done = stage.state === "done" || already;
  const pct = stage.state === "installing" && stage.size ? Math.round(((stage.got ?? 0) / stage.size) * 100) : null;

  return (
    <div className="cm-detail">
      <div className="cm-media">
        {d.images.length > 0 ? (
          <>
            <img className="cm-shot" src={d.images[pic]} alt={tx("picture", { name: d.name, number: pic + 1 })} referrerPolicy="no-referrer" />
            {d.images.length > 1 && (
              <div className="cm-thumbs" role="group" aria-label={tx("pictures")}>
                {d.images.map((u, i) => (
                  <button key={u} aria-pressed={i === pic} onClick={() => setPic(i)} aria-label={tx("pictureAlt", { number: i + 1 })}>
                    <img src={u} alt="" referrerPolicy="no-referrer" />
                  </button>
                ))}
              </div>
            )}
          </>
        ) : (
          <div className="cm-shot cm-noimg">{tx("noPictures")}</div>
        )}
      </div>
      <div className="cm-info stack-tight">
        <Badges list={(d.item ? badgesOf(d) : [])} trust={d.trust} listed={!!d.item && d.item.status === "listed"} />
        {d.item?.summary && <p className="cm-summary">{d.item.summary}</p>}
        <TrustNote trust={d.trust} listed={!!d.item} />
        {d.item?.map && <BotFacts d={d} />}
        {d.kind === "drill" && d.item?.drill && (
          <div className="cm-needs" data-testid="cm-drill-facts">
            <h4>{tx("drillKind")}</h4>
            <p className="small-note">{drillLine(d.item.drill)}</p>
            <p className="muted small-note">{tx("drillGoesWhere")}</p>
          </div>
        )}
        {d.needs && <ModeNeeds needs={d.needs} />}
        {((d.needsWeapons?.length ?? 0) > 0 || (d.kind !== "weapon" && (d.item?.weapons?.length ?? 0) > 0)) && <WeaponNeeds list={d.needsWeapons ?? []} brings={d.kind !== "weapon" ? (d.item?.weapons ?? []).map((w) => w.name) : []} />}
        {(d.item?.creatures?.length ?? 0) > 0 && (
          <div className="cm-needs" data-testid="cm-includes-creatures">
            <h4>{tx("includes")}</h4>
            <ul>
              {d.item!.creatures!.map((c) => (
                <li key={c.name}>
                  {c.name}
                  {c.model || c.sounds ? <span className="muted small-note"> {" "}{c.model && c.sounds ? tx("withModelAndSounds", { count: c.sounds }) : c.model ? tx("withModel") : tx("withSounds", { count: c.sounds })}</span> : null}
                </li>
              ))}
            </ul>
            <p className="muted small-note">{tx("creaturesGoGameKept")}</p>
          </div>
        )}

        <div className="cm-try">
          {stage.state === "askingWeapons" ? (
            <div className="cm-confirm" role="alertdialog" aria-label={tx("beforeInstalling")} data-testid="cm-ask-weapons">
              <p>{stage.list.some((w) => w.kind === "creature") ? stage.question : stage.list.some((w) => w.kind === "class") ? tx(stage.list.some((w) => w.kind !== "class") ? "usesWeaponsClassesQuestion" : "usesClassesQuestion") : tx("usesWeaponsQuestion")}</p>
              <ul>
                {stage.list.map((w) => (
                  <li key={w.name}>
                    <strong>{w.name}</strong>{" "}
                    {w.item ? <span className="muted small-note">{tx("weaponFrom", { name: w.item.name || tx("pageNumber", { id: w.item.id }), author: w.item.author ?? "" })}</span> : <span className="muted small-note">{tx("weaponNotOnCommunity")}</span>}
                    {w.note && <span className="muted small-note"> {w.note}</span>}
                  </li>
                ))}
              </ul>
              <div className="row">
                <button className="btn primary" onClick={() => go(confirmedRef.current, true)}>{tx("getWeaponsToo")}</button>
                <button className="btn" onClick={() => go(confirmedRef.current, false)}>{tx("installWithoutWeapons")}</button>
                <button className="btn" onClick={() => setStage({ state: "idle" })}>{tx("cancel")}</button>
              </div>
            </div>
          ) : stage.state === "asking" && (ask || d.trust.confirm) ? (
            <div className="cm-confirm" role="alertdialog" aria-label={tx("beforeInstalling")}>
              <p>{ask || trustConfirm(d.trust)}</p>
              <div className="row">
                <button className="btn primary" onClick={() => go(true)}>{tx("install")}</button>
                <button className="btn" onClick={() => setStage({ state: "idle" })}>{tx("cancel")}</button>
              </div>
            </div>
          ) : stage.state === "installing" ? (
            <div className="cm-progress" aria-live="polite">
              <span className="spinner" aria-hidden="true" />
              <span>{stage.message || tx("installing")}{pct !== null ? ` ${pct}%` : ""}</span>
            </div>
          ) : done && map ? (
            <div className="stack-tight">
              <p className="cm-ok">{already && stage.state !== "done" ? tx("gameAlt", { map }) : tx("installedReadyPlay")}</p>
              <div className="row cm-play">
                <button className="btn primary" onClick={() => play()}>{tx("playBots")}</button>
                {playable.map((m) => (
                  <button key={m.id} className="btn" onClick={() => play(m.id)}><Trans t={tx} k="play" vars={{ name: modeName(m) }} /></button>
                ))}
              </div>
              {wanted.length > playable.length && modes.data && (
                <p className="muted small-note"><Trans t={tx} k="madeForTooAddIn" vars={{ join: fmtList(wanted.filter((w) => !playable.some((p) => p.id === w)).map(modeNameOf)), modes: wanted.length - playable.length === 1 ? tx("modeAlt") : tx("thoseModes"), count: wanted.length - playable.length }} /></p>
              )}
            </div>
          ) : (stage.state === "done" && stage.mode) || (d.kind === "mode" && d.installed?.mode && stage.state !== "done") ? (
            <div className="stack-tight">
              <p className="cm-ok">{stage.state === "done" ? tx("builtComputerAddedModes") : tx("modesAlt")}</p>
              {stage.state === "done" && stage.message && <p className="muted small-note" data-testid="cm-done-note">{stage.message}</p>}
              <div className="row cm-play">
                <button className="btn primary" onClick={() => play(stage.state === "done" ? stage.mode : d.installed!.mode)}>{tx("playBots")}</button>
              </div>
            </div>
          ) : (stage.state === "done" && stage.creatures) || (d.kind === "creature" && d.installed && stage.state !== "done") ? (
            <div className="stack-tight" data-testid="cm-creature-done">
              <p className="cm-ok">{stage.state === "done" ? stage.message || tx("addedCreatures") : tx("creaturesAlt")}</p>
              <div className="row">
                <button className="btn primary" onClick={() => useNav.getState().go("tools", "creatures")}>{tx("openCreatureStudio")}</button>
                <RemixCreatureButton name={(stage.state === "done" ? stage.creatures?.[stage.creatures.length - 1] : undefined) ?? d.item?.creatures?.[d.item.creatures.length - 1]?.name ?? ""} title={d.name} />
              </div>
            </div>
          ) : (stage.state === "done" && stage.weapons) || (d.kind === "weapon" && d.installed && stage.state !== "done") ? (
            <div className="stack-tight" data-testid="cm-weapon-done">
              <p className="cm-ok">{stage.state === "done" ? stage.message || tx("addedWeapons") : tx("weaponsAlt")}</p>
              <div className="row">
                <button className="btn primary" onClick={() => useNav.getState().go("tools", "weapons")}>{tx("openWeaponStudio")}</button>
              </div>
            </div>
          ) : (stage.state === "done" && stage.classes) || (d.kind === "class" && d.installed && stage.state !== "done") ? (
            <div className="stack-tight" data-testid="cm-class-done">
              <p className="cm-ok">{stage.state === "done" ? stage.message || tx("addedClasses") : tx("classesAlt")}</p>
              <div className="row">
                <button className="btn primary" onClick={() => useNav.getState().go("tools", "classes")}>{tx("openClassStudio")}</button>
              </div>
            </div>
          ) : (stage.state === "done" && stage.skin != null) || (d.kind === "skin" && d.installed && stage.state !== "done") ? (
            <div className="stack-tight" data-testid="cm-skin-done">
              <p className="cm-ok">{stage.state === "done" ? stage.message || tx("addedSkin") : tx("skinAlt")}</p>
              <div className="row">
                <button className="btn primary" onClick={() => useNav.getState().go("tools", "skins")}>{tx("openSkinStudio")}</button>
              </div>
            </div>
          ) : (stage.state === "done" && stage.drill != null) || (d.kind === "drill" && d.installed && stage.state !== "done") ? (
            <div className="stack-tight" data-testid="cm-drill-done">
              <p className="cm-ok">{stage.state === "done" ? stage.message || tx("addedDrill") : tx("drillAlt")}</p>
              <div className="row">
                <button className="btn primary" onClick={openPractice}>{tx("openPractice")}</button>
                {missingNeeds.map((m) => (
                  <button key={`${m.model}:${m.id}`} className="btn" onClick={() => useNav.getState().go("tools", `community:${m.model === "Spray" ? "spray" : "mod"}:${m.id}`)}>{tx("openMapPage", { name: m.name || tx("pageNumber", { id: m.id }) })}</button>
                ))}
              </div>
            </div>
          ) : stage.state === "done" && stage.prefabs ? (
            <div className="stack-tight">
              <p className="cm-ok"><Trans t={tx} k="addedToYourPrefabLibrary" vars={{ join: stage.prefabs.join(", ") }} /></p>
              <div className="row">
                <button className="btn primary" onClick={() => useNav.getState().go("tools", "editor:prefabs")}>{tx("openMapEditor")}</button>
              </div>
            </div>
          ) : done ? (
            <p className="cm-ok"><Trans t={tx} k="installed" vars={{ sprayNote: d.kind === "spray" ? tx("pickGetMoreSprays") : "" }} /></p>
          ) : (
            <>
              <button className="btn primary cm-tryit" disabled={!d.canTry || getting !== null} title={!d.canTry ? (d.why ? serverText(d, "why") : undefined) || (d.trust.allowed ? undefined : trustNote(d.trust)) : undefined} onClick={() => go(false)}>{missingNeeds.length ? (d.kind === "drill" ? tx("justDrill") : tx("justMode")) : d.kind === "creature" || d.kind === "weapon" || d.kind === "class" || d.kind === "drill" ? tx("get") : tx("try")}</button>
              {d.kind === "map" && d.item?.source && <RemixButton model={d.model} id={d.id} name={d.name} />}
              {missingNeeds.length > 0 && (
                <button className="btn" disabled={!d.canTry || getting !== null} onClick={() => void getEverything()} title={tx("modePlusMapsContent")}>
                  {getting !== null ? (
                    <>
                      <span className="spinner" aria-hidden="true" />
                      {getting}
                    </>
                  ) : (
                    tx("getEverything")
                  )}
                </button>
              )}
              {getNotes.map((n) => (
                <p key={n} className="muted small-note">{n}</p>
              ))}
              {d.why && <p className="muted small-note">{serverText(d, "why")}</p>}
              {d.otherGame && <p className="muted small-note">{d.otherGame.replace(/ Install it anyway\?$/, "")}</p>}
            </>
          )}
          {stage.state === "failed" && <p className="cm-bad" role="alert">{stage.message}</p>}
          {(d.installed || stage.state === "done") && stage.state !== "installing" && <InstalledActions d={d} onChanged={() => setStage({ state: "idle" })} />}
        </div>

        {d.text && (
          <details className="cm-more" open={!d.item?.summary}>
            <summary>{tx("aboutGamebanana")}</summary>
            <p className="cm-text">{d.text}</p>
          </details>
        )}
        {d.files.length > 0 && (
          <details className="cm-more">
            <summary>{tx("filesPage")}</summary>
            <ul className="cm-files">
              {d.files.map((f) => (
                <li key={f.id}>
                  <code>{f.file}</code>
                  <span className="muted small-note">
                    {sizeText(f.size)} · {ago(f.added)}
                    {!f.clean ? tx("flaggedGamebananasVirusCheck") : !f.supported ? tx("notSomethingAppInstalls") : ""}
                    {d.item?.file === f.id ? tx("oneLonerStrikeLists") : ""}
                  </span>
                </li>
              ))}
            </ul>
          </details>
        )}
        <p className="muted small-note"><Trans t={tx} k="likesDownloads" vars={{ likes: tx("likesCount", { count: d.likes }), downloads: tx("downloadsCount", { count: d.downloads }), category: d.category ? ` · ${d.category}` : "" }} /></p>
      </div>
    </div>
  );
}

/** Tells the Loner-Strike moderators something's wrong with a creation: a reason and an optional
 *  note, nothing about you. They can pull it from Community in one step. */
function ReportForm({ model, id, name, onClose }: { model: Model; id: number; name?: string; onClose: () => void }) {
  const [reason, setReason] = useState<ReportReason | "">("");
  const [note, setNote] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [sent, setSent] = useState(false);
  const { working, run } = useBusy();
  const send = () =>
    run(tx("sending"), async () => {
      if (!reason) return;
      setError(null);
      const r = await report(model, id, reason, note.trim());
      if (r.error) setError(r.error);
      else setSent(true);
    });
  if (sent)
    return (
      <div className="cm-report" role="status">
        <p className="cm-line ok"><Trans t={tx} k="thanksTheLonerStrikeModerators" vars={{ about: name ? tx("about", { name }) : "" }} /></p>
        <div className="row"><button className="btn" onClick={onClose}>{tx("close")}</button></div>
      </div>
    );
  return (
    <form className="cm-report" aria-label={tx("reportCreation")} onSubmit={(e) => { e.preventDefault(); send(); }}>
      <fieldset>
        <legend>{tx("whatsWrong")}</legend>
        {REPORT_REASONS().map((r) => (
          <label key={r.id} className="cm-report-reason">
            <input type="radio" name="reason" value={r.id} checked={reason === r.id} onChange={() => setReason(r.id)} />
            {r.label}
          </label>
        ))}
      </fieldset>
      <label className="cm-report-note">
        <span className="muted small-note"><Trans t={tx} k="anythingThatHelpsOptionalCharacters" vars={{ count: NOTE_MAX - note.length }} /></span>
        <textarea rows={3} maxLength={NOTE_MAX} value={note} onChange={(e) => setNote(e.target.value)} />
      </label>
      <p className="muted small-note">{tx("pageReasonNoteSent")}</p>
      {error && <p className="cm-bad" role="alert">{error}</p>}
      <div className="row">
        <BusyButton type="submit" className="btn primary" busy={working !== null} busyLabel={working ?? tx("sending")} label={tx("sendReport")} disabled={!reason} />
        <button type="button" className="btn" onClick={onClose}>{tx("cancel")}</button>
      </div>
    </form>
  );
}

function badgesOf(d: Details): Entry["badges"] {
  const it = d.item!;
  const b: Entry["badges"] = [];
  if (it.featured) b.push("featured");
  if (it.map?.nav && it.map.lsv) b.push("bots");
  else if (it.map?.nav) b.push("nav");
  if (it.health?.verdict === "good") b.push("checked");
  if (d.kind === "mode" && it.mode && it.mode.plugins.length === 0) b.push("data");
  return b;
}

function TrustNote({ trust, listed }: { trust: Trust; listed: boolean }) {
  // a mode that's only tagged on GameBanana: the plain reason, no "Not checked" label
  if (!listed && trust.level === "unreviewed") return <p className="muted small-note" data-testid="cm-not-listed">{trustNote(trust)}</p>;
  const tone = trust.level === "blocked" || trust.level === "unreviewed" ? "bad" : trust.level === "verified" ? "warn" : "ok";
  return (
    <p className={`cm-trustline ${tone}`}>
      <strong>{trustLabel(trust)}.</strong> {trustNote(trust)}
      {!listed && trust.level === "content" ? tx("isntLonerStrikeList") : ""}
    </p>
  );
}

function BotFacts({ d }: { d: Details }) {
  const m = d.item!.map!;
  const h = d.item!.health;
  return (
    <ul className="cm-facts">
      <li>{m.nav ? (m.lsv ? tx("botsKnowMapFirst") : tx("comesBotNavMap")) : tx("noBotNavBots")}</li>
      {m.nav && m.places && <li>{tx("placesNamedBotsCall")}</li>}
      {m.modes.length > 0 && <li><Trans t={tx} k="madeFor" vars={{ join: fmtList(m.modes.map(modeNameOf)) }} /></li>}
      {h && (
        <li>
          <Trans t={tx} k="botSimulationMinBotsStuck" vars={{ minutes: h.minutes, count: h.bots, verdict: h.verdict === "good" ? tx("noRealProblems") : h.verdict === "warn" ? tx("fewThingsWorthLook") : tx("realProblemsFound"), falls: h.falls ? tx("falls", { count: h.falls }) : "", stuckPct: fmtNumber(h.stuckPct, { minimumFractionDigits: 1, maximumFractionDigits: 1 }), coverage: h.coveragePct != null ? tx("botsUsedMap", { coveragePct: Math.round(h.coveragePct) }) : "" }} />
        </li>
      )}
    </ul>
  );
}

/** CP-kind: "Remix": an installed creature copied into your own types (credited), for Creature Studio. */
function RemixCreatureButton({ name, title }: { name: string; title: string }) {
  const toast = useToast();
  const { working, run } = useBusy();
  const go = () =>
    run(tx("remixing"), async () => {
      const r = await remixCreature(name);
      if (r.error) return toast(serverText(r), true);
      toast(serverText(r, "message") || tx("yoursChangeRemix", { name: r.name, title }));
      useNav.getState().go("tools", "creatures");
    });
  if (!name) return null;
  return <BusyButton className="btn" busy={working !== null} busyLabel={working ?? tx("remixing")} label={tx("remix")} onClick={go} />;
}

/** P5: "Remix this map": its editable source as a new project of yours (credited), opened in the editor. */
function RemixButton({ model, id, name }: { model: Model; id: number; name: string }) {
  const toast = useToast();
  const { working, run } = useBusy();
  const go = () =>
    run(tx("remixing"), async () => {
      const r = await remixMap(model, id);
      if (r.error) return toast(serverText(r), true);
      toast(tx("yoursChangeRemixPublishing", { name: r.name, name2: name }));
      useNav.getState().go("tools", "editor");
    });
  return (
    <BusyButton
      className="btn"
      busy={working !== null}
      busyLabel={working ?? tx("remixing")}
      label={tx("remixMap")}
      onClick={go}
    />
  );
}
