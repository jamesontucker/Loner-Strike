import { useState } from "react";
import { isPseudo, LANGUAGES, setLanguage, showPseudo, SOURCE, systemLanguage, useLang, useT } from ".";

/** Settings, App, Language: Automatic (the system's), then every language with a folder in
 *  src/locales, by its own name. Per device, like the text size. */
export function LanguagePicker() {
  const { t } = useT("settings");
  const { pick } = useLang();
  const [busy, setBusy] = useState(false);
  const label = (code: string) => LANGUAGES[code].name;
  const codes = Object.keys(LANGUAGES)
    .filter((c) => !isPseudo(c) || showPseudo())
    .sort((a, b) => Number(isPseudo(a)) - Number(isPseudo(b)) || LANGUAGES[a].english.localeCompare(LANGUAGES[b].english));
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
          <option key={c} value={c} lang={isPseudo(c) ? "en" : c}>
            {label(c)}
          </option>
        ))}
      </select>
    </div>
  );
}
