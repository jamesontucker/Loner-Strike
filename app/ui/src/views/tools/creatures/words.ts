import { fmtNumber, fmtPercent, hasText, tr, type Vars } from "../../../i18n";
import type { Creature } from "./creaturesApi";
const tx = (k: string, v?: Vars) => tr(k, v, "creatures");
// Plain words for Creature Studio's controls (docs/CREATURES.md says what each does in the game).

export const CATEGORY_WORDS = (): Record<string, string> => ({
  infected: tx("infected"),
  alien: tx("alien"),
  wildlife: tx("wildlife"),
  mechanical: tx("machine"),
  boss: tx("boss"),
  special: tx("special"),
});

export const BEHAVIOUR_WORDS = (): Record<string, { label: string; help: string }> => ({
  idle: { label: tx("standStill"), help: tx("staysPutUntilNotices") },
  wander: { label: tx("wander"), help: tx("walksAroundHomeSpot") },
  patrol: { label: tx("patrol"), help: tx("walksRoutePathCorner") },
  guard: { label: tx("guard"), help: tx("holdsSpotFightsNear") },
  chase: { label: tx("huntHorde"), help: tx("alwaysKnowsNearestEnemy") },
  flee: { label: tx("keepAway"), help: tx("runsPeopleComesBack") },
});

export const TARGET_WORDS = (): Record<string, { label: string; help: string }> => ({
  nearest: { label: tx("nearest"), help: tx("goesWhoeverClosest") },
  weakest: { label: tx("weakest"), help: tx("goesWhoeverLeastHealth") },
  attacker: { label: tx("lastAttacker"), help: tx("goesWhoeverHurtLast") },
  random: { label: tx("random"), help: tx("picksSomeoneSeeRandom") },
});

export const HATES_WORDS = (): Record<string, string> => ({ all: tx("everyone"), t: tx("terrorists"), ct: tx("counterTerrorists") });
export const BLOOD_WORDS = (): Record<string, string> => ({ red: tx("red"), yellow: tx("yellow"), none: tx("none") });
export const ATTACK_WORDS = (): Record<string, string> => ({ none: tx("none"), melee: tx("melee"), ranged: tx("ranged") });

export const SOUND_WORDS = () => ([
  { label: tx("idle"), add: tx("addSound.idle"), help: tx("nowWhileNothing") },
  { label: tx("noticesSomeone"), add: tx("addSound.noticesSomeone"), help: tx("spotsEnemy") },
  { label: tx("attacks"), add: tx("addSound.attacks"), help: tx("startsAttack") },
  { label: tx("hits"), add: tx("addSound.hits"), help: tx("attackLands") },
  { label: tx("misses"), add: tx("addSound.misses"), help: tx("attackMisses") },
  { label: tx("hurt"), add: tx("addSound.hurt"), help: tx("whenHurt") },
  { label: tx("dies"), add: tx("addSound.dies"), help: tx("whenDies") },
  { label: tx("fly.wings"), add: tx("addSound.wings"), help: tx("fly.wingsHelp") },
]);

export const ANIM_WORDS = () => ([tx("idle"), tx("walk"), tx("run"), tx("attack"), tx("flinch"), tx("die"), tx("roost")]);

export function aggressionWords(a: number): string {
  if (a <= 0) return tx("neverStartsFightFights");
  if (a < 0.5) return tx("territorialAttacksComesClose");
  if (a < 0.9) return tx("attacksMostPeopleNotices");
  return tx("attacksAnyoneNotices");
}

/** Where a model or sound comes from, in words for a badge. */
export const KIND_WORDS = (): Record<string, string> => ({
  game: tx("everyoneHas"),
  hl: tx("halfLifesOwn"),
  custom: tx("playersDownload"),
  missing: tx("notGame"),
  bad: tx("notModelPath"),
});

export const TEMPLATE_WORDS = (): Record<string, string> => ({
  zombie: tx("zombieAverageSlowWanders"),
  runner: tx("runnerFastFragileHunts"),
  brute: tx("bruteToughSlowHits"),
  spitter: tx("spitterShootsAfarRuns"),
  hound: tx("houndGuardsPatch"),
  turret: tx("turretDoesntMoveShoots"),
  boss: tx("bossHugeHealthHits"),
  headcrab: tx("headcrabSmallLeaps"),
  vortigaunt: tx("vortigauntZapsRange"),
  babygarg: tx("babyGargHeavyBurns"),
  snark: tx("snarkTinyFastComes"),
  babycrab: tx("babyCrabTinyWeak"),
  miniturret: tx("miniTurretSmallFast"),
  assassin: tx("assassinQuickShootsFlanks"),
  soldier: tx("soldierBurstsFireTakes"),
  gonarch: tx("gonarchBossToughHuge"),
  controller: tx("controllerFliesFiresBalls"),
  stukabat: tx("stukabatFliesFlocksRoosts"),
});

// One line in plain words about how a type plays: the same as tools/creatures.rs summary(),
// written here so it shows in the app's language (creatures:summary.*).
const num = (v: number) => fmtNumber(Math.round(v * 1000) / 1000);
function rateWords(r: number): string {
  if (Math.abs(r - 1) < 0.05) return tx("summary.rateOnce");
  if (r < 1) return tx("summary.rateEvery", { seconds: num(Math.round((1 / r) * 10) / 10) });
  return tx("summary.rateTimes", { times: num(r) });
}
export function typeSummary(t: Creature): string {
  const whatId = !t.moves ? "turret" : t.category;
  const thing = hasText(`creatures:summary.what.${whatId}`) ? tx(`summary.what.${whatId}`) : whatId;
  const what = t.friendly ? tx("summary.friendly", { what: thing }) : thing;
  const tough = t.hp >= 1500 ? "boss" : t.hp >= 300 ? "tough" : t.hp <= 60 ? "fragile" : "average";
  const flies = t.movement === "fly";
  const speedId = t.speed >= 280 ? "fast" : t.speed >= 200 ? "quick" : t.speed >= 120 ? "slow" : "verySlow";
  const speed = !t.moves ? "" : tx(`summary.${flies ? "fly" : "speed"}.${speedId}`);
  const mood = t.friendly ? "friendly" : t.aggression >= 0.8 ? "anyone" : t.aggression > 0 ? "close" : t.flee_hp > 0 || t.attack === "none" ? "never" : "back";
  const attack =
    t.attack === "melee" ? tx("summary.melee", { damage: num(t.damage), rate: rateWords(t.attack_rate) })
    : t.attack === "ranged" && (t.projectile || t.volley > 1)
      ? tx(t.projectile ? "summary.rangedProjectile" : "summary.rangedVolley", { damage: num(t.damage), rate: rateWords(t.attack_rate), range: num(t.attack_range), volley: t.volley > 1 ? tx("summary.volley", { count: t.volley }) : "" })
    : t.attack === "ranged" ? tx("summary.ranged", { damage: num(t.damage), rate: rateWords(t.attack_rate), range: num(t.attack_range) })
    : "";
  // (a flier: roosting and flocks, after where it goes)
  const air = !flies ? "" : (t.roost ? tx("summary.roosts") : "") + (t.flock[1] > 1 ? tx("summary.flock", { flock: t.flock[0] === t.flock[1] ? String(t.flock[0]) : `${t.flock[0]}-${t.flock[1]}` }) : "");
  const home = ["chase", "guard", "patrol", "wander", "flee"].includes(t.behaviour) ? t.behaviour : "idle";
  return tx("summary.line", {
    who: tx(`summary.who.${tough}`, { what }),
    speed,
    mood: tx(`summary.mood.${mood}`),
    attack,
    home: tx(`summary.home.${home}`, { radius: num(t.radius) }) + air,
    flee: t.flee_hp > 0 && t.aggression > 0 ? tx("summary.flee", { percent: fmtPercent(Math.round(t.flee_hp * 100), 0) }) : "",
    respawn: t.respawn > 0 ? tx("summary.respawn", { seconds: num(t.respawn) }) : "",
  });
}
