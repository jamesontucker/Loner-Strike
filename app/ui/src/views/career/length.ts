// How long a career is (length.rs): the New career screen's choices and the estimate, worked out
// from the numbers the app sends (GET /api/career/world, its length block) so the page and the app
// count the same way.
import type { T } from "../../i18n";

export type LengthChoices = { years: number[]; default: number; lengths: string[]; finale: number; seasonsPerYear: number; weeks: Record<string, number>; clans: Record<string, number>; playoffNights: number; minutesPerNight: number; lockWeek: Record<string, number> };

/** (the app's own numbers, for an older app that doesn't send them) */
export const DEFAULT_CHOICES: LengthChoices = { years: [2003, 2004, 2005, 2006, 2007], default: 2004, lengths: ["normal", "short"], finale: 2007, seasonsPerYear: 4, weeks: { normal: 8, short: 6 }, clans: { normal: 8, short: 6 }, playoffNights: 2, minutesPerNight: 26, lockWeek: { normal: 6, short: 4 } };

/** About how long a career is to the finale (length.rs estimate) */
export function estimate(ch: LengthChoices, year: number, length: string, nights: number) {
  const seasons = Math.max(0, ch.finale + 1 - year) * ch.seasonsPerYear;
  const total = seasons * ((ch.weeks[length] ?? ch.weeks.normal) + ch.playoffNights);
  const hours = (total * ch.minutesPerNight) / 60;
  const months = total / Math.min(7, Math.max(1, nights)) / (365.25 / 12 / 7);
  return { seasons, nights: total, hours, months };
}

/** "~70 h" (to five hours from 20 up) */
export const hoursText = (h: number) => String(h >= 20 ? Math.round(h / 5) * 5 : Math.max(1, Math.round(h)));

/** "About 16 seasons to the 2007 finale · ~70 h at a typical mix" */
export function estimateLine(t: T, ch: LengthChoices, year: number, length: string) {
  const e = estimate(ch, year, length, 2);
  return t("rooms.newc.estimate", { count: e.seasons, finale: ch.finale, hours: hoursText(e.hours) });
}

/** "Real time: about 18 months" (weeks under two months, years from two) */
export function realLine(t: T, ch: LengthChoices, year: number, length: string, nights: number) {
  const m = estimate(ch, year, length, nights).months;
  if (m < 2) return t("rooms.newc.estimateWeeks", { count: Math.round(m * (365.25 / 12 / 7)) });
  if (m < 24) return t("rooms.newc.estimateMonths", { count: Math.round(m) });
  return t("rooms.newc.estimateYears", { count: Math.round(m / 12) });
}
