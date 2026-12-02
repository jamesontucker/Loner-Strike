import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "people");
// Plain words for gm_people's traits, values and play styles (plugins/scripting/gm_people.sma,
// docs/bot-people.md).

export const TRAIT_WORDS = (): Record<string, { label: string; info: string }> => ({
  warmth: { label: tx("warmth"), info: tx("friendlyWarmOneSays") },
  ego: { label: tx("ego"), info: tx("showOffBragsAbout") },
  temper: { label: tx("temper"), info: tx("fastGetSaltyThings") },
  talk: { label: tx("talk"), info: tx("muchChatMostReal") },
  humor: { label: tx("humor"), info: tx("kindJokesMakeDry") },
  age: { label: tx("age"), info: tx("kidsTeensTypeJoke") },
  skill: { label: tx("skill"), info: tx("goodTalkLikeBot") },
  role: { label: tx("role"), info: tx("placeServerRegularSomeone") },
  region: { label: tx("from"), info: tx("theyreEnglishShowsNow") },
  style: { label: tx("playsLike"), info: tx("botPlaysGoesBuys") },
});

export const VALUE_WORDS = (): Record<string, string> => ({
  cold: tx("cold"), neutral: tx("neutral"), warm: tx("warm"),
  humble: tx("humble"), normal: tx("normal"), showoff: tx("showOff"),
  chill: tx("chill"), tilty: tx("tilty"),
  silent: tx("silent"), quiet: tx("quiet"), chatty: tx("chatty"), spammer: tx("spammer"),
  none: tx("none"), dry: tx("dry"), goofy: tx("goofy"), troll: tx("troll"),
  kid: tx("kid"), teen: tx("teen"), adult: tx("adult"), old: tx("oldTimer"),
  newbie: tx("newbie"), average: tx("average"), good: tx("good"), pro: tx("exClanPro"),
  regular: tx("regular"), drifter: tx("passingThrough"), admin: tx("adminWannabe"), clan: tx("clanMember"), afk: tx("oftenAway"),
  us: tx("usa"), uk: tx("unitedKingdom"), de: tx("germany"), se: tx("sweden"), pl: tx("poland"), ru: tx("russia"), br: tx("brazil"), fr: tx("france"), nl: tx("netherlands"), es: tx("spain"), au: tx("australia"), fi: tx("finland"), dk: tx("denmark"),
  rusher: tx("rusher"), roamer: tx("roamer"), lurker: tx("lurker"), careful: tx("careful"), camper: tx("camper"), awper: "AWPer", knifer: tx("knifer"), nader: tx("nadeThrower"), ninja: tx("ninja"), objective: tx("objectivePlayer"), weirdgun: tx("oddGuns"),
  wc3: tx("warcraftIii"), wow: tx("worldWarcraft"), halo: tx("halo"), school: "school", work: "work", cars: "cars", music: "music", lan: tx("lanParties"), cz: tx("conditionZero"), source: tx("csSource"), awp: tx("awp"), sleep: "sleep", food: "food", girlfriend: tx("hisGirlfriend"), footy: "football", metal: "metal",
});

export const STYLE_NOTES = (): Record<string, string> => ({
  rusher: tx("firstSpawnStraightEnemy"),
  roamer: tx("movesAroundMapNever"),
  lurker: tx("sneaksAroundAloneCatches"),
  careful: tx("slowSteadyChecksCorners"),
  camper: tx("holdsOneSpotWaits"),
  awper: tx("alwaysWantsAwp"),
  knifer: tx("lovesKnifeKill"),
  nader: tx("throwsLotsGrenades"),
  ninja: tx("sneakyQuietGoesBomb"),
  objective: tx("playsBombHostages"),
  weirdgun: tx("playsOddGunsShotguns"),
});

export const word = (v: string) => VALUE_WORDS()[v] ?? v;
/** A hacker's level (people.rs: closet, mixed, rage). */
export const HACKER_LEVEL = (): Record<string, string> => ({ closet: tx("hackerCloset"), mixed: tx("hackerMixed"), rage: tx("hackerRage") });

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
