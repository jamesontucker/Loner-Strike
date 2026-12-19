/*
 * ls_fx.inc - Loner-Strike's one effects system: the game's own temporary effects (TE_*), stock
 * sprites, screen shake and fade, under one budget. Weapon Studio (gm_customweapons) and Game Mode
 * Studio's generated modes both draw their effects through it (docs/WEAPONS.md §7.2).
 *
 * The kinds keep Game Mode Studio's names (Effect Burst, Dynamic Light, Place Decal, Beam Ring,
 * Trail, Tracer, Beam, Sprite At, Screen Shake, Screen Fade), and its per-frame budget: an effect
 * message is skipped (never queued) once the frame's budget is used, and that's logged once a
 * second. A Game Mode Studio plugin defines LSFX_USE_LSG before including this, so effects take
 * room from the mode's own budget (lsg_msg_room: messages a frame and each client's bytes).
 *
 * Written effect lists (weapons.ini fx_<event> keys, and anything else that wants them):
 *
 *     <kind> key=value key=value ... | <kind> ...
 *
 *   kinds:  light smoke sparks tracer beam trail decal blood explosion ring streak sprite
 *           firework implosion tar teleport lava shake fade
 *   keys:   color=r,g,b (or #rrggbb)  size=<n>  life=<seconds>  count=<n>  bright=<0-255>
 *           sprite=sprites/<file>.spr  decal=<name, e.g. {scorch1>  who=self|target|near
 *
 *   size means: a light's or ring's radius, smoke/explosion/sprite scale (10 = normal), a beam's or
 *   trail's width, a shake's strength, a blood's or streak's amount.
 *
 * Use:
 *   plugin_precache:  lsfx_precache(); n = lsfx_parse("light color=255,80,0 size=120", list, 4)
 *   when it happens:  lsfx_shot(id) once per shot (the per-shot cap), then
 *                     lsfx_play(list[k], at, to, ent, owner, target, normal)
 */

#if defined _ls_fx_included
	#endinput
#endif
#define _ls_fx_included

#include <amxmodx>
#include <fakemeta>

enum
{
	LSFX_NONE = 0,
	LSFX_LIGHT,
	LSFX_SMOKE,
	LSFX_SPARKS,
	LSFX_TRACER,
	LSFX_BEAM,
	LSFX_TRAIL,
	LSFX_DECAL,
	LSFX_BLOOD,
	LSFX_EXPLOSION,
	LSFX_RING,
	LSFX_STREAK,
	LSFX_SPRITE,
	LSFX_FIREWORK,
	LSFX_IMPLOSION,
	LSFX_TAR,
	LSFX_TELEPORT,
	LSFX_LAVA,
	LSFX_SHAKE,
	LSFX_FADE,
	LSFX_KINDS
};

/* the written word of each kind */
stock const LSFX_WORDS[LSFX_KINDS][] = { "none", "light", "smoke", "sparks", "tracer", "beam", "trail", "decal", "blood",
	"explosion", "ring", "streak", "sprite", "firework", "implosion", "tar", "teleport", "lava", "shake", "fade" };
/* Game Mode Studio's name for it (the log says these) */
stock const LSFX_TITLES[LSFX_KINDS][] = { "None", "Dynamic Light", "Effect Burst", "Effect Burst", "Tracer", "Beam", "Trail",
	"Place Decal", "Effect Burst", "Explosion", "Beam Ring", "Streak Splash", "Sprite At", "Effect Burst", "Effect Burst",
	"Effect Burst", "Effect Burst", "Effect Burst", "Screen Shake", "Screen Fade" };
/* the messages one costs */
stock const LSFX_COST[LSFX_KINDS] = { 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1 };

/* who a screen effect is for */
enum { LSFX_WHO_TARGET = 0, LSFX_WHO_SELF, LSFX_WHO_NEAR };

enum _:LsFx
{
	LSFX_KIND,
	LSFX_R,
	LSFX_G,
	LSFX_B,
	LSFX_SIZE,
	LSFX_LIFE,      /* tenths of a second */
	LSFX_COUNT,
	LSFX_BRIGHT,
	LSFX_SPR,       /* model index of the sprite, 0 = the kind's stock one */
	LSFX_DECALI,    /* decal index, -1 = the kind's own */
	LSFX_WHO
};

/* ---- limits (cvars, made by lsfx_precache) ---- */
stock g_lsfxCvFrame, g_lsfxCvShot, g_lsfxCvSecond;
stock Float:g_lsfxAt, g_lsfxN, Float:g_lsfxSaid;
/* a shot's lines (the beams, trails and tracers that show where it went: a chain's links, pellets,
   ricochets) have room of their own, so its hit effects can't use it up: a first line and 8 more */
#define LSFX_LINES 9
stock g_lsfxLineN[33], g_lsfxKeep[33], bool:g_lsfxLine;
stock g_lsfxShotN[33], g_lsfxSecN[33], Float:g_lsfxSecAt[33], g_lsfxSkipped;

/* ---- stock sprites ---- */
stock g_lsfxBeam, g_lsfxSmoke, g_lsfxExplode, g_lsfxBlood, g_lsfxSpray, g_lsfxRing, g_lsfxGlow, g_lsfxShake, g_lsfxFade;

/* ---- files: a broken model or one too many stops the server, so both are checked first ---- */

/* what's left for the game and the mode's own plugins of the engine's 512 models and 512 sounds
   (they come after ours: some 190 and 310 with a stock mode), besides the map's own brush models */
#define LSFX_MODEL_ROOM 240
#define LSFX_SOUND_ROOM 380
stock g_lsfxMapModels = -1;

/* every place the game reads files from, as precache does: the mod's folder, its _downloads, and the
   base game's valve folder (a stock Half-Life model like models/player/barney lives there). The
   default "GAME" leaves valve out, so a whole valve model read as missing and was called broken */
#define LSFX_ALL_PATHS NULL_STRING

/* how many brush models (doors, walls, buttons...) this map has: the engine counts each as a model */
stock lsfx_map_models()
{
	if (g_lsfxMapModels >= 0)
		return g_lsfxMapModels;
	g_lsfxMapModels = 0;
	new p[80], map[64], len = 0;
	get_mapname(map, charsmax(map));
	formatex(p, charsmax(p), "maps/%s.bsp", map);
	new f = fopen(p, "rb", true, LSFX_ALL_PATHS);
	if (f)
	{
		/* (a .bsp: the version, then 15 lumps' place and length; the 15th is the models, 64 bytes each) */
		fseek(f, 4 + 14 * 8 + 4, SEEK_SET);
		fread(f, len, BLOCK_INT);
		fclose(f);
		g_lsfxMapModels = clamp(len / 64, 0, 512);
	}
	return g_lsfxMapModels;
}

stock bool:g_lsfxModelsFull, bool:g_lsfxSoundsFull;
/* whose files are being loaded, for the log: "weapon Plasma Rifle (plasma_rifle)" */
stock g_lsfxFor[96] = "an effect";

/* a file left out, for the app as well as the log: one line in data/gamemodes/content_left_out.txt
   (map, time, whose, kind, file, why, the map's own models), which gm_content puts in
   content_status.json once everything is loaded (Settings and the studios show it in plain words) */
stock lsfx_left_out(const kind[], const p[], const why[])
{
	new path[128], map[32];
	get_datadir(path, charsmax(path));
	add(path, charsmax(path), "/gamemodes/content_left_out.txt");
	/* (a few dozen lines a map at most; a server without gm_content stops adding at 32 KB) */
	if (file_size(path, FSOPT_BYTES_COUNT) > 32768)
		return;
	new f = fopen(path, "at");
	if (!f)
		return;
	get_mapname(map, charsmax(map));
	new who[96];
	copy(who, charsmax(who), g_lsfxFor);
	replace_all(who, charsmax(who), "^t", " ");
	fprintf(f, "%s^t%d^t%s^t%s^t%s^t%s^t%d^n", map, get_systime(), who, kind, p, why, lsfx_map_models());
	fclose(f);
}

/* does this model (.mdl) or sprite (.spr) read as one? (the engine ends the server on one that doesn't) */
stock bool:lsfx_file_good(const p[])
{
	new n = strlen(p);
	if (n < 5 || n > 120)
		return false;
	new size = file_size(p, FSOPT_BYTES_COUNT, true, LSFX_ALL_PATHS), f = fopen(p, "rb", true, LSFX_ALL_PATHS);
	if (!f)
		return false;
	new id = 0, ver = 0, len = 0;
	fread(f, id, BLOCK_INT);
	fread(f, ver, BLOCK_INT);
	new bool:good, groups = 0, textures = 1;
	if (equali(p[n - 4], ".mdl"))
	{
		/* "IDST", version 10, and no shorter than it says it is */
		fseek(f, 72, SEEK_SET);
		fread(f, len, BLOCK_INT);
		good = id == 0x54534449 && ver == 10 && size >= 244 && 0 < len <= size;
		/* its sequence groups and textures: more than one group lives in <name>01.mdl..., no textures in
		   <name>T.mdl, and the game needs those files too */
		fseek(f, 172, SEEK_SET);
		fread(f, groups, BLOCK_INT);
		fseek(f, 180, SEEK_SET);
		fread(f, textures, BLOCK_INT);
	}
	else
		good = id == 0x50534449 && ver == 2 && size > 44;
	fclose(f);
	if (good && equali(p[n - 4], ".mdl"))
	{
		new side[128];
		if (textures == 0)
		{
			copy(side, charsmax(side), p);
			formatex(side[n - 4], charsmax(side) - (n - 4), "T.mdl");
			if (!file_exists(side, true))
				good = false;
		}
		for (new g = 1; good && g < clamp(groups, 1, 100); g++)
		{
			copy(side, charsmax(side), p);
			formatex(side[n - 4], charsmax(side) - (n - 4), "%02d.mdl", g);
			if (!file_exists(side, true))
				good = false;
		}
	}
	return good;
}

/* precaches a model or sprite (call it in plugin_precache): its number, 0 when it can't be used (logged) */
stock lsfx_model(const p[])
{
	if (!lsfx_file_good(p))
	{
		log_amx("[left out] %s: %s is broken (not a whole model or sprite file, or a model without its T or 01 file beside it), so the stock one is used. Import it again.", g_lsfxFor, p);
		lsfx_left_out("model", p, "broken");
		return 0;
	}
	if (g_lsfxModelsFull || lsfx_map_models() >= 510 - LSFX_MODEL_ROOM)
	{
		log_amx("[left out] %s: %s isn't loaded on this map, so the stock one is used. The game takes 512 models; this map has %d of its own, and too few are left.", g_lsfxFor, p, lsfx_map_models());
		lsfx_left_out("model", p, "full");
		return 0;
	}
	new i = precache_model(p);
	/* (its number counts the map's brush models already: they're in the list before any plugin's) */
	if (i >= 510 - LSFX_MODEL_ROOM)
		g_lsfxModelsFull = true;
	return i;
}

/* the same for a sound (its file already found): 1, or 0 when there's no room */
stock lsfx_sound(const p[])
{
	if (g_lsfxSoundsFull)
	{
		log_amx("[left out] %s: sound %s isn't loaded on this map: the game takes 512 sounds, and too few are left.", g_lsfxFor, p);
		lsfx_left_out("sound", p, "full");
		return 0;
	}
	if (precache_sound(p) >= 511 - LSFX_SOUND_ROOM)
		g_lsfxSoundsFull = true;
	return 1;
}

/* a stock sprite (the beam's when this game hasn't got it: a missing file ends the server) */
stock lsfx_stock(const p[])
	return file_exists(p, true) ? precache_model(p) : g_lsfxBeam;

stock lsfx_precache()
{
	g_lsfxBeam = precache_model("sprites/laserbeam.spr");
	g_lsfxSmoke = lsfx_stock("sprites/steam1.spr");
	g_lsfxExplode = lsfx_stock("sprites/zerogxplode.spr");
	g_lsfxBlood = lsfx_stock("sprites/blood.spr");
	g_lsfxSpray = lsfx_stock("sprites/bloodspray.spr");
	g_lsfxRing = lsfx_stock("sprites/shockwave.spr");
	g_lsfxGlow = lsfx_stock("sprites/glow01.spr");
	/* messages a server frame: Game Mode Studio's default budget */
	g_lsfxCvFrame = register_cvar("ls_fx_frame", "48");
	/* effect messages one shot may send besides its lines (a 9-pellet shotgun with sparks on every pellet: 6) */
	g_lsfxCvShot = register_cvar("ls_fx_shot", "6");
	/* effect messages one player's weapons and abilities may send a second */
	g_lsfxCvSecond = register_cvar("ls_fx_second", "60");
}

/* a new shot (one use of an ability, one projectile going off) starts: the per-shot count starts
   over. keep: how much of the owner's second stays free for lines (-1: as it was). */
stock lsfx_shot(owner, keep = -1)
{
	if (!(1 <= owner <= 32))
		return;
	g_lsfxShotN[owner] = 0;
	g_lsfxLineN[owner] = 0;
	if (keep >= 0)
		g_lsfxKeep[owner] = keep;
}

/* an effect list that shows where a shot went: its first beam, trail or tracer is a line */
stock lsfx_play_line(const list[][LsFx], n, const Float:at[3], const Float:to[3], ent, owner, const Float:normal[3])
{
	new drawn = 0, bool:had = false;
	for (new k = 0; k < n; k++)
	{
		new kind = list[k][LSFX_KIND];
		if (!had && (kind == LSFX_BEAM || kind == LSFX_TRAIL || kind == LSFX_TRACER))
			had = g_lsfxLine = true;
		drawn += lsfx_play(list[k], at, to, ent, owner, 0, normal);
		g_lsfxLine = false;
	}
	return drawn;
}

/* ---- a shot's line starts at the gun it's seen to come from (what it hits is worked out from the eye) ---- */

/* the line being drawn starts at this: player | attachment << 12, 0 for where it's told to */
stock g_lsfxGun, Trie:g_lsfxAtt;

/* has a model an attachment (a view model's muzzle, a player's hand)? Without one the client would draw
   from anywhere. Each file's read once a map */
stock bool:lsfx_has_att(const path[])
{
	if (!path[0])
		return false;
	if (g_lsfxAtt == Invalid_Trie)
		g_lsfxAtt = TrieCreate();
	new n = 0;
	if (TrieGetCell(g_lsfxAtt, path, n))
		return n > 0;
	new f = fopen(path, "rb", true, LSFX_ALL_PATHS), id = 0;
	if (f)
	{
		/* (studiohdr_t: numattachments) */
		fread(f, id, BLOCK_INT);
		if (id == 0x54534449 && !fseek(f, 212, SEEK_SET))
			fread(f, n, BLOCK_INT);
		fclose(f);
	}
	TrieSetCell(g_lsfxAtt, path, n);
	return n > 0;
}

/* a player's gun for TE_BEAMENTPOINT: the muzzle of their own view model, the hand for everyone else;
   0 when their models have none, or they look through a scope (no gun in view) */
stock lsfx_gun(id)
{
	if (!(1 <= id <= MaxClients) || !is_user_alive(id))
		return 0;
	new path[128], name[48];
	if (!is_user_bot(id))
	{
		new Float:fov;
		pev(id, pev_fov, fov);
		if (0.0 < fov < 89.0)
			return 0;
		pev(id, pev_viewmodel2, path, charsmax(path));
		if (!lsfx_has_att(path))
			return 0;
	}
	get_user_info(id, "model", name, charsmax(name));
	formatex(path, charsmax(path), "models/player/%s/%s.mdl", name, name);
	return lsfx_has_att(path) ? id | 0x1000 : 0;
}

/* where a shot from the eye is seen to start: in front, to the right and below (less so when what it
   hits is close, and never past a wall). Returns the gun to start at instead, 0 for none */
stock lsfx_gun_at(id, const Float:eye[3], const Float:to[3], Float:at[3])
{
	new Float:ang[3], Float:f[3], Float:r[3], Float:u[3], Float:l = get_distance_f(eye, to);
	pev(id, pev_v_angle, ang);
	engfunc(EngFunc_AngleVectors, ang, f, r, u);
	new Float:k = floatmin(l / 60.0, 1.0);
	for (new i = 0; i < 3; i++)
		at[i] = eye[i] + (f[i] * 24.0 + r[i] * 6.5 - u[i] * 5.0) * k;
	engfunc(EngFunc_TraceLine, eye, at, IGNORE_MONSTERS, id, 0);
	new Float:part;
	get_tr2(0, TR_flFraction, part);
	if (part < 1.0)
		get_tr2(0, TR_vecEndPos, at);
	return part < 1.0 || l < 64.0 ? 0 : lsfx_gun(id);
}

/* lsfx_play_line for a shot's first stretch, from the shooter's eye */
stock lsfx_play_shot(const list[][LsFx], n, const Float:eye[3], const Float:to[3], owner, const Float:normal[3])
{
	new Float:at[3];
	g_lsfxGun = lsfx_gun_at(owner, eye, to, at);
	new drawn = lsfx_play_line(list, n, at, to, 0, owner, normal);
	g_lsfxGun = 0;
	return drawn;
}

stock lsfx_said(const what[], const why[])
{
	g_lsfxSkipped++;
	new Float:now = get_gametime();
	if (now - g_lsfxSaid >= 1.0)
	{
		g_lsfxSaid = now;
		log_amx("[effects] %s skipped: %s (%d skipped so far)", what, why, g_lsfxSkipped);
	}
}

/* room for an effect of cost messages, sent for owner (0 = nobody's) */
stock bool:lsfx_room(const what[], cost, owner)
{
	new Float:now = get_gametime();
	new bool:line = g_lsfxLine && 1 <= owner <= 32 && g_lsfxLineN[owner] + cost <= LSFX_LINES;
	if (1 <= owner <= 32)
	{
		if (!line && g_lsfxShotN[owner] + cost > max(get_pcvar_num(g_lsfxCvShot), 1))
		{
			lsfx_said(what, "past the effects a shot may send (ls_fx_shot)");
			return false;
		}
		if (now - g_lsfxSecAt[owner] >= 1.0 || now < g_lsfxSecAt[owner])
		{
			g_lsfxSecAt[owner] = now;
			g_lsfxSecN[owner] = 0;
		}
		new second = max(get_pcvar_num(g_lsfxCvSecond), 1);
		if (g_lsfxSecN[owner] + cost > (line ? second : max(second - g_lsfxKeep[owner], 1)))
		{
			lsfx_said(what, "past the effects a player may send a second (ls_fx_second)");
			return false;
		}
	}
#if defined LSFX_USE_LSG
	if (!lsg_msg_room(what, cost, 0, max(get_pcvar_num(g_lsfxCvFrame), 1)))
		return false;
#else
	if (now != g_lsfxAt)
	{
		g_lsfxAt = now;
		g_lsfxN = 0;
	}
	if (g_lsfxN + cost > max(get_pcvar_num(g_lsfxCvFrame), 1))
	{
		lsfx_said(what, "too many effects this server frame (ls_fx_frame)");
		return false;
	}
	g_lsfxN += cost;
#endif
	if (1 <= owner <= 32)
	{
		if (line)
			g_lsfxLineN[owner] += cost;
		else
			g_lsfxShotN[owner] += cost;
		g_lsfxSecN[owner] += cost;
	}
	return true;
}

/* ---- reading written effects ---- */

stock lsfx_kind(const word[])
{
	for (new k = 1; k < LSFX_KINDS; k++)
		if (equali(word, LSFX_WORDS[k]))
			return k;
	/* Game Mode Studio's words for a few */
	if (equali(word, "dlight") || equali(word, "dynamic_light"))
		return LSFX_LIGHT;
	if (equali(word, "flash"))
		return LSFX_LIGHT;
	return LSFX_NONE;
}

stock lsfx_defaults(fx[LsFx], kind)
{
	fx[LSFX_KIND] = kind;
	fx[LSFX_R] = 255;
	fx[LSFX_G] = 200;
	fx[LSFX_B] = 120;
	fx[LSFX_COUNT] = 1;
	fx[LSFX_BRIGHT] = 200;
	fx[LSFX_SPR] = 0;
	fx[LSFX_DECALI] = -1;
	fx[LSFX_WHO] = LSFX_WHO_TARGET;
	switch (kind)
	{
		case LSFX_LIGHT: { fx[LSFX_SIZE] = 150; fx[LSFX_LIFE] = 2; }
		case LSFX_SMOKE: { fx[LSFX_SIZE] = 10; fx[LSFX_LIFE] = 10; }
		case LSFX_BEAM, LSFX_TRACER: { fx[LSFX_SIZE] = 10; fx[LSFX_LIFE] = 2; }
		case LSFX_TRAIL: { fx[LSFX_SIZE] = 6; fx[LSFX_LIFE] = 5; }
		case LSFX_EXPLOSION: { fx[LSFX_SIZE] = 20; fx[LSFX_LIFE] = 10; }
		case LSFX_RING: { fx[LSFX_SIZE] = 200; fx[LSFX_LIFE] = 4; }
		case LSFX_STREAK: { fx[LSFX_SIZE] = 20; fx[LSFX_LIFE] = 5; }
		case LSFX_BLOOD: { fx[LSFX_SIZE] = 10; fx[LSFX_LIFE] = 5; fx[LSFX_R] = 247; }
		case LSFX_SPRITE: { fx[LSFX_SIZE] = 10; fx[LSFX_LIFE] = 5; }
		case LSFX_SHAKE: { fx[LSFX_SIZE] = 8; fx[LSFX_LIFE] = 10; }
		case LSFX_FADE: { fx[LSFX_SIZE] = 100; fx[LSFX_LIFE] = 5; fx[LSFX_R] = 255; fx[LSFX_G] = 255; fx[LSFX_B] = 255; }
		default: { fx[LSFX_SIZE] = 10; fx[LSFX_LIFE] = 5; }
	}
}

stock lsfx_hex(c)
{
	if ('0' <= c <= '9')
		return c - '0';
	if ('a' <= c <= 'f')
		return c - 'a' + 10;
	if ('A' <= c <= 'F')
		return c - 'A' + 10;
	return 0;
}

stock lsfx_color(const v[], fx[LsFx])
{
	if (v[0] == '#' && strlen(v) >= 7)
	{
		fx[LSFX_R] = lsfx_hex(v[1]) * 16 + lsfx_hex(v[2]);
		fx[LSFX_G] = lsfx_hex(v[3]) * 16 + lsfx_hex(v[4]);
		fx[LSFX_B] = lsfx_hex(v[5]) * 16 + lsfx_hex(v[6]);
		return;
	}
	new a[8], rest[24], b[8], c[8];
	copy(rest, charsmax(rest), v);
	strtok(rest, a, charsmax(a), rest, charsmax(rest), ',');
	strtok(rest, b, charsmax(b), c, charsmax(c), ',');
	fx[LSFX_R] = clamp(str_to_num(a), 0, 255);
	fx[LSFX_G] = clamp(str_to_num(b), 0, 255);
	fx[LSFX_B] = clamp(str_to_num(c), 0, 255);
}

/* true while reading something this game won't use (a class no mode or map here hands out): a sprite
   its effects name isn't loaded */
stock bool:g_lsfxSkip;

/* a sprite file a written effect names: a safe relative sprites/ path that's there (else 0) */
stock lsfx_sprite_file(const p[])
{
	if (g_lsfxSkip)
		return 0;
	new n = strlen(p);
	if (n < 12 || n > 95 || !equali(p, "sprites/", 8) || !equali(p[n - 4], ".spr") || containi(p, "..") >= 0 || contain(p, "\") >= 0 || contain(p, ":") >= 0)
		return 0;
	if (!file_exists(p, true))
	{
		log_amx("[effects] missing %s: the effect's stock sprite is used", p);
		return 0;
	}
	return lsfx_model(p);
}

/* "kind key=value ... | kind ..." into out (max at most); call it in plugin_precache (a named
   sprite is precached then). Unknown kinds and keys are skipped. */
stock lsfx_parse(const text[], out[][LsFx], max)
{
	new n = 0, rest[400], one[160], word[48], key[16], val[96];
	copy(rest, charsmax(rest), text);
	while (rest[0] && n < max)
	{
		/* (entries are split by | : weapons.ini takes ; as a comment) */
		new tmp[400];
		copy(tmp, charsmax(tmp), rest);
		strtok(tmp, one, charsmax(one), rest, charsmax(rest), '|');
		trim(one);
		if (!one[0])
			continue;
		/* the kind, then key=value words */
		new pos = 0, first = 1, kind = LSFX_NONE;
		while (one[pos])
		{
			new used = 0;
			while (one[pos] == ' ' || one[pos] == 9)
				pos++;
			if (!one[pos])
				break;
			while (one[pos + used] && one[pos + used] != ' ' && one[pos + used] != 9 && used < charsmax(word))
			{
				word[used] = one[pos + used];
				used++;
			}
			word[used] = 0;
			pos += used;
			if (first)
			{
				first = 0;
				kind = lsfx_kind(word);
				if (kind == LSFX_NONE)
					break;
				lsfx_defaults(out[n], kind);
				continue;
			}
			new eq = contain(word, "=");
			if (eq <= 0)
				continue;
			copy(key, min(eq, charsmax(key)), word);
			copy(val, charsmax(val), word[eq + 1]);
			if (equali(key, "color") || equali(key, "colour"))
				lsfx_color(val, out[n]);
			else if (equali(key, "size"))
				out[n][LSFX_SIZE] = clamp(str_to_num(val), 1, 4096);
			else if (equali(key, "life"))
				out[n][LSFX_LIFE] = clamp(floatround(str_to_float(val) * 10.0), 1, 250);
			else if (equali(key, "count"))
				out[n][LSFX_COUNT] = clamp(str_to_num(val), 1, 10);
			else if (equali(key, "bright"))
				out[n][LSFX_BRIGHT] = clamp(str_to_num(val), 0, 255);
			else if (equali(key, "sprite"))
				out[n][LSFX_SPR] = lsfx_sprite_file(val);
			else if (equali(key, "decal"))
			{
				new d = engfunc(EngFunc_DecalIndex, val);
				out[n][LSFX_DECALI] = d >= 0 ? d : -1;
			}
			else if (equali(key, "who"))
				out[n][LSFX_WHO] = equali(val, "self") ? LSFX_WHO_SELF : (equali(val, "near") ? LSFX_WHO_NEAR : LSFX_WHO_TARGET);
		}
		if (kind != LSFX_NONE)
		{
			/* sizes as each message can carry them */
			switch (kind)
			{
				case LSFX_LIGHT: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 10, 2550);
				case LSFX_SMOKE, LSFX_EXPLOSION, LSFX_SPRITE, LSFX_BLOOD: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 1, 255);
				case LSFX_BEAM, LSFX_TRACER, LSFX_TRAIL: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 1, 255);
				case LSFX_RING: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 8, 4096);
				case LSFX_STREAK: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 1, 255);
				case LSFX_SHAKE: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 1, 15);
				case LSFX_FADE: out[n][LSFX_SIZE] = clamp(out[n][LSFX_SIZE], 1, 255);
			}
			n++;
		}
	}
	return n;
}

/* ---- drawing ---- */

stock lsfx_coord(const Float:o[3])
{
	engfunc(EngFunc_WriteCoord, o[0]);
	engfunc(EngFunc_WriteCoord, o[1]);
	engfunc(EngFunc_WriteCoord, o[2]);
}

stock lsfx_begin(const Float:o[3])
	engfunc(EngFunc_MessageBegin, MSG_PVS, SVC_TEMPENTITY, o, 0);

/* one Effect Burst of a kind (Game Mode Studio's lsg_burst draws through this) */
stock lsfx_burst_one(kind, const Float:o[3], r, g, b, size = 10, life = 10)
{
	lsfx_begin(o);
	switch (kind)
	{
		case LSFX_SMOKE:
		{
			write_byte(TE_SMOKE);
			lsfx_coord(o);
			write_short(g_lsfxSmoke);
			write_byte(clamp(size * 2, 1, 255));
			write_byte(clamp(120 / max(life, 1), 4, 30));
		}
		case LSFX_BLOOD:
		{
			write_byte(TE_BLOODSPRITE);
			lsfx_coord(o);
			write_short(g_lsfxSpray);
			write_short(g_lsfxBlood);
			write_byte(r);
			write_byte(clamp(size, 1, 255));
		}
		case LSFX_FIREWORK:
		{
			write_byte(TE_EXPLOSION2);
			lsfx_coord(o);
			write_byte(random_num(0, 200));
			write_byte(16);
		}
		case LSFX_IMPLOSION:
		{
			write_byte(TE_IMPLOSION);
			lsfx_coord(o);
			write_byte(clamp(size * 128 / 10, 16, 255));
			write_byte(20);
			write_byte(clamp(life / 2, 1, 255));
		}
		case LSFX_TAR:
		{
			write_byte(TE_TAREXPLOSION);
			lsfx_coord(o);
		}
		case LSFX_TELEPORT:
		{
			write_byte(TE_TELEPORT);
			lsfx_coord(o);
		}
		case LSFX_LAVA:
		{
			write_byte(TE_LAVASPLASH);
			lsfx_coord(o);
		}
		case LSFX_LIGHT:
		{
			/* (Game Mode Studio's colored flash) */
			write_byte(TE_DLIGHT);
			lsfx_coord(o);
			write_byte(clamp(size * 3, 1, 255));
			write_byte(r);
			write_byte(g);
			write_byte(b);
			write_byte(clamp(life * 8 / 10, 1, 255));
			write_byte(30);
		}
		default:
		{
			write_byte(TE_SPARKS);
			lsfx_coord(o);
		}
	}
	message_end();
	/* (a firework's light, in its color) */
	if (kind == LSFX_FIREWORK)
	{
		lsfx_begin(o);
		write_byte(TE_DLIGHT);
		lsfx_coord(o);
		write_byte(25);
		write_byte(r);
		write_byte(g);
		write_byte(b);
		write_byte(6);
		write_byte(20);
		message_end();
	}
}

stock lsfx_screen(p, const fx[LsFx])
{
	if (!is_user_connected(p) || is_user_bot(p))
		return;
	if (fx[LSFX_KIND] == LSFX_SHAKE)
	{
		if (!g_lsfxShake)
			g_lsfxShake = get_user_msgid("ScreenShake");
		message_begin(MSG_ONE_UNRELIABLE, g_lsfxShake, _, p);
		write_short(fx[LSFX_SIZE] << 12);
		write_short(clamp(fx[LSFX_LIFE] * 410, 0, 65535));
		write_short(clamp(fx[LSFX_SIZE] * 2, 1, 255) << 8);
		message_end();
	}
	else
	{
		if (!g_lsfxFade)
			g_lsfxFade = get_user_msgid("ScreenFade");
		message_begin(MSG_ONE_UNRELIABLE, g_lsfxFade, _, p);
		write_short(clamp(fx[LSFX_LIFE] * 410, 0, 65535));
		write_short(0);
		write_short(0);
		write_byte(fx[LSFX_R]);
		write_byte(fx[LSFX_G]);
		write_byte(fx[LSFX_B]);
		write_byte(fx[LSFX_SIZE]);
		message_end();
	}
}

/*
 * Draws one effect. at: where it happens; to: the other end (a tracer's or beam's end, a
 * streak's direction source; pass at again if none); ent: an entity it follows (a trail), 0 none;
 * owner: whose effect it is (the per-shot and per-second caps), 0 nobody's; target: a player it
 * happened to (screen effects with who=target); normal: the surface's normal (decals, streaks).
 * Returns 1 drawn, 0 skipped (over a cap, or nothing to draw).
 */
stock lsfx_play(const fx[LsFx], const Float:at[3], const Float:to[3], ent, owner, target, const Float:normal[3])
{
	new kind = fx[LSFX_KIND];
	if (kind <= LSFX_NONE || kind >= LSFX_KINDS)
		return 0;
	new cost = LSFX_COST[kind] * (kind >= LSFX_FIREWORK && kind <= LSFX_LAVA || kind == LSFX_SMOKE || kind == LSFX_SPARKS ? fx[LSFX_COUNT] : 1);
	if (kind == LSFX_SHAKE || kind == LSFX_FADE)
	{
		/* to players: the target, the owner, or everyone near (size of a light's reach: 300) */
		new sent = 0;
		if (fx[LSFX_WHO] == LSFX_WHO_NEAR)
		{
			for (new p = 1; p <= MaxClients; p++)
			{
				if (!is_user_alive(p))
					continue;
				new Float:o[3];
				pev(p, pev_origin, o);
				if (get_distance_f(o, at) <= 300.0 && lsfx_room(LSFX_TITLES[kind], 1, owner))
				{
					lsfx_screen(p, fx);
					sent++;
				}
			}
			return sent > 0;
		}
		new p = fx[LSFX_WHO] == LSFX_WHO_SELF ? owner : target;
		if (!(1 <= p <= MaxClients) || !lsfx_room(LSFX_TITLES[kind], 1, owner))
			return 0;
		lsfx_screen(p, fx);
		return 1;
	}
	if (!lsfx_room(LSFX_TITLES[kind], cost, owner))
		return 0;
	new spr = fx[LSFX_SPR];
	switch (kind)
	{
		case LSFX_LIGHT:
		{
			lsfx_begin(at);
			write_byte(TE_DLIGHT);
			lsfx_coord(at);
			write_byte(clamp(fx[LSFX_SIZE] / 10, 1, 255));
			write_byte(fx[LSFX_R]);
			write_byte(fx[LSFX_G]);
			write_byte(fx[LSFX_B]);
			write_byte(fx[LSFX_LIFE]);
			write_byte(clamp(fx[LSFX_SIZE] / max(fx[LSFX_LIFE], 1), 1, 255));
			message_end();
		}
		case LSFX_SMOKE, LSFX_SPARKS, LSFX_BLOOD, LSFX_FIREWORK, LSFX_IMPLOSION, LSFX_TAR, LSFX_TELEPORT, LSFX_LAVA:
		{
			for (new i = 0; i < (kind == LSFX_BLOOD ? 1 : fx[LSFX_COUNT]); i++)
				lsfx_burst_one(kind, at, fx[LSFX_R], fx[LSFX_G], fx[LSFX_B], fx[LSFX_SIZE], fx[LSFX_LIFE]);
		}
		case LSFX_TRACER:
		{
			lsfx_begin(at);
			write_byte(TE_TRACER);
			lsfx_coord(at);
			lsfx_coord(to);
			message_end();
		}
		case LSFX_BEAM, LSFX_TRAIL:
		{
			if (kind == LSFX_TRAIL && ent > 0 && pev_valid(ent))
			{
				message_begin(MSG_BROADCAST, SVC_TEMPENTITY);
				write_byte(TE_BEAMFOLLOW);
				write_short(ent);
				write_short(spr ? spr : g_lsfxBeam);
				write_byte(fx[LSFX_LIFE]);
				write_byte(fx[LSFX_SIZE]);
				write_byte(fx[LSFX_R]);
				write_byte(fx[LSFX_G]);
				write_byte(fx[LSFX_B]);
				write_byte(fx[LSFX_BRIGHT]);
				message_end();
			}
			else
			{
				/* (a short one goes along with the gun; one that stays a while stays where it was) */
				new bool:gun = g_lsfxGun > 0 && fx[LSFX_LIFE] <= 2;
				lsfx_begin(at);
				write_byte(gun ? TE_BEAMENTPOINT : TE_BEAMPOINTS);
				if (gun)
					write_short(g_lsfxGun);
				else
					lsfx_coord(at);
				lsfx_coord(to);
				write_short(spr ? spr : g_lsfxBeam);
				write_byte(0);
				write_byte(10);
				write_byte(fx[LSFX_LIFE]);
				write_byte(fx[LSFX_SIZE]);
				write_byte(kind == LSFX_BEAM ? 0 : 0);
				write_byte(fx[LSFX_R]);
				write_byte(fx[LSFX_G]);
				write_byte(fx[LSFX_B]);
				write_byte(fx[LSFX_BRIGHT]);
				write_byte(kind == LSFX_BEAM ? 20 : 0);
				message_end();
			}
		}
		case LSFX_DECAL:
		{
			new d = fx[LSFX_DECALI];
			if (d < 0)
				d = engfunc(EngFunc_DecalIndex, "{shot1");
			if (d < 0)
				return 0;
			new hit = target > 0 && pev_valid(target) && !(1 <= target <= MaxClients) ? target : 0;
			message_begin(MSG_BROADCAST, SVC_TEMPENTITY);
			if (hit)
			{
				write_byte(d > 255 ? TE_DECALHIGH : TE_DECAL);
				lsfx_coord(at);
				write_byte(d & 255);
				write_short(hit);
			}
			else
			{
				write_byte(d > 255 ? TE_WORLDDECALHIGH : TE_WORLDDECAL);
				lsfx_coord(at);
				write_byte(d & 255);
			}
			message_end();
		}
		case LSFX_EXPLOSION:
		{
			lsfx_begin(at);
			write_byte(TE_EXPLOSION);
			engfunc(EngFunc_WriteCoord, at[0]);
			engfunc(EngFunc_WriteCoord, at[1]);
			engfunc(EngFunc_WriteCoord, at[2] + 20.0);
			write_short(spr ? spr : g_lsfxExplode);
			write_byte(fx[LSFX_SIZE]);
			write_byte(clamp(150 / max(fx[LSFX_LIFE], 1), 5, 60));
			write_byte(0);
			message_end();
		}
		case LSFX_RING:
		{
			lsfx_begin(at);
			write_byte(TE_BEAMCYLINDER);
			lsfx_coord(at);
			engfunc(EngFunc_WriteCoord, at[0]);
			engfunc(EngFunc_WriteCoord, at[1]);
			engfunc(EngFunc_WriteCoord, at[2] + float(fx[LSFX_SIZE]));
			write_short(spr ? spr : (g_lsfxRing ? g_lsfxRing : g_lsfxBeam));
			write_byte(0);
			write_byte(0);
			write_byte(fx[LSFX_LIFE]);
			write_byte(12);
			write_byte(0);
			write_byte(fx[LSFX_R]);
			write_byte(fx[LSFX_G]);
			write_byte(fx[LSFX_B]);
			write_byte(fx[LSFX_BRIGHT]);
			write_byte(0);
			message_end();
		}
		case LSFX_STREAK:
		{
			/* sparks thrown out along the surface's normal (or back toward to) */
			new Float:d[3];
			if (normal[0] != 0.0 || normal[1] != 0.0 || normal[2] != 0.0)
				d = normal;
			else
			{
				for (new i = 0; i < 3; i++)
					d[i] = to[i] - at[i];
				new Float:l = vector_length(d);
				if (l > 0.0)
					for (new i = 0; i < 3; i++)
						d[i] /= l;
			}
			lsfx_begin(at);
			write_byte(TE_STREAK_SPLASH);
			lsfx_coord(at);
			engfunc(EngFunc_WriteCoord, d[0]);
			engfunc(EngFunc_WriteCoord, d[1]);
			engfunc(EngFunc_WriteCoord, d[2]);
			/* the palette's color 5 is orange sparks, 0 white */
			write_byte(fx[LSFX_R] > 200 && fx[LSFX_G] < 180 ? 5 : 0);
			write_short(clamp(fx[LSFX_SIZE], 1, 255));
			write_short(clamp(fx[LSFX_LIFE] * 40, 20, 1000));
			write_short(80);
			message_end();
		}
		case LSFX_SPRITE:
		{
			lsfx_begin(at);
			write_byte(TE_SPRITE);
			lsfx_coord(at);
			write_short(spr ? spr : g_lsfxGlow);
			write_byte(fx[LSFX_SIZE]);
			write_byte(fx[LSFX_BRIGHT]);
			message_end();
		}
	}
	return 1;
}

/* every effect of a list */
stock lsfx_play_all(const list[][LsFx], n, const Float:at[3], const Float:to[3], ent, owner, target, const Float:normal[3])
{
	new drawn = 0;
	for (new k = 0; k < n; k++)
		drawn += lsfx_play(list[k], at, to, ent, owner, target, normal);
	return drawn;
}
