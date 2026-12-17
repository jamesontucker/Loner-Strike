/*
 * gm_botchat_casual.inc - the everyday things people tell bots (part of gm_botchat.sma, which
 * includes it once): pace and place, guns, the round, who to go for; corrections and small talk
 * about orders; copying, games and other fun.
 *
 * A clause becomes I_PLAY with one of the PL_ numbers (casual_intent, from clause_intent); play_heard
 * works out who does it and play_do has one bot do it. Things a bot keeps doing (walking, holding
 * fire, leading the way, copying) are kept up once a second by casual_tick and end with "stop"
 * (casual_release), the time asked, the round or the bot's death.
 */

new Float:g_WallAt[33][3], Float:g_WallYaw[33], Float:g_WallIn[33]

// Phrases and what they mean: anywhere in a clause ("give me some space guys"), or with a "=" in front
// the whole of it ("=move"). On what's said and on what order_plain leaves of it
new const CASUAL[][] =
{
	"stop making noise,making noise,less noise,too loud,too much noise,be quiet,quiet down,walk quietly,move quietly,stay quiet,no footsteps,stop running,shift walk,slow walk,dont run,=walk,=walk now,=sneak,=quiet,=shh,=no running,=everyone walk,=walk everyone,=shift",
	"=run,=hurry,=hurry up,=faster,=move faster,=go faster,=sprint,=run now,=speed up,=quick,=come on faster,=stop walking,move your,move your ass,pick up the pace",
	"give me space,give me some space,give me room,give me some room,spread out,dont stack,stop stacking,dont bunch up,stop bunching,not so close,crowding me,in my face,on top of me,back off me,too close to me,split up a bit",
	"hold fire,hold your fire,cease fire,dont shoot,nobody shoot,no one shoot,dont fire,stop shooting,stop firing,weapons hold",
	"open fire,weapons free,fire at will,you can shoot,free to shoot,start shooting",
	"hide and survive,survive,stay alive,save your gun,save that gun,keep that gun,keep your gun,save the awp,save your awp,hide and save,dont die,everybody hide,everyone hide,go hide,play it safe,hide somewhere,save your life,=hide,=save it",
	"kill him,get him,shoot him,focus him,take him out,kill that guy,get that guy,kill that one,focus that guy,=kill,=focus,=get,=kill them,=attack him",
	"leave him,he is mine,hes mine,that ones mine,dont kill him,let me have him,let me get him,leave him to me,leave them to me,dont shoot him,all mine,ill handle him,i got him,ill get him",
	"let me clutch,let me do it,let me solo,let me try,stay back let me",
	"knife him,knife them,knife that guy,stab him,stab them",
	"=protect,=guard,=defend,=escort,=bodyguard",
	"silencer on,silencers on,put your silencer on,put on your silencer,use your silencer,put the silencer on,=silencer,=use silencer",
	"silencer off,silencers off,take your silencer off,take off your silencer,remove your silencer,no silencer",
	"buy armor,buy armour,buy kevlar,buy vest,buy a vest,get armor,get kevlar,buy a helmet,buy helmet",
	"buy a kit,buy kit,buy kits,get a kit,buy a defuse kit,buy a defuser,buy defuser,get a defuser,buy the kit",
	"dont buy an awp,dont buy awp,dont awp,no awps,no awp,stop awping,dont buy the awp,no more awps",
	"your pistol out,go pistol,go pistols,switch to your pistol,switch to pistol,use your pistol,pull out your pistol,take out your pistol,get your pistol out,pistols out,use pistols,use your deagle,switch to your deagle,use your sidearm",
	"switch to your rifle,use your rifle,use your ak,use your m4,take out your rifle,pull out your rifle",
	"switch to your awp,use your awp,take out your awp,pull out your awp,use your sniper,switch to your sniper,use your scout,switch to awp",
	"use your shotgun,switch to your shotgun,take out your shotgun,pull out your shotgun",
	"use your smg,use your mp5,switch to your smg,use your p90",
	"switch to your primary,use your primary,use your gun,take out your gun,pull out your gun,get your gun out,use a gun,put the knife away,put your knife away,guns out,use a real gun",
	"wait for my flash,wait for the flash,wait until i flash,wait till i flash,after my flash,after i flash,go after my flash,push after my flash",
	"stay behind me,hide behind me,get behind me,keep behind me,stand behind me",
	"leave the bomb,forget the bomb,dont pick up the bomb,leave the bomb there,dont touch the bomb",
	"dont plant,dont plant yet,wait to plant,not yet dont plant,hold off planting",
	"out of my way,out of the way,blocking me,get past you,get past,get by you,get through you,block me,youre in my way,you are in my way,in my way,let me through,let me past,let me by,move over,step aside,scoot over,stop blocking,=move,=move it,=move move,=scoot",
	"go first,take point,lead the way,you lead,on point,walk ahead,go ahead of me,walk in front,go in front,after you,ladies first,lead us,show the way",
	"eyes on that,eyes on the door,aim at that,cover that door,that door covered,that covered,keep watching that,watch that,watch there,watch the door,watch left,watch right,watch the left,watch the right,hold that angle,hold this angle,cover that,cover the door,aim at that,eye on that,eyes on that,watch over there,watch my left,watch my right,watch the window,watch the corner,watch the stairs,hold that door",
	"that gun off,gun off the floor,gun off the ground,pick up that,pick that up,grab that gun,grab that awp,take that gun,pick up the gun,pick up this,grab the gun,grab that,get that gun,pick up the awp,pick up the ak,pick up the m4,grab the awp,pick it up,take this gun,pick up a gun,pick up your gun",
	"pick up the bomb,pick up bomb,get the bomb,grab the bomb,take the bomb,pick up the c4,get the c4,grab the c4,someone get bomb",
	"guard the bomb,watch the bomb,defend the bomb,cover the bomb,stay with the bomb,protect the bomb,stay on the bomb,sit on the bomb",
	"copy me,copy what i do,mimic my,copy my,mirror my,imitate my,do my moves,do what i do,do as i do,mimic me,mirror me,imitate me,be my shadow,do everything i do,follow my moves",
	"like a statue,like statues,be a statue,be statues,play dead,mannequin challenge,pretend youre a statue",
	"like a vip,like the president,form up around me,form up on me,get around me,all around me,be my bodyguard,be my bodyguards,form a ring around me,circle of protection,protect me like,guard me like,bodyguards around me,surround me",
	"surround him,surround them,surround that,box him in,circle him",
	"chase me,catch me,come get me,run after me,try to catch me",
	"run from me,run away from me,run away,get away from me,flee",
	"=march,march,march with me,military march",
	"moonwalk,moon walk,walk backwards,walk backward",
	"stand on my head,jump on my head,get on my head,human pyramid,human tower,make a tower,make a pyramid,form a pyramid,form a tower,totem pole",
	"flashlight on,flashlights on,lights on,turn on your flashlight,turn on your light,turn your flashlight on,turn your light on,use your flashlight,light it up",
	"flashlight off,flashlights off,lights off,turn off your flashlight,turn your flashlight off,turn off your light,lights out",
	"=disco,disco,rave,party lights,light show,strobe",
	"t-bag him,tbag him,teabag him,tea bag him,teabag that,tbag that,teabag them,tbag them",
	"nade party,grenade party,throw all your nades,throw all your grenades,nade everything,throw everything",
	"red light green light,play red light,lets play red light",
	"=red light,=red,=red red",
	"=green light,=green,=green green",
	"wait for my go,wait for my signal,wait for go,wait for my call,get in position,get ready to go,hold for my go,wait on my go,wait for me to say go",
	"he is low,hes low,he is one,hes one shot,he is one shot,he is hurt,hes lit,he is lit,he is almost dead,finish him,hes weak,they are low",
	"he is defusing,hes defusing,they are defusing,stop the defuse,hes on the bomb,he is on the bomb,he is planting,they are planting,hes planting,stop the plant",
	"behind you,turn around,look behind you,on your six,on your back,watch your back",
	"=attention,attention everyone,listen up,eyes on me",
	"strat roulette,dumb strat,stupid strat,silly strat,random strat,crazy strat,give us a strat,give me a strat,pick a strat",
	"human wall,make a wall,form a wall,build a wall,wall of bots,block that door,block the door,block that,block it off,block the way",
	"freeze when i look,statues game,play statues,weeping angel,weeping angels,dont move when i look,stop when i look",
	"=copy,=mimic,=imitate",
	"save your nades,save your grenades,keep your nades,keep your grenades,save your flashes,save your smokes,dont throw your,dont waste your nades,hold your nades,hold onto your nades,dont use your nades",
	"fake plant,fake the plant,fake a plant,pretend to plant,act like youre planting,tap the bomb plant",
	"fake defuse,fake the defuse,fake a defuse,pretend to defuse,tap the bomb,tap the defuse",
	"rate my shot,rate that,rate my aim,how was that shot,rate that shot,rate my play"
}
new const CASUAL_PL[] = { PL_WALK, PL_RUN, PL_SPACE, PL_HOLDFIRE, PL_FREEFIRE, PL_SAVE, PL_KILL, PL_LEAVEHIM, PL_CLUTCH, PL_KNIFEHIM, PL_PROTECT, PL_SIL_ON, PL_SIL_OFF,
	PL_ARMOR, PL_KIT, PL_NOAWP, PL_PISTOL, PL_RIFLE, PL_SNIPER, PL_SHOTGUN, PL_SMG, PL_PRIMARY, PL_WAITFLASH, PL_BEHIND, PL_LEAVEBOMB, PL_NOPLANT, PL_MOVE, PL_POINT, PL_WATCH,
	PL_PICKUP, PL_GETBOMB, PL_GUARDBOMB, PL_COPY, PL_STATUE, PL_VIP, PL_SURROUND, PL_CHASE, PL_RUNAWAY, PL_MARCH, PL_MOONWALK, PL_TOWER, PL_LIGHT_ON, PL_LIGHT_OFF,
	PL_DISCO, PL_TBAG, PL_NADEPARTY, PL_REDGAME, PL_RED, PL_GREEN, PL_WAITGO, PL_HURT, PL_STOPDEF, PL_TURN, PL_ATTEND, PL_STRAT, PL_WALL, PL_STATUES, PL_COPYBOT, PL_KEEPNADES, PL_FAKEPLANT, PL_FAKEDEF, PL_RATE }

// Team talk and what it comes to: "phrases>order", "=" for the whole clause
new const SYNONYM[][] =
{
	"in trouble over here,in trouble here,get back over here,get back here>come here",
	"cant get past you,let me past>get out of my way",
	"camp right here,camp right there,camp this spot,park it,stay where you are,=dont go anywhere>hold here",
	"move out together,stay together with me,lets move out>follow me",
	"set the bomb,get the bomb planted,get it planted>plant the bomb",
	"let me carry the bomb,let me carry it,ill take the bomb,ill carry the bomb>give me the bomb",
	"stop holding,free to go,forget about that,=forget that,=as you were,dismissed>do your thing",
	"youre in my way,you are in my way,youre blocking me>get out of my way",
	"go on ahead,go ahead of me,walk in front of me>you go first",
	"spot me a rifle,spot me a gun,can i have your gun,let me have your gun>drop me a gun",
	"anchor,hold it down,hold it there,lock it down,stay and hold>hold here",
	"=lurk,go lurk,you lurk,lurk around>flank",
	"bait for me,draw them out,be the bait,go bait,bait them>lead the way",
	"crossfire with me,set up a crossfire,play off me,crossfire>watch that",
	"=execute,execute now,hit it now,hit the site,=hit it,hit site now>rush the bomb site",
	"=retake,retake it,lets retake,retake the site>go to the bomb site",
	"group up first,=regroup,regroup on me,group up>come here",
	"=default,play default,play it slow,play slow,play for picks,play picks,lets default>walk quietly",
	"play contact,=contact,contact play,go quiet until,quiet until they see>walk quietly",
	"push up,take map control,get map control,take control,move up,keep pushing>push with me",
	"dry peek,jiggle that,jiggle it,shoulder that,shoulder peek,shoulder it,jiggle peek>peek that",
	"popflash over,pop flash over,flash over this,flash over that,popflash this>flash for me",
	"prefire it,prefire that,wallbang that,spam that,shoot through that>shoot that",
	"off angle,off angles,play off angles>spread out",
	"exit frags,go for exits,exit frag,just save,play for exits>save your gun",
	"play the bomb,play for time,play time,play off the bomb,stall them>guard the bomb",
	"you cover that side,cover your side,watch your side>hold here",
	"entry for me,you entry,be entry,entry frag>lead the way",
	"stick with the bomb,go with the bomb>guard the bomb",
	"spray war,spray wars,tag the wall,tag this wall>spray here",
	"jump scare,jumpscare,scare them,scare whoever>hide somewhere",
	"be a decoy,=decoy,distract them,be the distraction>lead the way",
	"sneak up and knife,follow him and knife,sneak up on him>knife him",
	"do the wave,mexican wave>crouch spam"
}

// One of a comma list is in a clause ("=" in front: is the clause)
bool:casual_in(const c[], const list[])
{
	new item[40], i, k
	for (;;)
	{
		k = 0
		while (list[i] && list[i] != ',')
		{
			if (k < charsmax(item))
				item[k++] = list[i]
			i++
		}
		item[k] = 0
		if (item[0] == '=')
		{
			if (phrase_is(c, item[1]))
				return true
		}
		else if (k && word_in(c, item))
			return true
		if (!list[i])
			return false
		i++
	}
	return false
}

// The tables' phrases, split up once: each, the row it's from, the whole clause or anywhere in it
new Array:g_CasText, Array:g_CasRow, Array:g_SynText, Array:g_SynRow

casual_split(const list[], row, Array:text, Array:rows)
{
	new item[40], i, k
	for (;;)
	{
		k = 0
		while (list[i] && list[i] != ',' && list[i] != '>')
		{
			if (k < charsmax(item))
				item[k++] = list[i]
			i++
		}
		item[k] = 0
		if (k)
		{
			ArrayPushString(text, item)
			ArrayPushCell(rows, row)
		}
		if (list[i] != ',')
			return
		i++
	}
}

casual_load()
{
	if (g_CasText)
		return
	g_CasText = ArrayCreate(40, 512)
	g_CasRow = ArrayCreate(1, 512)
	g_SynText = ArrayCreate(40, 128)
	g_SynRow = ArrayCreate(1, 128)
	for (new i = 0; i < sizeof CASUAL; i++)
		casual_split(CASUAL[i], i, g_CasText, g_CasRow)
	for (new i = 0; i < sizeof SYNONYM; i++)
		casual_split(SYNONYM[i], i, g_SynText, g_SynRow)
}

// The next row (after `from` phrases) one of whose phrases is in either text; -1 none
casual_find(const c[], const plain[], Array:text, Array:rows, &from)
{
	new item[40], n = ArraySize(text)
	for (; from < n; from++)
	{
		ArrayGetString(text, from, item, charsmax(item))
		new bool:hit
		if (item[0] == '=')
			hit = phrase_is(c, item[1]) || phrase_is(plain, item[1])
		else
			hit = (contain(c, item) != -1 && word_in(c, item)) || (contain(plain, item) != -1 && word_in(plain, item))
		if (hit)
			return ArrayGetCell(rows, from++)
	}
	return -1
}

// Told about, not told to: "i have to walk", "he was in my way", "they are running away", "why do you ..."
bool:casual_not(const c[])
{
	// (a callout to act on: "he is low", "theyre defusing")
	static const ACT[][] = { "defusing", "planting", "he is low", "they are low", "he is lit", "he is one", "one shot", "he is hurt", "he is weak", "almost dead", "finish him", "on the bomb" }
	if (word_in(c, "hold off") || word_in(c, "dont plant"))
		return false
	if (any_in(c, ACT, sizeof ACT) && !word_in(c, "im") && !word_in(c, "i am") && !word_in(c, "i was"))
		return false
	if (about_past(c) && !word_in(c, "when i look") && !word_in(c, "he is all") && !word_in(c, "ill handle") && !word_in(c, "he is mine") && !word_in(c, "what i do") && !word_in(c, "how was that") && !word_in(c, "they"))
		return true
	static const NOT[][] = { "i have to", "i had", "i need to", "im going", "i am", "i will", "i want to", "i cant", "im gonna", "nice", "if i", "if you", "when i", "because", "you look", "look like", "i got", "i love", "i hate", "i like", "used to" }
	// ("after i flash" is one; "i need you to" isn't about themself)
	return any_in(c, NOT, sizeof NOT) && !word_in(c, "flash") && !word_in(c, "when i look")
}

casual_intent(id, const c[], const plain[], &arg)
{
	new w = count_words(c)
	if (!w || w > 12 || casual_not(c))
		return I_NONE
	new bool:q = contain(c, "?") != -1
	new bool:conga = contain(g_ParseMsg, "conga") != -1
	// "say ... in all chat"
	if (lead_word(plain, "say") && w >= 2 && (word_in(c, "chat") || word_in(c, "to them") || word_in(c, "to everyone") || word_in(c, "to the other team")) && !word_in(c, "something") && !(word_in(c, "to everyone") && (word_in(c, "say hi") || word_in(c, "say hello"))))
	{
		arg = PL_SAY
		return I_PLAY
	}
	// "rotate": the other site; "dont rotate", "stay on your site": where they are
	static const STAY[] = "dont rotate,dont leave,stay on your site,stay on site,hold your site,dont leave your site,stay on your spot,hold your spot,hold your position"
	if (casual_in(c, STAY))
		return I_HOLD
	static const ROT[] = "=rotate,=rotate now,=rotate rotate,=everyone rotate,=switch sites,=go to the other site,=go other site,=other site,=rotate guys"
	if ((casual_in(c, ROT) || casual_in(plain, ROT)) && g_SiteCount >= 2)
	{
		new k = near_site(id)
		arg = k >= 0 && g_SiteLetter[k] == 'a' ? SPOT_B : SPOT_A
		return I_GOTO
	}
	static const SWAP[] = "switch with me,switch spots,switch places,swap with me,swap spots,trade places,take my spot,take my place"
	if (casual_in(c, SWAP))
		return I_COME
	static const HOSTS[] = "get the hostages,get hostages,rescue the hostages,save the hostages,grab the hostages,rescue hostages,get the hossies"
	if (casual_in(c, HOSTS))
	{
		arg = SPOT_HOST
		return I_GOTO
	}
	static const PEEK[] = "peek that,peek there,peek it,clear that,clear it,clear the corner,clear that corner,check that,check there,check that corner,check it out,check the corner,go check,check over there"
	if (casual_in(c, PEEK) && !word_in(c, "dont"))
	{
		new spot, place[32], probe[160]
		formatex(probe, charsmax(probe), "go %s", c)
		if (!goto_target(probe, spot, place, charsmax(place)) || spot == SPOT_THERE)
		{
			arg = SPOT_THERE | (1 << SPOT_NSHIFT)
			return I_GOTO
		}
	}
	casual_load()
	new from, row
	while ((row = casual_find(c, plain, g_CasText, g_CasRow, from)) >= 0)
	{
		new pl = CASUAL_PL[row]
		// (asked about, not told: "watch that?"; the rating is a question)
		if (q && pl != PL_RATE && !word_in(c, "can you") && !word_in(c, "could you") && !word_in(c, "can someone") && !word_in(c, "could someone") && !word_in(c, "can you guys") && !word_in(c, "will you"))
			continue
		// a conga's lead is the conga's; "move" after "wait" lets them go
		if (pl == PL_POINT && (conga || conga_on(id)))
			continue
		if (pl == PL_MOVE && g_AskBot[id] && get_gametime() - g_AskAt[id] < 20.0 && (g_AskIntent[id] == I_HOLD || g_AskIntent[id] == I_FOLLOW) && w <= 2)
			continue
		// ("kill", "get": only someone named, or him)
		if (pl == PL_KILL && w <= 1 && !casual_foe(id))
			continue
		if ((pl == PL_PROTECT || pl == PL_COPYBOT) && !casual_friend(id))
			continue
		if ((pl == PL_RED || pl == PL_GREEN) && (!g_RedBy || g_RedBy != id))
			continue
		if (pl == PL_RUN && w <= 2 && g_RedBy && g_RedBy == id)
			continue
		arg = pl
		return I_PLAY
	}
	// "buy an ak", "everyone buy awps" (for themselves; "buy me" is for the person)
	if ((lead_word(plain, "buy") || lead_word(plain, "get")) && !word_in(c, "me") && !word_in(c, "only") && !word_in(c, "dont"))
	{
		new gun = gun_named(c)
		if (!gun && word_in(c, "awps"))
			gun = CSW_AWP
		if (gun && (lead_word(plain, "buy") || w <= 4) && custom_named(c) < 0)
		{
			arg = PL_BUYGUN + gun
			return I_PLAY
		}
	}
	// "save" said well into the round: hide, keep the gun (in freeze time it's the buying)
	if (phrase_is(plain, "save") && is_user_alive(id) && !g_Freeze && get_gametime() - g_RoundLiveAt > 25.0)
	{
		arg = PL_SAVE
		return I_PLAY
	}
	return I_NONE
}

// The enemy a line is about: named in it, the one they're aiming at, else who just killed or shot them
casual_foe(id)
{
	new best, score
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_alive(i) || (get_user_team(i) == get_user_team(id) && !teams_off()))
			continue
		new sc = name_score(g_ParseMsg, i)
		if (sc > score)
		{
			score = sc
			best = i
		}
	}
	if (score >= 3)
		return best
	if (is_user_alive(id))
	{
		new t, body
		get_user_aiming(id, t, body)
		if (t >= 1 && t <= MaxClients && is_user_alive(t) && get_user_team(t) != get_user_team(id))
			return t
	}
	new k = g_KillerOf[id]
	if (k >= 1 && k <= MaxClients && get_gametime() - g_KillerOfAt[id] < 30.0 && is_user_alive(k) && get_user_team(k) != get_user_team(id))
		return k
	return 0
}

// The teammate to look after: the last one named in the line
casual_friend(id)
{
	new who, at = -1, parts[4][24]
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_alive(i) || get_user_team(i) != get_user_team(id))
			continue
		new n = name_parts(i, parts, 4)
		for (new p = 0; p < n; p++)
		{
			new k = strlen(parts[p]) >= 3 ? word_at(g_ParseMsg, parts[p]) : -1
			if (k > at)
			{
				at = k
				who = i
			}
		}
	}
	return who
}

// ---- what a bot's kept at ------------------------------------------------------------------


// How long something without an end asked lasts
Float:play_until(Float:secs)
{
	new Float:now = get_gametime()
	if (g_LineSecs != 0.0)
		return order_until(g_LineSecs, now)
	return now + (obey_always() ? floatmax(secs, 60.0) : secs)
}

bool:play_ok(b, id, bool:dead = false)
{
	if (b == id || !is_user_connected(b) || !is_user_bot(b) || get_user_team(b) != get_user_team(id) || g_SteeredMode || !puppets_ok())
		return false
	return dead || bool:is_user_alive(b)
}

// Who does it, one of them says so
Float:play_heard(id, to, what, bool:team, Float:extra)
{
	new t = get_user_team(id)
	g_NoShare = false
	if (teams_off() || (t != 1 && t != 2) || g_SteeredMode || !puppets_ok())
		return -1.0
	if (what == PL_SAY)
		return say_heard(id, to, extra)
	if (what == PL_RATE)
	{
		new b = to ? to : talker_mate(id)
		if (b)
			answer_soon(b, "r_rate", id, team, extra)
		return 1.5
	}
	if (what == PL_RED || what == PL_GREEN || what == PL_REDGAME || what == PL_STATUES)
		return red_heard(id, what, extra)
	if (what == PL_STRAT)
		return strat_heard(id, extra)
	if (what == PL_MARCH)
	{
		new Float:r = conga_heard(id, to, team, extra)
		for (new b = 1; b <= MaxClients; b++)
			if (in_conga(b))
				g_PlWalk[b] = get_gametime() + 60.0
		return r
	}
	new foe
	if (what == PL_KILL || what == PL_LEAVEHIM || what == PL_KNIFEHIM || what == PL_SURROUND)
	{
		foe = casual_foe(id)
		if (!foe && what != PL_LEAVEHIM)
		{
			new b = to ? to : talker_mate(id)
			if (b)
				answer_soon(b, "r_play_who", id, true, extra)
			ask_wait(id, ASK_WHO)
			return 1.5
		}
	}
	new vip = (what == PL_PROTECT || what == PL_COPYBOT) ? casual_friend(id) : what == PL_SURROUND ? foe : id
	if (to == vip)
		to = 0
	new bool:buy = what >= PL_BUYGUN || what == PL_ARMOR || what == PL_KIT || what == PL_NOAWP
	if (what >= PL_BUYGUN && !g_BuyMode)
		return -1.0
	new list[32], n
	if (to)
	{
		if (!play_ok(to, id, buy))
		{
			answer_soon(to, is_user_alive(to) ? "r_req_cant" : "r_req_dead", id, true, extra)
			return 1.0
		}
		list[n++] = to
	}
	else
	{
		// (the nearest first)
		new done[33], nd, low[192]
		copy(low, charsmax(low), g_HeardMsg)
		new most = (what > PL_TEAM_END && what < PL_FUN) ? (what == PL_GUARDBOMB ? 2 : 1) : 31
		if (what == PL_COPY || what == PL_COPYBOT || what == PL_VIP || what == PL_CHASE || what == PL_RUNAWAY || what == PL_STATUE || what == PL_DISCO)
			most = 31
		else if (what > PL_FUN && what < PL_BUYGUN && !team_asked(g_HeardMsg))
			most = what == PL_TOWER ? 2 : what == PL_WALL ? 5 : what == PL_MOONWALK || what == PL_TBAG ? 1 : 31
		if (order_count(low))
			most = order_count(low)
		else if (two_said(low))
			most = 2
		else if (team_asked(g_HeardMsg))
			most = 31
		if (buy)
			for (new b = 1; b <= MaxClients && n < 32; b++)
			{
				if (play_ok(b, id, true))
					list[n++] = b
			}
		else
			for (new k = 0; k < 31 && n < most; k++)
			{
				new b = nearest_mate(id, done, nd)
				if (!b)
					break
				done[nd++] = b
				if (b != vip && play_ok(b, id) && !play_unfit(b, id, what))
					list[n++] = b
			}
	}
	for (new i = 0; i < n; i++)
		g_PlFor[list[i]] = id
	new took, said
	for (new i = 0; i < n; i++)
	{
		new b = list[i]
		trace_bot(b)
		new bool:fun = what > PL_FUN && what < PL_BUYGUN
		if (!obey_always() && (grudge(b, id) || random_float(0.0, 1.0) >= obey_odds(fun ? 0.6 : 0.85)))
		{
			if (to)
				answer_soon(b, fun ? "r_req_no_fun" : "r_req_no", id, true, extra)
			continue
		}
		took++
		play_do(b, id, what, foe ? foe : vip, took)
		if (!said && can_answer(b, id) && !g_WasBusy[b] && (to || random_float(0.0, 1.0) < say_yes_odds(0.6, false)))
		{
			said = b
			new sec[24]
			play_section(what, sec, charsmax(sec))
			if (sec[0])
				answer_soon(b, sec, id, true, extra)
		}
	}
	trace_add(g_TrDecision, charsmax(g_TrDecision), fmt("play %d took %d", what, took))
	// (nobody the thing fits: no gun like that, no bomb on the floor)
	if (!n)
	{
		new b = talker_mate(id)
		if (b)
			answer_soon(b, "r_req_cant", id, true, extra)
	}
	return 1.5
}

// It doesn't apply to this one: no such gun, not in the way
bool:play_unfit(b, id, what)
{
	switch (what)
	{
		case PL_PISTOL: return !pistol_csw(b)
		case PL_SNIPER: return !user_has_weapon(b, CSW_AWP) && !user_has_weapon(b, CSW_SCOUT)
		case PL_RIFLE, PL_PRIMARY: return !primary_csw(b)
		case PL_SHOTGUN: return !user_has_weapon(b, CSW_M3) && !user_has_weapon(b, CSW_XM1014)
		case PL_SMG: return !user_has_weapon(b, CSW_MP5NAVY) && !user_has_weapon(b, CSW_P90) && !user_has_weapon(b, CSW_UMP45) && !user_has_weapon(b, CSW_MAC10) && !user_has_weapon(b, CSW_TMP)
		case PL_SIL_ON, PL_SIL_OFF: return !user_has_weapon(b, CSW_M4A1) && !user_has_weapon(b, CSW_USP)
		case PL_NOPLANT, PL_FAKEPLANT: return !user_has_weapon(b, CSW_C4)
		case PL_FAKEDEF: return get_user_team(b) != 2 || !g_BombPlanted
		case PL_TURN: return entity_dist(b, id) > 1200.0
		case PL_GETBOMB: return get_user_team(b) != 1
		case PL_SPACE: return entity_dist(b, id) > 600.0
		case PL_KEEPNADES: return get_cvar_num("ls_api_ver") < 2
	}
	return false
}

play_section(what, sec[], len)
{
	switch (what)
	{
		case PL_TURN, PL_HURT, PL_STOPDEF: sec[0] = 0
		case PL_ATTEND: copy(sec, len, "r_play_yes")
		case PL_WATCH, PL_WAITFLASH, PL_WAITGO, PL_CLUTCH, PL_STATUE: copy(sec, len, "r_req_hold")
		case PL_BEHIND, PL_PROTECT, PL_VIP, PL_CHASE: copy(sec, len, "r_req_follow")
		case PL_POINT, PL_PICKUP, PL_GETBOMB, PL_GUARDBOMB, PL_KILL, PL_KNIFEHIM: copy(sec, len, "r_play_go")
		case PL_MOVE, PL_SPACE: copy(sec, len, "r_play_move")
		case PL_SAVE: copy(sec, len, "r_play_save")
		case PL_TOWER: copy(sec, len, word_in(g_HeardMsg, "my head") ? "r_play_crouch" : "r_play_fun")
		case PL_COPY, PL_COPYBOT, PL_WALL, PL_DISCO, PL_MOONWALK, PL_NADEPARTY, PL_SURROUND, PL_RUNAWAY: copy(sec, len, "r_play_fun")
		case PL_ARMOR, PL_KIT, PL_NOAWP: copy(sec, len, "r_nade_buy")
		default: copy(sec, len, what >= PL_BUYGUN ? "r_nade_buy" : "r_req_ok")
	}
}

// One bot does it. `who`: the enemy or the teammate it's about; `nth`: which of them it is
play_do(b, id, what, who, nth)
{
	new Float:now = get_gametime(), Float:o[3], Float:p[3], Float:h[3], Float:ang[3], Float:fwd[3]
	pev(b, pev_origin, o)
	pev(id, pev_origin, h)
	pev(id, pev_v_angle, ang)
	ang[0] = 0.0
	angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
	switch (what)
	{
		case PL_WALK: g_PlWalk[b] = play_until(45.0)
		case PL_RUN:
		{
			walk_end(b)
			if (g_ReqWalk[b] && (g_ReqAct[b] == I_GOTO))
			{
				g_ReqWalk[b] = false
				req_do(b, id, I_GOTO, g_ReqArg[b])
			}
		}
		case PL_MOVE, PL_SPACE:
		{
			// off to the side of the way they look (space: anywhere round, further)
			for (new tries = 0; tries < 8; tries++)
			{
				new Float:side = (tries & 1) ? 1.0 : -1.0, Float:far = what == PL_SPACE ? random_float(350.0, 600.0) : 110.0 + 20.0 * float(tries)
				if (what == PL_SPACE)
				{
					new Float:a = float(nth) * 1.9 + float(tries) * 0.8
					p[0] = h[0] + floatcos(a) * far
					p[1] = h[1] + floatsin(a) * far
				}
				else
				{
					p[0] = o[0] - fwd[1] * side * far
					p[1] = o[1] + fwd[0] * side * far
				}
				p[2] = o[2] + 16.0
				new Float:at[3]
				if (walkable_near(p, o, at))
				{
					server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 %d bc", b, at[0], at[1], at[2], what == PL_SPACE ? 6 : 2)
					g_FtNudge[b] = now + 6.0
					break
				}
			}
		}
		case PL_HOLDFIRE:
		{
			g_PlCease[b] = now + (g_LineSecs > 0.0 ? floatmin(g_LineSecs, 60.0) : 12.0)
			server_cmd("ls_bot %d fire 0", b)
			server_cmd("ls_bot %d ignore all %.0f", b, g_PlCease[b] - now)
		}
		case PL_FREEFIRE: cease_end(b)
		// (the brain's: ls_bot nonades)
		case PL_KEEPNADES: server_cmd("ls_bot %d nonades %.0f", b, play_until(60.0) - now)
		case PL_SAVE:
		{
			req_set(b, id, I_PLAY, what, "", true, false, false, 1)
			server_cmd("ls_bot %d hide 120 2500", b)
		}
		case PL_KILL: server_cmd("ls_bot %d enemy %d 30", b, who)
		case PL_KNIFEHIM:
		{
			server_cmd("ls_bot %d enemy %d 25", b, who)
			server_cmd("ls_bot %d knifeonly 25", b)
		}
		case PL_LEAVEHIM:
		{
			// (nobody in particular: everyone, for a bit)
			if (who && who != id)
				server_cmd("ls_bot %d ignore %d 20", b, who)
			else
			{
				g_PlCease[b] = now + 10.0
				server_cmd("ls_bot %d ignore all 10", b)
			}
		}
		case PL_CLUTCH:
		{
			req_set(b, id, I_HOLD, 0, "", true, false, false, 1)
			req_attempt(b)
			g_PlCease[b] = now + 20.0
			server_cmd("ls_bot %d ignore all 20", b)
		}
		case PL_PROTECT, PL_VIP, PL_SURROUND:
		{
			req_set(b, id, I_PLAY, what, "", true, false, false, 1)
			g_PlVip[b] = who
			g_PlVipSlot[b] = nth
			g_PlVipUntil[b] = play_until(what == PL_SURROUND ? 20.0 : 90.0)
			vip_step(b)
		}
		case PL_BEHIND:
		{
			req_set(b, id, I_PLAY, what, "", true, false, false, 1)
			server_cmd("ls_bot %d shadow %d 300", b, id)
		}
		case PL_SIL_ON, PL_SIL_OFF:
		{
			static const CLS[][] = { "weapon_m4a1", "weapon_usp" }
			for (new k = 0; k < sizeof CLS; k++)
			{
				new e = -1
				while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", CLS[k])) > 0)
					if (pev(e, pev_owner) == b)
						cs_set_weapon_silen(e, what == PL_SIL_ON ? 1 : 0, 2)
			}
		}
		case PL_PISTOL, PL_RIFLE, PL_SNIPER, PL_SHOTGUN, PL_SMG, PL_PRIMARY:
		{
			new gun = what == PL_PISTOL ? pistol_csw(b) : primary_csw(b), name[24]
			get_weaponname(gun, name, charsmax(name))
			server_cmd("ls_bot %d knifeonly 0", b)
			if (what == PL_PRIMARY)
				server_cmd("ls_bot %d weaponlock off", b)
			else
				server_cmd("ls_bot %d weaponlock %s %.0f", b, name[7], play_until(45.0) - now)
			engclient_cmd(b, name)
		}
		case PL_ARMOR: play_wish(b, "vesthelm")
		case PL_KIT: if (get_user_team(b) == 2) play_wish(b, "defuser")
		case PL_NOAWP: play_wish(b, get_user_team(b) == 2 ? "m4a1" : "ak47")
		case PL_WAITFLASH, PL_WAITGO:
		{
			req_set(b, id, I_HOLD, 0, "", true, false, false, 1)
			req_attempt(b)
			g_PlFlash[b] = what == PL_WAITFLASH
			g_PlGo[b] = what == PL_WAITGO
		}
		// stands there, eyes on them, for what's next
		case PL_ATTEND:
		{
			casual_release(b)
			req_set(b, id, I_HOLD, 0, "", true, false, false, 1)
			g_ReqShort[b] = true
			req_attempt(b)
			g_PlAttend[b] = now + 14.0
			server_cmd("ls_bot %d freeze 14", b)
			server_cmd("ls_bot %d lookent %d 14", b, id)
		}
		case PL_TURN:
		{
			ahead(b, -300.0, 17.0, p)
			server_cmd("ls_bot %d look %.0f %.0f %.0f 1 2", b, p[0], p[1], p[2])
			server_cmd("ls_bot %d lookat %.0f %.0f %.0f 0.8", b, p[0], p[1], p[2])
		}
		case PL_HURT:
		{
			new v = g_LastHurt[id]
			if (v && is_user_alive(v) && get_user_team(v) != get_user_team(b) && now - g_LastHurtAt[id] < 15.0)
			{
				new Float:at[3]
				pev(v, pev_origin, at)
				server_cmd("ls_bot %d enemy %d 12", b, v)
				server_cmd("ls_bot %d callout %.0f %.0f %.0f", b, at[0], at[1], at[2])
			}
		}
		case PL_STOPDEF:
		{
			new Float:at[3]
			if (!bomb_spot(at))
			{
				if (!g_SiteCount || near_site(id) < 0)
					return
				at = g_Sites[near_site(id)]
			}
			server_cmd("ls_bot %d callout %.0f %.0f %.0f", b, at[0], at[1], at[2])
			server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 4 bc force", b, at[0], at[1], at[2])
		}
		case PL_LEAVEBOMB:
		{
			server_cmd("ls_bot %d nopickup 40", b)
			server_cmd("ls_bot %d release bc", b)
		}
		case PL_NOPLANT: g_PlNoPlant[b] = now + 40.0
		case PL_FAKEPLANT, PL_FAKEDEF:
		{
			if (play_unfit(b, id, what))
				return
			copy_hook()
			g_FakeUse[b] = what == PL_FAKEPLANT ? 1 : 2
			g_FakeFrom[b] = g_FakeOff[b] = 0.0
			g_PlNoPlant[b] = 0.0
			if (what == PL_FAKEPLANT)
				req_set(b, id, I_PLANT, 0, "", true, false, false, 1)
			else
				req_set(b, id, I_GOTO, SPOT_BOMB, "", true, false, false, 1)
			req_attempt(b)
		}
		case PL_POINT:
		{
			req_set(b, id, I_PLAY, what, "", true, false, false, 1)
			g_PlPointFor[b] = id
			g_PlPoint[b] = play_until(60.0)
			g_PlPointNext[b] = 0.0
		}
		case PL_WATCH:
		{
			new Float:at[3], Float:n[3]
			new side = word_in(g_HeardMsg, "left") ? 1 : word_in(g_HeardMsg, "right") ? -1 : 0
			if (side)
			{
				for (new k = 0; k < 2; k++)
					at[k] = h[k] + (k ? fwd[0] : -fwd[1]) * 600.0 * float(side)
				at[2] = h[2] + 17.0
			}
			else if (!aim_point(id, at, n))
				return
			req_set(b, id, I_HOLD, 0, "", true, false, false, 1)
			req_attempt(b)
			g_PlWatch[b] = at
			g_PlWatching[b] = true
		}
		case PL_PICKUP: server_cmd("ls_bot %d pickup 1000", b)
		case PL_GETBOMB, PL_GUARDBOMB:
		{
			if (!bomb_spot(p))
				return
			g_ReqTo[b] = p
			req_set(b, id, I_GOTO, SPOT_PLACE, "", true, false, false, 1)
			g_ReqShort[b] = what == PL_GETBOMB
			req_do(b, id, I_GOTO, SPOT_PLACE)
			g_FtAgain[b] = false
			watch_start(b)
		}
		case PL_COPY: copy_start(b, id)
		case PL_COPYBOT: copy_start(b, who)
		// side by side across where they're looking
		case PL_WALL:
		{
			new Float:at[3], Float:ahead_[3], Float:fr, tr = create_tr2()
			for (new s = 0; s < 3; s++)
				ahead_[s] = h[s] + fwd[s] * 260.0
			engfunc(EngFunc_TraceLine, h, ahead_, IGNORE_MONSTERS, id, tr)
			get_tr2(tr, TR_flFraction, fr)
			free_tr2(tr)
			for (new s = 0; s < 3; s++)
				ahead_[s] = h[s] + fwd[s] * floatmax(260.0 * fr - 40.0, 70.0)
			if (!walkable_near(ahead_, h, at))
				at = h
			new Float:k = float((nth / 2) * ((nth & 1) ? 1 : -1)) * 46.0
			p[0] = at[0] - fwd[1] * k
			p[1] = at[1] + fwd[0] * k
			p[2] = at[2] + 8.0
			if (!walkable_near(p, at, g_WallAt[b]))
				g_WallAt[b] = at
			req_set(b, id, I_PLAY, what, "", true, false, false, 1)
			g_PlVipUntil[b] = play_until(45.0)
			g_WallYaw[b] = ang[1]
			wall_step(b)
		}
		case PL_STATUE:
		{
			g_StatueUntil[b] = play_until(15.0)
			server_cmd("ls_bot %d freeze %.0f", b, g_StatueUntil[b] - now)
			pev(b, pev_v_angle, ang)
			ahead(b, 300.0, 17.0, p)
			server_cmd("ls_bot %d lookat %.0f %.0f %.0f %.0f", b, p[0], p[1], p[2], g_StatueUntil[b] - now)
		}
		case PL_CHASE, PL_RUNAWAY:
		{
			req_set(b, id, I_PLAY, what, "", true, false, false, 1)
			g_PlChase[b] = what == PL_CHASE ? id : -id
			g_PlChaseUntil[b] = play_until(30.0)
			server_cmd("ls_bot %d knifeonly 30", b)
		}
		case PL_MOONWALK:
		{
			server_cmd("ls_bot %d backward 10", b)
			ahead(b, -700.0, 16.0, p)
			new Float:at[3]
			if (walkable_near(p, o, at) || spot_off(b, 500.0, at))
				server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, at[0], at[1], at[2])
		}
		case PL_TOWER:
		{
			// the first crouches by them, the next gets on its head (two's as high as it goes); "on my
			// head": they crouch for it
			static under[33]
			new bool:mine = word_in(g_HeardMsg, "my head")
			if (mine)
			{
				if (nth == 1)
					server_cmd("ls_bot %d headstand %d 25", b, id)
			}
			else if (nth & 1)
			{
				copy_hook()
				under[id] = b
				g_DuckUntil[b] = now + 25.0
				req_set(b, id, I_PLAY, what, "", true, false, false, 1)
				server_cmd("ls_bot %d freeze 25", b)
			}
			else if (under[id])
				server_cmd("ls_bot %d headstand %d 24", b, under[id])
		}
		case PL_LIGHT_ON: set_pev(b, pev_effects, pev(b, pev_effects) | EF_DIMLIGHT)
		case PL_LIGHT_OFF: set_pev(b, pev_effects, pev(b, pev_effects) & ~EF_DIMLIGHT)
		case PL_DISCO:
		{
			g_DiscoUntil[b] = floatmin(play_until(12.0), now + 30.0)
			hops(b, 10)
			if (!task_exists(TASK_DISCO))
				set_task(0.2, "task_disco", TASK_DISCO, _, _, "b")
		}
		case PL_TBAG:
		{
			server_cmd("ls_bot %d crouch 5 0.3", b)
			copy_duck(b, 12)
		}
		case PL_NADEPARTY:
		{
			nade_want(b, 7)
			new kind = user_has_weapon(b, CSW_HEGRENADE) ? 3 : user_has_weapon(b, CSW_FLASHBANG) ? 1 : user_has_weapon(b, CSW_SMOKEGRENADE) ? 2 : 3
			g_NadeFor[b] = id
			g_NadeKind[b] = kind
			g_NadeHere[b] = true
		}
		default:
			if (what >= PL_BUYGUN)
			{
				static const ALIAS[][] = { "", "p228", "", "scout", "", "xm1014", "", "mac10", "aug", "", "elites", "fn57", "ump45", "sg550", "galil", "famas", "usp", "glock", "awp", "mp5", "m249", "m3", "m4a1",
					"tmp", "g3sg1", "", "deagle", "sg552", "ak47", "", "p90" }
				new gun = what - PL_BUYGUN
				if (gun > 0 && gun < sizeof ALIAS && ALIAS[gun][0])
				{
					// (the other side's rifle: its own)
					new t = get_user_team(b)
					play_wish(b, gun == CSW_AK47 && t == 2 ? "m4a1" : gun == CSW_M4A1 && t == 1 ? "ak47" : ALIAS[gun])
				}
			}
	}
}

// Bought now if it can be, else next round
play_wish(b, const alias[])
{
	copy(g_PlWish[b], charsmax(g_PlWish[]), alias)
	g_PlWishRound[b] = g_Round + 2
}

walk_end(b)
{
	if (g_PlWalk[b] <= 0.0)
		return
	g_PlWalk[b] = 0.0
	if (is_user_alive(b))
		ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, b)
}

cease_end(b)
{
	if (g_PlCease[b] <= 0.0)
		return
	g_PlCease[b] = 0.0
	if (is_user_connected(b))
		server_cmd("ls_bot %d ignore 0", b)
}

// The bomb on the floor, or planted
bool:bomb_spot(Float:out[3])
{
	new e = -1, model[40]
	while ((e = engfunc(EngFunc_FindEntityByString, e, "classname", g_BombPlanted ? "grenade" : "weaponbox")) > 0)
	{
		pev(e, pev_model, model, charsmax(model))
		if (contain(model, g_BombPlanted ? "c4" : "backpack") != -1)
		{
			pev(e, pev_origin, out)
			out[2] += 16.0
			return true
		}
	}
	return false
}

// Round whoever it's looking after: its place in the ring, looking out
vip_step(b)
{
	new who = g_PlVip[b]
	if (who < 1 || who > MaxClients || !is_user_alive(who))
		return
	new Float:c[3], Float:me[3], Float:p[3], Float:at[3], n
	for (new k = 1; k <= MaxClients; k++)
		if (is_user_alive(k) && g_PlVip[k] == who)
			n++
	pev(who, pev_origin, c)
	pev(b, pev_origin, me)
	new Float:a = 6.2832 * float(g_PlVipSlot[b]) / float(max(n, 1))
	p[0] = c[0] + floatcos(a) * 130.0
	p[1] = c[1] + floatsin(a) * 130.0
	p[2] = c[2] + 8.0
	if (!walkable_near(p, c, at))
		at = c
	if (get_distance_f(me, at) > 70.0)
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, at[0], at[1], at[2])
	else
	{
		new Float:out[3]
		for (new k = 0; k < 2; k++)
			out[k] = c[k] + (k ? floatsin(a) : floatcos(a)) * 900.0
		server_cmd("ls_bot %d hold 2 bc", b)
		// (in: at the one surrounded)
		if (get_user_team(who) != get_user_team(b) || g_ReqArg[b] == PL_SURROUND)
			server_cmd("ls_bot %d lookent %d 1.5", b, who)
		else
			server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1.5", b, out[0], out[1], me[2] + 17.0)
	}
}

// Its place in the wall: there, then still, looking the way the person was
wall_step(b)
{
	new Float:o[3]
	pev(b, pev_origin, o)
	o[2] = g_WallAt[b][2]
	// (the last steps are fw_copy_cmd's: going somewhere ends a few steps short of it)
	if (get_distance_f(o, g_WallAt[b]) < 200.0)
	{
		copy_hook()
		g_WallIn[b] = get_gametime() + 1.6
	}
	else
	{
		server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, g_WallAt[b][0], g_WallAt[b][1], g_WallAt[b][2])
		return
	}
	server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1.6", b, o[0] + floatcos(g_WallYaw[b], degrees) * 500.0, o[1] + floatsin(g_WallYaw[b], degrees) * 500.0, o[2] + 17.0)
}

// Once a second, every slot
casual_tick(b, Float:now)
{
	if (!is_user_connected(b) || !is_user_bot(b))
		return
	if (g_PlWish[b][0])
	{
		if (g_Round > g_PlWishRound[b])
			g_PlWish[b][0] = 0
		else if (nade_can_buy(b) && (!g_Freeze || now - g_LastRound > 0.8))
		{
			server_cmd("ls_bot %d buy %s", b, g_PlWish[b])
			g_PlWish[b][0] = 0
		}
	}
	if (g_PlCease[b] > 0.0 && now > g_PlCease[b])
		g_PlCease[b] = 0.0
	if (!is_user_alive(b) || g_RoundOver)
	{
		if (!is_user_alive(b))
			casual_release(b)
		return
	}
	new bool:fight = bot_target(b) != 0
	if (g_PlWalk[b] > 0.0)
	{
		if (now > g_PlWalk[b])
			walk_end(b)
		else if (fight)
			ExecuteHamB(Ham_CS_Player_ResetMaxSpeed, b)
		else
		{
			// (under the speed footsteps start at)
			engfunc(EngFunc_SetClientMaxspeed, b, 125.0)
			set_pev(b, pev_maxspeed, 125.0)
		}
	}
	if (g_PlNoPlant[b] > now && user_has_weapon(b, CSW_C4) && !fight)
	{
		new Float:o[3]
		pev(b, pev_origin, o)
		for (new k = 0; k < g_SiteCount; k++)
			if (get_distance_f(o, g_Sites[k]) < 450.0)
			{
				server_cmd("ls_bot %d freeze 1.4", b)
				break
			}
	}
	if (g_PlWatching[b])
	{
		if (g_ReqAct[b] != I_HOLD)
			g_PlWatching[b] = false
		else if (!fight)
			server_cmd("ls_bot %d lookat %.0f %.0f %.0f 1.6", b, g_PlWatch[b][0], g_PlWatch[b][1], g_PlWatch[b][2])
	}
	if (g_PlFlash[b] && g_ReqAct[b] != I_HOLD)
		g_PlFlash[b] = false
	if (fight || g_Freeze)
		return
	if (g_ReqAct[b] == I_PLAY)
	{
		new id = g_ReqFor[b]
		new bool:there = id >= 1 && id <= MaxClients && is_user_alive(id)
		switch (g_ReqArg[b])
		{
			case PL_WALL:
				if (now > g_PlVipUntil[b])
					casual_end(b)
				else
					wall_step(b)
			case PL_VIP, PL_PROTECT, PL_SURROUND:
				if (now > g_PlVipUntil[b] || g_PlVip[b] < 1 || !is_user_alive(g_PlVip[b]))
					casual_end(b)
				else
					vip_step(b)
			case PL_POINT:
				if (now > g_PlPoint[b] || !there)
					casual_end(b)
				else if (now >= g_PlPointNext[b])
				{
					g_PlPointNext[b] = now + 2.0
					// ahead of where they're heading, and not out of sight
					new Float:h[3], Float:o[3], Float:ang[3], Float:fwd[3], Float:p[3], Float:at[3]
					pev(id, pev_origin, h)
					pev(b, pev_origin, o)
					pev(id, pev_v_angle, ang)
					ang[0] = 0.0
					angle_vector(ang, ANGLEVECTOR_FORWARD, fwd)
					if (get_distance_f(h, o) > 900.0)
					{
						server_cmd("ls_bot %d freeze 1.5", b)
						return
					}
					new tr = create_tr2(), Float:f
					for (new k = 0; k < 3; k++)
						p[k] = h[k] + fwd[k] * 650.0
					engfunc(EngFunc_TraceLine, h, p, IGNORE_MONSTERS, id, tr)
					get_tr2(tr, TR_flFraction, f)
					free_tr2(tr)
					for (new k = 0; k < 3; k++)
						p[k] = h[k] + fwd[k] * floatmax(650.0 * f - 40.0, 60.0)
					if (walkable_near(p, h, at) && get_distance_f(o, at) > 90.0)
						server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 2 bc", b, at[0], at[1], at[2])
				}
			case PL_CHASE, PL_RUNAWAY:
				if (now > g_PlChaseUntil[b] || !there)
					casual_end(b)
				else
				{
					new Float:h[3], Float:o[3], Float:at[3]
					pev(id, pev_origin, h)
					pev(b, pev_origin, o)
					if (g_PlChase[b] > 0)
					{
						server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, h[0], h[1], h[2])
						if (get_distance_f(h, o) < 90.0)
						{
							answer_soon(b, "r_play_caught", id, true, 0.0)
							casual_end(b)
						}
					}
					else if (get_distance_f(h, o) < 900.0)
					{
						// (the spot of a few that's furthest from them)
						new Float:best[3], Float:bd
						for (new k = 0; k < 5; k++)
							if (spot_off(b, random_float(400.0, 800.0), at) && get_distance_f(at, h) > bd)
							{
								bd = get_distance_f(at, h)
								best = at
							}
						if (bd > get_distance_f(h, o))
							server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, best[0], best[1], best[2])
					}
				}
		}
	}
}

// What it was kept at is over
casual_end(b)
{
	if (is_user_alive(b) && g_Fork)
	{
		server_cmd("ls_bot %d release bc", b)
		if (g_PlChase[b])
			server_cmd("ls_bot %d knifeonly 0", b)
	}
	g_PlVip[b] = g_PlChase[b] = 0
	if (g_ReqAct[b] == I_PLAY)
		req_clear(b)
}

// "stop", "nvm", its death: everything off
bool:casual_release(b)
{
	new bool:any = g_PlWalk[b] > 0.0 || g_PlCease[b] > 0.0 || g_CopyOf[b] || g_PlVip[b] || g_PlChase[b] || g_DiscoUntil[b] > 0.0 || g_StatueUntil[b] > get_gametime() || g_RedIn[b] || g_PlNoPlant[b] > get_gametime() || g_PlAttend[b] > get_gametime() || g_DuckUntil[b] > get_gametime() || g_HopUntil[b] > get_gametime()
	walk_end(b)
	cease_end(b)
	copy_end(b)
	g_PlVip[b] = g_PlChase[b] = 0
	g_PlWatching[b] = g_PlFlash[b] = g_PlGo[b] = g_RedIn[b] = false
	if (g_PlAttend[b] > get_gametime() && is_user_alive(b))
	{
		server_cmd("ls_bot %d freeze 0", b)
		server_cmd("ls_bot %d lookat 0 0 0 0", b)
	}
	g_PlAttend[b] = 0.0
	g_PlNoPlant[b] = g_DiscoUntil[b] = g_DuckUntil[b] = g_HopUntil[b] = 0.0
	if (g_StatueUntil[b] > get_gametime() && is_user_alive(b))
	{
		server_cmd("ls_bot %d freeze 0", b)
		server_cmd("ls_bot %d lookat 0 0 0 0", b)
	}
	g_StatueUntil[b] = 0.0
	return any
}

// Their flash is out: the ones waiting for it go where they're looking once it's popped
casual_flash(owner)
{
	if (is_user_connected(owner) && !is_user_bot(owner))
		set_task(1.7, "task_flash_go", TASK_FLASHGO + owner)
}

public task_flash_go(tid)
{
	// (+ 100: told to go, rather than a flash)
	new id = tid > TASK_FLASHGO + 100 ? tid - TASK_FLASHGO - 100 : tid - TASK_FLASHGO
	if (!is_user_alive(id))
		return
	new Float:at[3], label[16]
	new bool:there = req_target(id, SPOT_THERE, "", at, label, charsmax(label)), Float:h[3]
	pev(id, pev_origin, h)
	// (a wall in front of them: the site, else in with them)
	if (!there || get_distance_f(at, h) < 450.0)
	{
		new k = near_site(id)
		there = k >= 0 && get_distance_f(g_Sites[k], h) > 450.0
		if (there)
			at = g_Sites[k]
	}
	for (new b = 1; b <= MaxClients; b++)
	{
		if ((!g_PlFlash[b] && !(g_PlGo[b] && tid > TASK_FLASHGO + 100)) || !is_user_alive(b) || g_ReqFor[b] != id)
			continue
		g_PlFlash[b] = g_PlGo[b] = false
		if (!there)
		{
			req_set(b, id, I_FOLLOW, 0, "", true, false, false, 1)
			req_attempt(b)
			continue
		}
		spread_spot(at, g_ReqTo[b])
		req_set(b, id, I_GOTO, SPOT_THERE, "", true, false, false, 1)
		g_ReqShort[b] = true
		req_attempt(b)
	}
}

// ---- strat roulette -------------------------------------------------------------------------
// "strat roulette", "give us a dumb strat": a silly plan for the round, said by one of them and really
// played. The line | what it has them do, a letter each:
//   k knives till the first kill   p pistols   d deagles   h shotguns   s scouts   m spray guns
//   c crouched   j hopping   w walking   q not a word   l flashlights   g every grenade
//   b rush the nearest site   v round whoever asked   o all in one spot   t statues to start with
//   n a conga line   x whoever's hit dances   u moonwalk out of spawn   y spread out
new const STRATS[][] =
{
	"knives out till someone dies|kb", "everyone crouch walks, no exceptions|c", "you can only move if ur hopping|j", "buddy system, follow the guy in front|n",
	"{asker} is the king, protect the king|v", "we all sit in one corner|o", "pistols only, like men|pb", "shotguns and a dream|hb", "smoke party then we go|gb",
	"flashlights on, ghost hunters|lw", "silent round. not a word|qw", "whoever gets hit has to dance|xb", "deagles only, its high noon|dy", "scouts and bhops|sj",
	"spray and pray, cheap guns|mb", "statues. first to move is a coward|t", "moonwalk out of spawn, fear us|u", "sneaky boys, crouch and whisper|cq", "the bunny army|jb",
	"bodyguard mode, pistols only, very presidential|vp", "conga straight to site|nl", "knife crouch. maximum shame|kc", "hide and wait, boring is good|oq", "everyone spread out and make friends|yl"
}

strat_text(out[], len)
{
	new bar = contain(STRATS[g_Strat], "|"), name[32]
	copy(out, min(bar, len), STRATS[g_Strat])
	if (is_user_connected(g_StratBy))
		short_name(g_StratBy, name, charsmax(name))
	replace_string(out, len, "{asker}", name[0] ? name : "u")
}

Float:strat_heard(id, Float:extra)
{
	static last = -1
	new pick
	for (new tries = 0; tries < 20; tries++)
	{
		pick = random(sizeof STRATS)
		new fx[8]
		copy(fx, charsmax(fx), STRATS[pick][contain(STRATS[pick], "|") + 1])
		// (guns to buy: only where they can be)
		if (pick == last || (!g_BuyMode && (contain(fx, "d") != -1 || contain(fx, "h") != -1 || contain(fx, "s") != -1 || contain(fx, "m") != -1 || contain(fx, "g") != -1)))
			continue
		if (contain(fx, "b") != -1 && !g_SiteCount)
			continue
		break
	}
	g_Strat = last = pick
	g_StratBy = id
	g_StratTeam = get_user_team(id)
	// (well into a round: the next one)
	new bool:next = !g_Freeze && get_gametime() - g_RoundLiveAt > 20.0
	g_StratRound = next ? g_Round + 1 : g_Round
	new b = talker_mate(id), text[96]
	if (b)
	{
		strat_text(text, charsmax(text))
		if (next)
			format(text, charsmax(text), "next round: %s", text)
		queue(b, id, text, 1, true, extra + typing_time(text, 0.6, 1.2), "r_play_strat", true, true)
		trace_add(g_TrReply, charsmax(g_TrReply), text)
	}
	if (!next)
		set_task(1.0, "task_strat")
	return 2.0
}

// (each round: the one picked for it, and last round's over)
strat_round()
{
	if (g_Strat < 0)
		return
	if (g_Round > g_StratRound)
	{
		strat_end()
		return
	}
	if (g_Round == g_StratRound)
		set_task(1.5, "task_strat")
}

strat_end()
{
	g_Strat = -1
	g_StratDance = g_StratKnife = false
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_connected(b) && is_user_bot(b))
		{
			g_DuckUntil[b] = g_HopUntil[b] = 0.0
			server_cmd("ls_bot %d weaponlock off", b)
		}
}

public task_strat()
{
	new id = g_StratBy
	if (g_Strat < 0 || g_Round != g_StratRound || !is_user_connected(id) || g_RoundOver)
		return
	new fx[8], Float:now = get_gametime(), Float:end = now + 100.0, n
	copy(fx, charsmax(fx), STRATS[g_Strat][contain(STRATS[g_Strat], "|") + 1])
	copy_hook()
	new Float:spot[3], bool:have
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!play_ok(b, id) || get_user_team(b) != g_StratTeam)
			continue
		g_PlFor[b] = id
		n++
		for (new i = 0; fx[i]; i++)
			switch (fx[i])
			{
				case 'k': { g_StratKnife = true; server_cmd("ls_bot %d knifeonly 60", b); }
				case 'p': play_do(b, id, PL_PISTOL, 0, n)
				case 'd': { play_wish(b, "deagle"); server_cmd("ls_bot %d weaponlock pistol 100", b); }
				case 'h': { play_wish(b, "m3"); server_cmd("ls_bot %d weaponlock shotgun 100", b); }
				case 's': { play_wish(b, "scout"); server_cmd("ls_bot %d weaponlock sniper 100", b); }
				case 'm': { play_wish(b, g_StratTeam == 1 ? "mac10" : "tmp"); server_cmd("ls_bot %d weaponlock smg 100", b); }
				case 'c': g_DuckUntil[b] = end
				case 'j': g_HopUntil[b] = end
				case 'w': g_PlWalk[b] = end
				case 'q': g_ShutUntil[b] = end
				case 'l': set_pev(b, pev_effects, pev(b, pev_effects) | EF_DIMLIGHT)
				case 'g': play_do(b, id, PL_NADEPARTY, 0, n)
				case 'v': play_do(b, id, PL_VIP, id, n)
				case 't': play_do(b, id, PL_STATUE, id, n)
				case 'u': play_do(b, id, PL_MOONWALK, id, n)
				case 'y': play_do(b, id, PL_SPACE, id, n)
				case 'x': g_StratDance = true
				case 'o':
				{
					if (!have)
						have = bool:spot_off(b, 500.0, spot)
					if (have)
					{
						spread_spot(spot, g_ReqTo[b])
						req_set(b, id, I_GOTO, SPOT_PLACE, "", true, false, false, 1)
						req_do(b, id, I_GOTO, SPOT_PLACE)
					}
				}
			}
	}
	if (contain(fx, "b") != -1)
		radio_order(id, "everyone rush the bomb site")
	if (contain(fx, "n") != -1)
		conga_heard(id, 0, true, 0.0)
	if (get_pcvar_num(g_pAskTest) >= 2)
		server_print("[bc] strat %d ^"%s^" %d bots", g_Strat, STRATS[g_Strat], n)
}

// (the strat: knives till the first kill)
casual_death()
{
	if (!g_StratKnife || g_Round != g_StratRound)
		return
	g_StratKnife = false
	for (new b = 1; b <= MaxClients; b++)
		if (is_user_connected(b) && is_user_bot(b) && get_user_team(b) == g_StratTeam)
			server_cmd("ls_bot %d knifeonly 0", b)
}

// Hit while holding fire: that's over; and who they last hit ("he's low")
casual_hurt(b)
{
	new a = b >= 1 && b <= MaxClients ? get_user_attacker(b) : 0
	if (a >= 1 && a <= MaxClients && a != b)
	{
		g_LastHurt[a] = b
		g_LastHurtAt[a] = get_gametime()
	}
	if (b >= 1 && b <= MaxClients && g_PlCease[b] > 0.0)
		cease_end(b)
	// (the strat: whoever's hit dances)
	if (g_StratDance && b >= 1 && b <= MaxClients && g_Round == g_StratRound && is_user_bot(b) && is_user_alive(b) && get_user_team(b) == g_StratTeam)
	{
		hops(b, 4)
		g_CrazyKind[b] = 31
		crazy_steps(b)
	}
}

// ---- copy me ----------------------------------------------------------------------------------
// What they do, a moment later and a little off, as people copying each other are: their turning,
// walking, jumping, crouching, firing and gun. Through the bot's own moves (CmdStart), so it's as they
// did it; a fight, a drop, or a teammate in the way of a shot comes first

#define COPY_N 64
new g_CopyBtn[33][COPY_N], Float:g_CopyFwd[33][COPY_N], Float:g_CopySide[33][COPY_N], Float:g_CopyAng[33][COPY_N][3], Float:g_CopyAt[33][COPY_N], g_CopyPos[33], Float:g_CopyDelay[33]
new g_CopySlot[33], Float:g_CopyOff[33][2], Float:g_CopyHop[33], Float:g_CopyCome[33], g_CopyHook, g_CopyGun[33], g_DuckLeft[33], Float:g_DuckNext[33]

copy_hook()
{
	if (!g_CopyHook)
		g_CopyHook = register_forward(FM_CmdStart, "fw_copy_cmd")
}

copy_start(b, id)
{
	copy_hook()
	g_CopyOf[b] = id
	g_CopyUntil[b] = play_until(40.0)
	g_CopyDelay[b] = trait(b, "skill", "pro") ? random_float(0.12, 0.2) : trait(b, "skill", "newbie") ? random_float(0.4, 0.6) : random_float(0.18, 0.4)
	g_CopyGun[b] = 0
	new n
	for (new k = 1; k <= MaxClients; k++)
		if (k != b && g_CopyOf[k] == id)
			n++
	g_CopySlot[b] = n
	g_CopyCome[b] = get_gametime() + 6.0
	copy_gather(b)
}

// Near enough to be copying them: in sight, or right by them
bool:copy_near(id, of, Float:far)
{
	new Float:d = entity_dist(id, of)
	return d < 160.0 || (d < far && ExecuteHam(Ham_FVisible, id, of))
}

// Where it stands beside them, from here on
copy_place(id, of)
{
	new Float:me[3], Float:h[3]
	pev(id, pev_origin, me)
	pev(of, pev_origin, h)
	for (new k = 0; k < 2; k++)
		g_CopyOff[id][k] = floatclamp(me[k] - h[k], -170.0, 170.0)
}

// Over to its place: rows of three behind whoever it copies, so there's room to do as they do
copy_gather(b)
{
	new of = g_CopyOf[b], Float:h[3], Float:ang[3], Float:f[3], Float:p[3], Float:at[3]
	if (!of || !is_user_alive(of))
		return
	pev(of, pev_origin, h)
	pev(of, pev_v_angle, ang)
	ang[0] = 0.0
	angle_vector(ang, ANGLEVECTOR_FORWARD, f)
	new Float:back = 110.0 + float(g_CopySlot[b] / 3) * 80.0, Float:side = float(g_CopySlot[b] % 3 - 1) * 90.0
	p[0] = h[0] - f[0] * back - f[1] * side
	p[1] = h[1] - f[1] * back + f[0] * side
	p[2] = h[2] + 8.0
	if (!walkable_near(p, h, at))
		at = h
	server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, at[0], at[1], at[2])
}

copy_end(b)
{
	if (!g_CopyOf[b])
		return
	g_CopyOf[b] = 0
}

// Up and down `n` times, whatever else it's at
copy_duck(b, n)
{
	copy_hook()
	g_DuckLeft[b] = n
	g_DuckNext[b] = get_gametime() + 0.25
}

// A fake plant or defuse: begun (the beeps give it away), let go of for a moment to catch whoever
// comes, then for real
fake_use(id, uc, Float:now)
{
	new key = g_FakeUse[id] == 1 ? IN_ATTACK : IN_USE, btn = get_uc(uc, UC_Buttons)
	if (g_FakeOff[id] > 0.0)
	{
		if (now > g_FakeOff[id])
		{
			g_FakeUse[id] = 0
			return FMRES_IGNORED
		}
		// (a fight in the meantime: its gun's its own)
		if (bot_target(id) && get_user_weapon(id) != CSW_C4)
			return FMRES_IGNORED
		set_uc(uc, UC_Buttons, btn & ~key)
		return FMRES_HANDLED
	}
	new bool:at = (btn & key) && (g_FakeUse[id] == 1 ? get_user_weapon(id) == CSW_C4 : g_BombPlanted)
	if (at && g_FakeUse[id] == 2)
	{
		new Float:b[3], Float:me[3]
		pev(id, pev_origin, me)
		at = bomb_spot(b) && get_distance_f(b, me) < 120.0
	}
	if (!at)
		g_FakeFrom[id] = 0.0
	else if (g_FakeFrom[id] <= 0.0)
		g_FakeFrom[id] = now
	else if (now - g_FakeFrom[id] > 1.0)
	{
		g_FakeOff[id] = now + 2.5
		set_uc(uc, UC_Buttons, btn & ~key)
		if (get_pcvar_num(g_pAskTest) >= 2)
			server_print("[bc] fake %d bot=%d let go", g_FakeUse[id], id)
		return FMRES_HANDLED
	}
	return FMRES_IGNORED
}

public fw_copy_cmd(id, uc, seed)
{
	if (id < 1 || id > MaxClients)
		return FMRES_IGNORED
	new Float:now = get_gametime()
	new bool:copied = !is_user_bot(id) || test_copied(id)
	if (copied)
	{
		// what they do, remembered
		if (!is_user_alive(id))
			return FMRES_IGNORED
		new k = g_CopyPos[id] = (g_CopyPos[id] + 1) % COPY_N
		g_CopyBtn[id][k] = get_uc(uc, UC_Buttons)
		get_uc(uc, UC_ForwardMove, g_CopyFwd[id][k])
		get_uc(uc, UC_SideMove, g_CopySide[id][k])
		get_uc(uc, UC_ViewAngles, g_CopyAng[id][k])
		g_CopyAt[id][k] = now
		return FMRES_IGNORED
	}
	// a silly strat: crouched, or hopping along (not in a fight)
	if ((g_DuckUntil[id] > now || g_HopUntil[id] > now) && is_user_alive(id) && !bot_target(id))
	{
		new btn = get_uc(uc, UC_Buttons), Float:v[3]
		pev(id, pev_velocity, v)
		if (g_DuckUntil[id] > now)
			btn |= IN_DUCK
		else if (v[0] * v[0] + v[1] * v[1] > 8000.0 && !(pev(id, pev_oldbuttons) & IN_JUMP) && (pev(id, pev_flags) & FL_ONGROUND))
			btn |= IN_JUMP
		set_uc(uc, UC_Buttons, btn)
		return FMRES_HANDLED
	}
	if (g_DuckLeft[id] > 0 && is_user_alive(id))
	{
		if (now >= g_DuckNext[id])
		{
			g_DuckNext[id] = now + 0.25
			g_DuckLeft[id]--
		}
		new btn = get_uc(uc, UC_Buttons)
		set_uc(uc, UC_Buttons, (g_DuckLeft[id] & 1) ? btn | IN_DUCK : btn & ~IN_DUCK)
		return FMRES_HANDLED
	}
	if (g_FakeUse[id] && is_user_alive(id))
		return fake_use(id, uc, now)
	if (g_WallIn[id] > now && is_user_alive(id) && !bot_target(id))
	{
		new Float:me[3], Float:y = g_WallYaw[id], Float:cy = floatcos(y, degrees), Float:sy = floatsin(y, degrees), Float:ang[3]
		pev(id, pev_origin, me)
		new Float:dx = g_WallAt[id][0] - me[0], Float:dy = g_WallAt[id][1] - me[1], Float:out = floatsqroot(dx * dx + dy * dy)
		new Float:sp = out < 8.0 ? 0.0 : floatmin(250.0, 40.0 + out * 4.0)
		if (out > 0.0)
		{
			dx = dx / out * sp
			dy = dy / out * sp
		}
		ang[1] = y
		new Float:f = dx * cy + dy * sy, Float:sd = dx * sy - dy * cy
		if (sp > 0.0 && copy_drop(id, y, f, sd))
			f = sd = 0.0
		set_uc(uc, UC_Buttons, get_uc(uc, UC_Buttons) & ~(IN_JUMP | IN_DUCK))
		set_uc(uc, UC_ForwardMove, f)
		set_uc(uc, UC_SideMove, sd)
		set_uc(uc, UC_ViewAngles, ang)
		set_pev(id, pev_v_angle, ang)
		set_pev(id, pev_angles, ang)
		return FMRES_HANDLED
	}
	new of = g_CopyOf[id]
	if (!of)
		return FMRES_IGNORED
	if (!is_user_alive(id) || now > g_CopyUntil[id] || !is_user_alive(of) || g_RoundOver)
	{
		copy_end(id)
		return FMRES_IGNORED
	}
	if (bot_target(id) || now - g_FightAt[id] < 1.5 || g_Freeze || g_BombPlanted)
		return FMRES_IGNORED
	// (still getting to its place)
	if (g_CopyCome[id] > 0.0)
	{
		if (!copy_near(id, of, 420.0))
		{
			if (now > g_CopyCome[id])
			{
				g_CopyCome[id] = now + 2.0
				copy_gather(id)
			}
			return FMRES_IGNORED
		}
		g_CopyCome[id] = 0.0
		copy_place(id, of)
		server_cmd("ls_bot %d release bc", id)
	}
	else if (!copy_near(id, of, 800.0))
	{
		g_CopyCome[id] = now + 5.0
		copy_gather(id)
		return FMRES_IGNORED
	}
	// the newest of theirs that's old enough
	new k = g_CopyPos[of], Float:when = now - g_CopyDelay[id]
	for (new s = 0; s < COPY_N - 1 && g_CopyAt[of][k] > when; s++)
		k = (k + COPY_N - 1) % COPY_N
	if (g_CopyAt[of][k] <= 0.0 || now - g_CopyAt[of][k] > 2.0)
		return FMRES_IGNORED
	new btn = g_CopyBtn[of][k] & (IN_JUMP | IN_DUCK | IN_ATTACK | IN_ATTACK2 | IN_RUN)
	new Float:ang[3]
	for (new s = 0; s < 3; s++)
		ang[s] = g_CopyAng[of][k][s]
	new Float:f = g_CopyFwd[of][k], Float:sd = g_CopySide[of][k]
	// (a grenade or the bomb in hand, a teammate ahead: no shooting)
	if (btn & (IN_ATTACK | IN_ATTACK2))
	{
		new t, body, w = get_user_weapon(id)
		get_user_aiming(id, t, body)
		if (w == CSW_C4 || w == CSW_HEGRENADE || w == CSW_FLASHBANG || w == CSW_SMOKEGRENADE
			|| (t >= 1 && t <= MaxClients && get_user_team(t) == get_user_team(id) && get_cvar_num("mp_friendlyfire")))
			btn &= ~(IN_ATTACK | IN_ATTACK2)
	}
	// its place (where it stood beside them when it started) kept as they go: the same way they look,
	// walking over to it when a wall or a late start has put it out
	new Float:me[3], Float:h[3], Float:dx, Float:dy
	pev(id, pev_origin, me)
	pev(of, pev_origin, h)
	dx = h[0] + g_CopyOff[id][0] - me[0]
	dy = h[1] + g_CopyOff[id][1] - me[1]
	new Float:out = floatsqroot(dx * dx + dy * dy)
	if (out > 40.0)
	{
		new Float:sp = floatmin(250.0, 60.0 + out * 4.0), Float:cy = floatcos(ang[1], degrees), Float:sy = floatsin(ang[1], degrees)
		dx = dx / out * sp
		dy = dy / out * sp
		f = dx * cy + dy * sy
		sd = dx * sy - dy * cy
	}
	// (off a ledge only after them)
	if ((f != 0.0 || sd != 0.0) && me[2] - h[2] < 50.0 && copy_drop(id, ang[1], f, sd))
		f = sd = 0.0
	// (up a ledge on the way: the hop they did there, or its own)
	else if (out > 60.0 && (pev(id, pev_flags) & FL_ONGROUND) && now - g_CopyHop[id] > 0.7)
	{
		new Float:v[3]
		pev(id, pev_velocity, v)
		if (v[0] * v[0] + v[1] * v[1] < 400.0)
		{
			g_CopyHop[id] = now
			btn |= IN_JUMP
		}
	}
	set_uc(uc, UC_Buttons, btn)
	set_uc(uc, UC_ForwardMove, f)
	set_uc(uc, UC_SideMove, sd)
	set_uc(uc, UC_ViewAngles, ang)
	set_pev(id, pev_v_angle, ang)
	ang[0] = 0.0
	set_pev(id, pev_angles, ang)
	// their gun: the knife out when theirs is, a pistol, the rest its own
	new gun = get_user_weapon(of)
	if (gun != g_CopyGun[id])
	{
		g_CopyGun[id] = gun
		new name[24], mine = gun == CSW_KNIFE ? CSW_KNIFE : ((1 << gun) & PRIMARY_BITS) ? primary_csw(id) : pistol_csw(id)
		if (mine)
		{
			get_weaponname(mine, name, charsmax(name))
			engclient_cmd(id, name)
		}
	}
	return FMRES_HANDLED
}

// A bot someone's copying ("everyone copy leek")
bool:test_copied(id)
{
	for (new b = 1; b <= MaxClients; b++)
		if (g_CopyOf[b] == id && b != id)
			return true
	return false
}

// A step that way is off a ledge
bool:copy_drop(id, Float:yaw, Float:f, Float:s)
{
	if (!(pev(id, pev_flags) & FL_ONGROUND))
		return false
	new Float:o[3], Float:p[3], Float:d[3], Float:l = floatsqroot(f * f + s * s)
	pev(id, pev_origin, o)
	d[0] = (floatcos(yaw, degrees) * f + floatsin(yaw, degrees) * s) / l
	d[1] = (floatsin(yaw, degrees) * f - floatcos(yaw, degrees) * s) / l
	for (new i = 0; i < 2; i++)
		o[i] += d[i] * 48.0
	p = o
	p[2] -= 200.0
	new tr = create_tr2(), Float:fr
	engfunc(EngFunc_TraceLine, o, p, IGNORE_MONSTERS, id, tr)
	get_tr2(tr, TR_flFraction, fr)
	free_tr2(tr)
	return fr >= 1.0
}

public task_disco()
{
	new Float:now = get_gametime(), any
	for (new b = 1; b <= MaxClients; b++)
	{
		if (g_DiscoUntil[b] <= 0.0)
			continue
		if (!is_user_alive(b) || now > g_DiscoUntil[b] || bot_target(b))
		{
			g_DiscoUntil[b] = 0.0
			if (is_user_connected(b))
				set_pev(b, pev_effects, pev(b, pev_effects) & ~EF_DIMLIGHT)
			continue
		}
		any++
		new e = pev(b, pev_effects)
		set_pev(b, pev_effects, random_num(0, 1) ? e | EF_DIMLIGHT : e & ~EF_DIMLIGHT)
		new Float:o[3], Float:a = now * 4.0 + float(b)
		pev(b, pev_origin, o)
		server_cmd("ls_bot %d lookat %.0f %.0f %.0f 0.4", b, o[0] + floatcos(a) * 200.0, o[1] + floatsin(a) * 200.0, o[2] + 17.0)
		if (random_num(0, 9) == 0)
			hops(b, 1)
	}
	if (!any)
		remove_task(TASK_DISCO)
}

// ---- red light, green light -------------------------------------------------------------------
// "lets play red light green light": on "green light" they run at whoever runs it, on "red light" they
// stop - the slow ones get caught and are out; the first to reach them wins

Float:red_heard(id, what, Float:extra)
{
	new Float:now = get_gametime()
	if (what == PL_REDGAME || what == PL_STATUES)
	{
		g_RedLook = what == PL_STATUES
		g_RedAt = g_RedLook ? now : 0.0
		g_RedBy = id
		g_RedOn = false
		g_RedUntil = now + 180.0
		new n
		for (new b = 1; b <= MaxClients; b++)
		{
			g_RedIn[b] = play_ok(b, id)
			if (!g_RedIn[b])
				continue
			n++
			req_set(b, id, I_PLAY, PL_REDGAME, "", true, false, false, 1)
			g_RedLate[b] = now
			server_cmd("ls_bot %d freeze %d", b, g_RedLook ? 1 : 8)
			if (n == 1)
				answer_soon(b, "r_play_fun", id, true, extra)
		}
		if (n && !task_exists(TASK_RED))
			set_task(0.2, "task_red", TASK_RED, _, _, "b")
		return n ? 1.5 : -1.0
	}
	g_RedOn = what == PL_GREEN
	g_RedAt = now
	for (new b = 1; b <= MaxClients; b++)
		if (g_RedIn[b] && is_user_alive(b))
		{
			pev(b, pev_origin, g_RedFrom[b])
			// how long it takes to hear it
			g_RedLate[b] = now + (trait(b, "skill", "pro") ? random_float(0.1, 0.3) : random_num(1, 100) <= 12 ? random_float(0.9, 1.4) : random_float(0.2, 0.6))
		}
	return 0.5
}

public task_red()
{
	new id = g_RedBy, Float:now = get_gametime(), n, win
	if (id && is_user_alive(id) && now < g_RedUntil && !g_RoundOver && !g_BombPlanted)
		for (new b = 1; b <= MaxClients; b++)
		{
			if (!g_RedIn[b])
				continue
			if (!is_user_alive(b) || g_ReqAct[b] != I_PLAY || g_ReqArg[b] != PL_REDGAME)
			{
				g_RedIn[b] = false
				continue
			}
			n++
			if (bot_target(b))
				continue
			new Float:h[3], Float:o[3]
			pev(id, pev_origin, h)
			pev(b, pev_origin, o)
			if (get_distance_f(h, o) < 110.0 && g_RedAt > 0.0)
			{
				win = b
				break
			}
			if (now < g_RedLate[b])
				continue
			new bool:green = g_RedLook ? !(facing(id, b) && can_see(id, b)) : g_RedOn
			if (green)
			{
				server_cmd("ls_bot %d freeze 0", b)
				if (floatround(now * 5.0) % 8 == 0 || now - g_RedLate[b] < 0.25)
					server_cmd("ls_bot %d goto %.0f %.0f %.0f 0 0 bc", b, h[0], h[1], h[2])
			}
			else
			{
				// still moving well after "red": caught
				if (!g_RedLook && g_RedAt > 0.0 && g_RedLate[b] - g_RedAt > 0.8)
				{
					g_RedIn[b] = false
					answer_soon(b, "r_play_out", id, true, 0.0)
					server_cmd("ls_bot %d freeze 20", b)
					continue
				}
				server_cmd("ls_bot %d freeze 2", b)
			}
		}
	if (n && !win)
		return
	remove_task(TASK_RED)
	if (win)
		answer_soon(win, "r_play_won", id, true, 0.0)
	for (new b = 1; b <= MaxClients; b++)
	{
		g_RedIn[b] = false
		if (is_user_connected(b) && g_ReqAct[b] == I_PLAY && g_ReqArg[b] == PL_REDGAME)
		{
			if (is_user_alive(b))
			{
				server_cmd("ls_bot %d freeze 0", b)
				server_cmd("ls_bot %d release bc", b)
			}
			req_clear(b)
		}
	}
	g_RedBy = 0
	g_RedAt = 0.0
	g_RedLook = false
}

// ---- "say hello in all chat" --------------------------------------------------------------------

Float:say_heard(id, to, Float:extra)
{
	new b = to && can_answer(to, id) ? to : talker_mate(id)
	if (!b)
		return 0.0
	trace_bot(b)
	new text[128], low[160]
	// as they said it: after "say", up to "in all chat", "to them"
	copy(text, charsmax(text), g_HumanMsg)
	copy(low, charsmax(low), text)
	strtolower(low)
	new at = word_at(low, "say")
	if (at < 0)
		return 0.0
	copy(text, charsmax(text), text[at + 4])
	copy(low, charsmax(low), low[at + 4])
	new bool:all = word_in(low, "all chat") || word_in(low, "to them") || word_in(low, "to everyone") || word_in(low, "to the other team") || word_in(low, "in chat")
	static const END[][] = { "in all chat", "in team chat", "in the all chat", "in chat", "to them", "to everyone", "to the other team", "on all chat" }
	new cut = strlen(text)
	for (new i = 0; i < sizeof END; i++)
	{
		new k = word_at(low, END[i])
		if (k >= 0 && k < cut)
			cut = k
	}
	text[cut] = 0
	replace_string(text, charsmax(text), "^"", "")
	trim(text)
	clean_ai(text)
	new l = strlen(text)
	while (l > 0 && (text[l - 1] == ',' || text[l - 1] == ' ' || text[l - 1] == '.'))
		text[--l] = 0
	new cat[12]
	if (!text[0])
		return 0.0
	// (the words bots never say; with rude bots off, insults too)
	if (banned(text, cat, charsmax(cat), false) || cf_said(b, text, CF_SLUR | CF_SELFHARM | CF_SEEK) || (!rude_on() && insults_said(b, text)))
	{
		answer_soon(b, "r_play_nosay", id, true, extra)
		return 1.5
	}
	queue(b, id, text, 1, !all, extra + typing_time(text, 0.6, 1.2), "say_ask", true, true)
	return 1.5
}

// ---- talking about orders -----------------------------------------------------------------------
// Corrections ("no, the other one", "i meant b", "not you, ethan"), "who's following me", "what are you
// doing", "say that again", "shut up" / "you can talk". True: taken

// A bot asked back: the line it's about, kept for the answer
ask_wait(id, kind)
{
	g_AskWait[id] = kind
	g_AskWaitAt[id] = get_gametime()
	copy(g_AskLine[id], charsmax(g_AskLine[]), g_ParseMsg)
}

// The answer to that ("b", "the a site", "napoleon"): the order with it in
bool:asked_back(id, const msg[], bool:team)
{
	new kind = g_AskWait[id]
	if (!kind)
		return false
	g_AskWait[id] = ASK_NONE
	if (get_gametime() - g_AskWaitAt[id] > 10.0 || count_words(msg) > 4)
		return false
	new plain[64], probe[96], text[128], spot, place[32]
	order_plain(msg, plain, charsmax(plain))
	// (a new order of its own isn't the answer)
	if (kind == ASK_WHERE)
	{
		formatex(probe, charsmax(probe), "go %s", plain)
		if (lead_word(plain, "go") || !goto_target(probe, spot, place, charsmax(place)))
			return false
		copy(text, charsmax(text), g_AskLine[id])
		replace_word(text, charsmax(text), "there", "")
		new l = strlen(text)
		while (l > 0 && !isalnum(text[l - 1]))
			text[--l] = 0
		format(text, charsmax(text), "%s %s", text, plain)
		return order_again(id, text, team)
	}
	copy(g_ParseMsg, charsmax(g_ParseMsg), msg)
	if (!casual_foe(id))
		return false
	formatex(text, charsmax(text), "%s %s", g_AskLine[id], plain)
	return order_again(id, text, team)
}

bool:casual_synonym(const c[], const plain[], out[], len)
{
	if (casual_not(c) || count_words(c) > 8)
		return false
	casual_load()
	new from, row = casual_find(c, plain, g_SynText, g_SynRow, from)
	if (row >= 0)
	{
		copy(out, len, SYNONYM[row][contain(SYNONYM[row], ">") + 1])
		return true
	}
	return false
}

// ---- the game's own radio, from a person ---------------------------------------------------
// "Cover me", "Hold this position", "Go go go" from the radio menu are the same orders as said

new Float:g_RadioAt[33], g_RadioText[40]

public msg_radio(msgid, dest, who)
{
	if (get_msg_args() < 5 || get_msg_arg_int(1) != 5)
		return PLUGIN_CONTINUE
	new arg[32]
	get_msg_arg_string(2, arg, charsmax(arg))
	new id = str_to_num(arg), Float:now = get_gametime()
	// (sent to each teammate: once)
	if (id < 1 || id > MaxClients || !is_user_connected(id) || is_user_bot(id) || now - g_RadioAt[id] < 0.5)
		return PLUGIN_CONTINUE
	get_msg_arg_string(get_msg_args(), arg, charsmax(arg))
	static const RADIO[][] = { "#Cover_me", "#You_take_the_point", "#Hold_this_position", "#Regroup_team", "#Follow_me", "#Taking_fire", "#Go_go_go", "#Team_fall_back",
		"#Stick_together_team", "#Get_in_position_and_wait", "#Storm_the_front", "#Report_in_team", "#Need_backup", "#Negative" }
	static const SAID[][] = { "cover me", "take point", "everyone hold here", "everyone come here", "follow me", "need backup", "go go go", "everyone fall back",
		"everyone follow me", "everyone wait for my go", "everyone rush the bomb site", "report in", "need backup", "nvm" }
	for (new i = 0; i < sizeof RADIO; i++)
		if (equal(arg, RADIO[i]))
		{
			g_RadioAt[id] = now
			new data[2]
			data[0] = id
			data[1] = i
			// (out of the message first)
			set_task(0.1, "task_radio", 0, data, 2)
			copy(g_RadioText, charsmax(g_RadioText), SAID[i])
			break
		}
	return PLUGIN_CONTINUE
}
public task_radio(const data[])
{
	new id = data[0]
	if (!is_user_connected(id) || !is_user_alive(id) || !get_pcvar_num(g_pHumans) || !get_pcvar_num(g_pLevel))
		return
	radio_order(id, g_RadioText)
}

radio_order(id, const text[])
{
	if (equal(text, "go go go"))
	{
		go_said(id)
		return
	}
	if (equal(text, "report in"))
	{
		new said
		for (new b = 1; b <= MaxClients && said < 3; b++)
			if (is_user_alive(b) && is_user_bot(b) && get_user_team(b) == get_user_team(id) && answer_soon(b, "r_play_report", id, true, 0.3 + float(said) * 1.2))
				said++
		return
	}
	copy(g_HeardMsg, charsmax(g_HeardMsg), text)
	copy(g_HumanMsg, charsmax(g_HumanMsg), text)
	g_LineTeam = true
	g_LineTyped = false
	heard_intents(id, text, 0, true, false)
}

// "go": the ones waiting for it (true: some were)
bool:go_said(id)
{
	new n
	for (new b = 1; b <= MaxClients; b++)
		if (g_PlGo[b] && is_user_alive(b) && g_ReqFor[b] == id)
			n++
	if (n)
		task_flash_go(TASK_FLASHGO + 100 + id)
	return n > 0
}

bool:talk_orders(id, const msg[], to, bool:team)
{
	new plain[96], l
	copy(plain, charsmax(plain), msg)
	l = strlen(plain)
	while (l > 0 && !isalnum(plain[l - 1]))
		plain[--l] = 0
	new w = count_words(plain), Float:now = get_gametime()
	if (w > 8)
		return false
	static const GO[] = "=go,=go go,=go go go,=now,=go now,=ok go,=lets go,=move in,=push,=go in"
	if (casual_in(plain, GO) && go_said(id))
		return true
	new bool:last = g_LastOrder[id][0] && now - g_LastOrderAt[id] < 20.0
	if (last)
	{
		// the same again, somewhere else
		static const OTHER[] = "other one,other site,other way,other side,wrong site,wrong way"
		static const MEANT[] = "i meant,i mean,i said,no go,not that"
		new swap[128], bool:a = site_named(g_LastOrder[id], "a"), bool:b = !a && site_named(g_LastOrder[id], "b")
		copy(swap, charsmax(swap), g_LastOrder[id])
		new want = 0
		if (casual_in(plain, OTHER))
			want = a ? 'b' : b ? 'a' : 0
		else if (casual_in(plain, MEANT) || lead_word(plain, "no"))
			want = site_named(plain, "b") ? 'b' : site_named(plain, "a") ? 'a' : 0
		if (want && (a || b) && (want == 'a') != a)
		{
			if (a)
				site_swap(swap, 'a', 'b')
			else
				site_swap(swap, 'b', 'a')
			return order_again(id, swap, team)
		}
		// "not you, ethan": whoever took it lets go, and it's ethan's
		if (word_in(plain, "not you") || word_in(plain, "i meant") || word_in(plain, "i mean") || word_in(plain, "not him"))
		{
			new names[4], nn = named_bots(plain, names, 4, id)
			// (who it's for is the last one said)
			new who = nn ? casual_named_last(plain, id) : 0
			for (new k = 1; k <= MaxClients; k++)
				if (k != who && is_user_connected(k) && is_user_bot(k) && g_ReqFor[k] == id && now - g_ReqSetAt[k] < 20.0)
				{
					if (is_user_alive(k))
						server_cmd("ls_bot %d release bc", k)
					casual_release(k)
					req_clear(k)
				}
			if (who)
			{
				new body[128], text[128], parts[4][24]
				strip_names(id, g_LastOrder[id], body, charsmax(body))
				new n = name_parts(who, parts, 4)
				formatex(text, charsmax(text), "%s, %s", n ? parts[0] : "", body)
				return order_again(id, text, team)
			}
			return true
		}
	}
	// "yes" to "ff is on, you sure?"
	if (g_FFAskAt[id] > 0.0 && now - g_FFAskAt[id] < 20.0 && last)
	{
		static const YES[] = "=yes,=yeah,=yep,=sure,=im sure,=yes im sure,=do it"
		static const NO[] = "=no,=nah,=nope,=never mind"
		if (casual_in(plain, YES))
			return order_again(id, g_LastOrder[id], team)
		if (casual_in(plain, NO))
		{
			g_FFAskAt[id] = 0.0
			return true
		}
	}
	static const STRATQ[] = "whats the strat,what is the strat,whats the plan again,what was the strat,strat again"
	if (g_Strat >= 0 && casual_in(plain, STRATQ))
	{
		new b = talker_mate(id), text[96]
		strat_text(text, charsmax(text))
		if (b)
			queue(b, id, text, 1, true, random_float(0.8, 1.6), "r_play_strat", true, true)
		return true
	}
	if (g_Strat >= 0 && g_StratBy == id && (word_in(plain, "stop the strat") || word_in(plain, "no more strat") || word_in(plain, "forget the strat")))
	{
		strat_end()
		for (new b = 1; b <= MaxClients; b++)
			if (is_user_connected(b) && is_user_bot(b))
				casual_release(b)
		return true
	}
	static const WHOF[] = "whos following me,who is following me,whos with me,who is with me,anyone following me,is anyone following me"
	if (casual_in(plain, WHOF))
	{
		new said
		for (new b = 1; b <= MaxClients && said < 3; b++)
			if (is_user_alive(b) && is_user_bot(b) && g_ReqFor[b] == id && (g_ReqAct[b] == I_FOLLOW || g_ReqAct[b] == I_PAIR || g_ReqAct[b] == I_TRADE || g_ReqAct[b] == I_CONGA || (g_ReqAct[b] == I_PLAY && g_PlVip[b] == id))
				&& answer_soon(b, "r_fol_me", id, true, float(said) * 1.1))
				said++
		if (!said)
		{
			new b = talker_mate(id)
			if (b)
				answer_soon(b, "r_fol_none", id, true, 0.0)
		}
		return true
	}
	static const DOING[] = "=what are you doing,=what you doing,=whatcha doing,=wyd,=what are you up to,=what are you doing man"
	new body[96]
	strip_names(id, plain, body, charsmax(body))
	if (casual_in(body, DOING))
	{
		new b = to ? to : you_bot(id, plain, team)
		// (only a bot on an order of someone's: else it's just talk)
		if (!b || !is_user_alive(b) || !g_ReqAct[b] || get_user_team(b) != get_user_team(id))
			return false
		new who = g_ReqFor[b], sec[24]
		static const IT[] = { I_FOLLOW, I_HOLD, I_GOTO, I_COME, I_CONGA }
		static const SEC[][] = { "r_doing_follow", "r_doing_hold", "r_doing_goto", "r_doing_come", "r_doing_conga" }
		for (new i = 0; i < sizeof IT; i++)
			if (g_ReqAct[b] == IT[i])
				copy(sec, charsmax(sec), SEC[i])
		if (!sec[0] || who != id)
			return false
		copy(g_CtxSite, charsmax(g_CtxSite), g_ReqSite[b])
		if (equal(sec, "r_doing_goto") && !g_CtxSite[0])
			copy(sec, charsmax(sec), "r_doing_come")
		answer_soon(b, sec, id, true, 0.0)
		g_CtxSite[0] = 0
		return true
	}
	static const AGAIN[] = "=say that again,=say again,=what did you say,=come again,=repeat that,=say it again,=what was that,=huh what"
	if (casual_in(body, AGAIN))
	{
		for (new back = 0; back < g_HistCount; back++)
		{
			new h = (g_HistPos - 1 - back + HIST * 2) % HIST
			new b = g_HistId[h]
			if (b == id || b < 1 || !is_user_connected(b) || !is_user_bot(b) || (to && b != to) || (g_HistTeam[h] && g_HistTeam[h] != get_user_team(id)) || !can_answer(b, id))
				continue
			queue(b, id, g_HistText[h], 1, g_HistTeam[h] != 0, random_float(0.8, 1.6), "say_ask", true, true)
			return true
		}
		return true
	}
	// quiet for a couple of minutes: the one named, or all of theirs (only at the bots, not "shut up noob")
	static const SHUT[] = "stop talking,=shut up,shut up guys,shut up everyone,everyone shut up,guys shut up,bots shut up,=shush,stop chatting,stop typing,no talking,=quiet please,=silence,be silent"
	static const TALK[] = "you can talk,you can talk again,start talking,speak up,you may speak,unmute"
	if (casual_in(body, SHUT) || (word_in(body, "shut up") && crowd_words(body) && w <= 5))
	{
		new first
		for (new b = 1; b <= MaxClients; b++)
			if (is_user_connected(b) && is_user_bot(b) && (to ? b == to : get_user_team(b) == get_user_team(id)) && (obey_always() || random_float(0.0, 1.0) < obey_odds(0.75)))
			{
				if (!first && can_answer(b, id))
					first = b
				g_ShutUntil[b] = now + 120.0
			}
		if (first)
			answer_soon(first, "r_play_shut", id, team, 0.0)
		return first != 0
	}
	if (casual_in(body, TALK))
	{
		new first
		for (new b = 1; b <= MaxClients; b++)
			if (g_ShutUntil[b] > now && (!to || b == to))
			{
				g_ShutUntil[b] = 0.0
				if (!first)
					first = b
			}
		if (first)
			answer_soon(first, "r_play_talk", id, team, 0.0)
		return first != 0
	}
	return simon_heard(id, msg, team)
}

casual_named_last(const msg[], id)
{
	new who, at = -1, parts[4][24]
	for (new i = 1; i <= MaxClients; i++)
	{
		if (i == id || !is_user_connected(i) || !is_user_bot(i))
			continue
		new n = name_parts(i, parts, 4)
		for (new p = 0; p < n; p++)
		{
			new k = strlen(parts[p]) >= 3 ? word_at(msg, parts[p]) : -1
			if (k > at)
			{
				at = k
				who = i
			}
		}
	}
	return who
}

// The last letter standing alone, for the other ("go a" -> "go b")
site_swap(text[], from, to)
{
	for (new i = strlen(text) - 1; i >= 0; i--)
		if (text[i] == from && (i == 0 || !isalnum(text[i - 1])) && !isalnum(text[i + 1]))
		{
			text[i] = to
			return
		}
}

bool:order_again(id, const text[], bool:team)
{
	new m[128]
	copy(m, charsmax(m), text)
	copy(g_HeardMsg, charsmax(g_HeardMsg), m)
	copy(g_LastOrder[id], charsmax(g_LastOrder[]), m)
	g_LastOrderAt[id] = get_gametime()
	return heard_intents(id, m, addressed(m), team, false)
}

// ---- simon says ---------------------------------------------------------------------------------
// "simon says jump": everyone does it. "jump" on its own while it's on: some fall for it, and they're out

new g_SimonBy, Float:g_SimonUntil, bool:g_SimonOut[33]

bool:simon_heard(id, const msg[], bool:team)
{
	new Float:now = get_gametime()
	if (g_SimonBy && (now > g_SimonUntil || !is_user_connected(g_SimonBy)))
		g_SimonBy = 0
	new at = word_at(msg, "simon says")
	if (at >= 0)
	{
		if (g_SimonBy != id)
			arrayset(g_SimonOut, false, sizeof g_SimonOut)
		g_SimonBy = id
		g_SimonUntil = now + 25.0
		new rest[128], text[160]
		copy(rest, charsmax(rest), msg[at + 10])
		trim(rest)
		// ("lets play simon says")
		if (!isalnum(rest[0]) || at > 8)
		{
			new b = talker_mate(id)
			if (b)
				answer_soon(b, "r_play_fun", id, true, 0.0)
			return true
		}
		// each of them still in it; what's more than one bot's own thing (a conga, the copying) as said
		new li[3], ar[3], pl[3][32], ta[3][4], na[3]
		if (!parse_intents(id, rest, li, ar, pl, ta, na))
			return true
		formatex(text, charsmax(text), "everyone %s", rest)
		copy(g_HeardMsg, charsmax(g_HeardMsg), text)
		if (li[0] == I_PLAY || li[0] < I_FOLLOW || li[0] == I_CONGA || li[0] == I_GOTO || li[0] == I_UTIL)
		{
			heard_intents(id, text, 0, team, false)
			return true
		}
		for (new b = 1; b <= MaxClients; b++)
			if (play_ok(b, id) && !g_SimonOut[b])
			{
				req_set(b, id, li[0], ar[0], pl[0], team, false, false, 1)
				req_attempt(b)
			}
		return true
	}
	if (g_SimonBy != id)
		return false
	if (word_in(msg, "game over") || word_in(msg, "stop") || word_in(msg, "i win") || word_in(msg, "done"))
	{
		g_SimonBy = 0
		return false
	}
	// an order without simon: the ones who aren't listening do it
	new list[3], args[3], places[3][32], targets[3][4], nt[3]
	if (!parse_intents(id, msg, list, args, places, targets, nt) || !(fun_request(list[0]) || list[0] == I_PLAY || list[0] == I_COME || list[0] == I_HOLD))
		return false
	g_SimonUntil = now + 25.0
	new out
	for (new b = 1; b <= MaxClients; b++)
	{
		if (!play_ok(b, id) || g_SimonOut[b])
			continue
		new Float:p = trait(b, "skill", "newbie") || trait(b, "age", "kid") ? 0.35 : trait(b, "skill", "pro") ? 0.06 : 0.16
		if (random_float(0.0, 1.0) >= p)
			continue
		g_SimonOut[b] = true
		hops(b, 2)
		answer_soon(b, "r_play_out", id, true, 0.5 + float(out++) * 1.2)
	}
	if (!out)
	{
		new b = talker_mate(id)
		if (b && random_num(0, 1))
			answer_soon(b, "r_play_nosimon", id, true, 0.5)
	}
	return true
}
