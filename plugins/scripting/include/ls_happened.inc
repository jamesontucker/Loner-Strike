/*
 * ls_happened.inc - a mode's plugin tells Game Mode Studio's modes that something happened (gm_jail,
 * gm_race, gm_ze): ls_happened("jb_on_rebel", id, 0, "why") calls every plugin's
 *
 *     public jb_on_rebel(a, b, const s[])
 *
 * a tenth of a second later, so what a graph does there never runs in the middle of the teller's own
 * work, and an event that sets itself off again can't recurse.
 */
#if defined _ls_happened_included
	#endinput
#endif
#define _ls_happened_included

stock ls_happened(const what[], a = 0, b = 0, const s[] = "")
{
	new d[98]
	d[0] = a
	d[1] = b
	copy(d[2], 31, what)
	copy(d[34], 63, s)
	set_task(0.1, "ls_happened_now", 0, d, sizeof d)
}

public ls_happened_now(const d[])
{
	new what[32], s[64], r
	copy(what, charsmax(what), d[2])
	copy(s, charsmax(s), d[34])
	new f = CreateMultiForward(what, ET_IGNORE, FP_CELL, FP_CELL, FP_STRING)
	if (f <= 0)
		return
	ExecuteForward(f, r, d[0], d[1], s)
	DestroyForward(f)
}
