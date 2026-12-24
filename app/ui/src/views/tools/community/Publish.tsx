// Publish: package a map, a Game Mode Studio mode or a prefab for GameBanana, then register its
// page so it shows up in Community. Uploading happens on GameBanana's site (it has no upload API);
// the app prepares everything to paste and checks the page afterwards.
//
// The page is one column of numbered steps: what you're publishing, checks (a status list where
// each check says why in one line and has a button that fixes it), details, modes, pictures,
// credits, then the action. After packing: the upload steps, the terms tick and Add to Community.
//
// Other tools hand over a map with go("tools", "community:publish:<map>"), the Game Mode Studio a
// mode with "community:publish:mode:<id>", the prefab library a prefab with "community:publish:prefab:<id>",
// the other studios "community:publish:weapon:|class:|creature:|skin:|drill:<id>". 2.0 (P7): the landing
// lists every kind too, each with what you've made of it.

import { useQuery } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useRef, useState, type ReactNode } from "react";
import { copyText, getJson } from "../../../api";
import { useNav } from "../../../store";
import type { MapInfo } from "../../../types";
import { BusyButton, LoadError, Segmented, useToast } from "../../../ui";
import { errorText, post, useBusy } from "../common/api";
import { Empty, Loading, MapList } from "../common";
import { CreditsPanel } from "./Credits";
import { creatureStatus, lookModel } from "../creatures/creaturesApi";
import { weaponStatus } from "../weapons/weaponsApi";
import { classStatus, modelPath, STOCK_T } from "../classes/classesApi";
import { drawCover } from "./coverCard"; // MCP: the automatic cover card
import { BOT_NOTE, BOT_RATING_INFO } from "../../../games";
import {
  modeReadiness, publish, publishMode, readiness, register, reveal, sizeText, studioGraphs,
  CHANGE_TYPES, type AssetCredit, type ChangeLine, type DrillFacts, type Form, type MapOrigin, type MineState, type Package, type Readiness, type Shot, type SourceProject,
} from "./communityApi";
import { fmtDate, serverList, serverText, tr, Trans, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");

const MAX_SHOTS = 6;
const MAX_SHOT = 8 << 20;
type What = "map" | "mode" | "prefab" | "weapon" | "class" | "creature" | "skin" | "drill";
/** 2.0 (P7): every kind Publish takes, in the landing's order */
const KINDS: What[] = ["map", "mode", "prefab", "weapon", "class", "creature", "skin", "drill"];

export default function Publish({ maps, map, onMap, onDone }: { maps: MapInfo[]; map?: string; onMap: (m: string | undefined) => void; onDone: () => void }) {
  const [what, setWhat] = useState<What>("map");
  if (map?.startsWith("mode:")) return <PublishMode id={map.slice(5)} onBack={() => onMap(undefined)} onDone={onDone} />;
  if (map?.startsWith("prefab:")) return <PublishPrefab id={map.slice(7)} onBack={() => onMap(undefined)} onDone={onDone} />;
  // CP-kind: a creature, handed over by Creature Studio's Share… ("community:publish:creature:<type>")
  if (map?.startsWith("creature:")) return <PublishCreature name={map.slice(9)} onBack={() => useNav.getState().go("tools", "creatures")} onDone={onDone} />;
  // Weapon Studio: a weapon, handed over by its Share button ("community:publish:weapon:<name>")
  // Class Studio: a class, handed over by its Share button ("community:publish:class:<name>")
  if (map?.startsWith("class:")) return <PublishClass name={map.slice(6)} onBack={() => useNav.getState().go("tools", "classes")} onDone={onDone} />;
  // Practice: a drill, handed over by Build a drill's Publish ("community:publish:drill:<id>")
  if (map?.startsWith("drill:")) return <PublishDrill key={map} id={map.slice(6)} onBack={openPracticeBuild} onDone={onDone} />;
  // Skin Studio: a skin, handed over by its Publish button ("community:publish:skin:<id>")
  if (map?.startsWith("skin:")) return <PublishSkin id={map.slice(5)} onBack={() => useNav.getState().go("tools", "skins")} onDone={onDone} />;
  if (map?.startsWith("weapon:")) return <PublishWeapon name={map.slice(7)} onBack={() => useNav.getState().go("tools", "weapons")} onDone={onDone} />;
  if (map) return <PublishMap map={map} onBack={() => onMap(undefined)} onDone={onDone} />;
  return (
    <div className="cm-pub">
      <details className="cm-step panel cm-register-own" data-testid="register-own">
        <summary>{tx("alreadyUploadedAddGamebanana")}</summary>
        <p className="muted small-note">{tx("pageThatsAlreadyGamebanana")}</p>
        <RegisterForm file="" onDone={onDone} />
      </details>
      <Step n={1} title={tx("publishing")}>
        <Segmented label={tx("whatPublish")} values={KINDS} labels={KINDS.map((k) => tx(`kinds.${k}.label`))} current={what} onPick={(v) => setWhat(v as What)} />
        {what === "map" && (
          <>
            <p className="muted small-note">{tx("mapMadeCheckedPacked")}</p>
            <MapList maps={maps} onPick={onMap} placeholder={tx("pickMapPublish")} filter={(m) => m.source !== "stock"} order={mineFirst} none={tx("onlyYourMaps")} note={(m) => (m.nav ? null : tx("noBotNavYet"))} />
          </>
        )}
        {what === "mode" && <ModeList onPick={(id) => onMap(`mode:${id}`)} />}
        {what === "prefab" && <PrefabList onPick={(id) => onMap(`prefab:${id}`)} />}
        {(what === "weapon" || what === "class" || what === "creature" || what === "skin" || what === "drill") && <KindList key={what} kind={what} onPick={(id) => onMap(`${what}:${id}`)} />}
        <p className="muted small-note" data-testid="cm-pub-plugins">{tx("kinds.plugins")}</p>
      </Step>
    </div>
  );
}

/** Maps you added (the map editor's among them) before downloaded ones and a server's */
const mineFirst = (m: MapInfo) => (m.source === "added" ? 0 : 1);

// ---- building blocks ---------------------------------------------------------------------------

function Step({ n, title, note, children, id }: { n: number; title: string; note?: ReactNode; children: ReactNode; id?: string }) {
  return (
    <section className="cm-step panel" id={id} aria-labelledby={`cm-step-${n}`}>
      <header className="cm-step-head">
        <span className="cm-step-n" aria-hidden="true">{n}</span>
        <div>
          <h3 id={`cm-step-${n}`}>{title}</h3>
          {note && <p className="muted small-note">{note}</p>}
        </div>
      </header>
      <div className="cm-step-body">{children}</div>
    </section>
  );
}

type Check = { state: "ok" | "warn" | "bad" | "tip"; title: string; why: string; fix?: { label: string; to: string } };
const MARK = (): Record<Check["state"], [string, string]> => ({ ok: ["✓", tx("doneAlt")], warn: ["!", tx("worthLook")], bad: ["✕", tx("mustFix")], tip: ["·", tx("optional")] });

/** The checks: one line each, with the button that fixes it. */
function Checks({ rows }: { rows: Check[] }) {
  const go = useNav((s) => s.go);
  return (
    <ul className="cm-checks">
      {rows.map((c, i) => (
        // (two checks can share a title: "Requirements" for each file, P5 QA4-G)
        <li key={`${i}:${c.title}`} className={`cm-check ${c.state}`}>
          <span className="cm-check-mark" role="img" aria-label={MARK()[c.state][1]} title={MARK()[c.state][1]}>{MARK()[c.state][0]}</span>
          <span className="cm-check-title">{c.title}</span>
          <span className="cm-check-why muted">{c.why}</span>
          {c.fix ? (
            c.fix.to.startsWith("#") ? (
              <button className="btn small" onClick={() => document.querySelector(c.fix!.to)?.scrollIntoView({ behavior: "smooth", block: "start" })}>{c.fix.label}</button>
            ) : (
              <button className="btn small" onClick={() => go("tools", c.fix!.to)}>{c.fix.label}</button>
            )
          ) : <span />}
        </li>
      ))}
    </ul>
  );
}

function useAuthor(): [string, (v: string) => void, () => void] {
  const [author, setAuthor] = useState(() => {
    try {
      return localStorage.getItem("ls.community.author") ?? "";
    } catch {
      return "";
    }
  });
  const remember = () => {
    try {
      localStorage.setItem("ls.community.author", author.trim());
    } catch {
      /* remembered next time, maybe */
    }
  };
  return [author, setAuthor, remember];
}

function Details({ title, setTitle, author, setAuthor, summary, setSummary, about }: {
  title: string; setTitle: (v: string) => void; author: string; setAuthor: (v: string) => void; summary: string; setSummary: (v: string) => void; about: string;
}) {
  return (
    <div className="cm-grid2">
      <label className="cm-field">
        <span>{tx("name")}</span>
        <input className="search" value={title} maxLength={80} onChange={(e) => setTitle(e.target.value)} placeholder={tx("playersSee")} />
      </label>
      <label className="cm-field">
        <span>{tx("made")}</span>
        <input className="search" value={author} maxLength={40} onChange={(e) => setAuthor(e.target.value)} placeholder={tx("gamebananaName")} />
      </label>
      <label className="cm-field cm-span2">
        <span>{tx("aboutAlt")}</span>
        <textarea className="search" value={summary} maxLength={400} rows={3} onChange={(e) => setSummary(e.target.value)} placeholder={about} />
      </label>
    </div>
  );
}

/** Toggle chips, one per choice (names shown, ids sent). */
function Chips({ choices, picked, onToggle, label }: { choices: { id: string; name: string }[]; picked: string[]; onToggle: (id: string) => void; label: string }) {
  return (
    <div className="cm-chips" role="group" aria-label={label}>
      {choices.map((c) => (
        <button key={c.id} type="button" className="cm-chip-toggle" aria-pressed={picked.includes(c.id)} title={c.id} onClick={() => onToggle(c.id)}>
          {c.name}
        </button>
      ))}
    </div>
  );
}

function Action({ children, note }: { children: ReactNode; note?: ReactNode }) {
  return (
    <div className="cm-action panel">
      {note && <span className="muted small-note">{note}</span>}
      <div className="row">{children}</div>
    </div>
  );
}

function Head({ title, kind, onBack, busy, onRecheck }: { title: string; kind: string; onBack: () => void; busy: boolean; onRecheck: () => void }) {
  return (
    <div className="tl-head cm-pub-head">
      <div className="tl-head-title">
        <h3><Trans t={tx} k="publish" vars={{ title }} /></h3>
        <span className="muted">{kind}</span>
      </div>
      <div className="tl-head-actions">
        <button className="btn" onClick={onBack}>{tx("pickSomethingElse")}</button>
        <BusyButton className="btn" busy={busy} label={tx("checkAgain")} busyLabel={tx("checking")} onClick={onRecheck} />
      </div>
    </div>
  );
}

// ---- lists to pick from ------------------------------------------------------------------------------

/** Your Game Mode Studio modes (remixes included): only the graph is shared, each player's app builds it. */
function ModeList({ onPick }: { onPick: (id: string) => void }) {
  const q = useQuery({ queryKey: ["tools", "community", "studio-graphs"], queryFn: () => studioGraphs(), retry: false });
  if (q.isPending) return <Loading text={tx("loadingModes")} />;
  if (q.data?.error) return <LoadError text={q.data.error} onRetry={() => q.refetch()} />;
  const list = (q.data?.graphs ?? []).filter((g) => !g.damaged && !g.weapon); // (a weapon's logic goes with its weapon)
  if (!list.length)
    return (
      <Empty title={tx("noGameModeStudio")} text={tx("makeOneToolsGame")}>
        <button className="btn" onClick={() => useNav.getState().go("tools", "studio")}>{tx("openGameModeStudio")}</button>
      </Empty>
    );
  return (
    <>
      <p className="muted small-note">{tx("modesGraphSharedPlayers")}</p>
      <ul className="tl-maps">
        {list.map((g) => (
          <li key={g.id}>
            <button className="tl-map" onClick={() => onPick(g.id)}>
              <span className="tl-map-name">{g.name}</span>
              <span className="muted small-note">{g.nodes != null ? tx("nodes", { count: g.nodes }) : ""}</span>
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}

type KindRow = { id: string; name: string; note?: string };
/** 2.0 (P7): what you've made of a kind a studio hands over (weapons, classes, creatures, skins,
 *  drills), from that studio's own list; each opens the same publish page the studio's button does. */
async function kindRows(kind: "weapon" | "class" | "creature" | "skin" | "drill"): Promise<KindRow[]> {
  const fail = (r: unknown) => {
    const e = (r as { error?: string } | null | undefined)?.error;
    if (!r || e) throw new Error(e || tx("kinds.couldntLoad"));
  };
  if (kind === "weapon") {
    const r = await weaponStatus();
    fail(r);
    return (r.weapons ?? []).map((w) => ({ id: w.name, name: w.display || w.name, note: w.summary }));
  }
  if (kind === "class") {
    const r = await classStatus();
    fail(r);
    return (r.classes ?? []).map((c) => ({ id: c.name, name: c.display || c.name, note: c.summary }));
  }
  if (kind === "creature") {
    const r = await creatureStatus();
    fail(r);
    return (r.types ?? []).filter((t) => !t.builtin && t.inFile).map((t) => ({ id: t.name, name: t.display || t.name, note: t.summary }));
  }
  if (kind === "skin") {
    const r = await getJson<{ skins?: { id: string; name: string; weapon: string; earned?: unknown }[]; error?: string }>("/api/tools/skins/list");
    fail(r);
    return (r.skins ?? []).filter((x) => !x.earned).map((x) => ({ id: x.id, name: x.name, note: x.weapon }));
  }
  const r = await getJson<{ drills?: { id: string; name: string; map: string; builtin: boolean }[]; error?: string }>("/api/practice/drills");
  fail(r);
  return (r.drills ?? []).filter((d) => !d.builtin).map((d) => ({ id: d.id, name: d.name, note: d.map }));
}
const KIND_STUDIO: Record<"weapon" | "class" | "creature" | "skin" | "drill", () => void> = {
  weapon: () => useNav.getState().go("tools", "weapons"),
  class: () => useNav.getState().go("tools", "classes"),
  creature: () => useNav.getState().go("tools", "creatures"),
  skin: () => useNav.getState().go("tools", "skins"),
  drill: () => openPracticeBuild(),
};

function KindList({ kind, onPick }: { kind: "weapon" | "class" | "creature" | "skin" | "drill"; onPick: (id: string) => void }) {
  const q = useQuery({ queryKey: ["tools", "community", "kind-list", kind], queryFn: () => kindRows(kind), retry: false });
  if (q.isPending) return <Loading text={tx("kinds.loading")} />;
  if (q.isError) return <LoadError text={errorText(q.error, tx("kinds.couldntLoad"))} onRetry={() => q.refetch()} />;
  const open = <button className="btn" onClick={KIND_STUDIO[kind]}>{tx(`kinds.${kind}.open`)}</button>;
  if (!q.data.length) return <Empty title={tx(`kinds.${kind}.none`)} text={tx(`kinds.${kind}.make`)}>{open}</Empty>;
  return (
    <>
      <p className="muted small-note">{tx(`kinds.${kind}.note`)}</p>
      <ul className="tl-maps" data-testid={`cm-pub-${kind}-list`}>
        {q.data.map((x) => (
          <li key={x.id}>
            <button className="tl-map" onClick={() => onPick(x.id)}>
              <span className="tl-map-name">{x.name}</span>
              {x.note && <span className="muted small-note">{x.note}</span>}
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}

type PrefabRow = { id: string; name: string; builtin: boolean; brushes: number; entities: number };

function PrefabList({ onPick }: { onPick: (id: string) => void }) {
  const q = useQuery({ queryKey: ["tools", "community", "my-prefabs"], queryFn: () => getJson<{ prefabs: PrefabRow[] }>("/api/tools/editor/prefabs"), retry: false });
  if (q.isPending) return <Loading text={tx("loadingPrefabs")} />;
  if (q.isError) return <LoadError text={errorText(q.error, tx("couldntLoadPrefabs"))} onRetry={() => q.refetch()} />;
  const list = (q.data.prefabs ?? []).filter((p) => !p.builtin);
  if (!list.length)
    return (
      <Empty title={tx("noPrefabsOwnYet")} text={tx("mapEditorPickBrushes")}>
        <button className="btn" onClick={() => useNav.getState().go("tools", "editor:prefabs")}>{tx("openMapEditor")}</button>
      </Empty>
    );
  return (
    <>
      <p className="muted small-note">{tx("prefabLibrarySharedPackage")}</p>
      <ul className="tl-maps">
        {list.map((p) => (
          <li key={p.id}>
            <button className="tl-map" onClick={() => onPick(p.id)}>
              <span className="tl-map-name">{p.name}</span>
              <span className="muted small-note">{tx("brushCount", { count: p.brushes })}{p.entities ? tx("entities", { entities: p.entities }) : ""}</span>
            </button>
          </li>
        ))}
      </ul>
    </>
  );
}

/** A GameBanana member id from a profile link (gamebanana.com/members/123456) or the bare number. */
export function memberFrom(text: string): number {
  const t = text.trim().replace(/\/+$/, "");
  const m = /^(?:https?:\/\/)?(?:www\.)?gamebanana\.com\/members\/(\d{1,9})$/i.exec(t) ?? /^(\d{1,9})$/.exec(t);
  const n = m ? Number(m[1]) : 0;
  return n > 0 ? n : 0;
}

/** Shared creatures are named for the publisher's GameBanana account: asked for once, when this
 * computer doesn't know it yet (an earlier registration tells it). */
function MemberField({ known, value, setValue }: { known: number; value: string; setValue: (v: string) => void }) {
  if (known > 0) return null;
  const bad = value.trim() !== "" && !memberFrom(value);
  return (
    <label className="cm-field" data-testid="cm-member">
      <span>{tx("gamebananaProfile")}</span>
      <input className="search" value={value} onChange={(e) => setValue(e.target.value)} placeholder="https://gamebanana.com/members/123456" aria-label={tx("gamebananaProfile")} />
      <span className={bad ? "cs-error small-note" : "muted small-note"}>{bad ? tx("pasteProfileLinkNumber") : tx("creaturesNamedAccountNever")}</span>
    </label>
  );
}

/** The custom creatures a creation brings (packed with it, named for who made it). */
function creatureCheck(r: { creatures?: string[] }): Check | null {
  // (each line translated when the reply has its key: creaturepack.rs summary)
  const list = serverList(r, "creatures");
  if (!list.length) return null;
  return { state: "ok", title: tx("customCreatures"), why: tx("includesNamedNeverClash", { join: list.join(", ") }) };
}

/** The custom weapons a creation brings (your own, packed and named for you) or uses from Community. */
function weaponChecks(own?: string[], shared?: string[]): Check[] {
  const out: Check[] = [];
  if (own?.length) out.push({ state: "ok", title: tx("customWeapons"), why: tx("includesWeaponsNamed", { join: own.join(", ") }) });
  if (shared?.length) out.push({ state: "ok", title: tx("customWeapons"), why: tx("usesSharedWeapons", { join: shared.join(", ") }) });
  return out;
}

// ---- a map ----------------------------------------------------------------------------------------

/** The map's checks as a status list (from the server's readiness), each with its fix. */
function mapChecks(map: string, r: Readiness, maker: string | null): Check[] {
  const rows: Check[] = serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b }));
  const credit = (r.assets ?? []).filter((a) => (a.verdict === "ask" || a.verdict === "no") && !a.permission?.granted);
  const creditNo = credit.some((a) => a.verdict === "no");
  // (by kind, not wording: the bot nav warning also names the map doctor)
  const files = serverList(r, "fileWarnings");
  rows.push(
    files.length
      ? { state: "warn", title: tx("filesTextures"), why: files[0], fix: { label: tx("openMapDoctor"), to: `doctor:${map}` } }
      : { state: "ok", title: tx("filesTextures"), why: tx("everythingMapUsesGame") },
    r.map.nav
      ? { state: "ok", title: tx("botsKnowMap"), why: tx("shipsBotNav") }
      : { state: "warn", title: tx("botsKnowMap"), why: tx("noNavFitsMap"), fix: { label: tx("teachBots"), to: `doctor:${map}` } },
    r.map.lsv
      ? { state: "ok", title: tx("botMapKnowledge"), why: tx("finishedBotsPlayWell") }
      : { state: "tip", title: tx("botMapKnowledge"), why: tx("notFinishedYetRun"), fix: { label: tx("openMapSimulator"), to: `health:${map}` } },
    r.map.places
      ? { state: "ok", title: tx("callouts"), why: tx("placesNamedBotsSay") }
      : { state: "tip", title: tx("callouts"), why: tx("namePlacesBotsCall"), fix: { label: tx("openCallouts"), to: `callouts:${map}` } },
    r.map.overview
      ? { state: "ok", title: tx("radarPicture"), why: tx("shipsOverview") }
      : { state: "tip", title: tx("radarPicture"), why: tx("noOverviewRadarPicture"), fix: { label: tx("openRadarMaker"), to: `radar:${map}` } },
    !r.health
      ? { state: "tip", title: tx("botSimulation"), why: tx("runOneGoodResult"), fix: { label: tx("openMapSimulator"), to: `health:${map}` } }
      : r.health.verdict === "bad"
        ? { state: "warn", title: tx("botSimulation"), why: tx("lastRunFoundReal"), fix: { label: tx("seeReport"), to: `health:${map}` } }
        : { state: "ok", title: tx("botSimulation"), why: tx("lastRun", { date: fmtDate(r.health.when * 1000), verdict: r.health.verdict }) },
    maker !== null
      ? { state: "warn", title: tx("creditsPermissions"), why: maker ? tx("mapSharePermissionCreditBy", { maker }) : tx("mapSharePermissionCredit"), fix: { label: tx("seeCredits"), to: "#cm-credits" } }
      : credit.length
        ? { state: creditNo ? "bad" : "warn", title: tx("creditsPermissions"), why: tx(creditNo ? "creditFilesNotShareable" : "creditFilesAskFirst", { count: credit.length }), fix: { label: tx("seeCredits"), to: "#cm-credits" } }
        : { state: "ok", title: tx("creditsPermissions"), why: tx("everyoneWhoseFilesUses") },
  );
  const cr = creatureCheck(r);
  if (cr) rows.push(cr);
  rows.push(...weaponChecks(r.weapons, r.needsWeapons));
  // the creature-name warnings, by key (shown translated); the English test is for an older app
  const wkeys = ((r as unknown as { warnings_keys?: (string | null)[] }).warnings_keys ?? []);
  const shown = serverList(r, "warnings");
  const NAME_KEYS = ["tools.creaturepack.carriedOf", "tools.creaturepack.carriedSomeone", "tools.creaturepack.sharedAsShort"];
  r.warnings.forEach((x, i) => {
    if (wkeys[i] ? NAME_KEYS.includes(wkeys[i]!) : /can be listed once|the full name is too long/.test(x)) rows.push({ state: "warn", title: tx("creatureNames"), why: shown[i] ?? x });
  });
  return rows;
}

/** Asked when a map may be someone else's: downloaded, added by hand, or its own text names a maker. */
function MadeIt({ origin, maker, mine, setMine, allowed, setAllowed }: { origin: MapOrigin; maker: string; mine: "yes" | "no" | null; setMine: (v: "yes" | "no") => void; allowed: boolean; setAllowed: (v: boolean) => void }) {
  const why =
    origin.kind === "download"
      ? (origin.author ? tx("downloadedFromGbBy", { author: origin.author }) : tx("downloadedFromGb"))
      : origin.named
        ? tx("ownTextSays", { named: origin.named })
        : tx("wasntMadeLonerStrikes");
  return (
    <div className="cm-made-it" data-testid="cm-made-it">
      <b>{tx("makeMap")}</b>
      <p className="muted small-note">{why}</p>
      <Segmented label={tx("makeMap")} values="yes no" labels={[tx("mineYes"), tx("mineNo")].join("|")} current={mine ?? ""} onPick={(v) => setMine(v as "yes" | "no")} />
      {mine === "no" && (
        <label className="cm-wide-check">
          <input type="checkbox" checked={allowed} onChange={(e) => setAllowed(e.target.checked)} /> {maker ? tx("havePermissionOf", { maker }) : tx("haveMakersPermission")}
        </label>
      )}
    </div>
  );
}

/** P5: which editor project is the map's, and whether its editable source goes in the package. */
function SourceStep({ projects, project, setProject, on, setOn }: { projects: SourceProject[]; project: string; setProject: (p: string) => void; on: boolean; setOn: (v: boolean) => void }) {
  const picked = projects.find((p) => p.path === project);
  return (
    <div className="stack-tight cm-source" data-testid="cm-source">
      <label className="cm-wide-check">
        <input type="checkbox" checked={on} onChange={(e) => setOn(e.target.checked)} /> {tx("includeEditableSourceOthers")}
      </label>
      <label className="small-note">
        {tx("mapsProject")}{" "}
        <select value={project} onChange={(e) => setProject(e.target.value)} aria-label={tx("mapsProject")}>
          <option value="">{tx("none")}</option>
          {projects.map((p) => (
            <option key={p.path} value={p.path}>
              {p.name}.lsmap{p.match ? tx("namedLikeMap") : ""}
            </option>
          ))}
        </select>
      </label>
      {!projects.length && <p className="muted small-note">{tx("noMapProjectsEditors")}</p>}
      {on && <p className="muted small-note">{tx("addsSourcePackageProject")}</p>}
      {picked?.remixOf && (
        <p className="small-note">
          <Trans t={tx} k="remixCreditLine" vars={{ name: picked.remixOf.name, author: picked.remixOf.author }} components={{ b: <b /> }} />
        </p>
      )}
    </div>
  );
}

function PublishMap({ map, onBack, onDone }: { map: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready", map], queryFn: ({ signal }) => readiness(map, signal), retry: false });
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [memberText, setMemberText] = useState("");
  const [picked, setPicked] = useState<string[]>([]);
  const [shots, setShots] = useState<Shot[]>([]);
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const { working, run } = useBusy();
  // P5: the map's editor project (its editable source when asked, and a remix's credit)
  const [project, setProject] = useState<string | null>(null);
  const [withSource, setWithSource] = useState(false);
  // your plans for its bots (Tactics): only when asked
  const [withTactics, setWithTactics] = useState(false);
  // a map that may be someone else's (downloaded, added by hand, or its text names a maker)
  const [mine, setMine] = useState<"yes" | "no" | null>(null);
  const [allowed, setAllowed] = useState(false);

  useEffect(() => {
    if (!q.data) return;
    setTitle((t) => t || q.data.ready.title);
    setPicked((p) => (p.length ? p : q.data.suggestedModes));
    setProject((p) => p ?? (q.data.projects ?? []).find((x) => x.match)?.path ?? "");
  }, [q.data]);

  const head = <Head title={map} kind={tx("map")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("checkingAlt", { map })} /></div>;
  if (q.isError) return <div className="cm-pub">{head}<LoadError text={errorText(q.error, tx("couldntCheckMap"))} onRetry={() => q.refetch()} /></div>;
  const r = q.data.ready;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const choices = q.data.modeChoices ?? [];

  const addShots = async (files: FileList | null) => {
    if (!files) return;
    const room = MAX_SHOTS - shots.length;
    const read: Shot[] = [];
    for (const f of Array.from(files).slice(0, Math.max(0, room))) {
      if (!/^image\/(png|jpeg)$/.test(f.type)) {
        toast(tx("isntPngJpegPicture", { name: f.name }), true);
        continue;
      }
      if (f.size > MAX_SHOT) {
        toast(tx("over8Mb", { name: f.name }), true);
        continue;
      }
      const data = await new Promise<string>((ok, bad) => {
        const fr = new FileReader();
        fr.onload = () => ok(String(fr.result));
        fr.onerror = () => bad(fr.error);
        fr.readAsDataURL(f);
      }).catch(() => "");
      if (data) read.push({ name: f.name, data });
    }
    if (files.length > room) toast(tx("mostScreenshots", { MAX_SHOTS }), true);
    setShots((s) => [...s, ...read]);
  };
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await publish(map, { title, summary, author, modes: picked, screenshots: shots, project: project ?? "", source: withSource && !!project, tactics: withTactics && !!r.tactics, member: r.member || memberFrom(memberText) });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  const toggle = (id: string) => setPicked((p) => (p.includes(id) ? p.filter((x) => x !== id) : [...p, id]));
  const origin = q.data.origin;
  const ask = !!origin && (origin.kind !== "editor" || !!origin.named);
  const otherMaker = origin?.author || origin?.named || "";
  const theirs = ask && mine === "no";
  const blocked = r.blockers.length > 0;
  const unanswered = ask && (mine === null || (mine === "no" && !allowed));

  return (
    <div className="cm-pub">
      {head}
      <Step n={1} title={tx("checks")} note={blocked ? tx("fixWhatsMarkedMust") : tx("optionalItemsEarnBadges")}>
        {ask && origin && <MadeIt origin={origin} maker={otherMaker} mine={mine} setMine={setMine} allowed={allowed} setAllowed={setAllowed} />}
        <Checks rows={mapChecks(map, r, theirs ? otherMaker : null)} />
        <p className="muted small-note cm-ships">
          <Trans t={tx} k="inThePackageTheMap" vars={{ nav: r.map.nav ? tx("botNavAlt") : "", knowledge: r.map.lsv ? tx("botMapKnowledgeAlt") : "", files: r.files.length ? tx("fileUses", { count: r.files.length }) : "" }} />
        </p>
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutMap")} />
        {((r.creatures?.length ?? 0) > 0 || (r.weapons?.length ?? 0) > 0) && <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />}
        {!!r.tactics && r.map.nav && (
          <label className="cm-wide-check">
            <input type="checkbox" checked={withTactics} onChange={(e) => setWithTactics(e.target.checked)} /> {tx("includeTactics", { count: r.tactics })}
          </label>
        )}
      </Step>
      <Step n={3} title={tx("gameModesMade")} note={tx("pickedMapsOwnMade")}>
        {choices.length ? <Chips choices={choices} picked={picked} onToggle={toggle} label={tx("gameModes")} /> : <p className="muted small-note">{tx("noModesFoundGame")}</p>}
      </Step>
      <Step n={4} title={tx("screenshots")} note={tx("pngJpegUpMb")}>
        <div className="cm-shots">
          {shots.map((s, i) => (
            <figure key={i}>
              <img src={s.data} alt={s.name} />
              <button type="button" className="btn small" onClick={() => setShots(shots.filter((_, j) => j !== i))} aria-label={tx("removeAlt", { name: s.name })}>{tx("remove")}</button>
            </figure>
          ))}
          {shots.length < MAX_SHOTS && (
            <label className="btn cm-add">
              {tx("addPictures")}
              <input type="file" accept="image/png,image/jpeg" multiple hidden onChange={(e) => { void addShots(e.target.files); e.target.value = ""; }} />
            </label>
          )}
        </div>
      </Step>
      <Step n={5} title={tx("creditsPermissions")} id="cm-credits" note={tx("fileMapShipsCame")}>
        {theirs && (
          <p className="small-note" data-testid="cm-map-maker">
            {otherMaker ? <Trans t={tx} k="mapMakerBy" vars={{ maker: otherMaker }} components={{ b: <b /> }} /> : tx("mapMakerSomeone")}
          </p>
        )}
        {(r.assets ?? []).some((a) => a.source !== "stock" && a.source !== "mine") ? (
          <CreditsPanel assets={r.assets ?? []} onChanged={() => q.refetch()} />
        ) : theirs ? (
          <p className="muted small-note">{tx("otherFilesGamesOwn")}</p>
        ) : ask && mine === null ? (
          <p className="muted small-note">{tx("mapUsesGamesOwn")}</p>
        ) : (
          <p className="muted small-note">{tx("mapOnlyUsesGames")}</p>
        )}
      </Step>
      <Step n={6} title={tx("editableSource")} note={tx("optionalOthersOpenMap")}>
        <SourceStep projects={q.data.projects ?? []} project={project ?? ""} setProject={setProject} on={withSource} setOn={setWithSource} />
      </Step>
      <Action note={blocked ? tx("fixChecksMarkedMust") : unanswered ? (mine === "no" ? tx("tickMakersPermissionFirst") : tx("sayWhetherMadeMap")) : !title.trim() || !author.trim() ? tx("giveNameSayMade") : tx("nextUploadGamebananaAdd")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || unanswered || !title.trim() || !author.trim() || (withSource && !project)} onClick={build} />
      </Action>
    </div>
  );
}

// ---- a game mode ----------------------------------------------------------------------------------

function PublishMode({ id, onBack, onDone }: { id: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-mode", id], queryFn: ({ signal }) => modeReadiness(id, signal), retry: false });
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [memberText, setMemberText] = useState("");
  const [maps, setMaps] = useState("");
  const [bots, setBots] = useState("");
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const { working, run } = useBusy();
  // MCP: screenshots - the automatic cover card, playtest shots (F5 in the game), pictures added
  const [cover, setCover] = useState("");
  const [useCover, setUseCover] = useState(true);
  const [picked, setPicked] = useState<Shot[]>([]);
  const play = useQuery({ queryKey: ["tools", "community", "playtest-shots"], queryFn: () => getJson<{ shots?: (Shot & { map: string; at: number })[]; hint?: string; error?: string }>("/api/tools/community/playtest-shots"), staleTime: 10_000 });
  const tags = [
    ...(q.data?.requirements?.known?.creatures?.length ? [tx("kindCreatures")] : []),
    ...(bots && bots !== "none" ? [tx("botsAlt")] : []),
    ...(q.data?.requirements?.maps?.length ? [tx("mapCount", { count: q.data.requirements.maps.length })] : []),
  ];
  useEffect(() => {
    let gone = false;
    // drawn again whenever the name, the line or the tags change
    const t = setTimeout(() => void drawCover({ name: title, line: summary, tags }).then((d) => !gone && setCover(d)), 250);
    return () => {
      gone = true;
      clearTimeout(t);
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [title, summary, tags.join("|")]);
  const shotsToSend = (): Shot[] => [...(useCover && cover ? [{ name: "cover.png", data: cover }] : []), ...picked].slice(0, MAX_SHOTS);
  const togglePick = (s: Shot) => setPicked((p) => (p.some((x) => x.name === s.name) ? p.filter((x) => x.name !== s.name) : p.length + (useCover ? 1 : 0) >= MAX_SHOTS ? (toast(tx("mostScreenshots", { MAX_SHOTS }), true), p) : [...p, s]));
  const addFiles = async (files: FileList | null) => {
    for (const f of Array.from(files ?? [])) {
      if (!/^image\/(png|jpeg)$/.test(f.type)) {
        toast(tx("isntPngJpegPicture", { name: f.name }), true);
        continue;
      }
      if (f.size > MAX_SHOT) {
        toast(tx("over8Mb", { name: f.name }), true);
        continue;
      }
      const data = await new Promise<string>((ok) => {
        const fr = new FileReader();
        fr.onload = () => ok(String(fr.result));
        fr.onerror = () => ok("");
        fr.readAsDataURL(f);
      });
      if (data) togglePick({ name: f.name, data });
    }
  };
  useEffect(() => {
    if (!q.data) return;
    setTitle((t) => t || q.data.name);
    setSummary((s) => s || q.data.description);
    setBots((b) => b || q.data.botsSuggested || "");
  }, [q.data]);
  const head = <Head title={q.data?.name ?? id} kind={tx("headKind.studioMode")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("checkingMode")} /></div>;
  if (q.isError) return <div className="cm-pub">{head}<LoadError text={errorText(q.error, tx("couldntCheckMode"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  const blocked = r.blockers.length > 0;
  const checks: Check[] = blocked
    ? serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("graphProblems"), why: b, fix: { label: tx("openStudioAlt"), to: `studio:${id}` } }))
    : [{ state: "ok", title: tx("graph"), why: tx("passesStudiosChecksNodes", { count: r.nodes }) }];
  // (MCP: the mode's requirements: what players may not have)
  for (const w of r.requirementWarnings ?? []) checks.push({ state: "warn", title: tx("requirements"), why: w, fix: { label: tx("openStudioAlt"), to: `studio:${id}` } });
  // what players need beyond the game: the package and its page say so (QA4-G F6)
  const nd = r.requirements?.needs;
  if (nd && (nd.componentsPlugin || nd.creatures.length || nd.features.length)) {
    const brain = nd.modeVer && nd.creatureVer ? tx("brainBoth", { bots: nd.modeVer, creatures: nd.creatureVer }) : nd.modeVer ? tx("brainBots", { version: nd.modeVer }) : nd.creatureVer ? tx("brainCreatures", { version: nd.creatureVer }) : "";
    const parts = [nd.componentsPlugin ? tx("lonerStrikesComponents") : "", nd.creatures.length ? tx("needsCreatures", { types: nd.creatures.includes("all") ? tx("waveSpawnersTypes") : nd.creatures.join(", ") }) : "", brain ? tx("needsBrain", { brain, features: nd.features.map((f) => f.name).join("; ") }) : ""].filter(Boolean);
    checks.push({ state: "ok", title: tx("playersNeed"), why: tx("needsPackageReadmePage", { parts: parts.join(", ") }) });
  }
  const cr = creatureCheck(r);
  if (cr) checks.push(cr);
  checks.push(...weaponChecks(r.weapons, r.needsWeapons));
  if (r.remixOf) checks.push({ state: "ok", title: tx("remixCredit"), why: tx("remixPackagePageCredit", { name: r.remixOf.name, part: r.remixOf.author ? ` by ${r.remixOf.author}` : "" }) });
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await publishMode(id, { title, summary, author, maps: maps.split(/[\s,]+/).filter(Boolean), screenshots: shotsToSend(), bots, member: r.member || memberFrom(memberText) });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  return (
    <div className="cm-pub">
      {head}
      <Step n={1} title={tx("checks")}><Checks rows={checks} /></Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutMode")} />
        {((r.creatures?.length ?? 0) > 0 || (r.weapons?.length ?? 0) > 0) && <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />}
      </Step>
      <Step n={3} title={tx("wellBotsPlay")} note={r.botsSuggested ? tx("botRatingSuggested", { info: BOT_RATING_INFO }) : BOT_RATING_INFO}>
        <Chips
          choices={[{ id: "", name: tx("notSaying") }, ...(["great", "ok", "weak", "none"] as const).map((k) => ({ id: k, name: BOT_NOTE[k] }))]}
          picked={[bots]}
          onToggle={setBots}
          label={tx("botRating")}
        />
      </Step>
      <Step n={4} title={tx("mapsMade")} note={tx("optionalMapNamesSeparated")}>
        <input className="search cm-wide-input" value={maps} onChange={(e) => setMaps(e.target.value)} placeholder={tx("deDust2CsOffice")} aria-label={tx("mapsMade")} />
      </Step>
      <Step n={5} title={tx("screenshots")} note={tx("pngJpeg8Mb")}>
        <div className="cm-shots">
          <figure>
            {cover ? <img src={cover} alt={tx("coverCard")} /> : <span className="muted small-note"><span className="spinner" aria-hidden="true" />{tx("drawingCoverCard")}</span>}
            <label className="small-note">
              <input type="checkbox" checked={useCover} onChange={(e) => setUseCover(e.target.checked)} /> {tx("useCoverCardDrawn")}
            </label>
          </figure>
          {picked.filter((p) => !(play.data?.shots ?? []).some((x) => x.name === p.name)).map((p) => (
            <figure key={p.name}>
              <img src={p.data} alt={p.name} />
              <button type="button" className="btn small" onClick={() => togglePick(p)} aria-label={tx("removeAlt", { name: p.name })}>{tx("remove")}</button>
            </figure>
          ))}
          {picked.length + (useCover ? 1 : 0) < MAX_SHOTS && (
            <label className="btn cm-add">
              {tx("addPictures")}
              <input type="file" accept="image/png,image/jpeg" multiple hidden onChange={(e) => { void addFiles(e.target.files); e.target.value = ""; }} />
            </label>
          )}
        </div>
        <h4>{tx("playtests")}</h4>
        {play.isPending ? (
          <p className="muted small-note"><span className="spinner" aria-hidden="true" />{tx("lookingPlaytestScreenshots")}</p>
        ) : (play.data?.shots ?? []).length === 0 ? (
          <p className="muted small-note">{play.data?.error ? serverText(play.data) : play.data?.hint ? serverText(play.data, "hint") : tx("noPlaytestScreenshotsYet")}</p>
        ) : (
          <>
            <p className="muted small-note"><Trans t={tx} k="clickToPick" vars={{ hint: play.data?.hint ? serverText(play.data, "hint") : "" }} /></p>
            <div className="cm-shots">
              {(play.data?.shots ?? []).map((sh) => {
                const on = picked.some((p) => p.name === sh.name);
                return (
                  <figure key={sh.name} className={on ? "cm-shot-on" : undefined}>
                    <button type="button" className="cm-shot-pick" aria-pressed={on} onClick={() => togglePick({ name: sh.name, data: sh.data })} title={`${sh.map}${on ? " (picked)" : ""}`}>
                      <img src={sh.data} alt={tx("playtestScreenshot", { map: sh.map })} />
                    </button>
                    <figcaption className="small-note">{on ? tx("picked") : ""}{sh.map}</figcaption>
                  </figure>
                );
              })}
            </div>
          </>
        )}
      </Step>
      <Action note={blocked ? tx("fixGraphFirst") : !title.trim() || !author.trim() ? tx("giveNameSayMade") : tx("nextUploadGamebananaAdd")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || !title.trim() || !author.trim()} onClick={build} />
      </Action>
    </div>
  );
}

// ---- a prefab -------------------------------------------------------------------------------------

type PrefabReady = { id: string; name: string; description: string; author: string; tags: string[]; brushes: number; entities: number; credits: AssetCredit[]; creatures?: string[]; weapons?: string[]; needsWeapons?: string[]; blockers?: string[]; warnings?: string[]; member?: number };

function PublishPrefab({ id, onBack, onDone }: { id: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-prefab", id], queryFn: () => getJson<PrefabReady & { error?: string }>(`/api/tools/community/publish-prefab/${encodeURIComponent(id)}`), retry: false });
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [memberText, setMemberText] = useState("");
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (!q.data || q.data.error) return;
    setTitle((t) => t || q.data.name);
    setSummary((s) => s || q.data.description);
    if (q.data.author) setAuthor(author || q.data.author);
  }, [q.data]); // eslint-disable-line react-hooks/exhaustive-deps
  const head = <Head title={q.data?.name ?? id.replace(/^mine:/, "")} kind={tx("prefab")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("readingPrefab")} /></div>;
  if (q.isError || q.data.error) return <div className="cm-pub">{head}<LoadError text={q.data?.error ?? errorText(q.error, tx("couldntReadPrefab"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await post<{ package: Package; form: Form }>(`/api/tools/community/publish-prefab/${encodeURIComponent(id)}`, { title, summary, author, modes: [], screenshots: [], member: r.member || memberFrom(memberText) });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  return (
    <div className="cm-pub">
      {head}
      <Step n={1} title={tx("checks")}>
        <Checks rows={[
          { state: "ok", title: tx("prefabAlt"), why: tx("brushesPlainMapGoldsrc", { count: r.brushes, part: r.entities ? tx("entities", { count: r.entities }) : "" }) },
          r.credits.length
            ? { state: "ok", title: tx("credits"), why: tx("creditsSourceModelsTextures", { count: r.credits.length }) }
            : { state: "ok", title: tx("credits"), why: tx("usesGamesOwnFiles") },
          ...(r.blockers ?? []).map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b })),
          ...[creatureCheck(r)].filter((c): c is Check => !!c),
          ...weaponChecks(r.weapons, r.needsWeapons),
          ...serverList(r, "warnings").map((w) => ({ state: "warn" as const, title: tx("creatureNames"), why: w })),
        ]} />
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutPrefab")} />
        {((r.creatures?.length ?? 0) > 0 || (r.weapons?.length ?? 0) > 0) && <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />}
      </Step>
      {r.credits.length > 0 && (
        <Step n={3} title={tx("credits")} note={tx("carriedPackageWhoeverUses")}>
          <ul className="cm-credit-list">
            {r.credits.map((c, i) => (
              <li key={i}><strong>{c.name || tx("files")}</strong> <span className="muted small-note">{c.authors.map((a) => a.name).join(", ")} · {c.files.join(", ")}</span></li>
            ))}
          </ul>
        </Step>
      )}
      <Action note={!title.trim() || !author.trim() ? tx("giveNameSayMade") : tx("nextUploadGamebananasPrefabs")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={!title.trim() || !author.trim()} onClick={build} />
      </Action>
    </div>
  );
}

// ---- a creature (CP-kind) --------------------------------------------------------------------------

const CreaturePreview = lazy(() => import("../creatures/CreaturePreview"));
type CreatureReady = { weapons?: string[]; needsWeapons?: string[]; name: string; includes: string[]; blockers: string[]; remixOf?: { name: string; author: string; gb: number } | null; member?: number; error?: string };

/** One of your creature types, packed under your name with its models and sounds and a picture of it. */
function PublishCreature({ name, onBack, onDone }: { name: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-creature", name], queryFn: () => getJson<CreatureReady>(`/api/tools/community/publish-creature/${encodeURIComponent(name)}`), retry: false });
  const types = useQuery({ queryKey: ["tools", "creatures"], queryFn: ({ signal }) => creatureStatus(signal), retry: false });
  const t = types.data?.types.find((x) => x.name === name);
  const look = useQuery({ queryKey: ["tools", "creatures", "look", t?.model, t?.anim.join(","), t?.attack === "ranged"], queryFn: ({ signal }) => lookModel(t!.model, t!.anim, t!.attack === "ranged", signal), enabled: !!t?.model.trim(), retry: false });
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [picture, setPicture] = useState<string | null>(null);
  const [memberText, setMemberText] = useState("");
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const view = useRef<HTMLDivElement>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (t) {
      setTitle((v) => v || t.display || t.name);
      setSummary((v) => v || types.data?.types.find((x) => x.name === name)?.summary || "");
    }
  }, [t?.name]); // eslint-disable-line react-hooks/exhaustive-deps
  const head = <Head title={t?.display || name} kind={tx("creature")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("readingCreature")} /></div>;
  if (q.isError || q.data.error) return <div className="cm-pub">{head}<LoadError text={q.data?.error ?? errorText(q.error, tx("couldntReadCreature"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  const snap = () => {
    const c = view.current?.querySelector("canvas");
    try {
      const url = c?.toDataURL("image/png");
      if (!url || url.length < 200) return toast(tx("couldntTakePictureWait"), true);
      setPicture(url);
    } catch {
      toast(tx("couldntTakePicture"), true);
    }
  };
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await post<{ package: Package; form: Form }>(`/api/tools/community/publish-creature/${encodeURIComponent(name)}`, { title, summary, author, modes: [], screenshots: [], member: r.member || memberFrom(memberText), preview: { name: "preview.png", data: picture ?? "" } });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  const blocked = r.blockers.length > 0;
  return (
    <div className="cm-pub" data-testid="cm-pub-creature">
      {head}
      <Step n={1} title={tx("checks")}>
        <Checks rows={[
          { state: "ok", title: tx("creatureAlt"), why: tx("sharedUnderGamebananaAccount", { names: serverList(r, "includes").join(", ") || name }) },
          ...serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b })),
          ...weaponChecks(r.weapons, r.needsWeapons),
          ...(r.remixOf ? [{ state: "ok" as const, title: tx("remixCredit"), why: tx("remixPackagePageCredit", { name: r.remixOf.name, part: r.remixOf.author ? ` by ${r.remixOf.author}` : "" }) }] : []),
        ]} />
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutThing")} />
        <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />
      </Step>
      <Step n={3} title={tx("pictureNote")} note={tx("turnGoodAngleTake")}>
        <div className="cm-creature-shot">
          <div ref={view} className="cm-creature-view">
            {look.data?.model ? (
              <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3dView")}</p>}>
                <CreaturePreview look={look.data} skin={t?.skin ?? 0} glow={t?.glow ?? [0, 0, 0]} fallbackGlow={t?.fallback_glow ?? [0, 0, 0]} scale={t?.scale ?? 1} />
              </Suspense>
            ) : look.isFetching ? (
              <p className="muted"><span className="spinner" aria-hidden="true" /> {tx("lookingModel")}</p>
            ) : (
              <p className="muted">{look.data?.modelError ?? tx("noneModelsGameTheres")}</p>
            )}
          </div>
          <div className="cm-creature-pic">
            {picture ? <img src={picture} alt={tx("pictureLabel", { name })} /> : <p className="muted small-note">{tx("noPictureYet")}</p>}
            <button type="button" className="btn small" disabled={!look.data?.model} onClick={snap}>{picture ? tx("takeAgain") : tx("takePictureAlt")}</button>
          </div>
        </div>
      </Step>
      <Action note={blocked ? tx("fixWhatsAboveFirst") : !title.trim() || !author.trim() ? tx("giveNameSayMade") : !(r.member || memberFrom(memberText)) ? tx("addGamebananaProfile") : !picture ? tx("takePicture") : tx("nextUploadGamebananasSkins")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || !title.trim() || !author.trim() || !picture || !(r.member || memberFrom(memberText))} onClick={build} />
      </Action>
    </div>
  );
}

// ---- a weapon (Weapon Studio) ------------------------------------------------------------------------

const WeaponPreview = lazy(() => import("../weapons/WeaponPreview"));
type WeaponReady = { name: string; display: string; includes: string[]; blockers: string[]; remixOf?: { name: string; author: string; gb: number } | null; member?: number; error?: string };

/** One of your custom weapons, packed under your name with its own files and a picture of it. */
function PublishWeapon({ name, onBack, onDone }: { name: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-weapon", name], queryFn: () => getJson<WeaponReady>(`/api/tools/community/publish-weapon/${encodeURIComponent(name)}`), retry: false });
  const st = useQuery({ queryKey: ["tools", "weapons"], queryFn: ({ signal }) => weaponStatus(signal), retry: false });
  const w = st.data?.weapons.find((x) => x.name === name);
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [picture, setPicture] = useState<string | null>(null);
  const [memberText, setMemberText] = useState("");
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const view = useRef<HTMLDivElement>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (w) {
      setTitle((v) => v || w.display || w.name);
      setSummary((v) => v || w.summary || "");
    }
  }, [w?.name]); // eslint-disable-line react-hooks/exhaustive-deps
  const head = <Head title={w?.display || name} kind={tx("weapon")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("readingWeapon")} /></div>;
  if (q.isError || q.data.error) return <div className="cm-pub">{head}<LoadError text={q.data?.error ?? errorText(q.error, tx("couldntReadWeapon"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  const snap = () => {
    const c = view.current?.querySelector("canvas");
    try {
      const url = c?.toDataURL("image/png");
      if (!url || url.length < 200) return toast(tx("couldntTakePictureWait"), true);
      setPicture(url);
    } catch {
      toast(tx("couldntTakePicture"), true);
    }
  };
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await post<{ package: Package; form: Form }>(`/api/tools/community/publish-weapon/${encodeURIComponent(name)}`, { title, summary, author, modes: [], screenshots: [], member: r.member || memberFrom(memberText), preview: { name: "preview.png", data: picture ?? "" } });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  const blocked = r.blockers.length > 0;
  return (
    <div className="cm-pub" data-testid="cm-pub-weapon">
      {head}
      <Step n={1} title={tx("checks")}>
        <Checks rows={[
          { state: "ok", title: tx("weaponAlt"), why: tx("weaponSharedUnder", { files: r.includes.join(", ") || tx("weaponNoOwnFiles") }) },
          ...serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b })),
          ...(r.remixOf ? [{ state: "ok" as const, title: tx("remixCredit"), why: tx("remixPackagePageCredit", { name: r.remixOf.name, part: r.remixOf.author ? ` by ${r.remixOf.author}` : "" }) }] : []),
        ]} />
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutThing")} />
        <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />
      </Step>
      <Step n={3} title={tx("pictureNote")} note={tx("turnGoodAngleTake")}>
        <div className="cm-creature-shot">
          <div ref={view} className="cm-creature-view">
            {w ? (
              <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3dView")}</p>}>
                <WeaponPreview compact w={w} baseName={w.picked.base} />
              </Suspense>
            ) : (
              <p className="muted"><span className="spinner" aria-hidden="true" /> {tx("readingWeapon")}</p>
            )}
          </div>
          <div className="cm-creature-pic">
            {picture ? <img src={picture} alt={tx("pictureLabel", { name })} /> : <p className="muted small-note">{tx("noPictureYet")}</p>}
            <button type="button" className="btn small" disabled={!w} onClick={snap}>{picture ? tx("takeAgain") : tx("takePictureAlt")}</button>
          </div>
        </div>
      </Step>
      <Action note={blocked ? tx("fixWhatsAboveFirst") : !title.trim() || !author.trim() ? tx("giveNameSayMade") : !(r.member || memberFrom(memberText)) ? tx("addGamebananaProfile") : !picture ? tx("takePicture") : tx("nextUploadWeapons")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || !title.trim() || !author.trim() || !picture || !(r.member || memberFrom(memberText))} onClick={build} />
      </Action>
    </div>
  );
}

const ClassPreview = lazy(() => import("../classes/ClassPreview"));
type ClassReady = { name: string; display: string; includes: string[]; weapons?: string[]; declared?: string[]; blockers: string[]; remixOf?: { name: string; author: string; gb: number } | null; member?: number; error?: string };

/** One of your classes, packed under your name with its player models, sounds, the custom
 *  weapons it uses and a picture of its model. */
function PublishClass({ name, onBack, onDone }: { name: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-class", name], queryFn: () => getJson<ClassReady>(`/api/tools/community/publish-class/${encodeURIComponent(name)}`), retry: false });
  const st = useQuery({ queryKey: ["tools", "classes"], queryFn: ({ signal }) => classStatus(signal), retry: false });
  const c = st.data?.classes.find((x) => x.name === name);
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [picture, setPicture] = useState<string | null>(null);
  const [memberText, setMemberText] = useState("");
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const view = useRef<HTMLDivElement>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (c) {
      setTitle((v) => v || c.display || c.name);
      setSummary((v) => v || c.desc || c.summary || "");
    }
  }, [c?.name]); // eslint-disable-line react-hooks/exhaustive-deps
  const head = <Head title={c?.display || name} kind={tx("classKind")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("readingClass")} /></div>;
  if (q.isError || q.data.error) return <div className="cm-pub">{head}<LoadError text={q.data?.error ?? errorText(q.error, tx("couldntReadClass"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  const snap = () => {
    const cv = view.current?.querySelector("canvas");
    try {
      const url = cv?.toDataURL("image/png");
      if (!url || url.length < 200) return toast(tx("couldntTakePictureWait"), true);
      setPicture(url);
    } catch {
      toast(tx("couldntTakePicture"), true);
    }
  };
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await post<{ package: Package; form: Form }>(`/api/tools/community/publish-class/${encodeURIComponent(name)}`, { title, summary, author, modes: [], screenshots: [], member: r.member || memberFrom(memberText), preview: { name: "preview.png", data: picture ?? "" } });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  const blocked = r.blockers.length > 0;
  return (
    <div className="cm-pub" data-testid="cm-pub-class">
      {head}
      <Step n={1} title={tx("checks")}>
        <Checks rows={[
          { state: "ok", title: tx("classKind"), why: tx("classSharedUnder", { files: r.includes.join(", ") || tx("classNoOwnFiles") }) },
          ...weaponChecks(r.weapons, r.declared),
          ...serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b })),
          ...(r.remixOf ? [{ state: "ok" as const, title: tx("remixCredit"), why: tx("remixPackagePageCredit", { name: r.remixOf.name, part: r.remixOf.author ? ` by ${r.remixOf.author}` : "" }) }] : []),
        ]} />
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutThing")} />
        <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />
      </Step>
      <Step n={3} title={tx("pictureNote")} note={tx("turnGoodAngleTake")}>
        <div className="cm-creature-shot">
          <div ref={view} className="cm-creature-view">
            {c ? (
              <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3dView")}</p>}>
                <ClassPreview path={modelPath(c.model || c.model_t || c.model_ct || STOCK_T)} />
              </Suspense>
            ) : st.isError ? (
              <p className="cs-error">{errorText(st.error, tx("couldntReadClass"))}</p>
            ) : (
              <p className="muted"><span className="spinner" aria-hidden="true" /> {tx("readingClass")}</p>
            )}
          </div>
          <div className="cm-creature-pic">
            {picture ? <img src={picture} alt={tx("pictureLabel", { name })} /> : <p className="muted small-note">{tx("noPictureYet")}</p>}
            <button type="button" className="btn small" disabled={!c} onClick={snap}>{picture ? tx("takeAgain") : tx("takePictureAlt")}</button>
          </div>
        </div>
      </Step>
      <Action note={blocked ? tx("fixWhatsAboveFirst") : !title.trim() || !author.trim() ? tx("giveNameSayMade") : !(r.member || memberFrom(memberText)) ? tx("addGamebananaProfile") : !picture ? tx("takePicture") : tx("nextUploadClasses")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || !title.trim() || !author.trim() || !picture || !(r.member || memberFrom(memberText))} onClick={build} />
      </Action>
    </div>
  );
}

// ---- after packing: upload and register --------------------------------------------------------------

function CopyRow({ label, value, long }: { label: string; value: string; long?: boolean }) {
  const toast = useToast();
  return (
    <div className="cm-copy">
      <span className="muted small-note">{label}</span>
      {long ? <textarea readOnly rows={6} value={value} /> : <input readOnly value={value} />}
      <button type="button" className="btn small" onClick={async () => toast((await copyText(value)) ? tx("copied") : tx("couldntCopy"), false)}>{tx("copy")}</button>
    </div>
  );
}

/** Parity A: what to do about a refusal (the app's own page check or the Loner-Strike list's),
 *  in plain words, beside the reason itself. */
export function fixFor(why: string): string | null {
  const w = why.toLowerCase();
  if (/counter-strike 1\.6 section|wrong game|category/.test(w)) return tx("movePageGamebananasCounter");
  if (/software used|lonerstrike|\btag\b/.test(w)) return tx("gamebananasTechnicalTabUnder");
  if (/still checking|checksum yet|try again in a few minutes|didn't answer/.test(w)) return tx("gamebananaHasntFinishedChecking");
  if (/virus check/.test(w)) return tx("gamebananasFileCheckDidnt");
  if (/run code|plugin/.test(w)) return tx("sharedCreationsCantCarry");
  if (/unchanged|loner-strike\.json|the app made|isn't on the page|has no file|file list|entries don't match|same file twice/.test(w)) return tx("uploadZipPublishMade");
  if (/flagged/.test(w)) return tx("gamebananaFlaggedPageSort");
  if (/turned this file down|pulled/.test(w)) return tx("askLonerStrikeDiscord");
  return null;
}

/** Whether a refusal's reason already says what to do (then its fix would say it twice). */
export function saysWhatToDo(why: string): boolean {
  return /\b(try again|then press|add a custom tag|upload (the|it)|move the page|ask in the)\b/i.test(why);
}

function Refused({ why }: { why: string }) {
  // the fix only when it adds something: "still checking ... Try again in a few minutes." is said once
  const fix = saysWhatToDo(why) ? null : fixFor(why);
  return (
    <div className="inline-error cm-refusal">
      <p className="cm-line bad err-text" data-testid="refusal-why"><Trans t={tx} k="notAdded" vars={{ why }} /></p>
      {fix && <p className="small-note" data-testid="refusal-fix">{fix}</p>}
    </div>
  );
}

function Upload({ pkg, form, onDone }: { pkg: Package; form: Form; onDone: () => void }) {
  const toast = useToast();
  const show = async () => {
    const r = await reveal(pkg.file);
    if (r.error) toast(serverText(r), true);
  };
  return (
    <>
      <Step n={1} title={tx("packageReady")} note={tx("filesNote", { file: pkg.file, size: sizeText(pkg.size), count: pkg.contents.length, part: pkg.screenshots.length ? tx("screenshotsBeside", { count: pkg.screenshots.length }) : "" })}>
        {serverList(pkg, "warnings").map((w) => <p key={w} className="cm-line warn">{w}</p>)}
        <div className="row"><button className="btn" onClick={show}>{tx("showFolderAlt")}</button></div>
      </Step>
      {form.update ? (
        <Step n={2} title={tx("updateGamebanana")} note={tx("signFirst")}>
          <ol className="cm-checklist" aria-label={tx("gettingCommunity")} data-testid="cm-update-steps">
            <li><Trans t={tx} k="updateFileStep" vars={{ file: form.file }} components={{ b: <b /> }} /></li>
            <li><Trans t={tx} k="updateChangelogStep" components={{ b: <b /> }} /></li>
            <li><Trans t={tx} k="waitForGamebananaSFile" components={{ b: <b /> }} /></li>
          </ol>
          <div className="row"><a className="btn primary" href={form.update.url} target="_blank" rel="noreferrer">{tx("openYourPage", { name: form.update.name || form.title })}</a></div>
          <div className="cm-copies">
            {form.changelog ? <CopyRow label={tx("changelogBulkAdd")} value={form.changelog} long /> : <p className="muted small-note">{tx("noChangelogLines")}</p>}
            <CopyRow label={tx("description")} value={form.text} long />
          </div>
        </Step>
      ) : (
      <Step n={2} title={tx("uploadGamebanana")} note={tx("signFirst")}>
        <ol className="cm-checklist" aria-label={tx("gettingCommunity")}>
          <li><Trans t={tx} k="uploadStep" vars={{ file: form.file, game: form.game, category: form.category }} components={{ b: <b /> }} /></li>
          <li><Trans t={tx} k="customTagStep" vars={{ value: form.tag.value }} components={{ b: <b /> }} /></li>
          <li><Trans t={tx} k="pasteTheAuthorsCreditsCopy" components={{ b: <b /> }} /></li>
          <li><Trans t={tx} k="waitForGamebananaSFile" components={{ b: <b /> }} /></li>
        </ol>
        <div className="row"><a className="btn primary" href={form.submitUrl} target="_blank" rel="noreferrer">{tx("openGamebananasSubmitPage")}</a></div>
        <div className="cm-copies">
          <CopyRow label={tx("name")} value={form.title} />
          <CopyRow label={tx("description")} value={form.text} long />
          <CopyRow label={tx("customTagValue")} value={form.tag.value} />
          {form.authors && form.authors.length > 0 && <CopyRow label={tx("creditsGamebananasAuthorsModule")} value={form.authors.join("\n")} long />}
        </div>
        <p className="muted small-note">{tx("gamebananasTechnicalTabUnderAlt")} <code>{form.tag.value}</code> {tx("titleCanStayEmpty")}</p>
      </Step>
      )}
      <Step n={3} title={tx("addCommunity")} note={form.update ? tx("updateRegisterAgain") : tx("pastePagesLinkOnce")}>
        <RegisterForm file={pkg.file} onDone={onDone} initialUrl={form.update?.url} />
      </Step>
    </>
  );
}

/** Step 3's form: a GameBanana page's link, the Terms tick and Add to Community; the answers and
 *  their fixes. Also on its own above Publish ("Already uploaded?", `file` empty): for a page made
 *  on another computer or a map that comes with Loner-Strike; the app checks the page and the
 *  Loner-Strike list checks its file. */
function RegisterForm({ file, onDone, initialUrl }: { file: string; onDone: () => void; initialUrl?: string }) {
  const [url, setUrl] = useState(initialUrl ?? "");
  // (terms: registering is where the right to share matters most, so it's a required tick)
  const [agree, setAgree] = useState(false);
  const { working, run } = useBusy();
  const [result, setResult] = useState<{ state: MineState; error?: string | null; copy: string } | null>(null);
  const [studio, setStudio] = useState(false);
  // the app's own check of the page turned it down (the tag, the section, the file): said here
  const [checkErr, setCheckErr] = useState<string | null>(null);

  const send = () =>
    run(tx("busy.checkingThePage"), async () => {
      const r = await register(url.trim(), file);
      setStudio(!!r.studio);
      setCheckErr(null);
      if (r.error && !r.state) {
        // (each answer replaces the last one shown)
        setResult(null);
        if (r.studio) return;
        return setCheckErr(r.error);
      }
      setResult({ state: r.state, error: r.error, copy: r.copy });
    });

  return (
    <>
        <form className="cm-register" onSubmit={(e) => { e.preventDefault(); send(); }}>
          <input value={url} onChange={(e) => setUrl(e.target.value)} placeholder="https://gamebanana.com/mods/…" aria-label={tx("gamebananaLink")} aria-describedby="cm-needs" />
          <p className="muted small-note" id="cm-needs">{tx("needsCounterStrikeSection")}</p>
          <label className="check-row cm-agree">
            <input type="checkbox" checked={agree} onChange={(e) => setAgree(e.target.checked)} required />
            <span><Trans t={tx} k="iHaveTheRightTo" components={{ a: <a href="https://lonerstrike.com/terms" target="_blank" rel="noreferrer" /> }} /></span>
          </label>
          <div className="row">
            <BusyButton type="submit" className="btn primary" busy={working !== null} busyLabel={working ?? tx("checking")} label={tx("addCommunity")} disabled={!url.trim() || !agree} />
          </div>
        </form>
        {checkErr && (
          <div className="cm-result" role="status">
            <Refused why={checkErr} />
          </div>
        )}
        {studio && (
          <div className="cm-result" role="status">
            <p className="cm-line warn" data-testid="register-result">{tx("pluginModesCantShared")}</p>
            <button className="btn primary" onClick={() => useNav.getState().go("tools", "studio")}>{tx("openGameModeStudioAlt")}</button>
          </div>
        )}
        {result && (
          <div className="cm-result" role="status">
            {result.state === "listed" || result.state === "sent" ? (
              <p className="cm-line ok" data-testid="register-result">{tx("listedShowsCommunityWithin")}</p>
            ) : result.state === "pending" ? (
              <p className="cm-line ok" data-testid="register-result">{tx("sentLonerStrikeModerator")}</p>
            ) : result.state === "refused" ? (
              <Refused why={result.error ? serverText(result) : tx("listGaveNoReason")} />
            ) : (
              <>
                <p className="cm-line warn" data-testid="register-result">{tx("pageChecksButLoner")}</p>
                <CopyRow label={tx("entry")} value={result.copy} long />
              </>
            )}
            <button className="btn" onClick={onDone}>{tx("seeYouvePublished")}</button>
          </div>
        )}
    </>
  );
}

// ---- a weapon skin (Skin Studio) -------------------------------------------------------------------

const SkinPreview = lazy(() => import("../skins/SkinPreview"));
type SkinReady = { id: string; name: string; weapon: string; label?: string; textures: number; models: string[]; needs: string[]; blockers: string[]; member?: number; error?: string };

/** One of your skins as a skin file, with a picture of it in 3D. */
function PublishSkin({ id, onBack, onDone }: { id: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-skin", id], queryFn: () => getJson<SkinReady>(`/api/tools/community/publish-skin/${encodeURIComponent(id)}`), retry: false });
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [picture, setPicture] = useState<string | null>(null);
  const [memberText, setMemberText] = useState("");
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const view = useRef<HTMLDivElement>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (q.data?.name) setTitle((v) => v || q.data.name);
  }, [q.data?.name]);
  const head = <Head title={q.data?.name || id} kind={tx("skinKind")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("readingSkin")} /></div>;
  if (q.isError || q.data.error) return <div className="cm-pub">{head}<LoadError text={q.data?.error ?? errorText(q.error, tx("couldntReadSkin"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  // (a skin file without its weapon or lists - an old or hand-edited one - still opens here, said as it is)
  const weapon = r.label || (r.weapon ?? "").replace(/^custom:/, "") || r.name || id;
  const needs = r.needs ?? [];
  const blockers = r.blockers ?? [];
  const snap = () => {
    const c = view.current?.querySelector("canvas");
    try {
      const url = c?.toDataURL("image/png");
      if (!url || url.length < 200) return toast(tx("couldntTakePictureWait"), true);
      setPicture(url);
    } catch {
      toast(tx("couldntTakePicture"), true);
    }
  };
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await post<{ package: Package; form: Form }>(`/api/tools/community/publish-skin/${encodeURIComponent(id)}`, { title, summary, author, modes: [], screenshots: [], member: r.member || memberFrom(memberText), preview: { name: "preview.png", data: picture ?? "" } });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  const blocked = blockers.length > 0;
  return (
    <div className="cm-pub" data-testid="cm-pub-skin">
      {head}
      <Step n={1} title={tx("checks")}>
        <Checks rows={[
          { state: "ok", title: tx("skinKind"), why: tx("skinSharedAs", { textures: tr("skins:changedCount", { count: r.textures ?? 0 }).replace(/\.$/, ""), weapon }) },
          ...needs.map((n) => ({ state: "ok" as const, title: tx("skinKind"), why: tx("skinNeeds", { weapon: n }) })),
          ...serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b })),
        ]} />
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutThing")} />
        <MemberField known={r.member ?? 0} value={memberText} setValue={setMemberText} />
      </Step>
      <Step n={3} title={tx("pictureNote")} note={tx("turnGoodAngleTake")}>
        <div className="cm-creature-shot">
          <div ref={view} className="cm-creature-view">
            <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3dView")}</p>}>
              <SkinPreview id={id} />
            </Suspense>
          </div>
          <div className="cm-creature-pic">
            {picture ? <img src={picture} alt={tx("pictureLabel", { name: title || id })} /> : <p className="muted small-note">{tx("noPictureYet")}</p>}
            <button type="button" className="btn small" onClick={snap}>{picture ? tx("takeAgain") : tx("takePictureAlt")}</button>
          </div>
        </div>
      </Step>
      <Action note={blocked ? tx("fixWhatsAboveFirst") : !title.trim() || !author.trim() ? tx("giveNameSayMade") : !(r.member || memberFrom(memberText)) ? tx("addGamebananaProfile") : !picture ? tx("takePicture") : tx("nextUploadSkins")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || !title.trim() || !author.trim() || !picture || !(r.member || memberFrom(memberText))} onClick={build} />
      </Action>
    </div>
  );
}

// ---- a practice drill (Practice > Build a drill) ----------------------------------------------------

type DrillReady = {
  id: string; name: string; description: string; kind: string; map: string; author: string; bots: number; spawns: number; plants: number; spots: number;
  needsMap: string | null; mapOnCommunity: boolean; blockers: string[]; warnings: string[]; member?: number;
  /** published before from this computer: this is an update of that page */
  update: { url: string; gb: number; name: string } | null;
  error?: string;
};

/** Practice opened on Build a drill (the drill's Back) */
function openPracticeBuild() {
  try {
    localStorage.setItem("ls.practice.mode", "build");
  } catch {
    /* (private window: Practice opens on its first tab) */
  }
  useNav.getState().go("practice");
}

/** PNG or JPEG files picked for screenshots, read as data URLs (what doesn't fit is said). */
async function readShots(files: FileList | null, room: number, toast: (m: string, bad?: boolean) => void): Promise<Shot[]> {
  if (!files) return [];
  const read: Shot[] = [];
  for (const f of Array.from(files).slice(0, Math.max(0, room))) {
    if (!/^image\/(png|jpeg)$/.test(f.type)) {
      toast(tx("isntPngJpegPicture", { name: f.name }), true);
      continue;
    }
    if (f.size > MAX_SHOT) {
      toast(tx("over8Mb", { name: f.name }), true);
      continue;
    }
    const data = await new Promise<string>((ok, bad) => {
      const fr = new FileReader();
      fr.onload = () => ok(String(fr.result));
      fr.onerror = () => bad(fr.error);
      fr.readAsDataURL(f);
    }).catch(() => "");
    if (data) read.push({ name: f.name, data });
  }
  if (files.length > room) toast(tx("mostScreenshots", { MAX_SHOTS }), true);
  return read;
}

/** One of your practice drills as a drill file; an update of one published before gets its
 *  changelog for GameBanana's Bulk Add. */
function PublishDrill({ id, onBack, onDone }: { id: string; onBack: () => void; onDone: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "community", "ready-drill", id], queryFn: () => getJson<DrillReady>(`/api/tools/community/publish-drill/${encodeURIComponent(id)}`), retry: false });
  const [title, setTitle] = useState("");
  const [summary, setSummary] = useState("");
  const [author, setAuthor, remember] = useAuthor();
  const [shots, setShots] = useState<Shot[]>([]);
  const [changes, setChanges] = useState<ChangeLine[]>([{ text: "", type: "Improvement" }]);
  const [done, setDone] = useState<{ pkg: Package; form: Form } | null>(null);
  const { working, run } = useBusy();
  useEffect(() => {
    if (q.data?.name) setTitle((v) => v || q.data.update?.name || q.data.name);
    if (q.data?.description) setSummary((v) => v || q.data.description);
  }, [q.data?.name, q.data?.description, q.data?.update?.name]);
  const head = <Head title={q.data?.name || id} kind={tx("drillKind")} onBack={onBack} busy={q.isFetching} onRecheck={() => q.refetch()} />;
  if (q.isPending) return <div className="cm-pub">{head}<Loading text={tx("readingDrill")} /></div>;
  if (q.isError || q.data.error) return <div className="cm-pub">{head}<LoadError text={q.data?.error ? serverText(q.data) : errorText(q.error, tx("couldntReadDrill"))} onRetry={() => q.refetch()} /></div>;
  if (done) return <div className="cm-pub">{head}<Upload pkg={done.pkg} form={done.form} onDone={onDone} /></div>;
  const r = q.data;
  const facts: DrillFacts = { kind: r.kind, map: r.map, spots: r.spots };
  const where = facts.map === "*" ? tr("practice:anyMap") : facts.map;
  const lines = changes.filter((c) => c.text.trim());
  const build = () =>
    run(tx("packing"), async () => {
      remember();
      const res = await post<{ package: Package; form: Form }>(`/api/tools/community/publish-drill/${encodeURIComponent(id)}`, { title, summary, author, modes: [], screenshots: shots, member: r.member ?? 0, changelog: r.update ? lines : [] });
      if (res.error) return toast(serverText(res), true);
      setDone({ pkg: res.package, form: res.form });
    });
  const blocked = r.blockers.length > 0;
  const setLine = (i: number, c: Partial<ChangeLine>) => setChanges((all) => all.map((x, j) => (j === i ? { ...x, ...c } : x)));
  return (
    <div className="cm-pub" data-testid="cm-pub-drill">
      {head}
      <Step n={1} title={tx("checks")}>
        <Checks rows={[
          { state: "ok", title: tx("drillKind"), why: tx("drillSharedAs", { kind: tr(`practice:kind.${r.kind}`), map: where, count: r.spots }) },
          r.needsMap
            ? { state: r.mapOnCommunity ? "ok" : "warn", title: tx("drillMap"), why: r.mapOnCommunity ? tx("drillNeedsMapListed", { map: r.needsMap }) : serverList(r, "warnings")[0] ?? tx("drillNeedsMapMissing", { map: r.needsMap }) }
            : { state: "ok", title: tx("drillMap"), why: facts.map === "*" ? tx("drillAnyMap") : tx("drillStockMap", { map: facts.map }) },
          ...(r.update ? [{ state: "tip" as const, title: tx("drillUpdate"), why: tx("drillUpdateOf", { name: r.update.name }) }] : []),
          ...serverList(r, "blockers").map((b) => ({ state: "bad" as const, title: tx("cantPublishYet"), why: b })),
        ]} />
      </Step>
      <Step n={2} title={tx("details")}>
        <Details title={title} setTitle={setTitle} author={author} setAuthor={setAuthor} summary={summary} setSummary={setSummary} about={tx("aboutThing")} />
      </Step>
      <Step n={3} title={tx("screenshots")} note={tx("drillScreenshotsNote")}>
        <div className="cm-shots">
          {shots.map((s, i) => (
            <figure key={i}>
              <img src={s.data} alt={s.name} />
              <button type="button" className="btn small" onClick={() => setShots(shots.filter((_, j) => j !== i))} aria-label={tx("removeAlt", { name: s.name })}>{tx("remove")}</button>
            </figure>
          ))}
          {shots.length < MAX_SHOTS && (
            <label className="btn cm-add">
              {tx("addPictures")}
              <input type="file" accept="image/png,image/jpeg" multiple hidden onChange={(e) => { const f = e.target.files; e.target.value = ""; void readShots(f, MAX_SHOTS - shots.length, toast).then((more) => setShots((x) => [...x, ...more])); }} />
            </label>
          )}
        </div>
      </Step>
      {r.update && (
        <Step n={4} title={tx("changelog")} note={tx("changelogNote")}>
          <ul className="cm-changelog" data-testid="cm-changelog">
            {changes.map((c, i) => (
              <li key={i} className="row">
                <input className="search" value={c.text} maxLength={200} placeholder={tx("changelogPlaceholder")} aria-label={tx("changelogLine", { n: i + 1 })} onChange={(e) => setLine(i, { text: e.target.value })} />
                <select value={c.type} aria-label={tx("changelogType")} onChange={(e) => setLine(i, { type: e.target.value as ChangeLine["type"] })}>
                  {CHANGE_TYPES.map((t) => <option key={t} value={t}>{tx(`changeType.${t}`)}</option>)}
                </select>
                {changes.length > 1 && <button type="button" className="btn small" onClick={() => setChanges((all) => all.filter((_, j) => j !== i))} aria-label={tx("removeAlt", { name: c.text || String(i + 1) })}>{tx("remove")}</button>}
              </li>
            ))}
          </ul>
          {changes.length < 30 && <button type="button" className="btn small" onClick={() => setChanges((all) => [...all, { text: "", type: "Improvement" }])}>{tx("addChangelogLine")}</button>}
          <p className="muted small-note">{tx("changelogCommas")}</p>
        </Step>
      )}
      <Action note={blocked ? tx("fixWhatsAboveFirst") : !title.trim() || !author.trim() ? tx("giveNameSayMade") : r.update ? (lines.length ? tx("nextUpdateDrill") : tx("sayWhatChanged")) : tx("nextUploadDrills")}>
        <BusyButton className="btn primary" busy={working !== null} busyLabel={working ?? tx("packing")} label={tx("makePackage")} disabled={blocked || !title.trim() || !author.trim() || (!!r.update && !lines.length)} onClick={build} />
      </Action>
    </div>
  );
}
