import { tr, type Vars } from "../../../i18n";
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
  idle: { label: tx("standStill"), help: tx("staysWhereItWasPut") },
  wander: { label: tx("wander"), help: tx("walksAroundItsHomeSpot") },
  patrol: { label: tx("patrol"), help: tx("walksRoutePathCorner") },
  guard: { label: tx("guard"), help: tx("holdsItsSpotAndOnly") },
  chase: { label: tx("huntHorde"), help: tx("alwaysKnowsWhereTheNearest") },
  flee: { label: tx("keepAway"), help: tx("runsFromPeopleComesBack") },
});

export const TARGET_WORDS = (): Record<string, { label: string; help: string }> => ({
  nearest: { label: tx("nearest"), help: tx("goesForWhoeverIsClosest") },
  weakest: { label: tx("weakest"), help: tx("goesForWhoeverHasThe") },
  attacker: { label: tx("lastAttacker"), help: tx("goesForWhoeverHurtIt") },
  random: { label: tx("random"), help: tx("picksSomeoneItCanSee") },
});

export const HATES_WORDS = (): Record<string, string> => ({ all: tx("everyone"), t: tx("terrorists"), ct: "Counter-Terrorists" });
export const BLOOD_WORDS = (): Record<string, string> => ({ red: tx("red"), yellow: tx("yellow"), none: tx("none") });
export const ATTACK_WORDS = (): Record<string, string> => ({ none: tx("none"), melee: tx("melee"), ranged: tx("ranged") });

export const SOUND_WORDS = () => ([
  { label: tx("idle"), help: tx("nowAndThenWhileIt") },
  { label: tx("noticesSomeone"), help: tx("whenItSpotsAnEnemy") },
  { label: tx("attacks"), help: tx("asItStartsAnAttack") },
  { label: tx("hits"), help: tx("whenAnAttackLands") },
  { label: tx("misses"), help: tx("whenAnAttackMisses") },
  { label: tx("hurt"), help: tx("whenItSHurt") },
  { label: tx("dies"), help: tx("whenItDies") },
]);

export const ANIM_WORDS = () => ([tx("idle"), tx("walk"), tx("run"), tx("attack"), tx("flinch"), tx("die")]);

export function aggressionWords(a: number): string {
  if (a <= 0) return tx("neverStartsAFightFights");
  if (a < 0.5) return tx("territorialOnlyAttacksWhoComes");
  if (a < 0.9) return tx("attacksMostPeopleItNotices");
  return tx("attacksAnyoneItNotices");
}

/** Where a model or sound comes from, in words for a badge. */
export const KIND_WORDS = (): Record<string, string> => ({
  game: tx("everyoneHasIt"),
  hl: tx("halfLifeSOwn"),
  custom: tx("playersDownloadIt"),
  missing: tx("notInYourGame"),
  bad: tx("notAModelPath"),
});

export const TEMPLATE_WORDS = (): Record<string, string> => ({
  zombie: tx("zombieAverageSlowWanders"),
  runner: tx("runnerFastFragileHunts"),
  brute: tx("bruteToughSlowHitsHard"),
  spitter: tx("spitterShootsFromAfarRuns"),
  hound: tx("houndGuardsItsPatch"),
  turret: tx("turretDoesnTMoveShoots"),
  boss: tx("bossHugeHealthHitsVery"),
  headcrab: tx("headcrabSmallLeapsAtYou"),
  vortigaunt: tx("vortigauntZapsFromRange"),
  babygarg: tx("babyGargAHeavyBurns"),
  snark: tx("snarkTinyFastComesIn"),
  babycrab: tx("babyCrabTinyWeakIn"),
  miniturret: tx("miniTurretSmallFastFiring"),
  assassin: tx("assassinQuickShootsAndFlanks"),
  soldier: tx("soldierBurstsOfFireTakes"),
  gonarch: tx("gonarchABossToughAnd"),
});
