// The five steps of making a class, and which of them each of its fields is in.

export const TABS = ["look", "stats", "weapons", "abilities", "where"] as const;
export type TabId = (typeof TABS)[number];

const FIELDS: Record<string, TabId> = { display: "look", desc: "look", model: "look", model_t: "look", model_ct: "look", snd_pick: "look", weapons: "weapons", strip: "weapons", allow: "weapons", forbid: "weapons", team: "where", side: "where", role: "where", limit: "where", bot: "where", modes: "where", low_health: "abilities", timer: "abilities" };
export const tabOf = (field: string): TabId => FIELDS[field] ?? (/^(ability|on_|fx_)/.test(field) ? "abilities" : "stats");
