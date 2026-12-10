// view.more events, world, gear, life, looks, transfers, pickup, budget (career/events.rs, gear.rs,
// life.rs, looks.rs, transfers.rs, pickup.rs, budget.rs views)
export type EventsView = { freq: string; off: string[]; kinds: string[]; freqs: string[]; cooldown: number };
export type WorldView = { preset: string; presets: string[]; features: { id: string; on: boolean }[] };
export type GearView = { items: { id: string; cost: number; clan: boolean }[]; players: { id: string; gear: string[]; oldPc: boolean }[]; repair: number; spares: number };
/** life.rs: who is away, why, from how many weeks from now, for how long, now or not, and whether he misses everything (all) or only the scrims */
export type LifeView = { away: { id: string; why: string; inWeeks: number; weeks: number; now: boolean; all: boolean }[] };
export type LooksView = { unlocks: Record<string, unknown>[]; former: Record<string, unknown>[]; progress: { who: string; gun: string; kills: number; need: number }[]; rivals: { clan: string; looks: unknown }[]; jerseys: number; serverPack: number; jerseysFree: boolean; skins: unknown[] };
/** transfers.rs (loyalty: your star's, pull: the offer's clan; he stays after a talk when loyalty >= pull) */
export type TransfersView = { loyalty?: number | null; pull?: number | null; on: boolean; star: string | null; locked: boolean; lockWeek: number; offer: Record<string, unknown> | null; warned: unknown; cold: unknown; log: unknown[] | null; approachedThisWeek: boolean; costs: { approach: number; fee: number; pay: number } };
export type PickupView = { on: boolean; week: number; who: string[]; find: { id: string; name: string; pos: string } | null };
export type BudgetView = { cap: number; full: number; open: number; custom: boolean; startShare: number; growing: unknown[] };
