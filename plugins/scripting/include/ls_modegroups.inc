/* Mode groups: the small headings the modes are listed under (the Game Mode Menu, nominations,
 * the mode vote's "[Group] Mode", the app's mode lists). modes.ini's sixth field names a mode's
 * group; a line without one of ours there takes the built-in modes' own group by id, and any
 * other mode (a host's own) is in More modes, always last. The names are GM_GROUP_<ID> in
 * loner_<code>.txt. */
#if defined _ls_modegroups_included
  #endinput
#endif
#define _ls_modegroups_included

#include <ls_lang>

/* In the order they're listed; More modes last */
#define LS_GROUPS     9
#define LS_GROUP_MORE 8
stock const LS_GROUP_ID[LS_GROUPS][] = { "classic", "dm", "weapon", "zombies", "survival", "movement", "party", "rpg", "more" };

/* The built-in modes' own groups (as the 35 lines in modes.ini have them) */
stock const LS_GROUP_MODE[][] = {
	"classic", "match", "practice",
	"csdm", "csdm_ffa", "gungame", "gungame_team", "gungame_solo",
	"knife", "pistols", "deagle", "awp", "scoutz", "grenadewar",
	"zombie", "basebuilder", "zp5", "ze",
	"laststand", "br", "br_duo", "br_squads",
	"surf", "kreedz", "deathrun", "deathrace", "race",
	"hns", "hns_chase", "paintball", "jailbreak", "fun", "soccerjam",
	"war3", "shero"
};
stock const LS_GROUP_OF[sizeof LS_GROUP_MODE] = {
	0, 0, 0,
	1, 1, 1, 1, 1,
	2, 2, 2, 2, 2, 2,
	3, 3, 3, 3,
	4, 4, 4, 4,
	5, 5, 5, 5, 5,
	6, 6, 6, 6, 6, 6,
	7, 7
};

/* A mode's group from modes.ini's field (group may be ""): that group, else (none, "more" or
 * one we don't know) the built-in mode's own group by id, else More modes. The app reads it
 * the same way (extras.rs parse_mode_groups). */
stock ls_mode_group(const mode[], const group[])
{
	for (new g = 0; g < LS_GROUP_MORE; g++)
		if (equal(group, LS_GROUP_ID[g]))
			return g;
	for (new i = 0; i < sizeof LS_GROUP_MODE; i++)
		if (equali(mode, LS_GROUP_MODE[i]))
			return LS_GROUP_OF[i];
	return LS_GROUP_MORE;
}

/* A group's name in a player's language (LANG_SERVER: the server's), as a %s value */
stock ls_group_name(id, g)
{
	new key[32], out[48];
	if (g < 0 || g >= LS_GROUPS)
		g = LS_GROUP_MORE;
	formatex(key, charsmax(key), "GM_GROUP_%s", LS_GROUP_ID[g]);
	strtoupper(key);
	if (!ls_lookup(out, charsmax(out), key, id))
		copy(out, charsmax(out), LS_GROUP_ID[g]);
	return out;
}
