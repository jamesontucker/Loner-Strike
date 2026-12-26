// What the app sends for Career (app/src-tauri/src/career/save.rs and mod.rs).
import { hasText } from "../../i18n";
import type { MoreView } from "./more/types";

export type Stats = { aim: number; reflexes: number; nerve: number; teamwork: number; aggression: number; utility: number };
export type Memory = { week: number; night: string; key: string; args: Record<string, unknown>; weight: number; count: number };
/** What a bot remembers from the Locker room (lockermem.rs Talked): what was said, by whom ("you" or a co-op
 *  friend's player id), what the game judged after the night and until which week it's remembered */
export type Talked = { id: number; who: string; person: string; kind: "promise" | "plan" | "argument" | "praise" | "joke" | "nickname" | "ask"; act: string; what: string; map: string; note: string; key: string; args: Record<string, unknown>; week: number; weight: number; state: string; outcome: Record<string, unknown>; until: number; src: string; nights: number };
export type Player = {
  id: string;
  name: string;
  clan: string;
  pos: string;
  stats: Stats;
  gun: string;
  age: number;
  region: string;
  feel: number;
  morale: number;
  /** the last three nights' ratings (people.rs) */
  form?: number[];
  /** a candidate (tryouts.rs): his #findclan line, condition, what you know, his ranges, report and tryout night */
  line?: number;
  cond?: string;
  known?: string;
  range?: Partial<Record<"aim" | "reflexes" | "nerve" | "teamwork" | "aggression" | "utility", [number, number]>>;
  report?: { best: string; worst: string };
  tryout?: { k: number; d: number; hs: number; rounds: number; score: [number, number] };
  bench: boolean;
  memories: Memory[];
  /** "f" or "m" (people.rs: the Men <-> Women slider) */
  g?: "f" | "m";
  /** left your clan (people.rs, kick.rs), or back for revenge in another clan (kick.rs) */
  left?: { season: string; year: number; why: string };
  /** banned by a cheating claim's guilty verdict for the rest of that season (accuse.rs; an older save's true: this season) */
  banned?: { season: string; year: number } | boolean;
  grudge?: { clan: string; site: number | null; season: string; year: number };
  /** how much he talks on the voice chat on Career nights (night.rs player_mic): set on his card (micSet) or worked out from him */
  micHabit?: "loves" | "sometimes" | "rarely" | "never";
  micSet?: boolean;
  /** what Automatic works out to for him */
  micAuto?: "loves" | "sometimes" | "rarely" | "never";
  /** one of your bot friends (career/friends.rs): their id in the list; a ringer's night, and who sat it out */
  friend?: string;
  ringer?: string;
  satOut?: string;
};
export type Clan = { id: string; name: string; tag: string; region: string; tagStyle?: string; colors?: string[]; /** the Clan tab's crest (art.tsx Logo) */ logo?: unknown; /** your clan's logo on your players' models on Career nights (clan.rs) */ logoOnPlayers?: boolean };
export type Line = { name: string; id: string; bot: number; k: number; d: number; hs: number; dmg: number; ok: number; od: number; clutch: number; k3: number; k4: number; k5: number; plant: number; defuse: number; tk: number; rounds: number };
export type Round = { w: number; side: string; why: string; clutch: string; vs: number; buy?: [number, number]; you?: [number, string] | null; plans?: string[]; rec?: number[] };
export type Kill = { round: number; t: number; by: string; of: string; at: [number, number, number]; fell: [number, number, number]; hs: boolean; gun: string };
export type Note = { kind: "keep" | "cost" | "try" | "later"; key: string; args: Record<string, unknown>; rounds: number[]; replay: [string, number] | null; /** the coach's own words (AI Conversation), when he said it (career/halftime.rs) */ said?: string | null; /** where on the map (world units), for the coach's map */ at?: [number, number, number] };
export type Outcome = { score: [number, number]; rounds: number; overtime: boolean; map: string; date: string; teams: [Line[], Line[]]; log: Round[]; kills?: Kill[]; how?: "play" | "watch" | "skip" | "quick" | "forfeit" | "noshow" | "coop" | ""; resumed_at?: number; coach?: Note[]; recording?: string | null; calls?: [number, number, number] };
/** One stop of a night, judged by the app (career/crash.rs): a crash never counts as leaving, an
 *  unknown one gets the benefit of the doubt once a night */
export type Stop = { at: number; kind: "crash" | "quit" | "unknown"; reason: string; counts: boolean; lenient?: boolean; forfeit?: boolean; from_round: number | null; rounds?: number | null; server?: boolean; text: string; evidence?: Record<string, unknown> };
export type Night = { id: string; kind: "scrim" | "match" | "tryout" | "lan" | "dryrun"; vs: string; map: string; maxrounds: number; playall: boolean; knife: boolean; overtime: boolean; state: "next" | "playing" | "simulating" | "stopped" | "done"; starts: number; how?: string; at?: number; auto?: boolean; moved?: boolean; practice?: string; style?: string; so_far?: Outcome | null; note?: string; /** the map it was on before its own couldn't be downloaded (maps.rs) */ map_was?: string; result: Outcome | null; stoplog?: Stop[]; /** the note the last stop wrote (career/crash.rs) */ stopNote?: string; /** its recording kept by hand ("Replay later": career/recordings.rs KEEP_MARK) */ keepRecording?: boolean };
export type Message = { n: number; chan: string; who: string; key: string; args: Record<string, unknown>; night: string };
export type Event = { id: string; who: string; chan: string; night: string; args: Record<string, unknown>; answer: number | null; /** (the app's own: which version of its words, rivalWords.ts) */ textKey?: string };
export type Fixture = { week: number; stage: "league" | "semi" | "final"; a: string; b: string; map: string; score: [number, number] | null; how: string; tries?: number; note?: string; so_far?: Round[]; from?: number; /** its recording for Replay (career/live.rs), and kept by hand ("Replay later") */ recording?: string; keep?: boolean };
export type News = { week: number; key: string; args: Record<string, unknown> };
export type Season = { division?: string; name: string; clans: string[]; fixtures: Fixture[]; level: string; rival: string; rivals?: string[]; queue: number[]; running: [number, string] | null; news: News[]; ended: string; paused?: boolean; /** the league's match the hidden server couldn't start (career/mod.rs start_failed): why, and the tries so far */ simProblem?: SimProblem | null };
/** A league match the hidden server couldn't start: it's settled by the league report after `max` tries */
export type SimProblem = { fixture: number; error: string; at: number; tries: number; max: number };
export type Row = { clan: string; played: number; won: number; lost: number; drawn: number; rounds_for: number; rounds_against: number };
export type Career = {
  /** 2 in a career made with 2.0's names (world.rs); 1 in a save from before them, which keeps its own names */
  worldNames?: number;
  /** Men to women (people.rs): the share of women among the players made from now on; an older save: 10 */
  women?: number;
  /** a Custom world (budget.rs) and its league of your own (custom.rs: the tiers bottom first) */
  customWorld?: boolean;
  customLeague?: { name: string; length: string; maps: string[]; tiers: { name: string; clans: string[] }[]; start: number };
  id: string;
  name: string;
  game: string;
  year: number;
  season: string;
  week: number;
  fund: number;
  clan: Clan;
  others: Clan[];
  players: Player[];
  nights: Night[];
  messages: Message[];
  events: Event[];
  league?: Season | null;
  /** your role (role.rs), as saved */
  role?: { kind?: string; pos?: string; caller?: string };
  /** what the bots remember from the Locker room (lockermem.rs) */
  talked?: Talked[];
  /** the Locker room's private message windows (irc.rs): opened ones, and when each was closed (the last message n then) */
  queries?: { open?: string[]; closed?: Record<string, number> };
};
export type Live = { id: string; phase: string; round: number; maxrounds: number; half: number; score: [number, number]; /** (newer gm_scrim, for the overlay) your side now, your timeouts left, your side's plan ("!" first: one a person called) */ overtime?: number; side?: string; pauses?: number; plan?: string; /** (newer gm_scrim) your part of the plan now, the plan line's "you: ..." */ you?: string };
/** The hidden server playing a skipped night (tools/health.rs progress) */
export type Sim = { run: { phase: string; detail: string; error: string | null }; active: boolean; left: number; fraction: number };
/** Your game while a night is being played in it: the game itself running (hl.exe), seen since the start, seconds since the start */
export type GameNow = { running: boolean; seen: boolean; since: number; missed?: boolean };
export type Pick = { plan: string; runs: number; won: number };
export type Scout = { clan: string; t_rounds: number; ct_rounds: number; t: Pick[]; ct: Pick[]; t_site: string; nights: number; matches: number };
export type HistoryLine = { season: string; year: number; division: string; league: string; place: number; won: number; lost: number; ended: string; prize: number };
export type Ledger = { week: number; /** the season it belongs to (older entries have none) */ season?: string; year?: number; night: string; fund: number; lines: { key: string; amount: number; count?: number; who?: string; broke?: boolean; /** a Locker room answer's words (deck.rs answered) */ label?: string; args?: Record<string, unknown>; name?: string; item?: string }[] };
export type Money = { keep: { server: boolean; vent: boolean }; costs: { server: number; vent: number; chipIn: number }; sponsor: Sponsor | null; /** the division's sponsor that pulled out this season (money.rs gone_view) */ sponsorGone?: { who: string; run?: number; /** league wins in a row since, and how many bring a local sponsor (money.rs comeback) */ winRun?: number; winsNeeded?: number; comeback?: { who: string; pays: number } | null } | null; ledger: Ledger[] };
/** The division's sponsor (money.rs sponsor_view): what it pays a week now, as pct of base (its pay at an even record), from your last four league matches and your reputation; atRisk: one more league loss and it pulls out */
export type Sponsor = { who: string; pays: number; base?: number; pct?: number; floor?: number; cap?: number; wins?: number; losses?: number; repStep?: number; run?: number; dropAfter?: number | null; atRisk?: boolean };
export type Series = { id: string; a: string; b: string; bans: [string, string][]; maps: string[]; games: [number, number][]; wins: [number, number] };
export type Lan = { w: { year: number; groups: [string[], string[]]; fixtures: Fixture[]; series: Series[]; ended: string; paid?: number; champion?: string; championId?: string; stayed?: boolean; /** played without you (regions.rs) */ away?: boolean }; tables: [Row[], Row[]]; veto: Series | null };
/** The world (regions.rs): a game of a regional cup or the World Cyber Gathering between two clans, its queue entry `q` */
export type WorldGame = { q: number; stage: string; a: string; b: string; map: string; score: [number, number] | null; how: string; note?: string; tries?: number; queued: boolean; running: boolean; goesOn: number; mine: boolean; /** on the hidden server now: its match id (the live match page); its recording for Replay, kept by hand */ match?: string | null; recording?: string | null; keep?: boolean };
export type WorldClan = { id: string; name: string; tag: string; country: string; strength: number; star?: { id: string; name: string; pos: string } | null };
export type WorldEntry = { clan: string; name: string; region: string; how: "champion" | "cup" | "cupRunnerUp" | "runnerUp" | "instead" };
export type WorldView = {
  home: string;
  migrated: boolean;
  regions: { id: string; league: string; cup: string; countries: string[]; home: boolean; clans: WorldClan[] }[];
  cups: { region: string; name: string; how: string[]; places: string[]; clans: WorldClan[]; games: WorldGame[] }[];
  drawn: boolean;
  weeks: { cut: number; semi: number; final: number };
  reached: number;
  /** how your region's clans get to the World Cyber Gathering from your division */
  path: "top" | "wildcard" | "watch";
  top: string;
  topName: string;
  field: WorldEntry[];
  lanGames: WorldGame[];
  waiting: number;
  away: boolean;
  history: { season: string; year: number; champion: string; name: string; runnerUp: string; field: WorldEntry[]; you: string; cups: { region: string; name: string; champion: string; you: number | null }[] }[];
};
/** Hardcore's three ways to die and how close each is now (consequences.rs risk; the rules are `death`'s) */
export type Risk = {
  money: { unpaid: number; limit: number; now: boolean; billsDue: boolean; bills: number; fund: number };
  roster: { out: number; limit: number; names: string[]; slipping: string[] };
  table: { open: boolean; before: boolean; place: number; clans: number; zone: number; played: number };
};
/** Consequences (consequences.rs): the level, warnings, a dead clan's memorial, a replay, a transfer lock */
export type Moment = { key: string; night?: string; vs?: string; us?: number; them?: number; map?: string; who?: string; count?: number };
export type Memorial = { how: string; at: number; season: string; year: number; division: string; place: number; clans: number; seasons: number; won: number; lost: number; titles: number; best: { division: string; place: number } | null; players: { id: string; name: string; pos: string; age: number; aim: number }[]; moments: Moment[]; fund: number; /** how the career was set up (length.rs): older entries have neither */ startYear?: number; length?: string; /** a Coach's career (role.rs): its five are five players */ coach?: boolean; /** the numbers that ended a Hardcore clan (consequences.rs why): older memorials have none */ why?: Record<string, unknown> };
export type Fate = { level: "relaxed" | "standard" | "hardcore"; levels: string[]; badgeLost: { season: string; year: number; fell?: boolean } | null; warnings: { key: string; args: Record<string, unknown> }[]; /** a living Hardcore clan's three ways to die, each with how close (consequences.rs risk) */ risk?: Risk | null; dead: Memorial | null; fell: Memorial | null; moved: { at: number; /** saved where the person picked (the computer's save dialog), or known whole on a phone (T-018) */ saved?: number; /** downloaded to a phone or tablet, finished or not: nothing says (T-018) */ downloaded?: number } | null; /** moved, and its transfer file was never saved anywhere else: deleting the career loses it (S-014) */ transferOnlyHere?: boolean; replay: string | null; startOver: boolean; stops: number | null };
/** Pace (pace.rs): Real time's nights, counters and vacations */
export type Clock = { pace: "own" | "realtime"; days: number[]; minute: number; now: number; openEarly: number; grace: number; asked: number; asks: number; vacationDays: number; vacationMax: number; vacations: { from: number; to: number }[]; lost: { season: string; year: number } | null; noShows: number; discord?: boolean };
export type RoleView = { kind: string; pos: string; caller: string; kinds: string[]; positions: string[]; /** each of your players' calling read and style, as the bot brain plays him calling (together.rs calling) */ reads?: Record<string, { read: "sharp" | "average" | "raw"; style: "aggressive" | "careful" | "creative" }> };
/** each of your players' seasons on the clan and average chemistry with the rest of it, 0-100 (together.rs view) */
export type TogetherView = Record<string, { seasons: number; chem: number }>;
/** The career's length (length.rs view) */
export type LengthView = { startYear: number; length: "normal" | "short"; weeks: number; clans: number | null; lockWeek: number; toNormal: boolean; wasShort: { season: string; year: number } | null; estimate: { seasons: number; nights: number; hours: number; months: number } };
/** The league's history (past.rs view): its champions, newest first */
export type PastView = { seasons: { season: string; year: number; division: string; league?: string | null; champion: string; championName: string; runnerUp: string; runnerUpName: string; final: [number, number]; before: boolean }[]; founded: number; /** your region's Open league (past.rs) */ league?: string; rivalry: { a: string; b: string; aName: string; bName: string; finals: number } | null };
/** a past season moved out of the career (archive.rs index): read with /api/career/<id>/archive/<key> */
export type ArchiveLine = { key: string; season: string; year: number; /** an older save's: this season and the ones before */ earlier: boolean; messages: number; events: number };
export type View = { career: Career; /** the past seasons' Locker room, read on demand (earlier.tsx) */ archive?: ArchiveLine[]; /** #clan's last lines before this season, with their season (archive.rs recent): the small views' tail */ recent?: (Message & { season: string; year: number })[]; /** the league can be changed now (custom.rs editable) */ leagueEdit?: boolean; length?: LengthView; past?: PastView; /** the Career additions (more/types.ts) */ more?: MoreView; /** game feel in matches (feel/types.ts) */ feel?: import("./feel/types").FeelView; /** the clans whose crest picture is saved (clan.rs crests) */ crests?: string[]; seed?: string; era?: { finale: boolean; legacy: (Memorial & { clan?: string }) | null; rounds: number; lastYear: number }; knows?: { plans: string[]; rows: { id: string; name: string; levels: number[] }[]; start: number; /** the side each plan was run on (knows.rs sides) */ sides?: Record<string, "T" | "CT"> }; styles?: string[]; role?: RoleView; together?: TogetherView; rivals?: string; consequences?: Fate; clock?: Clock; takeover?: { goal: string | null; judged: { season: string; goal: string; met: boolean }[] | null } | null; talk?: boolean; recordings?: { keep: number; cap_mb: number; count: number; mb: number; /** the other clans' matches the hidden server recorded */ others?: { count: number; mb: number } }; worlds?: { qualified: boolean; cost: number; pool: string[]; lan: Lan | null; /** through, the draw waiting on the regional cups */ waitingField?: boolean; /** why the season can't turn yet (the trip, the LAN), else null */ holds?: string | null }; world?: WorldView; money?: Money; scout?: Scout | null; ladder?: { /** where you start next season (the season over), else null */ next: string | null; /** the next division's entry fee */ entry?: number; /** where the ladder put you when the fund can't pay its entry fee at the turn (ladder.rs entering), else null */ wanted?: string | null; wantedEntry?: number; /** the fund at the turn: now plus the season's prize */ fundAtTurn?: number; /** the fee for staying in this division next season */ stayEntry?: number; history: HistoryLine[]; divisions: string[] }; tryouts?: { need: number; max: number; fee: number; signed: number; ready: boolean; tag: string } | null; table?: Row[] | null; league_sim?: Sim | null; levels?: string[]; you_pos: string; /** the career's first week is behind it (calendar.rs first_week_done): the first-week guide runs once a career */ firstWeekDone?: boolean; sim?: Sim | null; game?: GameNow | null; speed?: number; waiting: number; /** the Locker room questions (their index in career.events) that hold the next night until answered (story.rs holding); the others take their default */ holds?: number[]; next: { id: string; home: string[]; away: string[]; you_play?: boolean } | null; live: Live | null };
export type Summary = { id: string; name: string; /** a night of it is being played now (the overlay reads only that career) */ tonight?: boolean; clan: string; tag: string; game: string; year: number; season: string; week: number; played: number; nights: number; wins: number; losses: number; /** the whole career's league record and seasons (wins/losses: this season's table) */ careerWins?: number; careerLosses?: number; seasons?: number; consequences?: string; dead?: { how: string; season: string; year: number } | null; moved?: boolean; /** moved, and its transfer file was never saved anywhere else (S-014) */ transferOnlyHere?: boolean; /** when its transfer file was downloaded to a phone or tablet, finished or not: nothing says (T-018) */ transferDownloaded?: number | null; badgeLost?: boolean; pace?: string; /** a Custom world (budget.rs): its badge shows everywhere */ custom?: boolean; card?: CareerCard; /** the start year and season length (length.rs; an older save: 2004, normal) */ startYear?: number; length?: string };
/** The Careers page's card for a career (mod.rs card()) */
export type CareerCard = { league: { name: string; division: string; /** a league of your own's tier name (custom.rs) */ divisionName?: string | null } | null; place: number | null; clans: number; next: { kind: Night["kind"]; vs: string; map: string; at: number | null }[]; waiting: number; role: { kind: string; pos: string; caller: string }; seed: string; rivals: string; mb: number; keep: number; cap_mb: number; warnings: { key: string; args: Record<string, unknown> }[]; since: { season: string; year: number }; takeover: boolean; region: string };
export type Fail = { ok: false; error: string };
export const failed = (r: unknown): r is Fail => !!r && typeof r === "object" && "error" in r && !!(r as Fail).error;

/** How many choices each event has (story.rs choices()) */
export const CHOICES: Record<string, number> = { scrimStar: 2, scrimWorst: 3, move: 2, poach: 2, afterWin: 2, afterLoss: 3, rivalTaunt: 2, rivalSalty: 2, bench: 3, late: 2, cheat: 2, dues: 3, kid: 2, strat: 2, music: 2, tired: 2, /* the Career additions' (more.rs; texts under more.events) */ pcBroke: 3, lifeAway: 2, claimDemo: 2, sponsorOffer: 2, poachOffer: 3, pickupFind: 2 };
/** where a Locker room question's texts live: ours (the Career additions) under more.events */
/** the Career additions' Locker room questions (more.rs ours): they never block a night */
export const MORE_EVENTS = ["pcBroke", "lifeAway", "claimDemo", "sponsorOffer", "poachOffer", "pickupFind"];
/** the first deck's questions now in the Locker room deck (deck.json, old words): they take their default too */
export const DECK_OLD = ["late", "bench", "dues", "kid", "music", "strat", "tired"];
/** a question from the Locker room deck (deck.rs): its words are under lockerroom:ev.<id> */
const deckEvent = (id: string) => hasText(`lockerroom:ev.${id}.say.0`);
export const eventKey = (id: string) => (deckEvent(id) ? `lockerroom:ev.${id}` : MORE_EVENTS.includes(id) ? `more.events.${id}` : `events.${id}`);
/** someone in the Locker room waits for an answer that the night needs (not one of ours or the deck's, which take their default) */
const holdsNight = (e: Career["events"][number]) => e.answer == null && !MORE_EVENTS.includes(e.id) && !DECK_OLD.includes(e.id) && !deckEvent(e.id);
export const oldWaiting = (c: Career) => Array.isArray(c.events) && c.events.some(holdsNight);
/** the questions that hold the next night (story.rs holding: the server's list when the view has it), first first */
export const holding = (view: { career: Career; holds?: number[] }) => {
  const ev = view.career.events ?? [];
  const at = view.holds ?? ev.map((e, i) => (holdsNight(e) ? i : -1)).filter((i) => i >= 0);
  return at.map((i) => ({ e: ev[i], i })).filter((x) => x.e && x.e.answer == null);
};

/** The five numbers on the player cards, each a real bot setting (night.rs). Utility (grenades) is
 *  one too (people_fixed.ini utility=, the brain's grenades): Scouting shows it as its own row
 *  (Scouting.tsx ROWS), the player cards don't */
export const STATS = ["aim", "reflexes", "nerve", "teamwork", "aggression"] as const;

/** A line's worth, as story.rs rates it: kills and opening kills count, deaths cost */
export const rating = (l: Line) => l.k * 2 + l.ok - l.d * 2 - l.od + l.clutch * 2;

/** The numbers on the player cards (Team, Tryouts, a candidate): STATS and Utility, so a player shows
 *  the same six everywhere, Scouting included (K-12) */
export const CARD_STATS = ["aim", "reflexes", "nerve", "teamwork", "utility", "aggression"] as const;
