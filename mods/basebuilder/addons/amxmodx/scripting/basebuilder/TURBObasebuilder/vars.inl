new const PLUGIN[] 		= 	"BaseBuilder TURBO";
new const AUTHOR[] 		= 	"KoRrNiK - amxx.pl/user/69614-korrnik/";

new const fVAULTFILE[]		=	 "TURBOBB";
new const fVAULTFILE_BACKUP[]	=	 "TURBOBB_BACKUP";

new const PREFIXSAY_NORMAL[] 	=  	"[BaseBuilder]";
new const PREFIXSAY_LINE[] 	=  	"---";

new const folderLogs[]		=	"bbLogs";

new const accentMotdColor[]	=	"#ff003c";
new const accentColorHud[]	=	{ 120, 250, 50 };


#define DAY 				86400
#define HOUR 				3600
#define MINUTE 				60

#define USER_CONNECTING 		-1
#define USER_NONE 			0
#define USER_ZOMBIE 			1
#define USER_HUMAN			2
#define USER_SPEC			3
#define USER_ALL			-5

#define OFFSET_CLIPAMMO        		51
#define OFFSET_LINUX_WEAPONS   		4
#define OFFSET_LASTHITGROUP 		75
#define OFFSET_LINUX_PLAYER		5
#define OFFSET_NEXT 			42
#define OFFSET_ITEM_SLOT 		367
#define OFFSET_ID 			43
#define OFFSET_ACTIVE_ITEM 		373
#define OFFSET_PRIMARY_ATTACK 		46
#define OFFSET_SECONDARY_ATTACK 	47
#define OFFSET_BUYZONE 			235
#define OFFSET_DIRECTOR_STUFFTEXT_ID 	10

#define HUD_HIDE_MONEY 			(1<<5)
#define	HUD_HIDE_FLASH 			(1<<1)
#define	HUD_HIDE_TIMER 			(1<<4)
#define HUD_HIDE_RHA 			(1<<3)

#define fm_cs_get_weapon_ammo(%1,%2)    set_pdata_int(%1, OFFSET_CLIPAMMO, %2, OFFSET_LINUX_WEAPONS)

#define isPlayer(%1) 			((1 <= %1 && %1 < maxPlayers))
#define forPlayer(%1) 			for(new %1 = 1; %1 < maxPlayers; %1++)
#define forArray(%1,%2) 		for(new %1 = 0; %1 < sizeof(%2); %1++)

#pragma semicolon 	1
#pragma dynamic 	65536

native bb_set_in_fire(id, victim, duration);
native bb_set_in_ice(id, victim, duration);
native bool:bb_is_in_barrier(id);

	/*-*\
--| SMS			 |
	\*-*/


new timeVip[33];
new timeSVip[33];
new Float:fCodeCheckTime;
new szSmsCode[14];
new lastBuyer;
new userService[33];
new userLuzCoin[33];

#define TOTAL_BUY_SMSSHOP_PRICES 10
new const pricesMenu[TOTAL_BUY_SMSSHOP_PRICES][5][]={
	{"SKLEP", "72480",	"2,46",		"1.00",		"6"	},	//2
	{"SKLEP", "73480",	"3,69",		"1.50",		"9"	},	//3
	{"SKLEP", "74480",	"4,92",		"2.00",		"12"	},	//4
	{"SKLEP", "75480",	"6,15",		"2.50",		"15"	},	//5
	{"SKLEP", "76480",	"7,38",		"3.00",		"18"	},	//6
	{"SKLEP", "79480",	"11,07",	"4.50",		"27"	},	//9
	{"SKLEP", "91400",	"17,22",	"7.00",		"56"	},	//10
	{"SKLEP", "91900",	"23,37",	"9.50",		"76"	},	//11
	{"SKLEP", "92022",	"24,60",	"10.00",	"80"	},	//11
	{"SKLEP", "92521",	"30,75",	"12.50",	"100"	}	//12
};

#define TOTAL_BUY_SMSSHOP 5
new const itemsShop[TOTAL_BUY_SMSSHOP][3][]={
	// NAZWA							| CENA		| OPIS
	  {"VIP [30 days]", 					"18",		"You get VIP ( more at /vip )"}
	 ,{"Super VIP [30 days]", 					"27",		"You get Super VIP ( more at /vip )"}
	,{"XP scroll (2x XP) [6 hours]", 			"12",		"Twice the XP for shooting"}
	,{"Luck scroll (2x nuggets) [6 hours]", 			"12",		"Twice the nuggets for kills"}
	,{"Boost - mine (2x as fast) [55 minutes]",			"7",		"The goblins dig twice as fast!"}
};

	/*-*\
--| TASK			 |
	\*-*/

enum ( += 100){
	
	TASK_CLOCK = 100,
	TASK_MODEL,
	TASK_RESPAWN,
	TASK_IDLESOUND,
	TASK_GLOBAL,
	TASK_ADDEXP,
	TASK_ADDNUGGET,
	TASK_ADDBONE,
	TASK_IDLEZOMBIE,
	TASK_LOGIN,
	TASK_GRAVITY,
	TASK_AFK,
	TASK_MINER,
	TASK_SKILL_BLOOD,
	TASK_CHECKFPS,
	TASK_CLASS_POISON,
	TASK_PUSH,
	TASK_CODE,
	TASK_DAMAGEDEAL,
	TASK_EXPLODETORPED,
	TASK_SHOW_AD,
	TASK_TUTOR,
	TASK_ADVERTISMENT,
	TASK_WARNINGHUD
};


new userPoisonKiller[33];
new userPoison[33];

	/*-*\
--| USER			 |
	\*-*/
	
#define MAXBITAUTHID 35
#define MAXBITIP 32
	
new userClone[33];
new userCloned[33];
new userNoClip[33];
new userGodMod[33];
new userAllowBuild[33];
new userAdmin[33];
new userVip[33];
new userSVip[33];
new userConnected[33];
new bool:userJetPack[33];
new userName[33][33];
new userIp[33][MAXBITIP];
new userSid[33][MAXBITAUTHID];
new userTeam[33];
new userMenuId;
new userTeamMenu[33];
new userTeamSend[33];
new Float:userTimeConnectServer[33];
new userPlayerConnected[33];
new userTime[33];
new userMoveAs[33];
new Float:userPushBlock[33] ;
new userPlayerList[33][33];
new userMenuPlayer[33];
new bool:userReconnected[33];
new userRoundTeam[33];
new userGotGrenades[33];
new userLevel[33];
new Float:userExp[33];
new Float:userExpShow[33];
new Float:userLastExpDealt[33];
new userNugget[33];
new userNuggetShow[33];
new Float:userLastNuggetDealt[33];
new userBone[33];
new userBoneShow[33];
new Float:userLastBoneDealt[33];
new userGrab[33];
new userHudMoving[33];
new Float:userAimingHud[33];
new userBlocksUsed[33];
new Float:userLength[33];
new userVarList[33][33];
new userVarMenu[33];
new bool:userCanGrab[33];
new Float:userTeamLine[33];
new userTeamBlock[33];
new userTeamExp[33];
new userTeamNugget[33];
new userHudDeal[33];
new userHudGet[33];
new userNuggetCollectedRound[33];
new userTeamOpen[33];
new userSelectWeapon[33];
new userFirstSpawn[33];
new bool:userExtraFps[33];
new Float:userInfoFps[33];
new userReset[33];
new userNuggetAll[33];
new userJetpackSpeed[33] = 500;
new userLastAwardTime[33];
enum { BLOCK_COLOR, BLOCK_RENDER, BLOCK_NORENDER };
new userMoverBlockColor[33];
new userSqlId[33];
new userAllDmg[33];
new userAllAward[33];
new userMaxDmg[33];
new userFov[33];
new Float:userAfkValue[33];
new userScrollExp[33];
new userScrollNugget[33];
new userBoostMine[33];
new userMute[33];
new bool:serverOffChat;
new userPush[33];
new userSuggestTeam[33];
new userMaxHelp[33];
new userDayHelp[33];
new userHelpPoint[33];
new Float:userSpeedAdmin[33];
new userFirstLogin[33][33];
new userSecretPoint[33];
new userLastAwardFree[33];
new userLastAwardRow[33];
new userLastAwardGot[33];
new userCheckCamp[33];
new userDarkScreen[33];
new userPageColor[33];
new bool:jumpBlock[33];

new bool:userViewCamera[33];

new userStaminaDayRefresh[33];
new userLastStaminaTime[33];
new bool:userMinePayGoblin[33];

new userLastUpgradeTime[33];
new unlockCave[33];
new startUpgrade[33];

	
new userMineNugget[33];
//new Float:userInfoMine[33];
enum { mine_STONE = 0, mine_COAL, mine_IRON, mine_GOLD, mine_DIAMOND, mine_TOTAL };
new const mineOre[mine_TOTAL][2][] = {
	// NAZWA	| TWARDOSC
	  { "Stone" ,	"100"}
	,{ "Coal",	"150"}
	,{ "Iron",	"200"}
	,{ "Gold",	"80"}
	,{ "Diamond",	"250"}
	
};
new userDigging[33][mine_TOTAL];
new userTypeMine[33];

enum { up_PICKAXE, up_STAMINA, up_LUCK, up_GOBLIN,up_POWER, up_SEARCH,up_TRUCK, up_TOTAL };
new const upgradeMine[up_TOTAL][4][] = {
	// NAZWA		| OPIS								| POZIOM	| CENA
	  { "Pickaxe" ,		"Lets you dig up more minerals ( bonus )",	"10",		"2500"}
	,{ "Stamina",	"The goblins can dig for longer",				"5",		"2750"}
	,{ "Luck",		"A chance to dig up four times as much ( x4 nuggets from minerals )","5",		"2000"}
	,{ "Goblins",		"The more goblins you have, the faster you dig!",	"4",		"3000"}
	,{ "Pickaxe tip" ,	"More digging power",						"5",		"2250"}
	,{ "Searching" ,		"Lets you find more kinds of minerals",		"4",		"1750"}
	,{ "Cart" ,		"A bigger cart ( room for more minerals )",	"2",		"1500"}
};

new costMiner		=	15000;		// CENA KUPNA KOPALNI
new levelMiner 		=	10;		// POTRZEBNY LVL DO KUPNA KOPALNI
new staminaTime 		= 	3600;		// PODSTAWOWY CZAS STAMINY GOBLINOW
new powerMine 		=	2;		// PO ILE MA DODAWAC MOC KOPANIA ZA LVL
new Float:speedMine 	= 	15.0;		// ILE SEKUND TRWA JEDENO UDEZENIE W MINERAL
new mineralMax 		= 	3000;		// STANDARDOWA WARTOSC WUZKA W KOPALNI
new upgradeCave 		= 	5400;		// CZAS ILE SIE KUPUJE KOPALNIA
new truckMine		=	1000;		// + ILE MA DODAWAC WUZKA ZA LVL
new Float:boostAmount	=	2.0;		// ILE RAZY MA SZYBCIEJ KOPAC

new userUpgradeMine[33][up_TOTAL];
new userSaveOption[33];
enum {  PLAYER_HUD_RED, PLAYER_HUD_GREEN, PLAYER_HUD_BLUE , PLAYER_TOTAL };
new userHud[33][PLAYER_TOTAL];	
enum{save_TEAM,save_SPRAY,save_MODELS, save_CAVE, save_INVIS, save_SOUND, save_TOTAL};
enum { 
	MENU_VIEW_BLOCK = 0, MENU_CHANGE_TEAM, MENU_PASSWORD, MENU_GIVING_VIP, MENU_GIVING_NUGGET, MENU_GIVING_LUZCOIN, MENU_GIVING_LVL, MENU_GIVING_SKILLPOINT , MENU_GIVING_TIME, MENU_GIVING_RESET,
	MENU_GIVING_EXP, MENU_PLAYER_NUGGET, MENU_PLAYER_AWARD, MENU_PLAYER_STAMINA, MENU_PLAYER_MUTE, MENU_PLAYER_UNMUTE, MENU_PLAYER_WARNING, MENU_PLAYER_CAMP, MENU_SELECT_PLAYER, MENU_GIVING_BONES, MENU_CASE_CREATE,
	MENU_GIVING_EXP_ALL, MENU_GIVING_BONES_ALL, MENU_GIVING_NUGGET_ALL,MENU_GIVING_VIP_ALL, MENU_GIVING_SVIP_ALL, MENU_GIVING_SVIP
};
enum ( <<= 1 ){B1 = 1, B2, B3, B4, B5, B6, B7, B8, B9, B0 };

new const flagVip[]	=	"t";
new const flagSVip[]	=	"s";
public bool:isSuperAdmin(id)	return (!!(has_flag(id, "a")));
public bool:isAdmin(id)		return (!!(has_flag(id, "b")));
public bool:isVip(id)		return (!!(has_flag(id, flagVip)) || userVip[id]  || (timeVip[id] - get_systime() > 0));
public bool:isSVip(id)		return (!!(has_flag(id, flagSVip)) || userSVip[id]  || (timeSVip[id] - get_systime() > 0));
	
	
#define MAXHUDDEAL 5
new const Float:hudPosHit[9][1] = {
	0.4, 0.44, 0.48, 0.52, 0.56, 0.60, 0.64, 0.68, 0.72
};
	
new reconnectTable[33][33];
new Float:reconnectTableTime[33];
new Float:fOriginSave[33][3];
new Float:fOffset[33][3];
new bool:extraClone;

new userFPS[33];

new gTime;
new gBarrier;
new bool:buildTime;
new bool:prepTime;
new bool:roundEnd;
new bool:gameTime;
new bool:roundGood;
new bool:clockStop;

new gGameTime		=	230;
new gBuildTime 		= 	145;
new gPrepTime 		= 	40;


new const hpSVipHuman	=	40;
new const hpSVipZombi	=	800;

new const hpVipHuman	=	25;
new const hpVipZombi	=	500;


new const userAwardTime	=	18000;
	
new maxEnts 		= 	768;	

	/*-*\
--| WEAPON		 |
	\*-*/
	
#define TOTALWEAPONS 24	
	
new userWeaponSelect[33];

	
new userWeaponHs[33][TOTALWEAPONS];
new userWeaponKill[33][TOTALWEAPONS];
new userWeaponLevel[33][TOTALWEAPONS];
new Float:userWeaponDamage[33][TOTALWEAPONS];

new const weapons[][] = { 
	"", "weapon_p228", "", "weapon_scout", "weapon_hegrenade", "weapon_xm1014", "weapon_c4", "weapon_mac10",
	"weapon_aug", "weapon_smokegrenade", "weapon_elite", "weapon_fiveseven", "weapon_ump45", "weapon_sg550", "weapon_galil",
	"weapon_famas", "weapon_usp", "weapon_glock18", "weapon_awp", "weapon_mp5navy", "weapon_m249", "weapon_m3", "weapon_m4a1",
	"weapon_tmp", "weapon_g3sg1", "weapon_flashbang", "weapon_deagle", "weapon_sg552", "weapon_ak47", "weapon_knife", "weapon_p90" 
};

new const MAXLVL		=	60;
new const allGuns[TOTALWEAPONS][6][]={
	// GIVE			| NAME			| LEVEL		| TIME		| MAX LV: 	| KILLS
	  {"weapon_glock18", 	"Glock",		"0",		"0",		"10",		"100"   }
	,{"weapon_usp",     	"Usp",			"2",		"600",		"10",		"100" 	}
	,{"weapon_p228",    	"P228",    		"3",		"1800",		"10",		"100" 	}  
	,{"weapon_fiveseven",	"FiveSeven",    		"4",		"2400",		"10",		"100" 	}
	,{"weapon_deagle",  	"Deagle",  		"5",		"3600",		"10",		"100" 	}
	,{"weapon_elite",   	"Dual Elite", 		"6",		"4200",		"10",		"100" 	}	  
	,{"weapon_tmp",     	"Tmp",      		"7",		"7200",		"6",		"150" 	}      
	,{"weapon_mac10",   	"Mac10",    		"10",		"7800",		"6",		"150" 	}
	,{"weapon_ump45",   	"Ump45",    		"12",		"8400",		"6",		"150" 	}
	,{"weapon_mp5navy", 	"Mp5",      		"14",		"10800",	"6",		"150" 	}  
	,{"weapon_p90",     	"P90",      		"16",		"18000",	"6",		"150" 	}
	,{"weapon_scout",   	"Scout",   		"17",		"21600",	"5",		"50" 	}
	,{"weapon_awp",     	"Awp",      		"19",		"21600",	"5",		"50" 	}  
	,{"weapon_m3",      	"M3 Shotgun",   		"21",		"28800",	"3",		"225" 	}
	,{"weapon_xm1014",  	"Xm1014 Shotgun",	"23",		"32400",	"3",		"225" 	}
	,{"weapon_galil",    	"Galil",     		"26",		"36000",	"4",		"350" 	}
	,{"weapon_famas",   	"Famas",   		"30",		"43200",	"4",		"350" 	}
	,{"weapon_sg552",   	"SG552",    		"33", 		"46800",	"4",		"400" 	}      
	,{"weapon_aug",     	"Aug",      		"36",  		"50400",	"4",		"400" 	}
	,{"weapon_m4a1",    	"M4",       		"40",  		"54000",	"7",		"650" 	}
	,{"weapon_ak47",    	"Ak47",     		"45", 		"64800",	"7",		"650" 	}
	,{"weapon_sg550",   	"SG550",    		"50",		"72000",	"8",		"700" 	}
	,{"weapon_g3sg1",   	"G3SG1",    		"55",		"90000",	"8",		"700" 	}
	,{"weapon_m249",    	"M249",    	 	"60",		"126000",	"10",		"1000" 	}
};

new Float:paramWeaponFloat[TOTALWEAPONS][] = {
	// MAX DMG	| COST		| MIN * ( lvl * 0.5 ) - MAX * ( lvl * 2):
	  { 65.0,		100.0,		1.0}		// GLOCK
	,{ 65.0,		100.0,		1.0 }		// USP
	,{ 65.0,		100.0,		1.0 }		// P228
	,{ 65.0,		100.0,		1.0 }		// FIVESEVEN
	,{ 65.0,		100.0,		1.0 }		// DEAGLE
	,{ 65.0,		100.0,		1.0 }		// ELITE
	,{ 20.0,		100.0,		1.0 }		// TMP
	,{ 20.0,		100.0,		1.0 }		// MAC10
	,{ 20.0,		100.0,		1.0 }		// UMP45
	,{ 20.0,		100.0,		0.5 }		// MP5
	,{ 20.0,		100.0,		1.0 }		// P90
	,{ 40.0,		100.0,		1.5 }		// SCOUT
	,{ 40.0,		100.0,		1.5 }		// AWP
	,{ 35.0,		100.0,		0.5 }		// M3
	,{ 35.0,		100.0,		0.5 }		// XM1014
	,{ 30.0,		100.0,		0.5 }		// GALIL
	,{ 30.0,		100.0,		0.5 }		// FAMAS
	,{ 20.0,		100.0,		0.5 }		// SG552
	,{ 20.0,		100.0,		0.5 }		// AUG
	,{ 15.0,		100.0,		0.5 }		// M4A1
	,{ 15.0,		100.0,		0.5 }		// AK47
	,{ 10.0,		100.0,		0.5 }		// SG550
	,{ 10.0,		100.0,		0.5 }		// G3SG1
	,{ 25.5,		100.0,		0.5 }		// M249
	
	
};

new const g_MaxClipAmmo[] = {0,13,0,10,0,7,0,30,30,0,15,20,25,30,35,25,12,20,10,30,100,8,30,30,20,0,7,30,30,0,50};
new bool:userWeaponBool[33];


	/*-*\
--| SOUND / SPRITE	 |
	\*-*/

new const BARHP[]		=	"sprites/basebuildervt/barhp.spr";
	
new const TEAMSPRITE[]		=	"sprites/basebuildervt/teams3.spr";	
new const BLUEZSPRITE[]		=	"sprites/basebuildervt/bluez.spr";
new const LASERSPRITE[]		=	"sprites/basebuildervt/laserbeam.spr";
new const THUNDER[]		=	"sprites/basebuildervt/lgtning.spr";
new const EXPLODE[]		=	"sprites/basebuildervt/poison.spr";
new const LEVELUP[]		=	"sprites/basebuildervt/pousprite.spr";
new const EXPLODEFIREBALL[]	=	"sprites/basebuildervt/explo.spr";
new const EXPLODICEBOLT[]	=	"sprites/basebuildervt/iceboltexplode.spr";
new const POUICEBOLT[]		=	"sprites/basebuildervt/iceBoltPou.spr";
new const SHROOMSLEEP[]		=	"sprites/basebuildervt/sleepshroom.spr";

new const modelPoison[]		=	"models/basebuildervt/bottle.mdl";
new const modelField[]		=	"models/basebuildervt/field.mdl";
new const modelTrap[]		=	"models/basebuildervt/trap.mdl";
new const modelAmmo[]		=	"models/basebuildervt/ammobox.mdl";
new const modelBomb[]		=	"models/basebuildervt/bomb.mdl";
new const modelIce[]		=	"models/basebuildervt/icebonus.mdl";
new const modelFire[]		=	"models/basebuildervt/firebonus.mdl";
new const modelTrapBomb[]	=	"models/basebuildervt/bombertrap.mdl";
new const modelRocket[] 		= 	"models/basebuildervt/rocket.mdl";
new const modelRocketDefault[] 	= 	"models/rpgrocket.mdl";

new const classPoison[]		=	"poisonClass";
new const classField[]		=	"electricClass";
new const classTrap[]		=	"trapClass";
new const classAmmo[]		=	"ammoClass";
new const classFireBall[]	=	"fireBallClass";
new const classIceBolt[]		=	"iceBoldClass";
new const classBomb[]		=	"bombClass";
new const classbombTrap[]	=	"bombTrapClass";
new const rocketClass[] 		= 	"rocketClass";

new spriteBeam;
new sprite_explode;
new sprite_pouFire;
new sprite_pouIce;
new sprite_expIceBolt;
new sprite_expFireball;
new team_spr;
new sprite_bluez;
new thunder;
new sprite_sleepshroom;

enum{ sound_BUILD, sound_PREP , sound_START, sound_START2, sound_WINCT, sound_WINTT, sound_MOVESTART, sound_MOVESTOP, sound_HELLO,sound_LAUGHT, sound_PICKUP,sound_TOTAL };
new const soundsGame[sound_TOTAL][]={
	
	"basebuildervt/phase_build3.wav",
	"basebuildervt/phase_prep3.wav",
	"basebuildervt/round_start.wav",
	"basebuildervt/round_start2.wav",
	"basebuildervt/win_builders2.wav",
	"basebuildervt/win_zombies2.wav",
	"basebuildervt/block_drop.wav",
	"basebuildervt/block_grab.wav",
	"basebuildervt/hello.wav",
	"basebuildervt/laugh1.wav",
	"basebuildervt/pickupgem.wav",
	
};
enum { bonus_sound_ELECTRO,   bonus_sound_TRAP,  bonus_sound_FIRE, bonus_sound_ICEBOLT, bonus_sound_QUADDAMAGE,bonus_sound_POISON, bonus_sound_BRICK, bonus_sound_TOTAL };
new const bonusSound[bonus_sound_TOTAL][] = {
	  "basebuildervt/electroshock.wav"
	,"basebuildervt/trap.wav"
	,"basebuildervt/fireballexplode.wav"
	,"basebuildervt/iceboltexplode.wav"
	,"basebuildervt/quaddamage.wav"
	,"basebuildervt/glasspoison.wav"
	,"basebuildervt/brick.wav"
};
new const zombieSound[15][] ={
	
	"basebuildervt/zombie/pain/pain1.wav",		// 0
	"basebuildervt/zombie/pain/pain2.wav",		// 1
	"basebuildervt/zombie/pain/pain3.wav" ,		// 2
	"basebuildervt/zombie/death/death1.wav",		// 3	
	"basebuildervt/zombie/death/death2.wav",		// 4
	"basebuildervt/zombie/death/death2.wav" ,		// 5
	"basebuildervt/zombie/idle/idle1.wav",		// 6
	"basebuildervt/zombie/idle/idle2.wav",		// 7
	"basebuildervt/zombie/idle/idle3.wav" ,		// 8
	"basebuildervt/zombie/hit/hit1.wav",		// 9
	"basebuildervt/zombie/hit/hit2.wav",		// 10
	"basebuildervt/zombie/hit/hit3.wav" ,		// 11
	"basebuildervt/zombie/miss/miss1.wav",		// 12
	"basebuildervt/zombie/miss/miss2.wav",		// 13
	"basebuildervt/zombie/miss/miss3.wav" 		// 14
	
};

	/*-*\
--| STUCK			 |
	\*-*/

new const Float:size[][3] = {
	{0.0, 0.0, 1.0}, {0.0, 0.0, -1.0}, {0.0, 1.0, 0.0}, {0.0, -1.0, 0.0}, {1.0, 0.0, 0.0}, {-1.0, 0.0, 0.0}, {-1.0, 1.0, 1.0}, {1.0, 1.0, 1.0}, {1.0, -1.0, 1.0}, {1.0, 1.0, -1.0}, {-1.0, -1.0, 1.0}, {1.0, -1.0, -1.0}, {-1.0, 1.0, -1.0}, {-1.0, -1.0, -1.0},
	{0.0, 0.0, 2.0}, {0.0, 0.0, -2.0}, {0.0, 2.0, 0.0}, {0.0, -2.0, 0.0}, {2.0, 0.0, 0.0}, {-2.0, 0.0, 0.0}, {-2.0, 2.0, 2.0}, {2.0, 2.0, 2.0}, {2.0, -2.0, 2.0}, {2.0, 2.0, -2.0}, {-2.0, -2.0, 2.0}, {2.0, -2.0, -2.0}, {-2.0, 2.0, -2.0}, {-2.0, -2.0, -2.0},
	{0.0, 0.0, 3.0}, {0.0, 0.0, -3.0}, {0.0, 3.0, 0.0}, {0.0, -3.0, 0.0}, {3.0, 0.0, 0.0}, {-3.0, 0.0, 0.0}, {-3.0, 3.0, 3.0}, {3.0, 3.0, 3.0}, {3.0, -3.0, 3.0}, {3.0, 3.0, -3.0}, {-3.0, -3.0, 3.0}, {3.0, -3.0, -3.0}, {-3.0, 3.0, -3.0}, {-3.0, -3.0, -3.0},
	{0.0, 0.0, 4.0}, {0.0, 0.0, -4.0}, {0.0, 4.0, 0.0}, {0.0, -4.0, 0.0}, {4.0, 0.0, 0.0}, {-4.0, 0.0, 0.0}, {-4.0, 4.0, 4.0}, {4.0, 4.0, 4.0}, {4.0, -4.0, 4.0}, {4.0, 4.0, -4.0}, {-4.0, -4.0, 4.0}, {4.0, -4.0, -4.0}, {-4.0, 4.0, -4.0}, {-4.0, -4.0, -4.0},
	{0.0, 0.0, 5.0}, {0.0, 0.0, -5.0}, {0.0, 5.0, 0.0}, {0.0, -5.0, 0.0}, {5.0, 0.0, 0.0}, {-5.0, 0.0, 0.0}, {-5.0, 5.0, 5.0}, {5.0, 5.0, 5.0}, {5.0, -5.0, 5.0}, {5.0, 5.0, -5.0}, {-5.0, -5.0, 5.0}, {5.0, -5.0, -5.0}, {-5.0, 5.0, -5.0}, {-5.0, -5.0, -5.0}
};
new stuck[33];

	/*-*\
--| ACCOUNT		 |
	\*-*/

new bool:userLogged[33];
new bool:userLoaded[33];
new userPassword[33][PW_SIZE];
new bool:userPasswordSave[33];	// set or cleared since it was loaded
new bool:passwordConvert;		// the backup is there: plain passwords can be converted

	/*-*\
--| ZOMBIE | CT		 |
	\*-*/

enum{class_CLASSIC, class_SPEED, class_FAT, class_TANK, class_DRACULA, class_SNOWMAN,  class_DEVIL, class_HEALTH, class_POISON, class_DEATH, class_TERMINATOR, class_DEMON, class_TOTAL};
new const classesZombies[class_TOTAL][8][] = {
	// NAZWA		| HP		| SPEED		| LVL		| GODZ / sek	| MODEL			| RECE						| OPIS					
	{"Classic",     		"2500",         	"250",         	"0",        	"0",        	"bb_classic",    		"models/basebuildervt/v_hands.mdl",		"Classic zombie | balanced"}
	,{"Fast",     		"1600",         	"350",         	"3",        	"1800",    	"bb_nbh",    		"models/basebuildervt/v_knive_zombie.mdl",	"Very fast"}
	,{"Fat",     		"3500",         	"230",         	"7",        	"7200",    	"bb_ntank",    		"models/basebuildervt/v_cso_tank2.mdl",		"Lots of HP, takes less damage"}
	,{"Tank",     		"5500",         	"225",         	"10",       	"7800",     	"bb_ntanko",    		"models/basebuildervt/v_cso_tank2.mdl",		"A great deal of HP, but slow"}
	,{"Dracula",     		"3000",         	"275",        	"20",        	"21500",     	"bb_nwitch",    		"models/basebuildervt/v_zombie_guerilla.mdl",	"About to die, it has a 25% chance to start healing!"}
	,{"Snowman",     		"4000",         	"250",         	"25",        	"28000",     	"bb_snowman",    		"models/basebuildervt/v_snowman.mdl",		"Freeze grenades don't work on it!"}
	,{"Flame",    		"4000",		"250",         	"27",        	"30500",     	"bb_devil",    		"models/basebuildervt/v_devil.mdl",		"Fire grenades don't work on it!"}
	,{"Nurse", 	"3500",		"250",		"35",		"40500",	"bb_nnurse",		"models/basebuildervt/v_nurse.mdl",		"When it dies, a 15% chance to heal zombies around it by 250 HP" }
	,{"Poisoner",		"2750",		"250",		"39",		"50000",	"bb_npoisoner",		"models/basebuildervt/v_poison.mdl",		"Poisons builders: 2 damage a second for 5 s, never kills | a vial cures it" }
	,{"Death",		"3000",		"275",		"44",		"60000",	"bb_ndeath",		"models/basebuildervt/v_death.mdl",		"A 5% chance to kill a builder at one blow" }
	,{"Terminator",		"4000",		"300",		"50",		"70000",	"bb_nterminator",	"models/basebuildervt/v_terminator.mdl",	"Faster hands, 10 damage a hit" }
	,{"Demon",		"5000",		"220",		"59",		"120000",	"bb_ndemon",		"models/basebuildervt/v_demon.mdl",		"Takes 15% less damage"}

};
new userNewClass[33];
new userClass[33];
new userMaxHealth[33];
new Float:userMaxSpeed[33];
new userMaxArmor[33];
new bool:userDraculaUsed[33];
new Float:userDracula[33];
//new userClassSelect[33]

new const MODELHANDS[]	=	 "models/basebuildervt/kosa/v_hand.mdl";

new const MAXLVLCLASS 	=	30;
enum{ human_FREE, human_HEALER, human_ELEKTRYK, human_LAB, human_HUNTER,  human_SHOOTER, human_BULLDOZER,human_MAG, human_ICEMAG, human_AIM, human_BOOMBERMA, human_TRUPOSZ, human_SEARCH, human_MINER,  human_TOTAL };

// Loner-Strike: bb_unlocks (basebuilder.sma bbNeedLevel/bbNeedTime/bbClassCost)
new gCvarUnlocks;
new const defaultCostClass = 7500;
new const classesHuman[human_TOTAL][5][] = {	
	// NAZWA		| OPIS												| CENA 		| ULEPSZENIE CENA	| ID MOCY
	  {"Builder",		"A chance of extra nuggets while shooting",					"0",		"1",			"-1"}
	,{"Medic", 		"More HP and more damage! Can heal teammates", 				"0",		"1",			"3"}
	,{"Electrician", 		"A chance to strike with lightning, and an electric stand", 			"0",		"1",			"2"}
	,{"Scientist", 		"A vial of poison! And a chance to refill it", 					"0",		"1",			"0"}
	,{"Hunter", 		"A spike trap for zombies! And a chance to slow them", 				"0",		"1",			"1"}
	,{"Shooter",		"A chance of extra ammo! And an ammo station!",				"0",		"1",			"4"}
	,{"Bulldozer",		"A chance to push zombies back! And a push ring!",				"0",		"1",			"5"}
	,{"Fire mage",		"Throws a fireball! And a chance to set zombies on fire!",			"0",		"1",			"6"}
	,{"Ice mage",		"Throws an ice ball! And a chance to freeze zombies!",			"0",		"1",			"7"}
	,{"Aimer",		"A 100% headshot power, and a few % to hit the head wherever you shoot!",		"0",		"1",			"8"}
	,{"BomberMan",		"A bomb that blows up! And a chance of a trap after killing a zombie",			"0",		"1",			"9"}
	,{"Deadman",		"Can turn on double damage! With ricochets and crits",						"0",		"1",			"10"}
	,{"Seeker",	"A better chance of crates! And a rocket you can steer",		"0",		"1",			"11"}
	,{"Miner",		"A chance of nuggets while shooting! And rapid fire",			"0",		"1",			"12"}
	
};
new const classHumanKnifeModel[human_TOTAL][2][] = {
	
	  { "models/basebuildervt/kosa/v_budowniczy.mdl", 	"models/basebuildervt/kosa/p_budowniczy.mdl" } 
	,{ "models/basebuildervt/kosa/v_lekarz.mdl" , 	"models/basebuildervt/kosa/p_lekarz.mdl" } 
	,{ "models/basebuildervt/kosa/v_elektryk.mdl" , 	"models/basebuildervt/kosa/p_elektryk.mdl" } 
	,{ "models/basebuildervt/kosa/v_naukowiec.mdl", 	"models/basebuildervt/kosa/p_naukowiec.mdl" } 
	,{ "models/basebuildervt/kosa/v_mysliwy.mdl", 	"models/basebuildervt/kosa/p_mysliwy.mdl" } 
	,{ "models/basebuildervt/kosa/v_strzelec.mdl" ,	"models/basebuildervt/kosa/p_strzelec.mdl" }
	,{ "models/basebuildervt/kosa/v_buldozer.mdl", 	"models/basebuildervt/kosa/p_buldozer.mdl" } 
	,{ "models/basebuildervt/kosa/v_firemag.mdl", 	"models/basebuildervt/kosa/p_firemag.mdl" } 
	,{ "models/basebuildervt/kosa/v_icemag2.mdl", 	"models/basebuildervt/kosa/p_icemag2.mdl" } 
	,{ "models/basebuildervt/kosa/v_aim.mdl", 	"models/basebuildervt/kosa/p_aim.mdl" } 
	,{ "models/basebuildervt/kosa/v_bomberman.mdl" ,  	"models/basebuildervt/kosa/p_bomberman.mdl" } 
	,{ "models/basebuildervt/kosa/v_truposz.mdl", 	"models/basebuildervt/kosa/p_truposz.mdl" } 
	,{ "models/basebuildervt/kosa/v_poszukiwacz.mdl" ,"models/basebuildervt/kosa/p_poszukiwacz.mdl" } 
	,{ "models/basebuildervt/kosa/v_pickaxe.mdl", 	"models/basebuildervt/kosa/p_pickaxe.mdl" } 
	
};
new const paramClassesHuman[human_TOTAL][4][] = {
	// TYP (1.1)	|  TYP (1.2)		| TYP (2.1)	|  TYP (2.2)
	  { "0.05",		"_",			"_",		"_" }
	,{ "_",			"1",			"_",		"1" }
	,{ "0.05",		"20",			"0.1",		"_" }
	,{ "0.05",		"_",			"_",		"_" }
	,{ "0.09",		"_",			"_",		"_" }
	,{ "0.11",		"_",			"_",		"_" }
	,{ "0.04",		"_",			"20",		"_" }
	,{ "0.10",		"_",			"_",		"_" }
	,{ "0.10",		"_",			"_",		"_" }
	,{ "0.20",		"_",			"_",		"_" }
	,{ "0.30",		"20",			"_",		"_" }
	,{ "0.15",		"_",			"0.25",		"_" }
	,{ "0.01",		"20",			"_",		"_" }
	,{ "0.15",		"_",			"_",		"_" }
};
enum { bonus_BOTTLE, bonus_TRAP, bonus_FIELD , bonus_HEALTH, bonus_AMMO, bonus_PUSH,bonus_FIREBALL, bonus_ICEBOLT,  bonus_HS, bonus_BOMB, bonus_DAMAGE,bonus_ROCKET, bonus_SPEED, bonus_TOTAL };
new const bonusClass[bonus_TOTAL][5][] = {
	// NAZWA			| MIN	| MAX	| ODEJMIJ CZAS	| 	| OBRAZENIA
	  { "Poison vial", 	"20", 	"250",	"6",			"20" }
	,{ "Spike trap",		"20",	"290",	"7",			"60" }
	,{ "Electric stand",		"20",	"275",	"5",			"5"   }
	,{ "Healing",			"20",	"263",	"3",			"5"   }
	,{ "Ammo station",	"20",	"263",	"3",			"5"   }
	,{ "Push ring",	"20",	"353",	"9",			"30" }
	,{ "Fireball",			"20",	"325",	"8",			"50" }
	,{ "Ice ball",			"20",	"325",	"8",			"35" }
	,{ "100% HS",			"20",	"215",	"5",			"1"   }
	,{ "Bomb",			"20",	"150",	"2",			"22"  }
	,{ "2x DMG",			"20",	"215",	"5",			"1"   }
	,{ "Rocket",			"20",	"237",	"6",			"46"   }
	,{ "Rapid fire",		"20",	"215",	"5",			"1"   }
	
};
new Float:userClassUsed[33][bonus_TOTAL];
new Float:userClassLast[33][bonus_TOTAL];
new userClassHuman[33];
new userNewClassHuman[33];
new Float:userSlow[33];
new bool:userCritical[33];
new bool:userAddAmmo[33];
new Float:userSkillLast[33][bonus_TOTAL];
new Float:userSpeedFire[33];
new Float:userDamagexTwo[33];
new Float:userHitOnlyHs[33];
new userHuman[33];
new userHumanLevel[33][human_TOTAL];
new Float:userExpClass[33][human_TOTAL];
new userClassPoint[33];

new typeExpClass[5][2][] = {
	  { "0%",		"" }
	,{ "25%",	"| 25% class" }
	,{ "50%",	"| 50% class" }
	,{ "75%",	"| 75% class" }
	,{ "100%",	"| 100% class" }
	
};
new userGiveClassExp[33];

	/*-*\
--| HAPPY HOUR TIME	 |
	\*-*/

new const colorsHappy[8][]={
	{255,	0,	0},
	{255,	153,	0},
	{255,	255,	0},
	{0,	255,	0},
	{255,	255,	0},
	{0,	255,	255},
	{102, 	0, 	102},
	{255, 	51, 	204}
};
new randomHappyHour;
new bool:hourTime;
new nextColorsHappy;
new const happyHourChange 	=	15;
enum { happy_EXP, happy_NUGGETS, happy_BONES, happy_2XDMG, happy_DMG_PISTOL, happy_DMG_WEAPON,  happy_ALL_EXP_NUGGET,happy_CASE, happy_TOTAL };
new const happyHourDesc[happy_TOTAL][2][] = {
	  { "Twice the XP" ,							"2x XP"}
	,{ "Twice the nuggets" ,							"2x nuggets"}
	,{ "Twice the bones" ,							"2x bones"}
	,{ "10%% more damage with every gun" ,				"10% ALL WEAPON DMG"}
	,{ "30%% more damage with pistols" ,					"30% PISTOL DMG"}
	,{ "20%% more damage with rifles" ,					"20% RIFLE DMG"}
	,{ "15%% more damage with every gun + x2 XP/NUGGETS/BONES",	"2x XP/NUGGETS/BONES 15% ALL WEAPON DMG" }
	,{ "Twice the chance of a crate",				"2x DROP CASE" }
		
};
	/*-*\
--| TEAM			 |
	\*-*/

new typeExpParty[5][2][] = {
	  { "Give nothing", "gives you none of their^4 XP" }
	,{ "25%",	 "gives you^4 25%% of their XP" }
	,{ "50%",	 "gives you^4 50%% of their XP" }
	,{ "75%",	 "gives you^4 75%% of their XP" }
	,{ "All",	 "gives you all of their^4 XP" }
	
};
new typeNuggetParty[5][2][] = {
	  { "Give nothing", "gives you none of their^4 nuggets" }
	,{ "25%",	 "gives you^4 25%% of their nuggets" }
	,{ "50%",	 "gives you^4 50%% of their nuggets" }
	,{ "75%",	 "gives you^4 75%% of their nuggets" }
	,{ "All",	 "gives you all of their^4 nuggets" }
	
};
new bool:userHelp[33];

	/*-*\
--| SHOP			 |
	\*-*/

enum { shopB_HP, shopB_AMMO, shopB_DMG, shopB_RECOIL, shopB_NADE, shopB_FROST, shopB_PUSH, shopB_AUTOKAMPA,shopB_KROWA, shopB_TOTAL };
new const shopDescBuilder[shopB_TOTAL][4][] = {
	// NAZWA				| ILOSC/MOC	| MAX	| CENA
	  { "\w+50 HP", 				"50", 		"2", 	"100" }
	,{ "\wUnlimited ammo\y - 15 s", 		"15", 		"2", 	"500" }
	,{ "\w+25 DMG\y [Round]", 		"25", 		"1", 	"220" }
	,{ "\wNo recoil\y [Round]", 		"0", 		"1", 	"150" }
	,{ "\wFire grenade",		"1",		"3",	"340" }
	,{ "\wFreeze grenade",		"1",		"3",	"340" }
	,{ "\wPush grenade",		"1",		"3",	"340" }
	,{ "\wRandom auto sniper\y - 20 s",	"20",		"2",	"750" }
	,{ "\wM249\y - 15 s",			"15",		"1",	"800" }
};
enum { shopZ_HPROUND, shopZ_HP, shopZ_REGENERACJA, shopZ_TOTAL };
new const shopDescZombie[shopZ_TOTAL][4][] = {
	// NAZWA				| ILOSC - MOC	| MAX	| CENA
	  { "\w+1000\y HP\y [Round]", 		"1000", 		"5", 	"270" }
	,{ "\w+2500\y HP", 			"2500", 		"1", 	"370" }
	,{ "\wRegeneration\y (25hp/s)\y [Round]", "25",		"1",	"400" }
};
new bool:userSpeedAttack[33];
new bool:userExtraDmg[33];
new bool:userNoRecoil[33];
new bool:userHPRegen[33];
new Float:userAutoSniper[33];
new Float:userUnlimited[33];
new Float:userMiniGun[33];

new userShopBuilder[33][shopB_TOTAL];
new userShopZombie[33][shopZ_TOTAL];
new userHPAddRound[33];
new userDeathNum[33];


	/*-*\
--| MISSION		 |
	\*-*/
enum{ NUGGET = 0, EXP, VIP, LUZACZKI, TOTAL_ITEMS};
new const nameItems[TOTAL_ITEMS][1][] = {
	   {"Nuggets" }
	, {"XP" }
	, {"VIP (hours)" }
	, {"Coins" }
};
enum{  	 mission_CONNECT = 0,mission_HUMANDEATH, mission_SURVIVOR, mission_BUYHEALTH, mission_MAGIC,mission_BUILD,
	 mission_CLONE, mission_TOCIX, mission_NEW, mission_SOLD, mission_BEST, mission_TOTAL        
};
new const missionDesc[mission_TOTAL][4][] = {
	
	  {"Regular",		"Connect to the server: %d times",		"100",		""}		// 1
	,{"Dead Man",			"Die: %d times as a builder",		"250",		""}		// 2
	,{"Survivor",			"Survive: %d rounds as a builder",		"50",		""}		// 3
	,{"Surgeon",			"Buy: %d first aid kits",			"20",		""}		// 4
	,{"Magician",			"Use any power: %d times",			"70",		""}		// 5
	,{"Builder",			"Move: %d blocks",				"10000",	""}		// 6
	,{"Quick Hands",		"Copy: %d blocks",				"5000",		""}		// 7
	,{"Toxic Builder",	"Kill: %d builders",			"120",		""}		// 8
	,{"New Chapter",		"Reset your level: %d times",			"2",		""}		// 9
	,{"Window Shopper",			"Choose a gun: %d times",			"250",		""}		// 10
	,{"The Best",			"Get the most nuggets: %d times",		"10",		""}		// 11
	
};
new const missionAward[mission_TOTAL][] = {
	
	  { NUGGET,	2500}		// 1
	,{ EXP,		500}		// 2
	,{ VIP,		48}		// 3
	,{ NUGGET,	1700}		// 4
	,{ LUZACZKI,	5}		// 5
	,{ EXP,		700}		// 6
	,{ VIP,		48}		// 7
	,{ LUZACZKI,	10}		// 8
	,{ VIP,		720}		// 9
	,{ NUGGET,	2500}		// 10
	,{ LUZACZKI,	15}		// 11
	
};
enum{  	mission_secret_NEWBEGINNING = 0,  mission_secret_OPENER, mission_secret_GOLDNUGGET, mission_secret_CHEATER, mission_secret_LUCK,
	mission_secret_LUZAK, mission_secret_BLUE, mission_secret_GRENADIER, mission_secret_COLOR, mission_secret_MASTER, mission_secret_TOTAL         
};
new const missionDescSecret[mission_secret_TOTAL][4][] = {

	  {"Fresh Start",	"Reset your level while holding a Glock.",							"1",		""}	// 1
	,{"Opener",	 	"Open %d crates",								"20",		""}	// 2			
	,{"Rich Kid",	 	"Get %d nuggets by picking up yellow nuggets",					"3000",		""}	// 3			
	,{"Cheater",	 	"Write %d messages with less than 30 FPS",				"10",		""}	// 4			
	,{"Lucky One",	"Pick up %d black nuggets",							"300",		""}	// 5			
	,{"Easygoing",	 	"Get %d coins as rewards",							"15",		""}	// 6			
	,{"Feeling Blue",	"Pick up a blue nugget with 0 nuggets",					"1",		""}	// 7			
	,{"Grenadier",	 	"Buy a grenade (freeze/fire/push) during the round %d/1 times",	"5",		""}	// 8			
	,{"True Colors",	 	"Set the HUD color to ( red - 1, green - 1, blue - 1 )",		"1",		""}	// 9			
	,{"Champ",	 	"Reach the top level with the Glock",						"1",		""}	// 10			
};	
//  addSecretMission(id, mission_secret_MASTER, 1)

new const missionSecretAward[mission_secret_TOTAL][] = {
	
	  { NUGGET,	3500}	// 1
	,{ EXP,		750}	// 2
	,{ VIP,		96}	// 3
	,{ LUZACZKI,	35}	// 4
	,{ VIP,		720} 	// 5
	,{ NUGGET,	1800}	// 6
	,{ NUGGET,	2000}	// 7
	,{ EXP,		750}	// 8
	,{ VIP,		48}	// 9
	,{ EXP,		2000}	// 10

};

enum { MISSION_MENU_BASIC, MISSION_MENU_SECRET, MISSION_MENU_PRO };
new missionMenu[33];
new isMisisonMenu[33];
new const userMission[33][mission_TOTAL];
new const userMissionSecret[33][mission_secret_TOTAL];
new userFirstDeathHuman;

enum{	pro_DAMAGEFIELD = 0, pro_TIMEEFIELD,pro_BETON, pro_HIN, pro_DRACULA, pro_BEAR, pro_JELLY, pro_LARGEAMMO, pro_ECOBOX,
	pro_CAT, pro_TARGET, pro_ICE, pro_ICEFIRE, pro_MAGICFIRE, pro_FIRE, pro_RADIO, pro_POISON,pro_PAKER, pro_DEATH, pro_LAPCZYWIEC,
	pro_TRUPOSZ, pro_TORPEDE, pro_CASE, pro_MINER, TOTAL_PRO
};

new const proDesc[TOTAL_PRO][5][] = {
	   {"Electric Fence", 		"Do 10,000 damage with the electric stand", 				"1", 	"The stand does 40 more damage",		"10000"}
	 ,{"Electroshock", 			"Kill 100 zombies with the electric stand", 				"1", 	"Lasts 2 s longer",				"100"}
	 ,{"Concrete Skin", 			"Buy 20 first aid kits", 						"1", 	"+10 HP at the start as a Medic",			"20"}
	 ,{"Hin Han Health", 			"Heal teammates by 4000 HP", 						"1", 	"+25 HP of healing",				"4000"}
	 ,{"Rabies", 			"Set off Dracula 100 times", 						"1", 	"Lasts 2 s longer",				"100"}
	 ,{"Bear Trap", 			"Set a trap 100 times", 						"1", 	"Slows 2 s longer",				"100"}
	 ,{"Jelly", 			"Slow 50 zombies", 							"1",	"+1% slowing chance as a Hunter",		"50"}
	 ,{"Large Ammo", 			"Hand out 400 rounds of ammo", 							"1", 	"Gives you 2 rounds, not 1",		"400"}
	 ,{"Eco Box", 				"Set up the station 75 times", 						"1", 	"The station stands 5 s longer",			"75"}
	 ,{"CAT", 				"Push back 600 zombies", 							"1", 	"Pushes 50 further",			"600"}
	 ,{"Aim, Fire", 				"Use 100% HS 30 times", 						"1", 	"100% HS lasts 3 s longer",			"30"}
	 ,{"Ice Shard", 			"Kill 200 zombies with the ice ball", 					"1", 	"+50 damage and a second more frozen",	"200"}
	 ,{"Blizzard", 			"Do 30,000 damage with the ice ball", 					"1", 	"A second ball follows a second later",		"30000"}
	 ,{"Magic Fire", 			"Kill 200 zombies with the fireball", 					"1", 	"The fireball does 100 more damage",			"200"}
	 ,{"It's ON FIRE!", 				"Do 30,000 damage with the fireball", 					"1", 	"A second ball follows a second later",		"30000"}
	 ,{"Radio", 				"Do 10,000 damage with the poison vial", 				"1", 	"The vial does 100 more damage",			"10000"}
	 ,{"Rat Poison", 				"Poison builders 25 times", 						"1", 	"The poison does 2 more damage",			"25"}
	 ,{"Muscles", 				"Block 25,000 damage as the Demon", 					"1", 	"Takes 10% less damage",			"25000"}
	 ,{"Close to Death", 			"Kill 15 builders with Death's power", 			"1", 	"+3% chance to kill at once",		"15"}
	 ,{"Greedy", 			"Get 5,000 nuggets from zombies as a Builder", 			"1", 	"+ 5 to 10 nuggets for a kill as a Builder","5000"}
	 ,{"Ouuuuu", 				"Kill 300 zombies with the Deadman's power on", 				"1", 	"Lasts 1 s longer",			"300"}
	 ,{"Detonate", 				"Blow up 50 rockets",			 			"1", 	"The rocket does 100 more damage",			"50"}
	 ,{"Mine, Mine", 				"Pick up 25 crates as a Seeker", 				"1", 	"+0.5% chance of a crate with this class",	"25"}
	 ,{"Dig Dig", 				"Get 500 extra nuggets with rapid fire on", 	"1", 	"10% faster rapid fire",			"500"}
};

new userPro[33][TOTAL_PRO];
new userProSelected[33];
new const teamNames[4][2][]={
	{"...",			"..."},
	{"\yZombie\r",		"Zombie"},
	{"\wBuilders\r",	"Builders"},
	{"Spect",		"Spect"}
};

enum _:enumLogs { LOG_ERROR, LOG_SMS, LOG_TRANSFER, LOG_AWARD, LOG_ACCOUNT, LOG_MISSION, LOG_CLASS, LOG_MUTE, LOG_AFK, LOG_CAVE, LOG_CONNECT, LOG_CHAT, LOG_COSTUME, LOG_WARNING, LOG_CLAN, LOG_ADMIN }

new foldersLogs[enumLogs][] = {
	  "error"
	,"sms"
	,"transfer"
	,"award"
	,"account"
	,"mission"
	,"class"
	,"mute"
	,"afk"
	,"cave"
	,"connect"
	,"chat"
	,"costume"
	,"warnings"
	,"clan"
	,"admin"
};


new userLastDay[33];



#define MAXCOLORS 12
new const Float:colorAmount[MAXCOLORS][4] = {
	  {155.0, 	032.0, 	032.0,		170.0}
	,{055.0, 	000.0, 	000.0,		200.0}
	,{000.0, 	150.0, 	000.0,		170.0}
	,{000.0, 	050.0, 	000.0,		200.0}
	,{000.0, 	000.0, 	190.0,		130.0}
	,{000.0, 	000.0, 	125.0,		200.0}
	,{255.0, 	255.0, 	025.0,		170.0}
	,{255.0,	102.0, 	204.0,		170.0}
	,{045.0,	000.0,	135.0,		140.0}
	,{030.0,	000.0,	100.0,		200.0}
	,{001.0, 	001.0, 	001.0,		170.0}
	,{255.0, 	255.0, 	255.0,		170.0}

};
new const colorName[MAXCOLORS][] = {
	"Light red",
	"Red",
	"Light green",
	"Green",
	"Light blue",
	"Blue",
	"Yellow",
	"Pink",
	"Light purple",
	"Purple",
	"Black",
	"White"
	
};


new Handle:sql, Handle:connection, bool:sqlConnected;

new userKills[33];
new userDeaths[33];
new userPoints[33];
new userAcceptRestore[33];


enum _:clanInfo { CLAN_ID, CLAN_LEVEL, CLAN_POINTS, CLAN_NUGGET,CLAN_KILLS, CLAN_MEMBERS, Trie:CLAN_STATUS, CLAN_NAME[64] , CLAN_HEALTH, CLAN_DAMAGECLASS, CLAN_DAMAGEPLAYER, CLAN_CRITIC,CLAN_COOLDOWN,CLAN_EXPDROP, CLAN_NUGGETDROP, CLAN_INFO[64], CLAN_MOTD[20], CLAN_UPGRADETIME};
enum _:statusInfo { STATUS_NONE, STATUS_MEMBER, STATUS_DEPUTY, STATUS_LEADER };

new chosenName[33][64], clan[33], chosenId[33], chosenFlag[33], Array:bbClans;
new bool:pageClan[33];
new userClanSend[33];

enum {     SYMBOL_DOT = 0, SYMBOL_LINE, SYMBOL_PERMILLE, SYMBOL_CROSS, SYMBOL_APOSTROPHE, SYMBOL_R_ARROW,  SYMBOL_L_ARROW, SYMBOL_DL_ARROW, SYMBOL_DR_ARROW, SYMBOL_X, SYMBOL_CIRCLE_C,
	SYMBOL_CIRCLE_R, SYMBOL_SMALL_DOT,SYMBOL_EMPTY_DOT, SYMBOL_LINE_CURVE,SYMBOL_VERTICAL_LINE, SYMBOL_SQUARE_X, SYMBOL_DOLAR, SYMBOL_PILCROW,
	SYMBOL_SMALL_A, SYMBOL_SMALL_C, SYMBOL_SMALL_E, SYMBOL_SMALL_L, SYMBOL_SMALL_N, SYMBOL_SMALL_O, SYMBOL_SMALL_S, SYMBOL_SMALL_X, SYMBOL_SMALL_Z, 
	SYMBOL_LARGE_A, SYMBOL_LARGE_C, SYMBOL_LARGE_E, SYMBOL_LARGE_L, SYMBOL_LARGE_N, SYMBOL_LARGE_O, SYMBOL_LARGE_S, SYMBOL_LARGE_X, SYMBOL_LARGE_Z, SYMBOL_BB, TOTAL_SYMBOL_CUSTOM
};

new const symbolsCustom[TOTAL_SYMBOL_CUSTOM][] = {
	  "^xe2^x80^xa2"		// �		SYMBOL_DOT
	,"^xe2^x80^x93"		// �		SYMBOL_LINE
	,"^xe2^x80^xb0"		// � 		SYMBOL_PERMILLE
	,"^xe2^x80^xa0"		// �		SYMBOL_CROSS	
	,"^xe2^x80^x9c"		// �		SYMBOL_APOSTROPHE
	,"^xe2^x80^xaba"	// �		SYMBOL_R_ARROW   
	,"^xe2^x80^xab9"	// �		SYMBOL_L_ARROW
	,"^xc2^xab"		// �		SYMBOL_DL_ARROW
	,"^xc2^xbb"		// �		SYMBOL_DR_ARROW
	,"^xc3^x97"		// �		SYMBOL_X
	,"^xc2^xa9"		// � 		SYMBOL_CIRCLE_C
	,"^xc2^xae"		// � 		SYMBOL_CIRCLE_R
	,"^xc2^xb7"		// �		SYMBOL_SMALL_DOT
	,"^xc2^xb0"		// �		SYMBOL_EMPTY_DOT
	,"^xc2^xac"		// �		SYMBOL_LINE_CURVE
	,"^xc2^xa6"		// �		SYMBOL_VERTICAL_LINE
	,"^xc2^xa4"		// �		SYMBOL_SQUARE_X
	,"^xc2^xa7"		// �		SYMBOL_DOLAR
	,"^xc2^xb6"		// �		SYMBOL_PILCROW
	
	,"^xc4^x85"		// �		SYMBOL_SMALL_A
	,"^xc4^x87"		// �		SYMBOL_SMALL_C
	,"^xc4^x99"		// �		SYMBOL_SMALL_E
	,"^xc5^x82"		// �		SYMBOL_SMALL_L
	,"^xc5^x84"		// �		SYMBOL_SMALL_N
	,"^xc3^xb3"		// �		SYMBOL_SMALL_O
	,"^xc5^x9b"		// �		SYMBOL_SMALL_S
	,"^xc5^xba"		// �		SYMBOL_SMALL_X
	,"^xc5^xbc"		// �		SYMBOL_SMALL_Z
	
	,"^xc4^x84"		// �		SYMBOL_LARGE_A
	,"^xc4^x86"		// �		SYMBOL_LARGE_C
	,"^xc4^x98"		// �		SYMBOL_LARGE_E
	,"^xc5^x81"		// �		SYMBOL_LARGE_L
	,"^xc5^x83"		// �		SYMBOL_LARGE_N
	,"^xc3^x93"		// �		SYMBOL_LARGE_O
	,"^xc5^x9a"		// �		SYMBOL_LARGE_S
	,"^xc5^xb9"		// �		SYMBOL_LARGE_X
	,"^xc5^xbb"		// �		SYMBOL_LARGE_Z
	,"^x5c^x79^xe2^x80^x94^x5c^x64^x20^x62^x79^x5c^x72^x20 \
		^x4b^x6f^x52^x72^x4e^x69^x4b^x5c^x79^x20^xe2^x80^x94"
};

#define MAXNUGGETSFLOOR 100


enum { RED_NUGGET,  GREEN_NUGGET, YELLOW_NUGGET, BLUE_NUGGET, PINK_NUGGET, BLACK_NUGGET, TOTAL_NUGET};

new const Float:delayEffectNugget[] ={ 0.75, 0.7, 0.1, 0.2, 0.2, 1.0 };
new listNuggetOnFloor[MAXNUGGETSFLOOR];

new const modelNuggetDrop[] 	= 	"models/basebuildervt/brylka.mdl";


#define MAXCASESFLOOR 15
new listCaseOnFloor[MAXCASESFLOOR];

new bool:userPressOpen[33];

new const caseClass[] 	= 	"casesClass";
new const caseModel[] 	= 	"models/basebuildervt/chest.mdl";


new const colorNugget[TOTAL_NUGET][3] = {
	  { 255, 0 ,     4 }
	,{ 10,   255 , 22 }
	,{ 255, 242 , 0 }
	,{ 35,   163 , 255 }
	,{ 255, 0 ,     144 }
	,{ 255, 255, 255 }
};

enum { CREATE_CASE_PLAYER, Float:CREATE_CASE_ORIGIN[3], CREATE_CASE_TYPE,bool:CREATE_CASE_TIME, CREATE_CASE_TOTAL };
new caseCreate[33][CREATE_CASE_TOTAL];


new bool:userLoadVault[33];

new userChristmasStart[33];
new userChristmasMission[33];
new userChristmasType[33];
new userSelectHat[33];
new userSelectNewHat[33];
new userHat[33][4];


	#if defined CHRISTMAS_ADDON

		new firstDayDecember  =  1634943626;//1606777200;//1606780800;
		new const timePlayChristmas[] = {  15,14,12,17,14,18,9,16,14,17,18,17,17,16,16,16,16,15,18,19,16,15};
		new randomSoundChristmas;
		new configFile[128];
		
	#endif
	
	new menuPage[33][2];
	
	#define ALLFILEMODELS 4
	new const modelsCostumes[ALLFILEMODELS][3][] = {
		// NAME						| FIRT SEQ	| LAST SEQ
		{ "models/basebuildervt/ch_c1.mdl", 	"0", 		"48" },
		{ "models/basebuildervt/ch_c2.mdl", 	"49", 		"67" },
		{ "models/basebuildervt/ch_c3.mdl", 	"68", 		"91" },
		{ "models/basebuildervt/ch_c4.mdl", 	"92", 		"97" }
	};
	enum { 	
		CH_KILL1 = 0,		// 1
		CH_PICKUP,		// 2
		CH_FIRST,		// 3
		CH_BUILDER,		// 4
		CH_CHEST,		// 5
		CH_RANK,		// 6
		CH_WEAPON1,		// 7
		CH_KILL2,		// 8
		CH_DEATH,		// 9
		CH_KILL3,		// 10
		CH_GLOCK,		// 11
		CH_POWER,		// 12
		CH_SPEEDZOMBIE,		// 13
		CH_BLACKNUGGET,		// 14
		CH_HEAL,		// 15
		CH_SECOND,		// 16
		CH_CLASS,		// 17
		CH_GREENSCHROOM, 	// 18
		CH_POINTSCHROOM,	// 19
		CH_GRANADE,		// 20
		CH_GOLDSCHROOM,		// 21
		CH_CLASSICZOMBIE,	// 22
		CH_DROPCHEST,		// 23
		CH_PICKUPGOLD,		// 24
		CH_SECRET,		// 25
		CH_POISON,		// 26
		CH_ROUND,		// 27
		CH_DMG,			// 28
		CH_KILL4,		// 29
		CH_THREE,		// 30
		CH_WEAPON2,		// 31
		
	
	CHRISTMAS_TOTAL_MISSION
	};
	
	#if defined CHRISTMAS_ADDON
		
		new countDeath;

		new const christmasMission[CHRISTMAS_TOTAL_MISSION][2][] = {
			  { "Kill 100 zombies", 				"100" }	// 1
			,{ "Pick up 500 nuggets", 			"500" }	// 2
			,{ "Be the first to die 20 times", 		"20" }	// 3
			,{ "Kill 30 builders",			"30" }	// 4
			,{ "Pick up 2 crates",				"2" }	// 5
			,{ "Get 700 points ( TOP/RANK ) ", 		"700" } 	// 6		// AUREOLA
			,{ "Take a gun 20 times",			"20" }	// 7
			,{ "Kill 160 zombies", 				"160" }	// 8
			,{ "Die 70 times", 				"70" }	// 9
			,{ "Kill 150 zombies", 				"150" }	// 10
			,{ "Kill 100 players with the Glock", 			"100" }	// 11		
			,{ "Use your power 20 times", 				"20" }	// 12
			,{ "Kill 40 fast zombies", 			"40" }	// 13
			,{ "Pick up 10 black nuggets",			"10" }	// 14
			,{ "Buy 20 first aid kits", 				"20" }	// 15		// NIEDZWIEDZ
			,{ "Be the second to die 10 times",		"10"}	// 16
			,{ "Buy any class",			"1"}	// 17
			,{ "Shoot 100 green mushrooms", 		"100" }	// 18
			,{ "Score 50 at the mushrooms 5 times",	"5" }	// 19
			,{ "Buy a grenade 20 times ( any )", 		"20" }	// 20
			,{ "Shoot 30 golden mushrooms",		"30" }	// 21		// SKARPETA
			,{ "Die 100 times as a classic zombie",	"100" }	// 22
			,{ "Find 5 crates",		 		"5" }	// 23
			,{ "Get 400 golden nuggets",		 	"400" }	// 24
			,{ "Only a few know this one",		 "1" }	// 25
			,{ "Poison 20 builders",			 "20" }	// 26
			,{ "Play 15 rounds",				 "15" }	// 27
			,{ "Do 50,000 damage",			 "50000" }// 28
			,{ "Kill 200 zombies", 				"200" }	// 29
			,{ "Be the third to die 10 times",		"10"}	// 30
			,{ "Take a gun 30 times",			"30" }	// 31		// PINGWIN NA PLECACH
			
		};
	#endif
	
	enum { 	
		HAT_AUREOLA = 0,
		HAT_USZYKOTA,
		HAT_ROGIDIABLA,
		HAT_NIEDZWIEDZ,
		HAT_ALICE,
		HAT_CHINSKIKAPELUSZ,
		HAT_EGIPSKACZAPKA,
		HAT_DYNIA,
		HAT_BALWAN,
		HAT_CIASTKO,
		HAT_USZYSWINI,
		HAT_USZYPANDY,
		HAT_BAZZI,
		HAT_DAO,
		HAT_WIEWIORKA,
		HAT_INDIAN, 
		HAT_BUZIAINDIANA,
		HAT_DINO,
		HAT_ROSLINA,
		HAT_MROCZNYHELM,
		HAT_UROCZYHELM,
		HAT_SKRZYDLADIABLA,
		HAT_MASYWNYHELM,
		HAT_ZLOTYHELM,
		HAT_AFRO, 
		HAT_WLOSYKOBIETY, 
		HAT_PRZEBITEJABKO, 
		HAT_WAS, 
		HAT_OKULARY,
		HAT_BOXER, 
		HAT_SUPERHERO,
		HAT_ZOMBIE, 
		HAT_JACKMACK, 
		HAT_BOMBY, 
		HAT_MASYWNEROGI, 
		HAT_USZYKROLIKA, 
		HAT_MOTYL, 
		HAT_KURA, 
		HAT_SZERYF, 
		HAT_BANDYTA, 
		HAT_MASKADONURKOWANIA, 
		HAT_REKIN, 
		HAT_KAPELUSZ, 
		HAT_WIANEKKWIATOW,
		HAT_OSMIORNICA, 
		HAT_GOOGLE, 
		HAT_MLOTYTHORA, 
		HAT_CYLINDER, 
		HAT_WIANEKZKWIATAMI,
		HAT_JASNESKRZYDLA, 
		HAT_RYBANAPLECACH, 
		HAT_SKRZYDLAMROCZNEGO, 
		HAT_PINGWINNAPLECACH, 
		HAT_MUMIANAPLECACH, 
		HAT_DUCHNAPLECACH,
		HAT_SWIATECZNASKARPETA,
		HAT_WIDELEC, 
		HAT_PANDANAPLECACH, 
		HAT_ZOLADZ, 
		HAT_KLUCZ,
		HAT_CHINSIKEFLAGI, 
		HAT_TARCZAINDIANSKA, 
		HAT_DINONAPLECACH, 
		HAT_CZARNESKRZYDLA, 
		HAT_MANDARYNKA, 
		HAT_FENIKSOWESKRZYDLA, 
		HAT_OKRAGLATARCZA,
		HAT_ANIELSKIESKRZYDLA, 
		HAT_SMOCZESKRZYDLA, 
		HAT_ZLOTATARCZA, 
		HAT_TARCZAZPUNKTEM, 
		HAT_LASKA, 
		HAT_MIKROFON, 
		HAT_PLECAKSUPERHERO, 
		HAT_SKORUPAZMACKAMI, 
		HAT_SKORUMAZKOLCAMI, 
		HAT_SKRZYDLAMECHANICZNE, 
		HAT_SKRZYDLACMY,
		HAT_ZAMARZNIETAMACZUGA, 
		HAT_PLECAKRAKIETOWY, 
		HAT_TYTAN, 
		HAT_SKRZYDLAANGRY, 
		HAT_PLECAKWOJSKOWY, 
		HAT_SKRZYDLAMOTYLA, 
		HAT_TOMAHAWK, 
		HAT_KACZKARATUNKOWA, 
		HAT_PODUSZKA, 
		HAT_LATAJACYKOTEK, 
		HAT_LATAJACYPOKEMON,
		HAT_LATAJACYDUSZEK, 
		HAT_PLECAKODRZUTOWY, 
		HAT_SIEKIERANAPLECACH, 
		HAT_TYGRYSIATARCZA, 
		HAT_INDIANSKIPLECAK, 
		HAT_DESKALATAJACA, 
		HAT_SKRZYDLAROBOTA, 
		HAT_LATAJACAKOSTKA, 
		HAT_LATAJACYROBOCIK, 
		
	MAXHAT // 98
	};
	
	
		
	new const costumesNames[MAXHAT][2][] = {
	
		  { "Halo", 			"Luck | nuggets worth 1.5x as much" }
		,{"Cat ears",			"" }
		,{"Devil horns",		"" }
		,{"Bear",			"Damage | +5% DMG" }
		,{"Alice",			"" }
		,{"Chinese hat",		"" }
		,{"Egyptian skull",		"" }
		,{"Pumpkin",			"" }
		,{"Snowman",			"Grenade | 3% chance of a freeze grenade after killing a zombie" }
		,{"Cake",			"" }
		,{"Pig ears",			"" }
		,{"Panda ears",			"" }
		,{"Bazzi",			"" }
		,{"Dao",			"" }
		,{"Squirrel",			"" }
		,{"Indian",			"" }
		,{"Indian face",		"" }
		,{"Dino",			"" }
		,{"Plant",			"" }
		,{"Dark helmet",		"" }
		,{"Cute helmet",		"" }
		,{"Devil wings",		"" }
		,{"Massive helmet",		"" }
		,{"Golden helmet",			"" }
		,{"Afro",			"" }
		,{"Long hair",		"" }
		,{"Apple with an arrow",		"" }
		,{"Mustache",			"" }
		,{"Glasses <3",			"" }
		,{"Boxer",			"" }
		,{"SuperHero",			"" }
		,{"Zombie",			"" }
		,{"JackMask",			"" }
		,{"Bombs",			"" }
		,{"Massive horns",		"" }
		,{"Rabbit ears",		"" }
		,{"Butterfly",			"" }
		,{"Chicken",			"" }
		,{"Sheriff",			"" }
		,{"Bandit",			"" }
		,{"Diving mask",	"" }
		,{"Shark",			"" }
		,{"Hat",			"" }
		,{"Flower crown",		"" }
		,{"Octopus",			"" }
		,{"Ski goggles",		"" }
		,{"Thor's hammers",		"" }
		,{"Top hat",			"" }
		,{"Flower wreath",		"" }
		,{"Bright wings",		"" }
		,{"Fish backpack",		"" }
		,{"Dark wings",		"" }
		,{"Penguin backpack",		"Freezing | +2% chance to freeze" }
		,{"Mummy backpack",		"" }
		,{"Ghost backpack",		"" }
		,{"Christmas stocking",	"Freezing | +1% chance to freeze" }
		,{"Fork",			"" }
		,{"Panda backpack",		"" }
		,{"Acorn",			"" }
		,{"Key",			"" }
		,{"Chinese flags",		"" }
		,{"Indian shield",		"" }
		,{"Dino backpack",		"" }
		,{"Black wings",		"" }
		,{"Tangerine",			"" }
		,{"Phoenix wings",		"" }
		,{"Round shield",		"" }
		,{"Angel wings",		"" }
		,{"Dragon wings",		"" }
		,{"Golden shield",		"" }
		,{"Shield with a dot",		"" }
		,{"Cane",			"" }
		,{"Microphone",			"" }
		,{"SuperHero backpack",		"" }
		,{"Shell with tentacles",		"" }
		,{"Shell with spikes",		"" }
		,{"Mechanical wings",	"" }
		,{"Moth wings",		"" }
		,{"Frozen club",	"" }
		,{"Rocket backpack",		"" }
		,{"Titan",			"" }
		,{"Angry wings",		"" }
		,{"Army backpack",		"" }
		,{"Butterfly wings",		"" }
		,{"Tomahawk",			"" }
		,{"Rubber duck",		"" }
		,{"Pillow",			"" }
		,{"Flying kitten",		"" }
		,{"Flying Pokemon",		"" }
		,{"Flying ghost",		"" }
		,{"Jetpack",		"" }
		,{"Axe backpack",		"" }
		,{"Tiger shield",		"" }
		,{"Indian backpack",		"" }
		,{"Hoverboard",		"" }
		,{"Robot wings",		"" }
		,{"Flying cube",		"" }
		,{"Flying robot",		"" }
	
	};
	new selectHat[33][MAXHAT];

	
	
enum { PRICE_DEATH, PRICE_CLASS, bool:PRICE_GOD, PRICE_TIME, bool:PRICE_START, bool:PRICE_BUYGOD, bool:PRICE_LOST,  PRICE_TOTAL }
new userDeathPrice[33][PRICE_TOTAL];

new Float:bonusExpTeam;

#define MAXLEN 64
#define MAXWAR 15
	
new userWarningName[33][MAXLEN], userWarningTime[33][MAXLEN], userWarningMap[33][MAXLEN];
new userWarningPlayer[33][MAXLEN];
new userWarningAdmin[33][MAXLEN];
new userWarningAmount[33];
new userWarningInfo[33];
new userWarningMenu[33][33];
new userWarningItem[33];

new userWarningHudTime[33];
new userWarningHudInfo[33][MAXLEN];
new userWarningAccept[33];
new bool:userWarningHudStart[33];
new userWarningHudTarget[33];

new userViewClan[33][33];
new userViewClanInfo[33];

enum { UP_ZM_HEALTH, UP_ZM_SPEED, UP_ZM_REDUCTION, UM_ZM_TOTAL}

new userZombie[33][class_TOTAL][UM_ZM_TOTAL];

new const upgradeClasses[class_TOTAL][9][] = {
	// ADD HEALTH		| ADD SPEED	| ADD REDUCTION	| MAX HEALTH	| MAX SPEED	| MAX REDUCTION		| COST HEALTH	| COST SPEED	| COST REDUCTION			
	  {"25",			"5",		"0.5",		"10",        	"15",        	"10",                		"25",        	"35",        	"30"}            // Klasyczne
	,{"35",			"6",		"0.8",		"15",       	"15",        	"10",                		"40",        	"60",        	"50"}            // Szybkie
	,{"50",			"8",		"0.3",		"25",        	"15",        	"10",                		"40",        	"30",        	"30"}            // Grube
	,{"45",			"9",		"0.2",		"25",        	"15",        	"10",                		"40",        	"30",        	"30"}            // Tank
	,{"40",			"5",		"0.3",		"15",        	"15",        	"10",                		"40",        	"30",        	"30"}            // Dracula
	,{"50",			"6",		"0.6",		"15",        	"15",        	"10",                		"40",        	"45",        	"45"}            // Balwan
	,{"60",			"5",		"0.6",		"15",        	"15",        	"10",               	 	"45",        	"45",        	"45"}            // Plomyk
	,{"40",			"4",		"0.3",		"15",       	"15",        	"10",                		"50",       	"25",        	"35"}            // Pielegniarka
	,{"55",			"5",		"0.5",		"15",        	"15",        	"10",                		"40",       	"30",        	"45"}            // Truciciel
	,{"60",			"6",		"0.6",		"15",        	"15",        	"10",                		"50",        	"50",        	"45"}            // Smierc
	,{"30",			"8",		"0.4",		"15",        	"15",        	"10",                		"45",        	"60",        	"35"}            // Terminator
	,{"35",			"6",		"0.3",		"20",        	"15",        	"10",                		"30",        	"40",        	"60"}            // Demon

};

enum _:allCvars {
	cvarNightMultiplyEnable,
	cvarNightMultiplyTo,
	cvarNightMultiplyFrom,
	Float:cvarNightMultiply,
	Float:cvarDropPercentCase,
	Float:cvarExpForWillSurvive,
	Float:cvarExpForWillSurviveVip,
	cvarNuggetForWillSurvive,
	cvarNuggetForWillSurviveVip,
	cvarHelpMaxCount,
	cvarHelpEnable,
	cvarMoveMaxBlock,
	cvarMoveMaxBlockVip,
	cvarClansCostNugget,
	cvarClansCostLevel,
	cvarClansCostLuzaczki,
	cvarClansStartMember,
	cvarClansLevelMax,
	cvarClansLevelCost,
	cvarClansLevelCostNext,
	cvarClansLevelKill,
	cvarClansLevelKillNext,
	cvarClansLevelTimeUpgrade,
	cvarClansUpgradeExp,
	cvarClansUpgradeNugget,
	cvarClansUpgradeHealth,
	cvarClansUpgradeCritic,
	cvarClansUpgradeDamagePlayer,
	cvarClansUpgradeDamageClass,
	cvarClansUpgradeCoolDown,
	cvarClansRestore,
	cvarSchroomFrom,
	cvarSchroomTo,
	cvarSchroomPlayers,
	cvarPointToDeaths,
	cvarPointToKills,
	cvarMoveMaxBlockSVip,
	Float:cvarExpForWillSurviveSVip,
	cvarNuggetForWillSurviveSVip,
	cvarLimitFPS,
	Float:cvarAdsTime,
};
new bbCvar[allCvars];
enum _:allForward{
	forwardSpawned,
	forwardNewRound,
	forwardStartRound,
	forwardRestartRound,
	forwardEndRound,
	forwardEndGame,
	forwardStartGame,
	forwardStartPrep,
	forwardStartBuild,
	forwardStartRelease
};
new bbForward[allForward];

new userButtonAfk[33];

new oldMessage[33][124];

new Trie:userMutes[33];

new Array:lastPlayerName;
new Array:lastPlayerTime;


new userBarHp[33];
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
