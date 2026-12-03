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
]);

export const ANIM_WORDS = () => ([tx("idle"), tx("walk"), tx("run"), tx("attack"), tx("flinch"), tx("die")]);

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
});
