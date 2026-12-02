// Times in the app's language (not the system's): "3 hours ago", "yesterday", "12 Mar".
import { fmtDate, isPseudo, SOURCE, tr, useLang } from "../../../i18n";

/** the current language as a locale for Intl (a pseudo-locale formats as English) */
export const appLocale = () => {
  const l = useLang.getState().lang;
  return isPseudo(l) ? SOURCE : l;
};

/** "just now", "5 minutes ago", "yesterday", then the date ("12 Mar", "12 Mar 2025") */
export function agoText(secs: number): string {
  if (!secs) return "";
  const s = Date.now() / 1000 - secs;
  if (s < 60) return tr("toolsCommon:justNow");
  const rtf = new Intl.RelativeTimeFormat(appLocale(), { numeric: "auto" });
  if (s < 3600) return rtf.format(-Math.round(s / 60), "minute");
  if (s < 86400) return rtf.format(-Math.round(s / 3600), "hour");
  if (s < 7 * 86400) return rtf.format(-Math.round(s / 86400), "day");
  const d = new Date(secs * 1000);
  return fmtDate(d, d.getFullYear() === new Date().getFullYear() ? { day: "numeric", month: "short" } : { day: "numeric", month: "short", year: "numeric" });
}

/** the full date and time ("12 Mar 2026, 14:05") */
export const fullDateTime = (secs: number) => (secs ? fmtDate(secs * 1000, { dateStyle: "medium", timeStyle: "short" }) : "");
