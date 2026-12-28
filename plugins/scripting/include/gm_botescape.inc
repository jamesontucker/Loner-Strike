// Getting away from zombies as a player does: off along a nav route by the movement keys alone - forward, back and
// sideways against wherever its brain has it looking - so it keeps shooting the way it backs off, crouch-jumping up
// whatever's in its way (a block, a step, a crate) the way a player does: jump, then duck at the top of it.
// Nothing here moves a bot but its keys. For any mode with zombies on one side: the caller says where to and when
// (esc_start), and calls esc_cmd from its FM_CmdStart
//
// Needs botnav_route (gm_botnav)
#if defined _gm_botescape_included
	#endinput
#endif
#define _gm_botescape_included

#define ESC_PTS 32

new Float:g_EscPt[33][ESC_PTS][3], g_EscN[33], g_EscI[33], Float:g_EscUntil[33], Float:g_EscTo[33][3]
new Float:g_EscBest[33], Float:g_EscBestAt[33], g_EscReroute[33], bool:g_EscTuck[33]

// Whether the way to "to" keeps clear of the other side: no enemy alive within 80 of the route's points in its first
// 500 - a way out through the zombies coming in is no way out
stock bool:esc_way_clear(id, const Float:to[3])
{
	new Float:me[3], Float:pts[ESC_PTS * 3], Float:t[3], Float:e[3], Float:q[3]
	pev(id, pev_origin, me)
	t[0] = to[0]; t[1] = to[1]; t[2] = to[2]
	new n = botnav_route(me, t, pts, ESC_PTS)
	if (n <= 0)
		return false
	new team = get_user_team(id), Float:along, Float:prev[3]
	prev = me
	for (new k = 0; k < n && along < 500.0; k++)
	{
		q[0] = pts[k * 3]; q[1] = pts[k * 3 + 1]; q[2] = pts[k * 3 + 2]
		along += get_distance_f(prev, q)
		prev = q
		for (new z = 1; z <= MaxClients; z++)
		{
			if (z == id || !is_user_alive(z) || get_user_team(z) == team)
				continue
			pev(z, pev_origin, e)
			if (esc_d2(e, q) < 80.0 && floatabs(e[2] - q[2]) < 90.0)
				return false
		}
	}
	return true
}

// The nav spot within 700 that's furthest from every enemy (at least 160 from the nearest), its way there clear of them
// when "clear" - where a player backs off to. false: none
stock bool:esc_away_spot(id, Float:out[3], bool:clear)
{
	new Float:me[3], Float:c[3], Float:e[3], Float:best = 160.0, bool:got, team = get_user_team(id)
	pev(id, pev_origin, me)
	new na = botnav_area_count()
	for (new a = 0; a < na; a++)
	{
		botnav_area(a, c)
		if (esc_d2(me, c) > 700.0 || floatabs(c[2] - me[2]) > 160.0)
			continue
		new Float:near = 9999.0
		for (new z = 1; z <= MaxClients; z++)
		{
			if (z == id || !is_user_alive(z) || get_user_team(z) == team)
				continue
			pev(z, pev_origin, e)
			near = floatmin(near, get_distance_f(e, c))
		}
		if (near <= best || (clear && !esc_way_clear(id, c)))
			continue
		best = near
		out = c
		got = true
	}
	return got
}

// Off to "to" for up to secs: false if there's no way there
stock bool:esc_start(id, const Float:to[3], Float:secs)
{
	new Float:me[3], Float:pts[ESC_PTS * 3], Float:t[3]
	pev(id, pev_origin, me)
	t[0] = to[0]; t[1] = to[1]; t[2] = to[2]
	new n = botnav_route(me, t, pts, ESC_PTS)
	if (n <= 0)
		return false
	for (new k = 0; k < n; k++)
		for (new a = 0; a < 3; a++)
			g_EscPt[id][k][a] = pts[k * 3 + a]
	g_EscN[id] = n
	g_EscI[id] = 0
	g_EscTo[id][0] = to[0]; g_EscTo[id][1] = to[1]; g_EscTo[id][2] = to[2]
	g_EscUntil[id] = get_gametime() + secs
	g_EscBest[id] = 99999.0
	g_EscBestAt[id] = get_gametime()
	g_EscReroute[id] = 0
	g_EscTuck[id] = false
	return true
}

// Straight to one spot for up to secs (a step or two: backing off inside a place it can't get out of)
stock esc_point(id, const Float:to[3], Float:secs)
{
	g_EscPt[id][0][0] = to[0]; g_EscPt[id][0][1] = to[1]; g_EscPt[id][0][2] = to[2]
	g_EscN[id] = 1
	g_EscI[id] = 0
	g_EscTo[id][0] = to[0]; g_EscTo[id][1] = to[1]; g_EscTo[id][2] = to[2]
	g_EscUntil[id] = get_gametime() + secs
	g_EscBest[id] = 99999.0
	g_EscBestAt[id] = get_gametime()
	g_EscReroute[id] = 3
	g_EscTuck[id] = false
}

stock esc_stop(id)
{
	g_EscUntil[id] = 0.0
	g_EscN[id] = 0
}

stock bool:esc_on(id)
{
	return g_EscN[id] > 0 && get_gametime() < g_EscUntil[id]
}

// Its keys this frame while getting away (true: they're set). Its brain's look and trigger are left as they are
stock bool:esc_cmd(id, uc)
{
	if (!esc_on(id))
		return false
	new Float:me[3], Float:now = get_gametime()
	pev(id, pev_origin, me)
	// (the next point of the route not reached yet: within 28 across and a step up or down is reached)
	while (g_EscI[id] < g_EscN[id] - 1 && esc_d2(me, g_EscPt[id][g_EscI[id]]) < 28.0)
		g_EscI[id]++
	new Float:pt[3]
	pt = g_EscPt[id][g_EscI[id]]
	new Float:left = esc_d2(me, g_EscTo[id])
	if (left < 40.0 && floatabs(me[2] - g_EscTo[id][2]) < 60.0)
	{
		esc_stop(id)
		return false
	}
	// (no nearer the end in 1.5 s: a new route from where it stands, three times, then it's left to its brain)
	if (left < g_EscBest[id] - 16.0)
	{
		g_EscBest[id] = left
		g_EscBestAt[id] = now
	}
	else if (now - g_EscBestAt[id] > 1.5)
	{
		if (++g_EscReroute[id] > 3)
		{
			esc_stop(id)
			return false
		}
		new tries = g_EscReroute[id], Float:until = g_EscUntil[id], Float:to[3]
		to = g_EscTo[id]
		if (!esc_start(id, to, until - now))
		{
			esc_stop(id)
			return false
		}
		g_EscReroute[id] = tries
		pt = g_EscPt[id][0]
	}
	// the way it wants to go, as keys against where it looks
	new Float:va[3]
	get_uc(uc, UC_ViewAngles, va)
	new Float:dx = pt[0] - me[0], Float:dy = pt[1] - me[1]
	new Float:rel = floatatan2(dy, dx, degrees) - va[1]
	set_uc(uc, UC_ForwardMove, floatcos(rel, degrees) * 250.0)
	set_uc(uc, UC_SideMove, -floatsin(rel, degrees) * 250.0)
	// up onto what's in the way: a jump where the next point is over a step's height or something a step high is right in
	// front, then a duck at the top (the crouch-jump: 18 higher); otherwise no jump nor crouch of its brain's on the way
	new buttons = get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK)
	new flags = pev(id, pev_flags)
	if (flags & FL_ONGROUND)
	{
		g_EscTuck[id] = false
		new Float:yaw = floatatan2(dy, dx, degrees)
		if ((pt[2] - me[2] > 20.0 && esc_d2(me, pt) < 90.0) || esc_ledge(id, me, yaw))
		{
			buttons |= IN_JUMP
			g_EscTuck[id] = true
		}
	}
	else if (g_EscTuck[id])
		buttons |= IN_DUCK
	set_uc(uc, UC_Buttons, buttons)
	return true
}

// Something in its way it can only get over by jumping: shut at the knees 24 ahead, clear 46 up
stock bool:esc_ledge(id, const Float:me[3], Float:yaw)
{
	new Float:a[3], Float:b[3], Float:f
	a = me
	a[2] -= 18.0
	b[0] = a[0] + floatcos(yaw, degrees) * 24.0
	b[1] = a[1] + floatsin(yaw, degrees) * 24.0
	b[2] = a[2]
	engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, f)
	if (f >= 1.0)
		return false
	a[2] += 46.0
	b[2] += 46.0
	engfunc(EngFunc_TraceLine, a, b, IGNORE_MONSTERS, id, 0)
	get_tr2(0, TR_flFraction, f)
	return f >= 1.0
}

stock Float:esc_d2(const Float:a[3], const Float:b[3])
{
	new Float:dx = a[0] - b[0], Float:dy = a[1] - b[1]
	return floatsqroot(dx * dx + dy * dy)
}
