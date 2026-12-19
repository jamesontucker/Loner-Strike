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

new g_SlangMap[32]   // the map MAP_SLANG is read for

// At the start of a map: a place is the area nearest the middle of all of it
places_load()
{
	new map[64], path[96]
	get_mapname(map, charsmax(map))
	// (Condition Zero's own versions by their 1.6 map's name: de_dust2_cz's people say the same "xbox" or
	// "b car"; a name whose place the nav doesn't have is skipped as on any map)
	table_map(g_SlangMap, charsmax(g_SlangMap))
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

// What people call a part of one map that its nav names as a bigger place: "map|what they say,...=the nav's
// place(s)". Each is a place the map's nav really has (Callouts tool, gm_botchat_places); read before
// PLACE_ALIAS, so dust2's "ramp" is A here. Not given to the order model's place list (its input stays as it
// was trained); the rule parser and the chat reader take them (owner 2026-12-18: "going cat" got "huh cat")
// (inferno, train, nuke and mirage: the names on the pack's renamed navs - 2026-12-18 staging, from the era demo study's
// drills and plans; a name the map's nav doesn't have does nothing)
new const MAP_SLANG[][] =
{
	"de_dust2|goose,ramp,a ramp,blue,ninja,a site,a plat=a",
	"de_dust2|b car,plat,b plat,platform,b window,window b,b doors,b door,b site=b",
	"de_dust2|car=b,long",
	"de_dust2|a car=long",
	"de_dust2|xbox,x box,top mid,suicide,mid boxes=mid",
	"de_dust2|outside tunnels,outside tuns,outside tunnel=upper",
	"de_inferno|balc,balcony=balcony",
	"de_inferno|lib,library=library",
	"de_inferno|boiler,boiler room=apps",
	"de_inferno|top banana,top of banana,logs,top nana=banana",
	"de_inferno|car=banana,b",
	"de_inferno|coffins,coffin,dark,construction,b site,fountain=b",
	"de_inferno|graveyard,grave,a site=a",
	"de_inferno|sandbags,sandbag=b,a",
	"de_inferno|second mid,2nd mid,lower mid,long mid,short mid=mid",
	"de_train|ladder room,ladder=ladder",
	"de_train|main,main yard,yard,trains,lower yard=courtyard",
	"de_train|b halls,b hall,bathroom,bathrooms=bathroom",
	"de_train|upper b,lower b,b site=b",
	"de_train|a site,a front,back of a=a",
	"de_nuke|squeaky,squeaky door=hut",
	"de_nuke|silo,silos,yard,red box=outside",
	"de_nuke|rafters,a site=a",
	"de_nuke|vents,vent=vent",
	"de_nuke|lower,b site=b",
	"de_mirage|a halls,a hall=carpets",
	"de_mirage|halls,b hall=b halls",
	"de_mirage|corridor,connector=corridor"
}

// The place `said` is, the nearest to id of those it may be ("" none)
bool:place_alias(id, const said[], out[], len)
{
	new left[96], right[96], item[32]
	out[0] = 0
	for (new r = 0; r < sizeof MAP_SLANG + sizeof PLACE_ALIAS; r++)
	{
		if (r < sizeof MAP_SLANG)
		{
			new bar = contain(MAP_SLANG[r], "|")
			if (bar < 1 || !g_SlangMap[0] || !equal(MAP_SLANG[r], g_SlangMap, bar) || strlen(g_SlangMap) != bar)
				continue
			strtok2(MAP_SLANG[r][bar + 1], left, charsmax(left), right, charsmax(right), '=')
		}
		else
			strtok2(PLACE_ALIAS[r - sizeof MAP_SLANG], left, charsmax(left), right, charsmax(right), '=')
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

// Whether `said` is a place on this map: the nav's own name, one PLACE_ALIAS or MAP_SLANG knows, or (not an
// everyday word) a telling word of one
bool:route_place(id, const said[], bool:plain_ok)
{
	new place[32]
	if (TrieKeyExists(g_PlaceAt, said) || place_alias(id, said, place, charsmax(place)))
		return true
	return plain_ok && TrieGetString(g_PlaceWord, said, place, charsmax(place)) && place[0] != 0
}

// Someone saying where they themself are going ("going cat", "im heading b", "ill take long"), in English: the
// place as they said it (out), for the answer to echo ("ok cat"). Not a question; orders to others are read
// before this, so "go cat" is still an order. False when no place this map has is named
bool:route_said(id, const c[], out[], len)
{
	out[0] = 0
	if (contain(c, "?") != -1 || count_words(c) > 8)
		return false
	// (each at the line's start, after an "ok" or "nvm")
	static const LEAD[][] = { "ok", "k", "kk", "okay", "alright", "aight", "ya", "yeah", "yea", "so", "then", "and", "nvm", "guys", "well", "fine" }
	static const CUE[][] = { "im going", "i'm going", "i am going", "going", "im gonna go", "i'm gonna go", "imma go", "im heading", "i'm heading",
		"heading", "im headed", "headed", "ill go", "i'll go", "i go", "ill take", "i'll take", "i take", "im taking", "i'm taking", "taking",
		"ill check", "i'll check", "im checking", "checking", "ill play", "i'll play", "im playing", "ill hold", "i'll hold", "im holding",
		"holding", "ill push", "i'll push", "im pushing", "ill lurk", "i'll lurk", "im lurking", "lurking", "ill be", "i'll be" }
	new at
	for (new bool:again = true; again; )
	{
		again = false
		while (c[at] == ' ')
			at++
		for (new i = 0; i < sizeof LEAD; i++)
		{
			new l = strlen(LEAD[i])
			if (equal(c[at], LEAD[i], l) && (c[at + l] == ' ' || c[at + l] == ','))
			{
				at += l + 1
				again = true
				break
			}
		}
	}
	new cue = -1, best
	for (new i = 0; i < sizeof CUE; i++)
	{
		new l = strlen(CUE[i])
		if (l > best && equal(c[at], CUE[i], l) && c[at + l] == ' ')
		{
			cue = i
			best = l
		}
	}
	if (cue < 0)
		return false
	at += best
	// the first few words after it ("to", "the", "through" left out)
	static const SKIP[][] = { "to", "the", "thru", "through", "via", "into", "towards", "toward", "in", "at", "over" }
	new words[4][24], n
	for (new i = at; c[i] && n < 4; )
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && (isalnum(c[i]) || c[i] == 39))
		{
			if (k < 23)
				words[n][k++] = c[i]
			i++
		}
		words[n][k] = 0
		if (!k)
			break
		new bool:skip
		for (new s = 0; s < sizeof SKIP && !n; s++)
			skip = skip || bool:equal(words[n], SKIP[s])
		if (!skip)
			n++
	}
	if (!n)
		return false
	// two words first ("b car", "outside long"), then a site or mid as the first word, then one word of 3+ letters
	// (an everyday one - "back", "outside" - only as a place's own name)
	new two[48]
	for (new w = 1; w < n && w < 3; w++)
	{
		formatex(two, charsmax(two), "%s %s", words[w - 1], words[w])
		if (route_place(id, two, false))
		{
			copy(out, len, two)
			return true
		}
	}
	static const SITE_AFTER[][] = { "", "site", "now", "then", "pls", "please", "guys", "alone", "solo", "with", "rn", "again", "too", "lol" }
	if (equal(words[0], "a") || equal(words[0], "b") || equal(words[0], "c"))
	{
		new bool:fits = !equal(words[0], "c") || TrieKeyExists(g_PlaceAt, "c")
		if (equal(words[0], "a"))
		{
			fits = false
			for (new s = 0; s < sizeof SITE_AFTER && !fits; s++)
				fits = bool:equal(words[1], SITE_AFTER[s])
		}
		if (fits && (TrieKeyExists(g_PlaceAt, words[0]) || site_with(words[0][0]) >= 0))
		{
			copy(out, len, words[0])
			return true
		}
		if (fits)
			return false
	}
	if (equal(words[0], "mid") || equal(words[0], "middle"))
	{
		copy(out, len, "mid")
		return true
	}
	for (new w = 0; w < n && w < 2; w++)
		if (strlen(words[w]) >= 3 && route_place(id, words[w], !plain_word(words[w])))
		{
			copy(out, len, words[w])
			return true
		}
	return false
}

// English for a line in plain letters that names a place on this map: 5 a place, 5 more with an English order or
// route word ("go cat", "push long", "im going cat"). Callouts are said in English by players of every language, and
// a place's name can be a word elsewhere (dust2's "cat" is Romanian "how much": "go cat" was read "go how much" and
// was no order, 2026-12-18). A Romanian line with "cat" and no such word stays Romanian
place_en_hits(const low[])
{
	for (new i = 0; low[i]; i++)
		if ((low[i] & 0xFF) >= 0x80)
			return 0
	static const CUE[][] = { "go", "going", "push", "pushing", "rush", "hold", "holding", "take", "taking", "heading", "headed", "im", "ill",
		"check", "checking", "watch", "lurk", "lurking", "everyone", "all", "come", "stack", "rotate", "flash", "smoke", "nade", "they", "theyre",
		"one", "two", "three", "four", "five" }
	new w[24], prev[24], two[48], score, bool:cue
	for (new p = 0; low[p]; )
	{
		new k
		while (low[p] && !isalnum(low[p]))
			p++
		while (low[p] && isalnum(low[p]))
		{
			if (k < charsmax(w))
				w[k++] = low[p]
			p++
		}
		w[k] = 0
		if (!k)
			break
		for (new c = 0; c < sizeof CUE && !cue; c++)
			cue = bool:equal(w, CUE[c])
		formatex(two, charsmax(two), "%s %s", prev, w)
		if ((prev[0] && route_place(0, two, false)) || (k >= 3 && route_place(0, w, !plain_word(w))))
			score += 5
		copy(prev, charsmax(prev), w)
	}
	return score && cue ? score + 5 : score
}

// A place on this map named anywhere in a line ("cat is so annoying"): the words as said (out)
bool:line_place(id, const c[], out[], len)
{
	new word[24], prev[24], two[48]
	out[0] = 0
	for (new i = 0; c[i]; )
	{
		while (c[i] && !isalnum(c[i]))
			i++
		new k
		while (c[i] && isalnum(c[i]))
		{
			if (k < 23)
				word[k++] = c[i]
			i++
		}
		word[k] = 0
		if (!k)
			break
		formatex(two, charsmax(two), "%s %s", prev, word)
		if (prev[0] && route_place(id, two, false))
		{
			copy(out, len, two)
			return true
		}
		if (k >= 3 && route_place(id, word, !plain_word(word)) && (!plain_word(word) || TrieKeyExists(g_PlaceAt, word)))
		{
			copy(out, len, word)
			return true
		}
		copy(prev, charsmax(prev), word)
	}
	return false
}

// The person's line named a place on this map and the model's answer doesn't know it ("huh cat what is that",
// "cat? like the animal"): the written line instead (owner 2026-12-18). Its prompt has no map callouts
bool:place_puzzled(human, const asked[], const said[])
{
	new low[192], place[48]
	copy(low, charsmax(low), asked)
	strtolower(low)
	if (!line_place(human, low, place, charsmax(place)))
		return false
	copy(low, charsmax(low), said)
	strtolower(low)
	static const HUH[][] = { "never heard", "whats that", "what is that", "what's that", "wats that", "wtf is", "what is a", "whats a", "what's a",
		"what does that mean", "what do you mean", "what do u mean", "wdym", "no idea what", "dont know what", "don't know what", "idk what",
		"no clue what", "like the animal", "the animal", "a cat?", "meow", "you mean", "u mean", "what place", "where is that", "wheres that",
		"never been", "is that a", "which one is", "i understand this one" }
	for (new i = 0; i < sizeof HUH; i++)
		if (contain(low, HUH[i]) != -1)
			return true
	// "huh", "wat" with the place: asked about it
	if ((word_in(low, "huh") || word_in(low, "wat")) && contain(low, place) != -1)
		return true
	// taken for the everyday word: "lol cats are everywhere" to "cat is so annoying", a pet, a console
	new plural[52], asked_low[192]
	formatex(plural, charsmax(plural), "%ss", place)
	copy(asked_low, charsmax(asked_low), asked)
	strtolower(asked_low)
	if (word_in(low, plural) && !word_in(asked_low, plural))
		return true
	static const SENSE[][] = { "kitty", "kitten", "kittens", "meow", "animal", "animals", "my pet", "pets", "honk", "feathers", "playstation",
		"console", "controller", "parked", "driving", "my car" }
	for (new i = 0; i < sizeof SENSE; i++)
		if (word_in(low, SENSE[i]) && !word_in(asked_low, SENSE[i]))
			return true
	// "cat?" - the place said back as a question
	new at = contain(low, place)
	if (at != -1)
	{
		new e = at + strlen(place)
		while (low[e] == ' ')
			e++
		if (low[e] == '?')
			return true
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
	for (new i = 0; i < g_SiteCount; i++)
		server_print("[bc] site %c %.0f %.0f %.0f", g_SiteLetter[i], g_Sites[i][0], g_Sites[i][1], g_Sites[i][2])
	return PLUGIN_HANDLED
}
