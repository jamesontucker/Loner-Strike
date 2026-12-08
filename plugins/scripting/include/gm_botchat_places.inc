/*
 * gm_botchat_places.inc - the map's places from its bot nav, known from the start of the map (part of
 * gm_botchat.sma, which includes it once), and what else people call them. Without it a place is only
 * known once somebody has walked into it (the radar's messages, which the game sends to people).
 * The names are the nav's own, so what's named in the app's Callouts tool counts.
 *
 * The file: ReGameDLL game_shared/bot/nav_file.cpp (as gm_botnav reads it); version 5 has place names.
 */

#define NAV_PLACES 64

nav_u8(f)
{
	new v
	fread(f, v, BLOCK_BYTE)
	return v & 0xFF
}

nav_u16(f)
{
	new v
	fread(f, v, BLOCK_SHORT)
	return v & 0xFFFF
}

nav_u32(f)
{
	new v
	fread(f, v, BLOCK_INT)
	return v
}

// At the start of a map: a place is the area nearest the middle of all of it
places_load()
{
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	formatex(path, charsmax(path), "maps/%s.nav", map)
	new f = fopen(path, "rb", true)
	if (!f)
		return
	new names[NAV_PLACES][32], n
	if (nav_u32(f) != 0xFEEDFACE || nav_u32(f) != 5)
	{
		fclose(f)
		return
	}
	nav_u32(f)
	n = nav_u16(f)
	if (n < 1 || n > NAV_PLACES)
	{
		fclose(f)
		return
	}
	for (new i = 0; i < n; i++)
	{
		new l = nav_u16(f)
		if (l < 1 || l > 256)
		{
			fclose(f)
			return
		}
		for (new k = 0; k < l; k++)
		{
			new c = nav_u8(f)
			if (k < 31)
				names[i][k] = c
		}
	}
	// (an area: its place, its middle, its size)
	new Array:areas = ArrayCreate(5), count = nav_u32(f), bool:bad = count < 1 || count > 60000
	new Float:sum[NAV_PLACES][3], Float:weight[NAV_PLACES]
	for (new a = 0; a < count && !bad; a++)
	{
		if (feof(f))
			break
		new Float:ext[6], Float:row[5]
		nav_u32(f)
		nav_u8(f)
		fread_blocks(f, _:ext, 6, BLOCK_INT)
		fseek(f, 8, SEEK_CUR)
		for (new d = 0; d < 4 && !bad; d++)
		{
			new links = nav_u32(f)
			bad = links < 0 || links > 1024
			if (!bad && links)
				fseek(f, links * 4, SEEK_CUR)
		}
		if (bad)
			break
		new spots = nav_u8(f)
		if (spots)
			fseek(f, spots * 17, SEEK_CUR)
		new near = nav_u8(f)
		if (near)
			fseek(f, near * 14, SEEK_CUR)
		new enc = nav_u32(f)
		bad = enc < 0 || enc > 20000
		for (new e = 0; e < enc && !bad; e++)
		{
			fseek(f, 10, SEEK_CUR)
			new s = nav_u8(f)
			if (s)
				fseek(f, s * 5, SEEK_CUR)
		}
		new p = bad ? 0 : nav_u16(f)
		if (p < 1 || p > n)
			continue
		new Float:w = floatabs(ext[3] - ext[0]) * floatabs(ext[4] - ext[1])
		row[0] = float(p - 1)
		for (new k = 0; k < 3; k++)
		{
			row[k + 1] = (ext[k] + ext[k + 3]) * 0.5
			sum[p - 1][k] += row[k + 1] * w
		}
		row[4] = w
		weight[p - 1] += w
		ArrayPushArray(areas, _:row)
	}
	fclose(f)
	new total = ArraySize(areas)
	for (new i = 0; i < n; i++)
	{
		if (weight[i] <= 0.0)
			continue
		new Float:mid[3], Float:best[3], Float:bd = 9999999.0, Float:row[5], Float:at[3]
		for (new k = 0; k < 3; k++)
			mid[k] = sum[i][k] / weight[i]
		for (new a = 0; a < total; a++)
		{
			ArrayGetArray(areas, a, _:row)
			if (floatround(row[0]) != i)
				continue
			for (new k = 0; k < 3; k++)
				at[k] = row[k + 1]
			// (not a sliver of floor when there's better)
			new Float:d = get_distance_f(at, mid) + (row[4] < 2500.0 ? 200.0 : 0.0)
			if (d < bd)
			{
				bd = d
				best = at
			}
		}
		best[2] += 36.0
		new place[32]
		casual_place(names[i], place, charsmax(place))
		if (!place[0] || TrieKeyExists(g_PlaceAt, place))
			continue
		TrieSetArray(g_PlaceAt, place, _:best, 3)
		place_words(place)
	}
	ArrayDestroy(areas)
	places_alias()
}

// The sites the nav names (once they've been found)
public task_places_sites()
{
	static const SITE[][] = { "a", "b" }
	new Float:at[3]
	for (new i = 0; i < 2; i++)
		if (TrieGetArray(g_PlaceAt, SITE[i], _:at, 3))
			place_learned(SITE[i], at)
}

// What people call a place, and the places it may be ("tunnels" on dust2 is the upper or the lower ones):
// the one nearest them of those the map has
new const PLACE_ALIAS[][] =
{
	"tunnels,tunnel,tuns,b tunnels,tunnels=upper tunnel,lower tunnel,upper,lower,tunnels,tunnel",
	"upper tunnels,upper tunnel,upper tuns=upper,upper tunnel",
	"lower tunnels,lower tunnel,lower tuns=lower,lower tunnel",
	"cat,catwalk,short,a short=cat,catwalk,short",
	"long,a long,long a=long,outside long,long hall",
	"outside long=outside long",
	"mid doors,doors,double doors,middle doors=mid doors,double doors,long doors",
	"apps,apartments,apartment,aps,appartments=apartments,apps,apartment",
	"nana,banana=banana",
	"conn,connector,con=connector",
	"heaven,hell=heaven",
	"squeaky,squeaky door=squeaky,side door,security doors",
	"vents,vent,ducts,duct=vents,vent,ducts",
	"sewer,sewers=sewers",
	"cellar,wine cellar,wine=wine cellar",
	"projector,projector room=projector room",
	"storage,storage room=storage room",
	"yard,courtyard=courtyard,front yard,back yard,side yard",
	"hall,hallway,main=main hall,long hall,side hall,back hall",
	"alley=alley,back alley,side alley",
	"stairs,stairwell,staircase=stairs,stairwell",
	"windows,window=windows,window",
	"crates,boxes=crates",
	"plane,airplane=airplane",
	"ct,ct spawn,cts spawn,ct base=ct spawn",
	"t spawn,ts spawn,t base=t spawn",
	"market=market",
	"roof,rooftop,rafters=roof",
	"garage=garage",
	"ramp,a ramp=ramp,a ramp",
	"backyard,back yard=back yard",
	"frontyard,front yard=front yard"
}

// Whether one of a comma list is `what`, or the k-th of it (out)
bool:list_item(const list[], k, out[], len)
{
	new at, n, o
	out[0] = 0
	while (list[at] && n < k)
		if (list[at++] == ',')
			n++
	if (n < k || !list[at])
		return false
	while (list[at] && list[at] != ',' && list[at] != '=' && o < len)
		out[o++] = list[at++]
	out[o] = 0
	return o > 0
}

// The place `said` is, the nearest to id of those it may be ("" none)
bool:place_alias(id, const said[], out[], len)
{
	new left[96], right[96], item[32]
	out[0] = 0
	for (new r = 0; r < sizeof PLACE_ALIAS; r++)
	{
		strtok2(PLACE_ALIAS[r], left, charsmax(left), right, charsmax(right), '=')
		new bool:hit
		for (new k = 0; !hit && list_item(left, k, item, charsmax(item)); k++)
			hit = bool:equal(item, said)
		if (!hit)
			continue
		new Float:at[3], Float:me[3], Float:bd = 9999999.0
		new bool:here = id >= 1 && id <= MaxClients && is_user_connected(id)
		if (here)
			pev(id, pev_origin, me)
		for (new k = 0; list_item(right, k, item, charsmax(item)); k++)
			if (TrieGetArray(g_PlaceAt, item, _:at, 3))
			{
				new Float:d = here ? get_distance_f(at, me) : float(k)
				if (d < bd)
				{
					bd = d
					copy(out, len, item)
				}
			}
		return out[0] != 0
	}
	return false
}

// The single words of them, among the ones a place is known by
places_alias()
{
	new left[96], right[96], item[32], place[32]
	for (new r = 0; r < sizeof PLACE_ALIAS; r++)
	{
		strtok2(PLACE_ALIAS[r], left, charsmax(left), right, charsmax(right), '=')
		for (new k = 0; list_item(left, k, item, charsmax(item)); k++)
			if (strlen(item) >= 3 && contain(item, " ") == -1 && !TrieKeyExists(g_PlaceAt, item) && place_alias(0, item, place, charsmax(place)))
				TrieSetString(g_PlaceWord, item, place)
	}
}

// A place's word that's an everyday one too ("go back", "other side"): the place only with "the" or "to"
bool:plain_word(const word[])
{
	static const W[][] = { "back", "side", "front", "rear", "house", "water", "wall", "inside", "outside", "middle", "main", "con", "wine", "hell", "main", "window", "windows", "stairs", "boxes", "upper", "lower", "roof", "yard", "hall", "doors", "gate", "fence", "truck", "ladder" }
	for (new i = 0; i < sizeof W; i++)
		if (equal(word, W[i]))
			return true
	return false
}

// The places known, for tests: gm_botchat_places
public cmd_places()
{
	new TrieIter:it = TrieIterCreate(g_PlaceAt), key[32], Float:at[3], size
	for (; !TrieIterEnded(it); TrieIterNext(it))
	{
		TrieIterGetKey(it, key, charsmax(key))
		TrieIterGetArray(it, _:at, 3, size)
		server_print("[bc] place %s %.0f %.0f %.0f", key, at[0], at[1], at[2])
	}
	TrieIterDestroy(it)
	return PLUGIN_HANDLED
}
