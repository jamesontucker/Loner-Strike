/* What a game mode is, for the talk and the habits that only fit some modes: a round's buy talk
 * ("eco", "full buy"), site and plan talk ("b rush", "who has the bomb", "rotate"), the caller's
 * round-start radio. One table for the plugins that need it (gm_botchat's play= lines, gm_humanbots'
 * radio), by the mode's id (data/gamemodes/current.txt); the 34 built-in modes as their configs and
 * plugins play them, any other mode (a host's own, a Game Mode Studio mode) from the settings it runs with.
 *
 *   LSM_TEAMS   two sides against each other (not everyone for themselves, not one side against waves)
 *   LSM_ROUNDS  rounds that end, with a freeze time (not respawning all along)
 *   LSM_BUY     CS's buy rounds: money carried over, pistol / eco / force / full (gm_botchat round=)
 *   LSM_OBJ     the map's objectives played by two CS sides: bomb sites and hostages, so site and plan
 *               talk fits (the bot brain plays plans in about these too: cs_bot_ls_plans.cpp ModeKind)
 *   LSM_ASYM    the sides aren't alike: zombies and humans, prisoners and guards, hiders and seekers,
 *               a trap runner; their own talk, never CS site plans
 *
 * Weapon modes keep the rounds and the bomb (gamemodes.sma apply_weapons): Pistols, Deagle, AWP and
 * Scoutz are played for the sites (free guns, so no buy talk); Knife Arena and Grenade War are fights,
 * not site plays (the brain plays no plans there either). Warcraft 3 and SuperHero are CS with powers.
 */
#if defined _ls_modetraits_included
  #endinput
#endif
#define _ls_modetraits_included

#define LSM_TEAMS  1
#define LSM_ROUNDS 2
#define LSM_BUY    4
#define LSM_OBJ    8
#define LSM_ASYM   16

#define LSM_CS     (LSM_TEAMS | LSM_ROUNDS | LSM_BUY | LSM_OBJ)

stock const LSM_MODE[][] = {
	"classic", "match", "war3", "shero",
	"pistols", "deagle", "awp", "scoutz",
	"knife", "grenadewar", "paintball", "fun", "surf",
	"csdm", "gungame_team", "gungame_solo", "soccerjam",
	"csdm_ffa", "gungame", "practice", "kreedz", "deathrace", "race", "br", "br_duo", "br_squads",
	"hns", "jailbreak", "deathrun", "zombie", "zp5", "ze", "basebuilder",
	"laststand"
};
stock const LSM_OF[sizeof LSM_MODE] = {
	LSM_CS, LSM_CS, LSM_CS, LSM_CS,
	LSM_TEAMS | LSM_ROUNDS | LSM_OBJ, LSM_TEAMS | LSM_ROUNDS | LSM_OBJ, LSM_TEAMS | LSM_ROUNDS | LSM_OBJ, LSM_TEAMS | LSM_ROUNDS | LSM_OBJ,
	LSM_TEAMS | LSM_ROUNDS, LSM_TEAMS | LSM_ROUNDS, LSM_TEAMS | LSM_ROUNDS, LSM_TEAMS | LSM_ROUNDS, LSM_TEAMS | LSM_ROUNDS,
	LSM_TEAMS, LSM_TEAMS, LSM_TEAMS, LSM_TEAMS,
	0, 0, 0, 0, 0, 0, 0, 0, 0,
	LSM_TEAMS | LSM_ROUNDS | LSM_ASYM, LSM_TEAMS | LSM_ROUNDS | LSM_ASYM, LSM_TEAMS | LSM_ROUNDS | LSM_ASYM, LSM_TEAMS | LSM_ROUNDS | LSM_ASYM,
	LSM_TEAMS | LSM_ROUNDS | LSM_ASYM, LSM_TEAMS | LSM_ROUNDS | LSM_ASYM, LSM_TEAMS | LSM_ROUNDS | LSM_ASYM,
	LSM_ASYM
};

/* A built-in mode's traits by id ("": no mode picked, played as Classic); -1 a mode not built in */
stock ls_mode_traits_of(const mode[])
{
	if (!mode[0])
		return LSM_CS;
	for (new i = 0; i < sizeof LSM_MODE; i++)
		if (equal(mode, LSM_MODE[i]))
			return LSM_OF[i];
	return -1;
}

/* A mode's traits: a built-in one's from the table; any other's from the settings it runs with now (teams
 * unless free for all; rounds unless they never end or bots respawn; the sites unless the bomb is off or the
 * guns are knives or grenades only). A mode not built in never gets buy talk (as before this table) */
stock ls_mode_traits(const mode[])
{
	new t = ls_mode_traits_of(mode);
	if (t >= 0)
		return t;
	t = 0;
	if (!get_cvar_num("mp_freeforall"))
		t |= LSM_TEAMS;
	new inf[8];
	get_cvar_string("mp_round_infinite", inf, charsmax(inf));
	if ((!inf[0] || equal(inf, "0")) && !get_cvar_num("bot_deathmatch"))
		t |= LSM_ROUNDS;
	new w = get_cvar_num("gm_weapons");
	if ((t & LSM_TEAMS) && (t & LSM_ROUNDS) && !get_cvar_num("gm_nobomb") && w != 1 && w != 6)
		t |= LSM_OBJ;
	return t;
}

/* The mode that's on (gamemodes keeps its id in data/gamemodes/current.txt), "" none */
stock ls_mode_now(out[], len)
{
	out[0] = 0;
	new path[128];
	get_datadir(path, charsmax(path));
	add(path, charsmax(path), "/gamemodes/current.txt");
	new f = fopen(path, "rt");
	if (!f)
		return;
	fgets(f, out, len);
	fclose(f);
	trim(out);
}
