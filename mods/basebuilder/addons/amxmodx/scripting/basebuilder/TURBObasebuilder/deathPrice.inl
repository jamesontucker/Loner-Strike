#include <	amxmodx		>
#include <	amxmisc		>
#include <	cstrike		>
#include <	fun		>
#include <	fakemeta	>
#include <	fakemeta_util	>
#include <	engine		>
#include <	csx		>


public resetPriceDefault(id){
	userDeathPrice[id][PRICE_DEATH] = 0;
	userDeathPrice[id][PRICE_CLASS] = class_TOTAL;
	userDeathPrice[id][PRICE_GOD] = false;
	userDeathPrice[id][PRICE_TIME] = 0;
	userDeathPrice[id][PRICE_BUYGOD] = false;
	userDeathPrice[id][PRICE_LOST] = false;	
	userDeathPrice[id][PRICE_START] = false;
}
public deathPriceMenu(id){
	
	if(!is_user_connected(id)) return;
	
	if(get_user_team(id) != USER_HUMAN){
		chatPrint(id, PREFIX_LINE, "You have to be a builder to put a price on your life!");
		return;
	}	
	if(!gameTime){
		chatPrint(id, PREFIX_LINE, "Only during the round!");
		return;
	}	
	if(userDeathPrice[id][PRICE_LOST]){
		chatPrint(id, PREFIX_LINE, "Next round! You died!");
		return;
	}	
	if(userDeathPrice[id][PRICE_START]){
		chatPrint(id, PREFIX_LINE, "You already have a price on your life this round!");
		new gText[160], iLen = 0;
	
		iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 %s nuggets^4 |", formatNumber(userDeathPrice[id][PRICE_DEATH]));
		iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 %s^4 |", !userDeathPrice[id][PRICE_GOD] ? "God spots not allowed" : "God spots allowed");
		if(userDeathPrice[id][PRICE_CLASS] == class_TOTAL)
			iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 All zombies^4 |");
		else iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 Zombie: %s^4 |", classesZombies[userDeathPrice[id][PRICE_CLASS]][0]);
		if(userDeathPrice[id][PRICE_TIME] == 0)
			iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 Time: whole round");
		else iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 Time: %d:%s%d",userDeathPrice[id][PRICE_TIME]/60, (userDeathPrice[id][PRICE_TIME]%60 < 10 ? "0" : ""), userDeathPrice[id][PRICE_TIME]%60);
			
		chatPrint(id, PREFIX_LINE, "%s",gText);
		return;
	}	
	new menu = menu_create("\r[BaseBuilder]\y A price on your life!^n\r*\d If you leave before it's over, you lose the nuggets!", "deathPriceMenu_2");
	
	if(userDeathPrice[id][PRICE_DEATH] == 0)
	menu_additem(menu, "\yPrice:\d type how much");
	else if(userDeathPrice[id][PRICE_DEATH] > userNugget[id])
		menu_additem(menu, formatm("\yPrice:\w %s nuggets\r ( You don't have that many! )", formatNumber(userDeathPrice[id][PRICE_DEATH])));
	else menu_additem(menu, formatm("\yPrice:\w %s nuggets", formatNumber(userDeathPrice[id][PRICE_DEATH])));
	
	if(userDeathPrice[id][PRICE_CLASS] == class_TOTAL)
		menu_additem(menu, "\yWhich zombies:\r All");
	else menu_additem(menu, formatm("\yWhich zombies:\w %s", classesZombies[userDeathPrice[id][PRICE_CLASS]][0]));
	
	menu_additem(menu, formatm("\yGod spots:\w %s", !userDeathPrice[id][PRICE_GOD] ? "Not allowed" : "Allowed"));
	
	if(userDeathPrice[id][PRICE_TIME] == 0)
		menu_additem(menu, "\yHow long:\r Whole round^n");
	else if(userDeathPrice[id][PRICE_TIME] > gTime)
		menu_additem(menu, formatm("\yHow long:\w %d:%s%d\r ( That time is past, change it! )^n",userDeathPrice[id][PRICE_TIME]/60, (userDeathPrice[id][PRICE_TIME]%60 < 10 ? "0" : ""), userDeathPrice[id][PRICE_TIME]%60));
	else menu_additem(menu, formatm("\yHow long:\w %d:%s%d^n",userDeathPrice[id][PRICE_TIME]/60, (userDeathPrice[id][PRICE_TIME]%60 < 10 ? "0" : ""), userDeathPrice[id][PRICE_TIME]%60));
	
	menu_additem(menu, "\rCONFIRM");
	
	menu_display(id, menu, 0);
}
public deathPriceMenu_2(id, menu, item){
	
	if(item == MENU_EXIT){
		menu_destroy(menu);
		return;
	}
	switch(item){
		case 0: cmd_execute(id, "messagemode Price_in_nuggets");
		case 1:{
			if (++userDeathPrice[id][PRICE_CLASS] >= sizeof(classesZombies)+1) {
				userDeathPrice[id][PRICE_CLASS] = 0;
			}
		}
		case 2:{
			userDeathPrice[id][PRICE_GOD] =! userDeathPrice[id][PRICE_GOD];
		}
		case 3: cmd_execute(id, "messagemode How_long");
		case 4:{
			
			if(userDeathPrice[id][PRICE_DEATH] == 0){
				chatPrint(id, PREFIX_LINE, "Type how much to pay!");
			} else if(userDeathPrice[id][PRICE_DEATH] > userNugget[id]){
				chatPrint(id, PREFIX_LINE, "You don't have that many nuggets!");
			} else if(userDeathPrice[id][PRICE_TIME] > gTime) {
				chatPrint(id, PREFIX_LINE, "Change the time! The round ends before that!");
			} else {
				userNugget[id] -= userDeathPrice[id][PRICE_DEATH];
				userDeathPrice[id][PRICE_START] = true;
				
				new gText[157], iLen = 0;
				
				chatPrint(0, PREFIX_LINE, "Player^4 %s^3 has put a price on their life!", userName[id]);
				
				iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 %s nuggets^4 |", formatNumber(userDeathPrice[id][PRICE_DEATH]));
				iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 %s^4 |", !userDeathPrice[id][PRICE_GOD] ? "God spots not allowed" : "God spots allowed");
				if(userDeathPrice[id][PRICE_CLASS] == class_TOTAL)
					iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 All zombies^4 |");
				else iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 Zombie: %s^4 |", classesZombies[userDeathPrice[id][PRICE_CLASS]][0]);
				if(userDeathPrice[id][PRICE_TIME] == 0)
					iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 Time: whole round");
				else iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "^3 Time: %d:%s%d",userDeathPrice[id][PRICE_TIME]/60, (userDeathPrice[id][PRICE_TIME]%60 < 10 ? "0" : ""), userDeathPrice[id][PRICE_TIME]%60);
			
				chatPrint(0, PREFIX_LINE, "%s",gText);
				return;
			}
		}
	}
	deathPriceMenu(id);
}

public deathPlayerPrice(attacker, victim){
	if(get_user_team(attacker) == USER_ZOMBIE && get_user_team(victim) == USER_HUMAN){
		if(userDeathPrice[victim][PRICE_START]){
			if((!userDeathPrice[victim][PRICE_GOD]) || (!userDeathPrice[attacker][PRICE_BUYGOD] && userDeathPrice[victim][PRICE_GOD])){
				if((userDeathPrice[victim][PRICE_CLASS] == userClass[attacker]) || (userDeathPrice[victim][PRICE_CLASS] == class_TOTAL)){
					if((userDeathPrice[victim][PRICE_TIME] == 0) || userDeathPrice[victim][PRICE_TIME] < gTime){
						chatPrint(0, PREFIX_LINE, "Well done!^3 %s^1 killed^3 %s^1 and got^3 %s nuggets", userName[attacker], userName[victim], formatNumber(userDeathPrice[victim][PRICE_DEATH]));
						userDeathPrice[victim][PRICE_LOST] = true;
						userNugget[attacker] += userDeathPrice[victim][PRICE_DEATH];
					} else deathPlayerWin(victim);
				} else deathPlayerWin(victim);
			} else deathPlayerWin(victim);
		}
	}
}
public deathPlayerWin(id){
	if(userDeathPrice[id][PRICE_START] && !userDeathPrice[id][PRICE_LOST]){
		userDeathPrice[id][PRICE_LOST] = true;
		userNugget[id] += userDeathPrice[id][PRICE_DEATH];
		chatPrint(id, PREFIX_LINE, "You got back the^3 nuggets^1 you put on your life!");
	}	
}	
public priceDeath(id){
	new szArg[9];
	read_argv(1, szArg, sizeof(szArg));
	remove_quotes(szArg);
	new value = abs(str_to_num(szArg));
	userDeathPrice[id][PRICE_DEATH] = value;
	deathPriceMenu(id);
}
public timeDeath(id){
	new szArg[9];
	read_argv(1, szArg, sizeof(szArg));
	remove_quotes(szArg);
	new value = abs(str_to_num(szArg));
	userDeathPrice[id][PRICE_TIME] = value % gTime;
	deathPriceMenu(id);
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
