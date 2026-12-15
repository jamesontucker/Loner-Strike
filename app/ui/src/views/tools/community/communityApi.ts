// Community creations' server side (tools/community.rs). Files live on GameBanana; the
// Loner-Strike index adds modes, bot readiness, bot simulation results and trust.

import { fmtDate, fmtList, fmtNumber, hasText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "community");
import { get, post, tryGet } from "../common/api";

export type Kind = "map" | "mode" | "prefab" | "spray" | "texture" | "creature" | "weapon" | "class" | "skin" | "drill" | "other";
/** Practice: a shared drill's kind, the map it's made for ("*" any map) and its spots */
export type DrillFacts = { kind: string; map: string; spots: number };
export type Model = "Mod" | "Spray";

export type Trust = {
  level: "content" | "data" | "reviewed" | "verified" | "unreviewed" | "blocked";
  label: string;
  allowed: boolean;
  confirm: string | null;
  note: string;
  /** which case of the trust rules (pulled, content, notListed, settingsOnly, settingsRisky,
   *  plugins): label and note are shown by it in the app's language (trustLabel, trustNote) */
  id?: string;
  /** what a mode does beyond its own game, in English ("Runs server commands"); shown by
   *  riskCodes in the app's language (riskName) */
  risks?: string[];
  /** the same as codes: sent back with the yes, so the install is bound to what was shown */
  riskCodes?: string[];
};

// what a mode does beyond its own game (community.rs RISKS), by code: community:risk.*
const riskKey = (code: string) => code.replace(/_(\w)/g, (_, c: string) => c.toUpperCase());
/** A risk badge in the app's language ("Runs server commands"); the English when the code is new. */
export const riskName = (code: string, en = code) => (hasText(`community:risk.${riskKey(code)}`) ? tr(`community:risk.${riskKey(code)}`) : en);
/** The question before installing a mode that does these (the app's own words are English). */
export function riskQuestion(codes: string[], differs: boolean, logic = false): string {
  const known = codes.filter((c) => hasText(`community:risk.inline.${riskKey(c)}`));
  const list = fmtList(known.map((c) => tr(`community:risk.inline.${riskKey(c)}`)));
  // (custom weapons' logic graphs in a map, creature or weapon package: their own words)
  if (logic) return tr(differs ? "community:risk.logicQuestionDiffers" : "community:risk.logicQuestion", { list });
  return tr(differs ? "community:risk.questionDiffers" : "community:risk.question", { list });
}
/** A trust case's label and note in the app's language (the backend's English for a case it doesn't know). */
export const trustLabel = (t: Trust) => (t.id && hasText(`community:trust.${t.id}.label`) ? tr(`community:trust.${t.id}.label`) : t.label);
export const trustNote = (t: Trust) => (t.id && hasText(`community:trust.${t.id}.note`) ? tr(`community:trust.${t.id}.note`) : t.note);
/** The question a trust asks before installing, in the app's language. */
export const trustConfirm = (t: Trust) => (t.confirm && t.riskCodes?.length ? riskQuestion(t.riskCodes, false, t.id === "contentRisky") : t.confirm);

export type Badge = "featured" | "bots" | "nav" | "checked" | "data";

export type Entry = {
  /** how many shared creatures it brings */
  creatures?: number;
  model: Model;
  id: number;
  key: string;
  kind: Kind;
  name: string;
  author: string;
  summary: string;
  category: string;
  image: string | null;
  likes: number;
  added: number;
  updated: number;
  /** in Loner-Strike's index (else only tagged on GameBanana) */
  listed: boolean;
  map: string | null;
  modes: string[];
  /** the map is already in your game */
  have: boolean;
  badges: Badge[];
  /** game modes: how well bots play it (the app's own scale), "" not said */
  bots: "" | "great" | "ok" | "weak" | "none";
  trust: Trust;
  canTry: boolean;
  url: string;
  /** the games it's made for ("cstrike", "czero"; empty: not said), and whether that's only the
   *  other game (P5, QA4-G F5) */
  games?: string[];
  otherGame?: boolean;
  /** Skin Studio: the weapon (or player model, or hands) a skin is for */
  skin?: { weapon: string; label: string } | null;
  /** Practice: a drill's kind, map and spots */
  drill?: DrillFacts | null;
};

export type Browse = {
  items: Entry[];
  /** the weapons the weapon skins found are for, with how many (before the weapon filter) */
  skinWeapons?: { weapon: string; label: string; count: number }[];
  index: "live" | "cached" | "none" | "newer";
  gamebanana: "live" | "cached" | "offline";
  indexUpdated: number;
  tag: string;
};

export type MapMeta = { name: string; bspSize: number; bspSha256: string; modes: string[]; nav: boolean; places: boolean; lsv: boolean; res: boolean; overview: boolean };
export type HealthMeta = { verdict: "good" | "warn" | "bad" | string; when: number; mode: string; minutes: number; bots: number; stuckPct: number; falls: number; killsPerBotMin: number; coveragePct: number | null };
export type PluginMeta = { file: string; sha256: string; source: string };
export type ModeMeta = { id: string; plugins: PluginMeta[]; review: "none" | "verified" | "reviewed"; maps: string[] };
export type Item = {
  kind: Kind; model: Model; gb: number; file: number; md5: string; name: string; author: string; summary: string; games: string[];
  map: MapMeta | null; mode: ModeMeta | null; health: HealthMeta | null; screenshots: string[]; tags: string[]; featured: boolean;
  added: number; updated: number; status: "listed" | "hidden" | "revoked";
  /** P5: a map shipped with its editable source (it can be remixed) */
  source?: boolean;
  /** the shared creatures it brings (creatures/creatures.ini in its package) */
  creatures?: { name: string; model: boolean; sounds: number }[];
  /** Weapon Studio: the shared weapons it brings (weapons/weapons.ini in its package) */
  weapons?: { name: string; model: boolean; sounds: number }[];
  /** Weapon Studio: shared weapons it uses that come from Community on their own */
  needsWeapons?: string[];
  /** Practice: a drill's kind, map and spots */
  drill?: DrillFacts;
};

/** A shared custom weapon a creation uses: whether this game has it and the Community weapon that brings it. */
export type WeaponNeed = { name: string; have: boolean; item: (NeedLink & { author?: string }) | null };
/** Asked before installing: the custom weapons it uses that this game doesn't have (note: the weapon's own trust question). */
/** A shared weapon (or Class Studio class: kind "class") a creation uses that this game lacks. */
export type WeaponAsk = { name: string; kind?: "weapon" | "class" | "creature"; item: (NeedLink & { author?: string }) | null; note?: string | null };

export type GbFile = { id: number; file: string; size: number; added: number; md5: string; clean: boolean; supported: boolean };

export type InstalledInfo = { key: string; file: number; installed: number; maps: string[]; mode: string; prefabs: string[]; update: number | null };

export type Details = {
  model: Model; id: number; kind: Kind; name: string; author: string; category: string; text: string; images: string[];
  files: GbFile[]; url: string; tagged: boolean; likes: number; downloads: number; item: Item | null; trust: Trust;
  canTry: boolean; why: string | null; have: boolean; installed: InstalledInfo | null;
  /** made for the other game only: what's asked before it installs (P5) */
  otherGame?: string | null;
  /** a mode's "Plays on" and "Needs" (its requirements), each with whether you have it */
  needs?: Needs | null;
  /** the shared custom weapons it uses (Weapon Studio), each with whether you have it */
  needsWeapons?: WeaponNeed[] | null;
};

export type NeedLink = { model: Model; id: number; name: string };
export type Needs = {
  defaultMap: string | null;
  maps: { name: string; have: boolean; base: boolean; item: NeedLink | null }[];
  content: { path: string; kind: string; have: boolean; link: NeedLink | null }[];
  /** components, creatures and bot-brain features, each with whether this computer has them (QA4-G F6) */
  brain?: BrainNeeds;
};
export type BrainFeature = { id: string; name: string; brain: "mode" | "creature"; ver: number; have?: boolean };
export type BrainNeeds = {
  componentsPlugin: boolean; components: string[]; creatures: string[]; creaturesHave?: boolean; modeVer: number; creatureVer: number;
  features: BrainFeature[];
  /** this computer's bot brain (none: no game set up) */
  here?: { modeVer: number; creatureVer: number } | null;
};

export type Author = { name: string; role: string; url: string };
export type CreditAsset = {
  rel: string; sha256: string; source: "stock" | "gamebanana" | "community" | "mine" | "manual" | "unknown"; page: string; name: string;
  authors: Author[]; checklist: Record<string, string>; ported: string; verdict: "ok" | "ask" | "no" | "none"; why: string;
  permission: { granted: boolean; note: string; date: number; authors: Author[]; page: string } | null;
};
export type AssetCredit = { files: string[]; page: string; name: string; authors: Author[]; permission: string; note: string };
export type Readiness = {
  blockers: string[]; warnings: string[]; tips: string[]; map: MapMeta; health: HealthMeta | null; files: string[]; title: string; game: string;
  assets: CreditAsset[]; credits: AssetCredit[];
  /** custom creatures it brings: "runner_x (with its model)" */
  creatures?: string[];
  /** your custom weapons it brings (packed, named for your account) */
  weapons?: string[];
  /** shared custom weapons it uses (fetched from Community on install) */
  needsWeapons?: string[];
  /** how many plans you made for its bots (Tactics) */
  tactics?: number;
  /** the publisher's GameBanana member id this computer knows (0: ask for the profile link) */
  member?: number;
  /** the warnings about the map's own files and textures (also in warnings) */
  fileWarnings?: string[];
};
/** Who made a map, as far as the app can tell: made in the map editor, downloaded from GameBanana
 *  (author: that page's), or added by hand; named: a maker its own text names ("Map by Dewolt") */
export type MapOrigin = { kind: "editor" | "download" | "added"; author: string | null; named: string | null };
export const notePermission = (b: { key: string; granted: boolean; note: string; authors?: Author[]; page?: string }) =>
  post<{ ok: boolean }>(`/api/tools/credits/${b.authors ? "manual" : "permission"}`, b);

export type Package = {
  file: string; size: number; md5: string; sha256: string; contents: string[]; screenshots: string[]; item: Item; warnings: string[];
};

export type Form = {
  submitUrl: string; game: string; category: string; title: string; text: string; tag: { title: string; value: string }; file: string; md5: string;
  /** rows for GameBanana's Credits module */
  credits?: { group: string; name: string; role: string; url: string }[];
  /** GameBanana's Authors module: "<name> — <role>", one line per person, the publisher first */
  authors?: string[];
  /** published before from this computer (same permanent id): an update of that page */
  update?: { url: string; gb: number; model: Model; name: string } | null;
  /** an update's changelog for GameBanana's Add Update, Bulk Add: "<change>, <type>" per line */
  changelog?: string;
};

/** GameBanana's changelog types (community.rs CHANGE_TYPES) */
export const CHANGE_TYPES = ["Feature", "Improvement", "Bugfix", "Addition", "Adjustment", "Tweak", "Removal", "Optimization", "Overhaul", "Refactor", "Amendment"] as const;
export type ChangeLine = { text: string; type: (typeof CHANGE_TYPES)[number] };

/** listed / pending (a moderator looks first) / refused (error says why) / waiting (not sent yet); "sent" from older versions */
export type MineState = "listed" | "pending" | "refused" | "waiting" | "sent";
export type Mine = { item: Item; url: string; state: MineState; when: number; error?: string };
export type PackageRow = { file: string; name: string; size: number; md5: string; made: number; map: string | null };

const base = "/api/tools/community";

/** `weapon`: weapon skins for one weapon (a Browse skinWeapons entry's weapon); "" all */
export const browse = (kind: string, q: string, sort: string, refresh = false, signal?: AbortSignal, weapon = "") =>
  get<Browse>(`${base}/browse?kind=${encodeURIComponent(kind)}&q=${encodeURIComponent(q)}&sort=${encodeURIComponent(sort)}${weapon ? `&weapon=${encodeURIComponent(weapon)}` : ""}${refresh ? "&refresh=1" : ""}`, signal);

export const details = (model: Model, id: number, signal?: AbortSignal) => get<Details>(`${base}/item/${model.toLowerCase()}/${id}`, signal);

/** Try it / Get. `withWeapons`: the shared custom weapons it uses that aren't here: true gets them
 *  from Community first, false installs without them, undefined asks (askWeapons). */
export const tryIt = (model: Model, id: number, confirmed: boolean, file?: number, risks?: string[], withWeapons?: boolean) =>
  post<{ ok: boolean; job: string; section: string; map: string | null; kind?: "prefab" | "mode" | "creature" | "weapon" | "class" | "skin" | "drill"; skin?: string; drill?: string; missingMap?: string | null; types?: string[]; message?: string; prefabs?: string[]; wads?: string[]; mode?: string; name?: string; needsConfirm?: string; risks?: string[]; riskCodes?: string[]; differs?: boolean; logic?: boolean; askWeapons?: WeaponAsk[]; question?: string; weaponsAdded?: string[]; missingWeapons?: string[]; weapons?: string[]; creatures?: string[] }>(`${base}/try`, { model, id, confirmed, ...(file ? { file } : {}), ...(risks ? { risks } : {}), ...(withWeapons !== undefined ? { withWeapons } : {}) });

export const readiness = (map: string, signal?: AbortSignal) =>
  get<{ ready: Readiness; suggestedModes: string[]; modeChoices?: { id: string; name: string; uid: string; studio: boolean }[]; tag: string; projects?: SourceProject[]; origin?: MapOrigin }>(`${base}/publish/${encodeURIComponent(map)}`, signal);

/** P5: an editor project that can be a map's editable source (`match`: named like the map). */
export type SourceProject = { path: string; name: string; match: boolean; remixOf?: { gb: number; name: string; author: string } | null };

export type Shot = { name: string; data: string };
export const publish = (map: string, body: { title: string; summary: string; author: string; modes: string[]; screenshots: Shot[]; project?: string; source?: boolean; tactics?: boolean; member?: number }) =>
  post<{ package: Package; form: Form }>(`${base}/publish/${encodeURIComponent(map)}`, body);

/** P5: "Remix this map": the map's editable source as a new project, opened in the editor. */
export const remixMap = (model: Model, id: number) => post<{ ok: boolean; path: string; name: string; error?: string }>(`${base}/remix-map`, { model, id });

export const register = (url: string, file: string) =>
  post<{ ok: boolean; state: MineState; error?: string | null; item: Item; copy: string; studio?: boolean }>(`${base}/register`, { url, file });

export type ReportReason = "broken" | "malware" | "stolen" | "offensive" | "not-loner-strike" | "other";
export const REPORT_REASONS = (): { id: ReportReason; label: string }[] => ([
  { id: "broken", label: tx("doesntWorkCrashesMissing") },
  { id: "malware", label: tx("looksHarmfulMalwareSomething") },
  { id: "stolen", label: tx("someoneElsesWork") },
  { id: "offensive", label: tx("offensiveInappropriate") },
  { id: "not-loner-strike", label: tx("isntLonerStrikeCreation") },
  { id: "other", label: tx("somethingElse") },
]);
export const NOTE_MAX = 500;
/** Sends a report to the Loner-Strike moderators: the page, a reason and an optional note, nothing about you. */
export const report = (model: Model, id: number, reason: ReportReason, note: string) => post<{ ok: boolean }>(`${base}/report`, { model, id, reason, note });

export const mine = (signal?: AbortSignal) => get<{ mine: Mine[]; packages: PackageRow[] }>(`${base}/mine`, signal);

export const reveal = (file: string) => post<{ ok: boolean }>(`${base}/reveal`, { file });

export type StartMode = { id: string; name: string };
export const startModes = () => tryGet<{ modes: StartMode[] }>("/api/app/start-options");

/** Starts the game on a map with bots (optionally in a mode), like the Play page does. */
export const launch = (map: string | null, mode?: string) => post<{ ok?: boolean }>("/api/app/launch", { ...(map ? { map } : {}), ...(mode ? { mode } : {}) });

// ---- the library (tools/communitylib.rs): what's installed from Community ----

export type Credit = { model: Model; gb: number; name: string; author: string };
export type Installed = {
  key: string; kind: Kind; model: Model; gb: number; file: number; md5: string; name: string; author: string; game: string; section: string;
  maps: string[]; prefabs: string[]; mode: string; installed: number; url: string; update: number | null; pulled: boolean; gone?: string | null; remixOf: Credit | null;
  /** a newer file waiting for the map or mode to be free */
  pending: number; previousFile: number; canGoBack: boolean;
  /** a map that comes with Loner-Strike: Remove only forgets the Community record */
  builtin?: boolean;
};
export type { Chip } from "./chip";
import type { Chip } from "./chip";
export type Library = { items: Installed[]; maps: Record<string, Chip>; modes: Record<string, Chip>; prefabs: Record<string, Chip>; pages: Record<string, Chip>; updates: number; waiting: number };

export const library = (signal?: AbortSignal) => get<Library>(`${base}/library`, signal);
export const uninstall = (key: string) => post<{ ok: boolean; removed: string[]; kept?: string[] }>(`${base}/uninstall`, { key });
export const update = (key: string) => post<{ ok: boolean; job?: string; kind?: string; state?: "waiting" | "installing" | "done"; message?: string }>(`${base}/update`, { key });
export const updateAll = () => post<{ ok: boolean; updates: { key: string; name: string; result: { state?: string } | null; error: string | null }[] }>(`${base}/update-all`, {});
export const goBack = (key: string) => post<{ ok: boolean; state?: string; job?: string }>(`${base}/go-back`, { key });
export type UpdateNote = { title: string; version: string; date: number; text: string; changes: { cat: string; text: string }[] };
export const updateNotes = (model: Model, id: number, signal?: AbortSignal) => get<{ notes: UpdateNote[] }>(`${base}/notes/${model.toLowerCase()}/${id}`, signal);
export const remix = (key: string) => post<{ ok: boolean; id: string; name: string }>(`${base}/remix`, { key });

export type ModeReady = {
  id: string; name: string; description: string; nodes: number; blockers: string[]; remixOf: Credit | null; botsSuggested: string;
  /** the mode's requirements (requirements.rs), when the game is set up here */
  requirements?: { maps: { name: string }[]; known: { creatures: string[] }; needs?: BrainNeeds; brainHere?: { modeVer: number; creatureVer: number } | null };
  requirementWarnings?: string[];
  /** custom creatures it brings: "runner_x (with its model)" */
  creatures?: string[];
  /** your custom weapons it brings (packed, named for your account) */
  weapons?: string[];
  /** shared custom weapons it uses (fetched from Community on install) */
  needsWeapons?: string[];
  /** the publisher's GameBanana member id this computer knows (0: ask for the profile link) */
  member?: number;
};
export const modeReadiness = (id: string, signal?: AbortSignal) => get<ModeReady>(`${base}/publish-mode/${encodeURIComponent(id)}`, signal);
export const publishMode = (id: string, body: { title: string; summary: string; author: string; maps: string[]; screenshots: Shot[]; bots: string; member?: number }) =>
  post<{ package: Package; form: Form }>(`${base}/publish-mode/${encodeURIComponent(id)}`, body);
export type StudioGraph = { id: string; name: string; description?: string; nodes?: number; damaged?: boolean; installed?: boolean; weapon?: string };
export const studioGraphs = () => tryGet<{ graphs: StudioGraph[] }>("/api/tools/studio/graphs");

export type ServerItem = { key: string; kind: Kind; name: string; author: string; url: string; maps: string[]; mode: string; on: boolean; there: boolean };
export type ServerView = { server: { id: string; name: string; remote: boolean; ready: boolean; game: string }; items: ServerItem[] };
export const serverContent = (id: string, signal?: AbortSignal) => get<ServerView>(`${base}/server/${encodeURIComponent(id)}`, signal);
export const setServerContent = (id: string, picks: { maps: string[]; modes: string[] }) =>
  post<{
    ok: boolean;
    job: string | null;
    problems: string[];
    uploaded: boolean | null;
    /** after a mode went on or came off: the server's menu lists it now, after its next map, or when it starts */
    modes?: "now" | "next_map" | "off";
    modesNote?: string | null;
  }>(`${base}/server/${encodeURIComponent(id)}`, picks);

export const KIND_LABEL = (): Record<Kind, string> => ({ map: tx("map"), mode: tx("gameModeAlt"), prefab: tx("prefab"), spray: tx("spray"), texture: tx("textures"), creature: tx("creature"), weapon: tx("weapon"), class: tx("classKind"), skin: tx("skinKind"), drill: tx("drillKind"), other: tx("other") });
/** Weapon Studio: an installed shared weapon as your own (credited); `to` "" picks a free name. */
export const remixWeapon = (name: string, to = "") => post<{ ok?: boolean; name?: string; message?: string; error?: string }>("/api/tools/community/remix-weapon", { name, to });
/** CP-kind: an installed shared creature as your own type (credited); `to` "" picks a free name. */
export const remixCreature = (name: string, to = "") => post<{ ok?: boolean; name?: string; message?: string; error?: string }>("/api/tools/community/remix-creature", { name, to });

export const BADGE_LABEL = (): Record<Badge, { label: string; help: string }> => ({
  featured: { label: tx("featured"), help: tx("pickedLonerStrikeTeam") },
  bots: { label: tx("worksBots"), help: tx("shipsBotNavFinished") },
  nav: { label: tx("botNav"), help: tx("shipsBotNavBots") },
  checked: { label: tx("checkedBots"), help: tx("lonerStrikeMapSimulation") },
  data: { label: tx("settings"), help: tx("gameModeStudioMode") },
});

export const sizeText = (b: number) => (b >= 1 << 20 ? tx("mb", { n: fmtNumber(b / (1 << 20), { minimumFractionDigits: 1, maximumFractionDigits: 1 }) }) : tx("kb", { n: Math.max(1, Math.round(b / 1024)) }));

export const ago = (ts: number) => {
  if (!ts) return "";
  const d = Math.max(0, Date.now() / 1000 - ts);
  if (d < 3600) return tx("justNow");
  if (d < 86400) return tx("hAgo", { count: Math.round(d / 3600) });
  if (d < 86400 * 60) return Math.round(d / 86400) === 1 ? tx("yesterday") : tx("daysAgo", { count: Math.round(d / 86400) });
  return fmtDate(ts * 1000);
};
