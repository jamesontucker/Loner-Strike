// GET/POST /api/app/mode-groups as the app answers it (prefs.rs, extras.rs BUILTIN_GROUPS): the
// built-in modes' groups and order, `own` the groups other modes' modes.ini lines give, and this
// computer's Move to… kept in `moved` (a POST changes it).
export const BUILTIN_GROUPS: [string, string[]][] = [
  ["classic", ["classic", "match", "practice"]],
  ["dm", ["csdm", "csdm_ffa", "gungame", "gungame_solo", "gungame_team"]],
  ["weapon", ["awp", "scoutz", "deagle", "pistols", "knife", "grenadewar"]],
  ["zombies", ["zombie", "zp5", "ze", "basebuilder"]],
  ["survival", ["laststand", "br", "br_duo", "br_squads"]],
  ["movement", ["kreedz", "surf", "race", "deathrace", "deathrun"]],
  ["party", ["hns", "hns_chase", "jailbreak", "paintball", "soccerjam", "fun"]],
  ["rpg", ["shero", "war3"]],
];
export const GROUP_IDS = [...BUILTIN_GROUPS.map(([g]) => g), "more"];

export function modeGroupsAnswer(ids: string[], moved: Record<string, string>, post: boolean, body: unknown, own: Record<string, string> = {}): unknown {
  if (post) {
    const b = (body ?? {}) as { mode?: string; group?: string | null };
    if (!b.mode || (b.group != null && !GROUP_IDS.includes(b.group))) return { error: "Unknown mode or group.", error_key: "prefs.unknownModeGroup" };
    if (b.group == null) delete moved[b.mode];
    else moved[b.mode] = b.group;
    return { ok: true, moved };
  }
  const modes: Record<string, string> = {};
  const rank: Record<string, number> = {};
  // (every built-in mode as the shipped modes.ini lists them, and the others asked about)
  for (const id of new Set([...BUILTIN_GROUPS.flatMap(([, l]) => l), ...ids, ...Object.keys(own)])) {
    const b = BUILTIN_GROUPS.find(([, l]) => l.includes(id));
    modes[id] = own[id] ?? b?.[0] ?? "more";
    if (b) rank[id] = b[1].indexOf(id);
  }
  return { groups: GROUP_IDS, modes, rank, moved };
}
