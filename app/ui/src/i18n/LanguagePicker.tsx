import { useState } from "react";
import { LANGUAGES, PSEUDO, setLanguage, showPseudo, SOURCE, systemLanguage, useLang, useT } from ".";

/** Settings, App, Language: Automatic (the system's), then every language with a folder in
 *  src/locales, by its own name. Drafts say so. Per device, like the text size. */
export function LanguagePicker() {
  const { t } = useT("settings");
  const { lang, pick } = useLang();
  const [busy, setBusy] = useState(false);
  const label = (code: string) => {
    const m = LANGUAGES[code];
    return m.status === "draft" && code !== PSEUDO ? t("app.draft", { name: m.name }) : m.name;
  };
  const codes = Object.keys(LANGUAGES)
    .filter((c) => c !== PSEUDO || showPseudo())
    .sort((a, b) => (a === PSEUDO ? 1 : b === PSEUDO ? -1 : LANGUAGES[a].english.localeCompare(LANGUAGES[b].english)));
  const meta = LANGUAGES[lang];
  return (
    <div className="stack-tight">
      <select
        aria-label={t("app.language")}
        value={pick in LANGUAGES ? pick : "auto"}
        disabled={busy}
        onChange={async (e) => {
          setBusy(true);
          await setLanguage(e.target.value).finally(() => setBusy(false));
        }}
      >
        <option value="auto">{t("app.languageAuto", { name: LANGUAGES[systemLanguage()]?.name ?? LANGUAGES[SOURCE].name })}</option>
        {codes.map((c) => (
          <option key={c} value={c} lang={c === PSEUDO ? "en" : c}>
            {label(c)}
          </option>
        ))}
      </select>
      {meta && meta.status === "draft" && lang !== PSEUDO && <p className="muted small-note">{t("app.draftNote")}</p>}
    </div>
  );
}
