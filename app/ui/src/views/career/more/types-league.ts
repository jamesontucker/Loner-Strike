// view.more rest, rivalry, rep, accuse, cups (career/rest.rs, rivalry.rs, rep.rs, accuse.rs, cups.rs views)
export type RestView = { clock: boolean; players: { id: string; tired: number; word: string }[]; restHint: string[]; tiredAt: number; wornAt: number };
export type Rival = { clan: string; name: string; heat: number; active: boolean; friendly: boolean; label: string; w: number; l: number; streak: number; moments: unknown[]; why: string | null };
export type RivalryView = { rivals: Rival[]; activeAt: number; derbyAt: number; grudgeAt: number; max: number };
export type RepView = { rep: number; word: string; seasonAvg: number; bigCrowd: number; expected: unknown; localSponsor: unknown };
export type AccuseView = { claim: Record<string, unknown> | null; hasDemo: boolean; past: unknown[] };
export type CupsView = { on: boolean; cup: ({ id: string; name: string; offered: number; entry: number; prize: number; state: string } & Record<string, unknown>) | null; entry: number; prize: number; every: number; history: unknown[]; wins: number };
