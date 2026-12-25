import { englishText, hasText, tr, type Vars } from "../../../i18n";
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

/** gm_people's regions (where a bot is from), by code. Apart from VALUE_WORDS' other values: "cz" is also the
 *  Condition Zero hobby, so a region's word is looked up with its trait (word(v, "region")). */
export const REGION_WORDS = (): Record<string, string> => ({
  us: tx("usa"), uk: tx("unitedKingdom"), de: tx("germany"), se: tx("sweden"), pl: tx("poland"), ru: tx("russia"), br: tx("brazil"), fr: tx("france"), nl: tx("netherlands"), es: tx("spain"), au: tx("australia"), fi: tx("finland"), dk: tx("denmark"),
  lv: tx("latvia"), tr: tx("turkey"), ua: tx("ukraine"), cn: tx("china"), ro: tx("romania"), bg: tx("bulgaria"), rs: tx("serbia"), hr: tx("croatia"), cz: tx("czechia"), sk: tx("slovakia"), hu: tx("hungary"), lt: tx("lithuania"), it: tx("italy"), pt: tx("portugal"), kz: tx("kazakhstan"), az: tx("azerbaijan"), uz: tx("uzbekistan"), vn: tx("vietnam"), id: tx("indonesia"), mn: tx("mongolia"), gr: tx("greece"), ee: tx("estonia"), by: tx("belarus"), ph: tx("philippines"), my: tx("malaysia"), tw: tx("taiwan"), jp: tx("japan"), kr: tx("southKorea"), th: tx("thailand"),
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
  ...REGION_WORDS(),
  rusher: tx("rusher"), roamer: tx("roamer"), lurker: tx("lurker"), careful: tx("careful"), camper: tx("camper"), awper: tx("styleAwper"), knifer: tx("knifer"), nader: tx("nadeThrower"), ninja: tx("ninja"), objective: tx("objectivePlayer"), weirdgun: tx("oddGuns"),
  wc3: tx("warcraftIii"), wow: tx("worldWarcraft"), halo: tx("halo"), school: tx("hobbyWord.school"), work: tx("hobbyWord.work"), cars: tx("hobbyWord.cars"), music: tx("hobbyWord.music"), lan: tx("lanParties"), cz: tx("conditionZero"), source: tx("csSource"), awp: tx("awp"), sleep: tx("hobbyWord.sleep"), food: tx("hobbyWord.food"), girlfriend: tx("hisGirlfriend"), footy: tx("hobbyWord.footy"), metal: tx("hobbyWord.metal"),
  ...Object.fromEntries(Object.values(HOBBY_GROUPS).flat().filter((id) => hasText(`people:hobbyWord.${id}`)).map((id) => [id, tx(`hobbyWord.${id}`)])),
});

/** Loner-Strike's hobbies by kind, for Bot people's Hobbies (people.ini lists the 16, then 2.0's in this
 *  order); a host's own go under "Your own" */
export const HOBBY_GROUPS: Record<string, string[]> = {
  games: ["wc3", "wow", "halo", "starcraft", "diablo", "runescape", "gta", "pokemon", "finalfantasy", "zelda", "smash", "tonyhawk", "guitarhero", "sims", "maplestory", "emulators", "newgrounds", "neopets", "habbo", "retro"],
  tabletop: ["mtg", "yugioh", "dnd", "warhammer", "chess"],
  cs: ["awp", "lan", "cz", "source", "mapping", "surf", "hltv", "skins", "netcafe"],
  sports: ["footy", "basketball", "nfl", "baseball", "hockey", "cricket", "rugby", "f1", "ufc", "tennis", "golf", "cycling", "swimming", "karate", "skatepark", "snowboarding", "surfing", "motocross", "karting", "paintball", "gym"],
  outdoors: ["fishing", "hunting", "camping", "climbing", "gardening"],
  music: ["music", "metal", "guitar", "drums", "rap", "djing", "punk", "karaoke"],
  making: ["modding", "webdesign", "drawing", "photography", "writing", "modelkits", "tuning", "collecting", "hamradio"],
  tech: ["overclocking", "linux", "irc", "limewire", "myspace"],
  tv: ["anime", "animecon", "simpsons", "wrestling"],
  jobs: ["work", "mall", "mcdonalds", "delivery", "nightshift", "mechanic", "construction", "trucking", "farming", "army"],
  life: ["school", "college", "driving", "paperround", "girlfriend", "dating", "baby", "kids", "grandkids", "divorce", "church", "dog", "cat", "aquarium", "cars", "motorbike", "food", "cooking", "beer", "sleep", "poker"],
  odd: ["falconry", "beekeeping", "juggling", "magictricks", "metaldetecting", "birdwatching"],
};
/** A hobby's own weights for some people ("region=uk:10 age=kid:0", people.ini's third field) in plain words:
 *  "UK 10, kid 0" (a region the page has no word for by its code) */
export const hobbyModsText = (mods?: string) =>
  (mods ?? "")
    .split(/\s+/)
    .map((m) => /^(\w+)=(\w+):(\d+)$/.exec(m))
    .filter((m): m is RegExpExecArray => !!m)
    .map(([, k, v, n]) => `${(k === "region" ? REGION_WORDS()[v] : undefined) ?? VALUE_WORDS()[v] ?? v.toUpperCase()} ${n}`);

/** A hobby's group (HOBBY_GROUPS), "own" for a host's own */
export const hobbyGroup = (id: string) => Object.keys(HOBBY_GROUPS).find((g) => HOBBY_GROUPS[g].includes(id)) ?? "own";
export const hobbyGroupLabel = (g: string) => tx(`hobbyGroup.${g}`);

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

/** A trait value's word; `trait` tells a region from a hobby with the same code ("cz") */
export const word = (v: string, trait?: string) => (trait === "region" ? REGION_WORDS()[v] : undefined) ?? VALUE_WORDS()[v] ?? v;
/** A hacker's level (people.rs: closet, mixed, rage). */
export const HACKER_LEVEL = (): Record<string, string> => ({ closet: tx("hackerCloset"), mixed: tx("hackerMixed"), rage: tx("hackerRage") });

const firstUp = (s: string) => (s ? s[0].toUpperCase() + s.slice(1) : s);

/** "just_plays" -> "Just plays"; one of Loner-Strike's kinds by its name (people:archetype.<name>),
 *  a host's own kind from its name. */
export const archLabel = (n: string) => {
  if (n && hasText(`people:archetype.${n}`)) return tx(`archetype.${n}`);
  const s = n.replace(/_/g, " ").trim();
  return s ? firstUp(s) : tx("noName");
};

/** Loner-Strike's group headings (people.ini's "; ---- ..." lines), by their English. */
const GROUPS = ["theEverydayMajority", "quietOnesAndLurkers", "tryhardsAndGoodPlayers", "saltyAndTilty", "jokersAndTrolls", "kidsAndTeens", "adultsAndOldTimers", "theTeamsPeople", "ruleEnforcersAndAdminWannabes", "mapPeople", "fromSomewhere", "hobbiesTheyBringUp", "grammarAndOtherSmallTypes"];

/** "; ---- jokers and trolls" -> "Jokers and trolls" (translated while it's still Loner-Strike's heading) */
export const groupLabel = (g: string) => {
  const s = firstUp(g.replace(/^;\s*/, "").replace(/^-+\s*/, "").replace(/\s*-+$/, "").trim());
  if (!s) return tx("noHeading");
  const id = GROUPS.find((k) => englishText(`people:archGroup.${k}`) === s);
  return id ? tx(`archGroup.${id}`) : s;
};

/** A personality letter's description (people.rs LETTER_DESC, English): translated by letter while
 *  it's still that English. */
export const letterDesc = (l: { letter: string; desc: string }) => {
  const s = firstUp(l.desc);
  return englishText(`people:letterDesc.${l.letter}`) === s ? tx(`letterDesc.${l.letter}`) : s;
};

/** A hacker's cheat (people.rs CHEATS: "wallhack", "no recoil"...), by its English. */
export const cheatWord = (c: string) => {
  const id = c.replace(/ (\w)/g, (_, x: string) => x.toUpperCase());
  return hasText(`people:cheat.${id}`) ? tx(`cheat.${id}`) : c;
};

/** A hobby's name on the page: what the person calls it in English chat (their [_hobby]), else
 *  Loner-Strike's name for one of its own, else its id ("skate_park" -> "skate park"). */
export const hobbyLabel = (id: string, own?: Record<string, string>) => own?.[id] || (VALUE_WORDS()[id] ?? id.replace(/_/g, " "));

/** A hobby id from a name ("Magic: The Gathering" -> "magic_the_gatheri"): small letters, digits and _,
 *  starting with a letter, 15 at most, not one of `taken` */
export function hobbyId(name: string, taken: string[]): string {
  let base = name.toLowerCase().normalize("NFKD").replace(/[^a-z0-9]+/g, "_").replace(/^[^a-z]+/, "").replace(/_+$/, "").slice(0, 15).replace(/_+$/, "");
  if (!base) base = "hobby";
  let id = base;
  for (let n = 2; taken.includes(id); n++) id = `${base.slice(0, 15 - String(n).length - 1)}_${n}`;
  return id;
}
