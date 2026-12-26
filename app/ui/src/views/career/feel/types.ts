// Career game feel (career/feel.rs, docs/notes/CareerFeel.md): the settings rows, tonight's plan
// and live numbers, what came back after a night, the scrapbook.
import type { Night, View } from "../types";
import { serverText } from "../../../i18n";

export type Level = "off" | "light" | "on" | "full";
export type FeelRow = { id: string; presets: [Level, Level, Level]; light: boolean; value: Level; locked: boolean; own: boolean };
export type QuakeInfo = { installed: boolean; announcer: string } | null;
export type Contract = { kind: string; target: number; who: string; text: string; done: string; reward: string; rewardText: string; from: string; why: string; /** the night whose coach notes set it (career/feel.rs; "" for a standing goal) */ after?: string; i18n?: GoalWords };
/** A goal's words as messages (career/feel.rs words_of: each its key and values) */
export type GoalWords = Partial<Record<GoalField, { key: string; args: Record<string, unknown> }>>;
export type GoalField = "text" | "done" | "rewardText" | "why";
/** A goal's text, done line, reward or reason in the page's language (the English when an older
 *  plan has no keys) */
export function goalText(g: Partial<Record<GoalField, string>> & { i18n?: GoalWords | null }, field: GoalField): string {
  const w = g.i18n?.[field];
  return serverText({ m: g[field] ?? "", m_key: w?.key, m_args: w?.args }, "m");
}
export type Milestone = { who: string; kind: string; before: number; mark: number; title: string; sub: string };
export type Plan = { match: string; features: Record<string, Level>; contracts: Contract[]; milestones: Milestone[]; hltv: { base: number; record: number }; ladder: [number, number]; report: boolean };
export type LiveFeel = { id: string; round: number; hltv: number; hltv_up: number; contracts: { kind: string; who: string; text: string; count: number; target: number; done: number }[] };
export type FeelResult = {
  id: string;
  complete?: number;
  ritual?: number;
  trophy?: number;
  contracts?: { kind: string; who: string; target: number; count: number; done: number }[];
  milestones?: { who: string; kind: string; count: number; crossed: number[] }[];
  clutches?: { round: number; who: string; team: number; vs: number; won: number }[];
  hltv?: { peak: number; samples: [number, number][] };
};
export type Highlight = { round: number; kind: "ace" | "multi" | "clutch" | "entry" | "defuse"; who: string; n: number; at: number | null; /** its recording (a night that stopped and went on has one per try: N-03); none: the night's */ rec?: string | null };
/** A scrapbook night: `night` is its uid (unique across seasons; the key to pick and delete it by),
 *  `id` its id in its season; a past season's says its season and year and the opponent's name then */
export type ScrapNight = { night: string; id?: string; kind: string; vs: string; vsName?: string; score: [number, number]; map: string; pictures: string[]; lines: { kind: string; done: string; rewardText: string; i18n?: GoalWords }[]; past?: boolean; season?: string; year?: number };
export type FeelView = {
  preset: "focused" | "standard" | "full";
  custom: boolean;
  rows: FeelRow[];
  mute: boolean;
  quakeLeague: boolean;
  quake: QuakeInfo;
  hof: boolean;
  tonight: { plan: Plan | null; result: FeelResult | null; live: LiveFeel | null } | null;
  scrapbook: ScrapNight[];
};
/** what a night keeps of its game feel (flattened night extras) */
export type FeelNight = Night & {
  feel?: Plan;
  feelResult?: FeelResult;
  feelLooks?: { id: string; kind: string; who: string; args?: Record<string, unknown> }[];
  feelRewards?: { kind: string; done: string; reward: string; rewardText: string; i18n?: GoalWords }[];
  highlights?: Highlight[];
  hof?: Highlight[];
  scrapbook?: string[];
};

export const feelOf = (v: View) => v.feel;
export const PRESETS = ["focused", "standard", "full"] as const;
export const scrapUrl = (careerId: string, name: string) => `/api/career/${encodeURIComponent(careerId)}/scrapbook/${encodeURIComponent(name)}`;
export const reportUrl = (careerId: string, night: string) => `/api/career/${encodeURIComponent(careerId)}/report?night=${encodeURIComponent(night)}`;
