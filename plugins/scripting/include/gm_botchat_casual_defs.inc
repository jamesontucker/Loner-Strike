/*
 * gm_botchat_casual_defs.inc - the numbers and state gm_botchat_casual.inc's orders use
 * (gm_botchat.sma includes it near its top: the rest of the plugin reads them too).
 */

enum
{
	PL_NONE,
	// who does it: the team
	PL_WALK, PL_RUN, PL_SPACE, PL_HOLDFIRE, PL_FREEFIRE, PL_SAVE, PL_KILL, PL_LEAVEHIM, PL_CLUTCH, PL_KNIFEHIM, PL_PROTECT,
	PL_SIL_ON, PL_SIL_OFF, PL_ARMOR, PL_KIT, PL_NOAWP, PL_PISTOL, PL_RIFLE, PL_SNIPER, PL_SHOTGUN, PL_SMG, PL_PRIMARY, PL_WAITFLASH, PL_BEHIND,
	PL_LEAVEBOMB, PL_NOPLANT, PL_WAITGO, PL_HURT, PL_STOPDEF, PL_KEEPNADES, PL_TEAM_END,
	// one or two, the nearest
	PL_MOVE, PL_ATTEND, PL_TURN, PL_POINT, PL_WATCH, PL_PICKUP, PL_GETBOMB, PL_GUARDBOMB, PL_FAKEPLANT, PL_FAKEDEF,
	// fun
	PL_FUN, PL_COPY, PL_STATUE, PL_VIP, PL_SURROUND, PL_CHASE, PL_RUNAWAY, PL_MARCH, PL_MOONWALK, PL_TOWER, PL_LIGHT_ON, PL_LIGHT_OFF, PL_DISCO, PL_TBAG,
	PL_NADEPARTY, PL_REDGAME, PL_RED, PL_GREEN, PL_SAY, PL_STRAT, PL_WALL, PL_STATUES, PL_COPYBOT, PL_RATE,
	// (PL_BUYGUN + the weapon's number)
	PL_BUYGUN = 150
}

new Float:g_PlWalk[33], Float:g_PlPoint[33], g_PlPointFor[33], Float:g_PlPointNext[33], Float:g_PlWatch[33][3], bool:g_PlWatching[33]
new bool:g_PlFlash[33], Float:g_PlCease[33], Float:g_PlNoPlant[33], g_PlWish[33][16], g_PlWishRound[33]
new g_PlVip[33], Float:g_PlVipUntil[33], g_PlVipSlot[33], g_PlChase[33], Float:g_PlChaseUntil[33]
new g_CopyOf[33], Float:g_CopyUntil[33], Float:g_DiscoUntil[33], Float:g_StatueUntil[33]
new g_RedBy, bool:g_RedOn, Float:g_RedAt, Float:g_RedUntil, bool:g_RedIn[33], Float:g_RedFrom[33][3], Float:g_RedLate[33]
new Float:g_ShutUntil[33]
new g_PlFor[33], bool:g_PlGo[33], Float:g_PlAttend[33], g_LastHurt[33], Float:g_LastHurtAt[33]
// what a bot asked back ("where?", "who?"), and the line it was about
enum { ASK_NONE, ASK_WHERE, ASK_WHO }
new g_AskWait[33], g_AskLine[33][128], Float:g_AskWaitAt[33]
// a crouch or a hop kept up whatever else it does (a silly strat), the round's strat
new Float:g_DuckUntil[33], Float:g_HopUntil[33], g_Strat = -1, g_StratBy, g_StratRound, g_StratTeam, bool:g_StratDance, bool:g_StratKnife, bool:g_RedLook
// a fake plant (1) or defuse (2) to do; since when it's been at it, and hands off until
new g_FakeUse[33], Float:g_FakeFrom[33], Float:g_FakeOff[33]
