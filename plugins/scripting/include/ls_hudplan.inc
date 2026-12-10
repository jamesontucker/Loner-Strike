/*
 * ls_hudplan.inc - one HUD layout and channel plan for Career nights (Loner-Strike 2.0).
 *
 * Every piece of Loner-Strike text on the HUD during a Career night goes through
 * gm_careerfeel's queue (feel_hud(), below), into one of four fixed regions. Nothing of ours
 * is drawn on top of AMX Mod X's default plugins, our other plugins or the game's own text.
 *
 * ---- What else writes on the HUD (the audit) ----------------------------------------------
 * Coordinates are AMX Mod X's (x, y of the text block's top; -1.0 = centered), measured on a
 * real client at 1024x768 (scripts/career-feel-tests, LSO_* below are the measured boxes).
 *
 * AMX Mod X default plugins (as shipped in plugins.ini):
 *   adminchat  amx_tsay       left  0.05, 0.636-0.721 (3 rows cycling)  6 s, auto channel
 *              amx_csay       center    0.186-0.271                     6 s, auto channel
 *              say @<text>    (admins) left 0.05, 0.636-0.721           6 s
 *              say @@<text>   center 0.286-0.371; say @@@<text> center 0.786-0.871
 *   imessage   center 0.20, 12 s, every few minutes (server ads)  -> paused on Career nights
 *   scrollmsg  0.90, fixed channel 2 (server ads)                 -> paused on Career nights
 *   timeleft   center 0.85, last seconds of a time limit           -> Career plays mp_timelimit 0
 *   statsx     on death: 0.05,0.15 / 0.55,0.35 / 0.55,0.60 (3 channels, 12 s), round end
 *              0.05,0.55, spectator 0.02,0.96                      -> paused on Career nights
 *              (Career shows its own stats: the match report)
 *   miscstats  (Quake sounds) 0.25, 0.30, 0.35, 0.38 center; 0.50 left; 0.60, 0.75 center;
 *              0.85 left                                          -> paused on Career nights
 *              except pub nights with Quake sounds on (gm_scrim): then our MATCH region moves
 *              up into BANNER (one queue) and nothing of ours is in miscstats' rows
 *   adminvote, mapchooser, nextmap: chat lines and menus only (menus: LSO_MENU)
 * Our plugins:
 *   gamemodes  welcome 0.18 (5 s, at join), nav build 0.15, learning 0.30, host announce
 *              0.30 (gm_announce), damage numbers x 0.53 y 0.44/0.48 (2 sync objects, 1 s)
 *   gm_extras  phone link code 0.30 (12 s), daily restart warning 0.30 (8 s)
 *   gm_scrim   warmup/Career join list 0.02,0.20 (refreshed), knife 0.20, LIVE 0.24,
 *              half-time 0.30, match over 0.28 (one sync object) -> on a Career night with
 *              gm_careerfeel running, the center ones go through feel_hud (MATCH)
 *   loner.inc  ls_hud slots 0.08 / 0.02,0.25 / 0.80,0.25 / 0.35 and ls_announce (DHUD 0.25):
 *              Last Stand and Battle Royale only (never on a Career night)
 *   gm_botchat, gm_trail, gm_tactics, gm_people, gm_humanbots: chat and say only, no HUD
 * The game itself:
 *   center print (round end, bomb planted, ...)    LSO_CENTER
 *   hints (HudTextPro)                             LSO_HINT
 *   aim status text (StatusText)                   LSO_STATUS
 *   chat, radio, "has left the game"               LSO_CHAT (bottom left)
 *   kill feed (top right, ~6 s per line)           LSO_FEED
 *   spectator bars when dead (top and bottom)      LSO_SPECTOP / LSO_SPECBOT
 *   radar (top left), money, health, armor, timer, ammo (bottom row)
 *
 * ---- Channels -------------------------------------------------------------------------------
 * The engine has 4 HUD text channels per player (TE_TEXTMESSAGE); director (DHUD) messages
 * don't use them. On a Career night:
 *   channel (sync object) : gm_scrim's warmup list (before live) / our CORNER (live only)
 *   channels (2 sync objects): our BANNER/MATCH line (one at a time): its first line, and the
 *                           rest in its second color. An admin's center line (amx_csay, say @@)
 *                           or a host line makes it go in the same frame; the rest comes back
 *                           after (top_yield in gm_careerfeel)
 *   channel (sync objects): gamemodes' damage numbers (when on: up to 2, 1 s each)
 *   channel (auto)        : adminchat, gm_extras and gamemodes' host lines (rare)
 *   DHUD                  : TOAST (ours; no game or admin text can come over its place)
 *   With gamemodes' damage numbers on (off by default), 5 can want a channel at once: the engine
 *   then reuses the oldest, which can end one of our lines early; it never draws two on one spot.
 * The CORNER is redrawn every second, so if an auto-channel line ever takes its channel it
 * comes back by itself.
 *
 * ---- Regions, priorities, queue -------------------------------------------------------------
 *   (y of the first line; lines LSR_STEP = 0.036 apart; boxes checked at 800x600 to 1920x1080)
 *   BANNER  y 0.115, 2 lines, center, 2 channels: clutch callout, trophy, ritual (under the spectator bar)
 *   MATCH   y 0.235 (under the kill feed's 5 lines), 3 lines, at most 0.34 wide (clear of the
 *           corner on the left and the feed on the right), center, 2 channels (after BANNER's, one queue): lo3/LIVE, match point, overtime, half-time,
 *           match over (gm_scrim): ends above the game's center print (0.35)
 *   TOAST   y 0.555, 2 lines, center, DHUD: milestones, contracts done, scrapbook: between the
 *           crosshair (damage numbers 0.44-0.50) and the hints (0.65); the chat starts lower
 *           (0.75 at 800x600)
 *   CORNER  x 0.015 y 0.235, 3 lines, one sync-object channel: HLTV viewers, coach contracts;
 *           only while alive (no spectator bars), live, and without a menu open (menus start
 *           at ~0.18 for long ones), under the radar (fixed 135 px: 0.225 of 600)
 *   Pub nights with Quake sounds: MATCH and TOAST move up into BANNER's place (one queue), so
 *   nothing of ours is in miscstats' rows (0.25-0.38, 0.50 left, 0.60, 0.75, 0.85 left).
 * One message per region at a time (DHUD can't be taken back, so the next one waits until the
 * last has faded). Higher priority first; a message that waited past its deadline is dropped.
 * A region waits while anything listed above is showing over it (gm_careerfeel follows the game's
 * center print, hints, status text, kill feed, menus, admin say commands and host announcements).
 */

#if defined _ls_hudplan_included
	#endinput
#endif
#define _ls_hudplan_included

#define LSR_BANNER 0
#define LSR_MATCH 1
#define LSR_TOAST 2
#define LSR_CORNER 3
#define LSR_COUNT 4

// priorities (higher first)
#define LSP_LOW 10  // HLTV milestones, small things
#define LSP_NORMAL 20  // toasts, contracts
#define LSP_HIGH 30  // clutch callout, match point, overtime
#define LSP_TOP 40  // LIVE, match over, the trophy, the ritual

// A region: x (-1.0 centered), y of the first line, line step, lines it holds
// (literal sizes: an array sized by an enum constant loses its Float tag in amxxpc)
stock const Float:LSR_X[4] = { -1.0, -1.0, -1.0, 0.015 }
stock const Float:LSR_Y[4] = { 0.115, 0.235, 0.555, 0.235 }
stock const Float:LSR_STEP = 0.036
stock const LSR_LINES[4] = { 2, 3, 2, 3 }

// Other HUD users as boxes {x0, y0, x1, y1} (screen fractions), measured (see the header)
#define LSO_CENTER 0  // the game's center print
#define LSO_HINT 1  // game hints
#define LSO_STATUS 2  // aim status text
#define LSO_FEED 3  // kill feed
#define LSO_MENU 4  // a text menu (radio, AMXX menus)
#define LSO_TSAY 5  // amx_tsay / say @
#define LSO_CSAY 6  // amx_csay / say @@ (top)
#define LSO_AT2 7  // say @@ (center)
#define LSO_AT3 8  // say @@@ (bottom)
#define LSO_HOST 9  // gm_announce, daily restart warning, phone link code (0.30)
#define LSO_WELCOME 10  // gamemodes' welcome at join (0.18)
#define LSO_MISCKILL 11  // miscstats after a kill (pub nights with Quake sounds)
#define LSO_MISCROUND 12  // miscstats at round start
#define LSO_COUNT 13
stock const Float:LSO_BOX[13][4] = {
	{ 0.10, 0.330, 0.90, 0.480 },  // center print: the engine draws it from 0.35 (up to 4 lines)
	{ 0.10, 0.640, 0.90, 0.780 },  // hints: titles.txt $position -1 0.65 (up to 3 lines)
	{ 0.20, 0.700, 0.80, 0.920 },  // status text (aim): bottom middle
	{ 0.55, 0.000, 1.00, 0.250 },  // kill feed: right, 5 lines
	{ 0.00, 0.150, 0.50, 0.850 },  // menus: left, centered up and down (radio, AMXX, vote)
	{ 0.04, 0.630, 0.85, 0.760 },  // tsay rows 3-6
	{ 0.10, 0.180, 0.90, 0.320 },  // csay rows 3-6
	{ 0.10, 0.280, 0.90, 0.420 },  // @@ rows 3-6
	{ 0.10, 0.780, 0.90, 0.920 },  // @@@ rows 3-6
	{ 0.10, 0.290, 0.90, 0.380 },  // host lines at 0.30 (2 lines)
	{ 0.10, 0.170, 0.90, 0.300 },  // welcome at 0.18 (3 lines)
	{ 0.04, 0.240, 0.96, 0.560 },  // miscstats after a kill: 0.25-0.38 centered, 0.50 left
	{ 0.10, 0.290, 0.90, 0.340 }   // miscstats round row 0.30
}
stock const Float:LSO_SECS[13] = { 3.5, 6.5, 1.6, 6.5, 0.0, 7.3, 7.3, 7.3, 7.3, 8.8, 7.0, 6.8, 6.8 }

// The HUD font is a fixed ~13 px face (measured on a real client: 20 px a line, ~7.4 px a character
// on average), so in screen fractions it's biggest at the smallest resolution the plan is made for,
// 800x600: a line is 0.033 of the height (LSR_STEP leaves a little air) and these widths are 800 px ones.
// A line's width as a screen fraction (caps are wider)
stock Float:lshud_width(const text[])
{
	new Float:w = 0.0
	for (new i = 0; text[i]; i++)
	{
		new c = text[i]
		if (c == ' ' || c == 'i' || c == 'l' || c == 'j' || c == 'I' || c == '.' || c == ',' || c == ':' || c == ';' || c == '!' || c == '|' || c == 39)
			w += 0.0050
		else if (c >= 'A' && c <= 'Z' || c == 'm' || c == 'w' || c == 'M' || c == 'W')
			w += 0.0115
		else
			w += 0.0090
	}
	return w
}

// A region's box for lines of text {x0, y0, x1, y1}
stock lshud_box(r, const lines[][], n, Float:box[4])
{
	new Float:w = 0.0
	for (new i = 0; i < n; i++)
		w = floatmax(w, lshud_width(lines[i]))
	if (LSR_X[r] < 0.0)
	{
		box[0] = 0.5 - w / 2.0 - 0.01
		box[2] = 0.5 + w / 2.0 + 0.01
	}
	else
	{
		box[0] = LSR_X[r] - 0.005
		box[2] = LSR_X[r] + w + 0.01
	}
	box[1] = LSR_Y[r] - 0.005
	box[3] = LSR_Y[r] + LSR_STEP * float(max(n, 1)) + 0.005
}

stock bool:lshud_meets(const Float:a[4], const Float:b[4])
{
	return a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

/**
 * Text on the HUD in a Career night region, through gm_careerfeel's queue.
 * Returns true when it's queued; false when gm_careerfeel isn't running tonight (show it
 * your own way then).
 *
 * @param region    LSR_*
 * @param prio      LSP_*
 * @param rgb       r << 16 | g << 8 | b
 * @param hold      seconds on screen
 * @param wait      seconds it may wait for its turn (dropped after that)
 * @param text      lines separated by ^n (at most the region's lines)
 */
stock bool:feel_hud(region, prio, rgb, Float:hold, Float:wait, const text[])
{
	if (callfunc_begin("feel_hud_ext", "gm_careerfeel.amxx") != 1)
		return false
	callfunc_push_int(region)
	callfunc_push_int(prio)
	callfunc_push_int(rgb)
	callfunc_push_float(hold)
	callfunc_push_float(wait)
	callfunc_push_str(text)
	return callfunc_end() == 1
}

/**
 * An int answer from gm_careerfeel (0 when it isn't running tonight).
 */
stock feel_ask(const fn[], a = 0, b = 0, c = 0, d = 0, e = 0, f = 0)
{
	if (callfunc_begin(fn, "gm_careerfeel.amxx") != 1)
		return 0
	callfunc_push_int(a)
	callfunc_push_int(b)
	callfunc_push_int(c)
	callfunc_push_int(d)
	callfunc_push_int(e)
	callfunc_push_int(f)
	return callfunc_end()
}
