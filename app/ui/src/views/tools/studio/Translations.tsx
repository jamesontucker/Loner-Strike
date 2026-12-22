// The mode's player-facing text in other languages (2.0, tools/studio/texts.rs): the side
// panel's summary and the sheet where the creator writes each text in each language. Players
// read it in their game's language (AMX Mod X's dictionary, data/lang/studio_<mode>.txt);
// anything not translated stays English.

import { useMemo, useState } from "react";
import { Sheet } from "../../../ui";
import { tr, type Vars } from "../../../i18n";
import { useStudio } from "./store";
import { GAME_LANGS, cleanTranslation, langName, textsIn, utf8Bytes, type Translations } from "./translatable";
import { nodeTitle } from "./pins";
import { ExportSheet } from "../common/ExportSheet";
import { DocsLink } from "../../DocsLink";
const tx = (k: string, v?: Vars) => tr(`studio:translations.${k}`, v);

const listOf = (g: { translations?: Translations }): Translations => g.translations ?? {};

/** Details panel: how much is translated, and the button to the sheet. */
export function ModeTranslations() {
  const graph = useStudio((s) => s.graph)!;
  const [open, setOpen] = useState(false);
  const texts = useMemo(() => textsIn(graph), [graph]);
  const tl = listOf(graph);
  const langs = Object.keys(tl);
  const done = (code: string) => texts.filter((t) => (tl[code]?.[t.text] ?? "").trim()).length;
  return (
    <>
      <h4 className="st-side-sub">{tx("title")}</h4>
      <p className="st-side-help">{texts.length === 0 ? tx("noTexts") : langs.length === 0 ? tx("none", { count: texts.length }) : tx("help")}</p>
      {langs.length > 0 && (
        <ul className="st-vars-list st-tl-summary">
          {langs.map((c) => (
            <li key={c}>
              {langName(c)} <span className="st-muted">{tx("count", { done: done(c), count: texts.length })}</span>
            </li>
          ))}
        </ul>
      )}
      {texts.length > 0 && (
        <button type="button" className="btn small" onClick={() => setOpen(true)}>
          {tx("open")}
        </button>
      )}
      {open && <TranslationsSheet onClose={() => setOpen(false)} />}
    </>
  );
}

/** The sheet: a language at a time, each English text with its translation. */
export function TranslationsSheet({ onClose }: { onClose: () => void }) {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const texts = useMemo(() => textsIn(graph), [graph]);
  const tl = listOf(graph);
  const langs = Object.keys(tl);
  const [lang, setLang] = useState(langs[0] ?? "");
  const put = (next: Translations) => edit((g) => ({ ...g, translations: Object.keys(next).length ? next : undefined }) as typeof g);
  const add = (code: string) => {
    if (!code || tl[code]) return;
    put({ ...tl, [code]: {} });
    setLang(code);
  };
  const remove = (code: string) => {
    const next = { ...tl };
    delete next[code];
    put(next);
    setLang(Object.keys(next)[0] ?? "");
  };
  const setText = (english: string, value: string, max: number, bytes: number) => {
    const mine = { ...(tl[lang] ?? {}) };
    const v = cleanTranslation(value, max, bytes);
    if (v) mine[english] = v;
    else delete mine[english];
    put({ ...tl, [lang]: mine });
  };
  // (R-062: one kept from before, or by an agent, that the game would cut: typing can't make one)
  const over = (t: (typeof texts)[number]) => utf8Bytes(tl[lang]?.[t.text] ?? "") > t.bytes;
  // translations of texts the graph doesn't have any more
  const unused = lang ? Object.keys(tl[lang] ?? {}).filter((e) => !texts.some((t) => t.text === e)) : [];
  const dropUnused = () => {
    const keep: Translations = {};
    for (const [c, m] of Object.entries(tl)) keep[c] = Object.fromEntries(Object.entries(m).filter(([e]) => texts.some((t) => t.text === e)));
    put(keep);
  };
  const free = GAME_LANGS.filter((c) => !tl[c]);
  const where = (t: (typeof texts)[number]) =>
    t.where
      .map((w) => graph.nodes.find((n) => n.id === w.node))
      .filter((n): n is NonNullable<typeof n> => !!n)
      .map((n) => nodeTitle(graph, n))
      .filter((x, i, a) => a.indexOf(x) === i)
      .join(", ");
  return (
    <Sheet className="sheet wide st-tl-sheet" label={tx("title")} onClose={onClose}>
      <div className="sheet-body">
        <h2>{tx("title")}</h2>
        <p className="muted">{tx("intro")}</p>
        <div className="row st-tl-langs">
          {langs.length > 0 && (
            <label className="st-tl-pick">
              <span>{tx("language")}</span>
              <select className="st-field" value={lang} onChange={(e) => setLang(e.target.value)}>
                {langs.map((c) => (
                  <option key={c} value={c}>
                    {langName(c)}
                  </option>
                ))}
              </select>
            </label>
          )}
          {free.length > 0 && (
            <select className="st-field" value="" aria-label={tx("add")} onChange={(e) => add(e.target.value)}>
              <option value="">{tx("add")}</option>
              {free.map((c) => (
                <option key={c} value={c}>
                  {langName(c)}
                </option>
              ))}
            </select>
          )}
          {lang && (
            <button type="button" className="btn small" onClick={() => remove(lang)}>
              {tx("remove", { lang: langName(lang) })}
            </button>
          )}
        </div>
        {!lang ? (
          <p className="muted">{tx("pickFirst")}</p>
        ) : (
          <table className="st-tl-table">
            <thead>
              <tr>
                <th>{tx("english")}</th>
                <th>{langName(lang)}</th>
              </tr>
            </thead>
            <tbody>
              {texts.map((t) => (
                <tr key={t.text}>
                  <td>
                    <div>{t.text}</div>
                    <div className="st-muted small">{where(t)}</div>
                  </td>
                  <td>
                    {t.max > 120 ? (
                      <textarea className="st-field" rows={3} maxLength={t.max} value={tl[lang]?.[t.text] ?? ""} placeholder={t.text} aria-label={tx("in", { lang: langName(lang), text: t.text })} aria-invalid={over(t) || undefined} onChange={(e) => setText(t.text, e.target.value, t.max, t.bytes)} />
                    ) : (
                      <input className="st-field" maxLength={t.max} value={tl[lang]?.[t.text] ?? ""} placeholder={t.text} aria-label={tx("in", { lang: langName(lang), text: t.text })} aria-invalid={over(t) || undefined} onChange={(e) => setText(t.text, e.target.value, t.max, t.bytes)} />
                    )}
                    {over(t) && <div className="st-muted small err-text">{tx("tooLong", { bytes: utf8Bytes(tl[lang]?.[t.text] ?? ""), max: t.bytes })}</div>}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
        {unused.length > 0 && (
          <p className="muted">
            {tx("unused", { count: unused.length })}{" "}
            <button type="button" className="link" onClick={dropUnused}>
              {tx("dropUnused")}
            </button>
          </p>
        )}
        <p className="muted small">{tx("note")} <DocsLink to="mode-translations" what={tx("title")} /></p>
        <div className="row">
          <button type="button" className="btn primary" onClick={onClose}>
            {tx("done")}
          </button>
        </div>
      </div>
    </Sheet>
  );
}

/** Details panel: Export for any server (the saved mode). */
export function ModeExport() {
  const graph = useStudio((s) => s.graph)!;
  const saved = useStudio((s) => s.saved);
  const [open, setOpen] = useState(false);
  const unsaved = !saved || saved !== graph;
  return (
    <>
      <h4 className="st-side-sub">{tr("toolsCommon:export.menu")}</h4>
      <p className="st-side-help">{unsaved ? tx("exportSaveFirst") : tr("toolsCommon:export.menuNote")}</p>
      <button type="button" className="btn small" disabled={unsaved} onClick={() => setOpen(true)}>
        {tx("exportButton")}
      </button>
      {open && <ExportSheet kind="mode" name={graph.mode.id} onClose={() => setOpen(false)} />}
    </>
  );
}
