import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "people");
// Plain words for gm_people's traits, values and play styles (plugins/scripting/gm_people.sma,
// docs/bot-people.md).

export const TRAIT_WORDS = (): Record<string, { label: string; info: string }> => ({
  warmth: { label: tx("warmth"), info: tx("howFriendlyTheyAreA") },
  ego: { label: tx("ego"), info: "A show-off brags about kills and their aim; a humble one plays it down." },
  temper: { label: tx("temper"), info: tx("howFastTheyGetSalty") },
  talk: { label: tx("talk"), info: tx("howMuchTheyChatMost") },
  humor: { label: tx("humor"), info: tx("whatKindOfJokesThey") },
  age: { label: tx("age"), info: "Kids and teens type and joke like it; old-timers remember 1.3 and talk about the old days." },
  skill: { label: tx("skill"), info: tx("howGoodTheyAreAnd") },
  role: { label: tx("role"), info: tx("theirPlaceOnTheServer") },
  region: { label: tx("from"), info: tx("whereTheyReFromTheir") },
  style: { label: tx("playsLike"), info: tx("howTheBotPlaysWhere") },
});

export const VALUE_WORDS = (): Record<string, string> => ({
  cold: "Cold", neutral: "Neutral", warm: "Warm",
  humble: "Humble", normal: "Normal", showoff: "Show-off",
  chill: "Chill", tilty: "Tilty",
  silent: "Silent", quiet: "Quiet", chatty: "Chatty", spammer: "Spammer",
  none: "None", dry: "Dry", goofy: "Goofy", troll: "Troll",
  kid: "Kid", teen: "Teen", adult: "Adult", old: "Old-timer",
  newbie: "Newbie", average: "Average", good: "Good", pro: tx("exClanPro"),
  regular: "Regular", drifter: tx("passingThrough"), admin: tx("adminWannabe"), clan: tx("clanMember"), afk: tx("oftenAway"),
  us: "USA", uk: "UK", de: "Germany", se: "Sweden", pl: "Poland", ru: "Russia", br: "Brazil", fr: "France", nl: "Netherlands", es: "Spain", au: "Australia", fi: "Finland", dk: "Denmark",
  rusher: "Rusher", roamer: "Roamer", lurker: "Lurker", careful: "Careful", camper: "Camper", awper: "AWPer", knifer: "Knifer", nader: tx("nadeThrower"), ninja: "Ninja", objective: tx("objectivePlayer"), weirdgun: tx("oddGuns"),
  wc3: tx("warcraftIii"), wow: tx("worldOfWarcraft"), halo: "Halo", school: "school", work: "work", cars: "cars", music: "music", lan: tx("lanParties"), cz: tx("conditionZero"), source: tx("csSource"), awp: "the AWP", sleep: "sleep", food: "food", girlfriend: "his girlfriend", footy: "football", metal: "metal",
});

export const STYLE_NOTES = (): Record<string, string> => ({
  rusher: tx("firstOutOfSpawnStraight"),
  roamer: tx("movesAroundTheMapNever"),
  lurker: tx("sneaksAroundAloneCatchesPeople"),
  careful: tx("slowAndSteadyChecksCorners"),
  camper: tx("holdsOneSpotAndWaits"),
  awper: tx("alwaysWantsTheAwp"),
  knifer: tx("lovesAKnifeKill"),
  nader: tx("throwsLotsOfGrenades"),
  ninja: tx("sneakyAndQuietGoesFor"),
  objective: tx("playsTheBombAndThe"),
  weirdgun: tx("playsOddGunsShotgunsThe"),
});

export const word = (v: string) => VALUE_WORDS()[v] ?? v;

/** "just_plays" -> "Just plays" */
export const archLabel = (n: string) => {
  const s = n.replace(/_/g, " ").trim();
  return s ? s[0].toUpperCase() + s.slice(1) : tx("noName");
};

/** "; ---- jokers and trolls" -> "Jokers and trolls" */
export const groupLabel = (g: string) => {
  const s = g.replace(/^;\s*/, "").replace(/^-+\s*/, "").replace(/\s*-+$/, "").trim();
  return s ? s[0].toUpperCase() + s.slice(1) : tx("noHeading");
};
