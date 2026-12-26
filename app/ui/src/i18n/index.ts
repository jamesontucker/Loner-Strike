// Translations for the app (docs/TRANSLATING.md).
//
// The text lives in src/locales/<lang>/<namespace>.json, in the i18next JSON v4 format
// (nested keys, {{name}} placeholders, plural forms as key_one / key_other / key_few ...),
// which Weblate and Crowdin read as is. US English (en) is the source: every other
// language falls back to it key by key, so a half-done language still shows everything.
//
// A language is a folder: adding src/locales/xx/ with a _meta.json and some namespaces is
// all it takes for it to show in Settings, App, Language. Its files load the first time
// it's picked (English is always in the start bundle).
//
//   const { t } = useT("settings");      // in a component: re-renders on a language change
//   t("phone.title")                      // "settings:phone.title"
//   t("common:actions.save")              // another namespace
//   t("updates.available", { version })   // "Version {{version}} is available."
//   t("maps.count", { count: n })         // maps.count_one / maps.count_other
//   tr("common:errors.offline")           // outside components (toasts in callbacks)
//   serverText(reply)                     // a message from the app (Rust), by its key
import { createElement, Fragment, isValidElement, cloneElement, type ReactElement, type ReactNode } from "react";
import { create } from "zustand";
import { isPseudo, pseudo, PSEUDO, PSEUDO_RTL, pseudoRtl } from "./pseudo";
export { isPseudo, PSEUDO, PSEUDO_RTL };

export type Catalog = { [k: string]: string | Catalog };
export type LangMeta = {
  /** the language's own name for itself ("Українська") */
  name: string;
  /** its name in English, for the docs and the review list */
  english: string;
  /** right-to-left scripts (Arabic, Hebrew, Persian) */
  dir?: "ltr" | "rtl";
  /** the language code AMX Mod X uses for it in game (data/lang), when it isn't the same */
  amxx?: string;
  /** the locale for dates and numbers (Intl) when the folder's code would pick another script
   *  (Serbian: sr-Latn, since players write Latin and plain "sr" formats months in Cyrillic) */
  intl?: string;
  /** whether the game (the GoldSrc client) can draw the script, docs/notes/I18N-SCRIPTS.md:
   *  "none": the game shows English while the app stays in this language (Arabic, Hebrew,
   *  Persian, Thai, Hindi, Georgian, Armenian); "windows": only the Windows client draws it
   *  (CJK: the Linux client shows blanks), so Linux sends English; unset: everywhere */
  gameText?: "none" | "windows";
};

// ---- the files ------------------------------------------------------------------------
// (outside Vite, as in the node tests esbuild bundles, there's no import.meta.glob: no catalogs,
// so text comes out as its key)
const none = <T,>(): Record<string, T> => ({});
const EN = (() => { try { return import.meta.glob<Catalog>("../locales/en/*.json", { eager: true, import: "default" }); } catch { return none<Catalog>(); } })();
const METAS = (() => { try { return import.meta.glob<LangMeta>("../locales/*/_meta.json", { eager: true, import: "default" }); } catch { return none<LangMeta>(); } })();
const LAZY = (() => { try { return import.meta.glob<Catalog>(["../locales/*/*.json", "!../locales/en/*.json", "!../locales/*/_meta.json"], { import: "default" }); } catch { return none<() => Promise<Catalog>>(); } })();

const parts = (path: string) => {
  const m = /locales\/([^/]+)\/([^/]+)\.json$/.exec(path);
  return m ? { lang: m[1], ns: m[2] } : null;
};

/** every language that has a folder, by code: what the picker lists */
export const LANGUAGES: Record<string, LangMeta> = {};
for (const [path, meta] of Object.entries(METAS)) {
  const p = parts(path);
  if (p) LANGUAGES[p.lang] = meta;
}
export const SOURCE = "en";
// (layout testing: accented, longer English; listed in development, or with ls.pseudo=1)
LANGUAGES[PSEUDO] = { name: "[Ƥšéûđö Éñĝļîšĥ]", english: "Pseudo-locale (layout test)" };
LANGUAGES[PSEUDO_RTL] = { name: "[RTL پسودو]", english: "Pseudo-locale, right to left (layout test)", dir: "rtl" };
export const showPseudo = () => {
  if (import.meta.env?.DEV) return true;
  try {
    return localStorage.getItem("ls.pseudo") === "1";
  } catch {
    return false;
  }
};

/** loaded catalogs: lang -> namespace -> catalog */
const loaded: Record<string, Record<string, Catalog>> = { en: {} };
for (const [path, cat] of Object.entries(EN)) {
  const p = parts(path);
  if (p && p.ns !== "_meta") loaded.en[p.ns] = cat;
}

async function load(lang: string) {
  if (loaded[lang] || isPseudo(lang)) return;
  const got: Record<string, Catalog> = {};
  await Promise.all(
    Object.entries(LAZY)
      .filter(([path]) => parts(path)?.lang === lang)
      .map(async ([path, imp]) => {
        got[parts(path)!.ns] = await imp().catch(() => ({}));
      }),
  );
  loaded[lang] = got;
}

// ---- which language -------------------------------------------------------------------
const KEY = "ls.lang";
/** the saved pick: a language code, or "auto" (the system's language) */
export function savedLanguage(): string {
  try {
    return localStorage.getItem(KEY) || "auto";
  } catch {
    return "auto";
  }
}
/** the best language we have for the system's (the web view's) preferred languages */
export function systemLanguage(): string {
  const wanted = typeof navigator !== "undefined" ? (navigator.languages?.length ? navigator.languages : [navigator.language]) : [];
  for (const w of wanted) {
    if (!w) continue;
    const exact = Object.keys(LANGUAGES).find((c) => c.toLowerCase() === w.toLowerCase());
    if (exact && !isPseudo(exact)) return exact;
    const base = w.split("-")[0].toLowerCase();
    const near = Object.keys(LANGUAGES).find((c) => c.toLowerCase() === base) ?? Object.keys(LANGUAGES).find((c) => c.split("-")[0].toLowerCase() === base);
    if (near && !isPseudo(near)) return near;
  }
  return SOURCE;
}
const resolve = (pick: string) => (pick !== "auto" && LANGUAGES[pick] ? pick : systemLanguage());

/** The game's `lang` setting for Play, as AMX Mod X's code: the language the app shows, sent
 *  on every start. The engine saves a `+setinfo` into config.cfg for good, so Automatic sends
 *  the system's language too (English: "en"), or the game would stay in the last one picked. */
export function gameLanguage(): string {
  const lang = resolve(savedLanguage());
  if (isPseudo(lang) || !LANGUAGES[lang]) return SOURCE;
  if (!gameDraws(LANGUAGES[lang])) return SOURCE;
  return (LANGUAGES[lang].amxx ?? lang.split("-")[0]).toLowerCase();
}

/** whether the game on this machine can draw a language's script (LangMeta.gameText); the Mac
 *  runs the Windows client under CrossOver */
const isLinux = () => typeof navigator !== "undefined" && /Linux/.test(navigator.userAgent) && !/Android/.test(navigator.userAgent);
export const gameDraws = (meta: LangMeta | undefined) => !meta?.gameText || (meta.gameText === "windows" && !isLinux());

/** rev: bumped when a part's own text (addLanguageLoader) arrives after the language was set */
type LangState = { lang: string; pick: string; rev: number };
export const useLang = create<LangState>(() => ({ lang: SOURCE, pick: "auto", rev: 0 }));

/** Text a part of the app keeps outside the catalogs and loads by itself (the Game Mode
 *  Studio's nodes, in locales/<lang>/studio/). A language change waits for every loader before
 *  it shows; a loader added later (its chunk loaded after the language was set) runs once for
 *  the current language, and the app re-renders when it's done. */
type Loader = (lang: string) => Promise<void> | void;
const loaders: Loader[] = [];
export function addLanguageLoader(f: Loader) {
  loaders.push(f);
  void Promise.resolve(f(useLang.getState().lang))
    .catch(() => {})
    .then(() => useLang.setState((s) => ({ rev: s.rev + 1 })));
}
const runLoaders = (lang: string) => Promise.all(loaders.map((f) => Promise.resolve(f(lang)).catch(() => {})));

/** English made into a pseudo-locale's text (for text outside the catalogs). */
export const pseudoText = (lang: string, s: string) => (lang === PSEUDO ? pseudo(s) : lang === PSEUDO_RTL ? pseudoRtl(s) : s);

function applyDocument(lang: string) {
  const el = document.documentElement;
  // (the RTL pseudo-locale writes Arabic letters: Arabic's fonts)
  el.lang = lang === PSEUDO_RTL ? "ar" : isPseudo(lang) ? "en" : lang;
  el.dir = LANGUAGES[lang]?.dir ?? "ltr";
}

/** Before the first render (main.tsx): the saved or the system's language, loaded. */
export async function initI18n() {
  const pick = savedLanguage();
  const lang = resolve(pick);
  await load(lang);
  await runLoaders(lang);
  applyDocument(lang);
  useLang.setState({ lang, pick });
}

/** Settings: a language code, or "auto". Loads its files, then everything re-renders. */
export async function setLanguage(pick: string) {
  try {
    if (pick === "auto") localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, pick);
  } catch {
    /* private window: this time only */
  }
  const lang = resolve(pick);
  await load(lang);
  await runLoaders(lang);
  applyDocument(lang);
  useLang.setState({ lang, pick });
}

// ---- looking up text ------------------------------------------------------------------
/** Values for {{placeholders}}; `count` picks the plural form, `ordinal: true` the ordinal one ("2nd": key_ordinal_two). */
export type Vars = Record<string, string | number | boolean | null | undefined>;

function find(cat: Catalog | undefined, path: string): string | undefined {
  let at: string | Catalog | undefined = cat;
  for (const k of path.split(".")) {
    if (!at || typeof at === "string") return undefined;
    at = at[k];
  }
  return typeof at === "string" ? at : undefined;
}

const plurals: Record<string, Intl.PluralRules> = {};
const pluralOf = (lang: string, n: number, ordinal = false) => {
  const l = isPseudo(lang) ? SOURCE : lang;
  try {
    return (plurals[`${l}${ordinal ? ":o" : ""}`] ??= new Intl.PluralRules(l, ordinal ? { type: "ordinal" } : undefined)).select(n);
  } catch {
    return n === 1 ? "one" : "other";
  }
};

/** the template for a key in one language (plural form picked), or undefined */
function template(lang: string, ns: string, key: string, vars?: Vars): string | undefined {
  const cat = loaded[lang]?.[ns];
  if (!cat) return undefined;
  if (typeof vars?.count === "number" && vars.ordinal === true) {
    return find(cat, `${key}_ordinal_${pluralOf(lang, vars.count, true)}`) ?? find(cat, `${key}_ordinal_other`) ?? find(cat, key);
  }
  if (typeof vars?.count === "number") {
    const form = vars.count === 0 ? find(cat, `${key}_zero`) : undefined;
    return form ?? find(cat, `${key}_${pluralOf(lang, vars.count)}`) ?? find(cat, `${key}_other`) ?? find(cat, key);
  }
  return find(cat, key);
}

const missing = new Set<string>();
function lookup(lang: string, ns: string, key: string, vars?: Vars): string {
  if (isPseudo(lang)) {
    const en = template(SOURCE, ns, key, vars);
    return en === undefined ? `${ns}:${key}` : lang === PSEUDO ? pseudo(en) : pseudoRtl(en);
  }
  // pt-BR -> pt-BR, pt -> en
  const chain = [lang, lang.includes("-") ? lang.split("-")[0] : null, SOURCE].filter((l): l is string => !!l);
  for (const l of chain) {
    const s = template(l, ns, key, vars);
    // (an empty translation is deliberate: a piece a language doesn't need, like "more")
    if (s !== undefined && (s !== "" || l !== SOURCE)) return s;
  }
  if (import.meta.env?.DEV && !missing.has(`${ns}:${key}`)) {
    missing.add(`${ns}:${key}`);
    console.warn(`i18n: no English text for ${ns}:${key}`);
  }
  return `${ns}:${key}`;
}

// ---- world terms -----------------------------------------------------------------------
/** Names a text puts in by itself when the caller doesn't pass them: {{worldLan}}, the LAN at the
 *  end of Career's season ("World Cyber Gathering"; a career saved before 2.0's names keeps "World
 *  Finals": career:terms.worldLanOld). The open career sets which (setWorldNames). */
let worldNames: "new" | "old" = "new";
export function setWorldNames(which: "new" | "old") {
  worldNames = which;
}
const TERMS: Record<string, () => string> = {
  worldLan: () => lookup(useLang.getState().lang, "career", worldNames === "old" ? "terms.worldLanOld" : "terms.worldLan"),
};

const fill = (s: string, vars?: Vars) =>
  s.includes("{{")
    ? s.replace(/\{\{\s*([\w.]+)\s*\}\}/g, (all, k: string) => {
        const v = vars?.[k];
        if (v !== undefined && v !== null) return String(v);
        return TERMS[k] ? TERMS[k]() : all;
      })
    : s;

const split = (full: string, ns: string) => {
  const i = full.indexOf(":");
  return i > 0 ? { ns: full.slice(0, i), key: full.slice(i + 1) } : { ns, key: full };
};

/** Text for a key, in the current language ("ns:key", or a key in `ns`). */
export function tr(full: string, vars?: Vars, ns = "common"): string {
  const k = split(full, ns);
  return fill(lookup(useLang.getState().lang, k.ns, k.key, vars), vars);
}

/** A name the game will show (a class's ability, its default names): English for a language
 *  the game can't draw at all (LangMeta.gameText "none": Arabic, Hebrew, Persian...), so the
 *  in-game menus don't show boxes; otherwise the current language's text. */
export function gameNameText(full: string, vars?: Vars, ns = "common"): string {
  if (LANGUAGES[useLang.getState().lang]?.gameText !== "none") return tr(full, vars, ns);
  const en = englishText(full, ns);
  return en === undefined ? tr(full, vars, ns) : fill(en, vars);
}

/** A disk's place as the app sends it (downloads.rs place_of): a drive ("C:") as is, and
 *  "this computer" (Mac and Linux) in the current language. */
export const placeText = (place: string): string => (place === "this computer" ? tr("common:place.thisComputer") : place);

/** A key's English text (the source), or undefined: for text that comes from elsewhere in
 *  English and is translated only while it still reads as the catalog's (gameText.ts). */
export function englishText(full: string, ns = "common"): string | undefined {
  const k = split(full, ns);
  return template(SOURCE, k.ns, k.key);
}

/** Whether a key has text in the current language or English. */
export function hasText(full: string, ns = "common"): boolean {
  const k = split(full, ns);
  return template(useLang.getState().lang, k.ns, k.key) !== undefined || template(SOURCE, k.ns, k.key) !== undefined;
}

/** Whether a key has text in the current language itself (or its base language), not only in English:
 *  a newer English-only alternative of a line can then give way to the translated line. */
export function hasOwnText(full: string, ns = "common"): boolean {
  const k = split(full, ns);
  const lang = useLang.getState().lang;
  if (isPseudo(lang) || lang === SOURCE) return template(SOURCE, k.ns, k.key) !== undefined;
  return [lang, lang.includes("-") ? lang.split("-")[0] : null].some((l) => !!l && template(l, k.ns, k.key) !== undefined);
}

export type T = (key: string, vars?: Vars) => string;
/** t() for a namespace; the component re-renders when the language changes. */
export function useT(ns = "common"): { t: T; lang: string } {
  const lang = useLang((s) => s.lang);
  // (a loader's text arriving re-renders too)
  useLang((s) => s.rev);
  return { t: (key, vars) => fill(lookup(lang, split(key, ns).ns, split(key, ns).key, vars), vars), lang };
}

/** Numbers and dates in the current language's way. */
export const fmtNumber = (n: number, o?: Intl.NumberFormatOptions) => new Intl.NumberFormat(locale(), o).format(n);
/** A number with exactly `digits` decimals, in the language's way (16,3 in ru; toFixed's 16.3 only in English). */
export const fmtFixed = (n: number, digits: number) => fmtNumber(n, { minimumFractionDigits: digits, maximumFractionDigits: digits });
/** A percentage from 0-100 ("16.3%", "16,3 %"), up to `digits` decimals. */
export const fmtPercent = (pct: number, digits = 1) => fmtNumber(pct / 100, { style: "percent", maximumFractionDigits: digits });
/** A list in the current language's way: "a, b and c" (conjunction) or "a, b, c" (unit). */
export function fmtList(items: string[], type: "conjunction" | "unit" = "conjunction"): string {
  const LF = (Intl as unknown as { ListFormat?: new (l: string, o: object) => { format(a: string[]): string } }).ListFormat;
  if (LF) return new LF(locale(), { type, style: "long" }).format(items);
  return items.join(tr("common:listSep"));
}
/** A language's name in the current language ("de" -> "German", "Deutsch" in German), the code when unknown. */
export function fmtLanguage(code: string): string {
  try {
    return new Intl.DisplayNames([locale()], { type: "language" }).of(code) ?? code;
  } catch {
    return code;
  }
}
/** A list the user typed: split at commas, semicolons and their full-width/CJK and Arabic-script forms (， 、 ； ، ؛),
 *  trimmed, empties dropped. Nobody has to switch to an English comma. */
export const LIST_SEPARATORS = /[,，、;；،؛]/;
export const splitList = (text: string) => text.split(LIST_SEPARATORS).map((x) => x.trim()).filter(Boolean);
/** A name in the current language's quotation marks (common:quoted). */
export const quoted = (text: string) => tr("common:quoted", { text });
export const fmtDate = (d: Date | number, o?: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(locale(), o).format(d);
const locale = () => {
  const l = useLang.getState().lang;
  return isPseudo(l) ? SOURCE : (LANGUAGES[l]?.intl ?? l);
};

/** Markup text writes a literal < > & as &lt; &gt; &amp; (`connect &lt;address&gt;`). */
const ENTITY: Record<string, string> = { lt: "<", gt: ">", amp: "&", quot: "\"" };
const unentity = (s: string) => (s.includes("&") ? s.replace(/&(lt|gt|amp|quot);/g, (_, e: string) => ENTITY[e]) : s);

// ---- text with markup -----------------------------------------------------------------
/**
 * Text with a few inline elements: the translation keeps the tags, the code supplies them.
 *   "open <b>Settings</b>, then <link>the guide</link>"
 *   <Trans t={t} k="phone.mac" components={{ b: <b />, link: <a href={url} /> }} />
 * Tags don't nest; <br/> is a line break.
 */
export function Trans({ t, k, vars, components = {} }: { t: T; k: string; vars?: Vars; components?: Record<string, ReactElement> }) {
  const text = t(k, vars);
  const out: ReactNode[] = [];
  const re = /<(\w+)\s*\/>|<(\w+)>([\s\S]*?)<\/\2>/g;
  let last = 0;
  let m: RegExpExecArray | null;
  let i = 0;
  while ((m = re.exec(text))) {
    if (m.index > last) out.push(unentity(text.slice(last, m.index)));
    if (m[1]) out.push(m[1] === "br" ? createElement("br", { key: i++ }) : components[m[1]] ? cloneElement(components[m[1]], { key: i++ }) : "");
    else {
      const el = components[m[2]];
      out.push(el && isValidElement(el) ? cloneElement(el, { key: i++ }, unentity(m[3])) : unentity(m[3]));
    }
    last = re.lastIndex;
  }
  if (last < text.length) out.push(unentity(text.slice(last)));
  return createElement(Fragment, null, ...out);
}

// ---- messages from the app (Rust) -----------------------------------------------------
/**
 * A reply's message in the current language. The app sends English text (`error`) and,
 * for the messages converted so far, a key and its values (`error_key`, `error_args`;
 * app/src-tauri/src/i18n.rs). The key is looked up in the "server" namespace; the English
 * text is the fallback, so a message without a key (or a translation) still shows.
 */
export function serverText(reply: object | null | undefined, field = "error"): string {
  if (!reply) return "";
  const r = reply as Record<string, unknown>;
  const en = typeof r[field] === "string" ? (r[field] as string) : "";
  const key = r[`${field}_key`];
  if (typeof key !== "string" || !key) return en;
  const raw = (r[`${field}_args`] ?? undefined) as Record<string, unknown> | undefined;
  const lang = useLang.getState().lang;
  if (lang === SOURCE) return en || tr(`server:${key}`, raw as Vars | undefined);
  // a value that's a message itself (setup's notes: "{{game}}: {{note}}") carries its own
  // key: <name>_key / <name>_args beside it
  const args: Vars = {};
  for (const [k, v] of Object.entries(raw ?? {})) {
    if (k.endsWith("_key") || k.endsWith("_args") || k.endsWith("_list")) continue;
    // a value that's a list of messages ("the mode x, your class y": <name>_list, one
    // {text, key, args} per item): each item translated, joined the language's way
    const list = raw?.[`${k}_list`];
    if (Array.isArray(list)) {
      args[k] = fmtList(list.map((it: { text?: string; key?: string; args?: unknown } | string) => (typeof it === "string" ? it : serverText({ m: it.text ?? "", m_key: it.key, m_args: it.args }, "m"))));
      continue;
    }
    args[k] = typeof raw?.[`${k}_key`] === "string" ? serverText({ m: v, m_key: raw[`${k}_key`], m_args: raw[`${k}_args`] }, "m") : k === "place" && typeof v === "string" ? placeText(v) : (v as Vars[string]);
  }
  const s = lookup(lang, "server", key, args);
  return s === `server:${key}` ? en : fill(s, args);
}

/** A job step from the app ("label" and "detail", each translated when the reply has its key). */
export function stepText(step: { label: string; detail?: string | null }): string {
  const label = serverText(step, "label");
  return step.detail ? `${label} · ${serverText(step, "detail")}` : label;
}

/** A list of messages from the app (`notes`, `warnings`, `errors`), each in the current
 *  language when the reply has its key (`notes_keys` / `notes_args`, one per item). */
/** After a removal: how many of the game's own files Steam's Verify integrity of game files will put back
 *  (ones Loner-Strike 1.1.0's nav pack wrote over without keeping a copy): a note of the setup job's */
export const VERIFY_NOTE = "setup.verifyPutsBack";
/** After a removal: what was left in place because it may be the player's (record.rs maybe_yours) */
export const LEFT_IN_PLACE_NOTE = "setup.leftInPlaceMaybeYours";

/** The items of a reply's list (serverList) that are one server message, by its key, translated
 *  ("setup.verifyPutsBack" among a setup job's notes). */
export function serverListOf(reply: object | null | undefined, key: string, field = "notes"): string[] {
  const keys = ((reply as Record<string, unknown> | null | undefined)?.[`${field}_keys`] ?? []) as (string | null)[];
  return serverList(reply, field).filter((_, i) => keys[i] === key);
}

export function serverList(reply: object | null | undefined, field = "notes"): string[] {
  const r = reply as Record<string, unknown> | null | undefined;
  const items = r && Array.isArray(r[field]) ? (r[field] as unknown[]) : [];
  const keys = (r?.[`${field}_keys`] ?? []) as (string | null)[];
  const args = (r?.[`${field}_args`] ?? []) as (Vars | null)[];
  return items.map((en, i) => serverText({ m: en, m_key: keys[i] ?? undefined, m_args: args[i] ?? undefined }, "m"));
}

