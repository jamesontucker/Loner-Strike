// Development pages (tools-dev, editor-dev, render-dev): start the language runtime like main.tsx
// does, so they show the saved (or the system's) language; ?lang=de picks one for this page.

import type { ReactNode } from "react";
import { initI18n, LANGUAGES, setLanguage, useLang } from "../../../i18n";

/** Before the first render: the language's text loaded (?lang=<code> sets it, as Settings would). */
export async function startDevLanguage() {
  await initI18n();
  const pick = new URLSearchParams(location.search).get("lang");
  if (pick && (pick === "auto" || LANGUAGES[pick])) await setLanguage(pick);
}

/** Re-renders the page when the language changes (text looked up with tr() during render). */
export function DevLanguageRoot({ children }: { children: ReactNode }) {
  useLang((s) => s.lang);
  useLang((s) => s.rev);
  return <>{children}</>;
}
