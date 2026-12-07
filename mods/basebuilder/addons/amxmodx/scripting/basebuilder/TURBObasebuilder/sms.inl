#include <amxmodx>
#include <amxmisc>
#include <http2>

public smsMainMenu(id){
	
	if( !playerLogged(id) ){
		chatPrint(id, PREFIX_NORMAL, "Log in to use this menu!");
		return PLUGIN_HANDLED;
	}
	
	new gText[512];
	new iLen;
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "Welcome to the shop\r %s", userName[id]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^nTo buy anything here you need coins first.");
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^nYou can also win coins with\y /nagroda.\r Good luck!");
	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n^n\y1.\w Top up your\r coins\w !");		
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\y2.\w Spend your\r coins\w !");	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\y3.\w What you have\w !");
	
	if( isSuperAdmin(id)){
		iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n^n\y6.\w Add\r currency\w!^n");
	}
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\y0.\w Exit");	
	showMenu(id, B1 | B2 | B3 | B6 | B0  , gText, -1, "smsMainMenu"  );
	return PLUGIN_HANDLED;
}
public smsMainMenu_2(id, item){
	switch(item){
		case 0: addCash(id);
		case 1: luzaczkiShop(id);
		case 2: yourBuyService(id);	
		case 5:{
			if(!isSuperAdmin(id)){
				smsMainMenu(id);
				return PLUGIN_CONTINUE;
			}
			addValueMenu(id);
		}
		
	}
	return PLUGIN_CONTINUE;
}
public addValueMenu(id){
	
	if(!is_user_connected(id)) return;
	
	new menu = menu_create("\r[BaseBuilder]\y Add currency", "addValueMenu_2");	
	
	menu_additem(menu, "Add VIP");
	menu_additem(menu, "Add SVIP");
	
	menu_additem(menu, "Add coins");
	menu_additem(menu, "Add nuggets");
	menu_additem(menu, "Add levels");
	menu_additem(menu, "Add play time");
	menu_additem(menu, "Add resets");
	menu_additem(menu, "Add XP");
	menu_additem(menu, "\dReset the reward");
	menu_additem(menu, "Add bones");
	menu_additem(menu, "Crates");
	
	menu_additem(menu, "Add XP for everyone");
	menu_additem(menu, "Add bones for everyone");
	menu_additem(menu, "Add nuggets for everyone");
	menu_additem(menu, "Add VIP for everyone");
	menu_additem(menu, "Add SVIP for everyone");
	
	
	menu_display(id, menu, 0);
}

public addValueMenu_2(id, menu, item){
	if(item == MENU_EXIT){
		menu_destroy(menu);
		return PLUGIN_CONTINUE;
	}
	
	if(!isSuperAdmin(id)) return PLUGIN_CONTINUE;
	
	
	switch(item){
		case 0:{
			userMenuPlayer[id] = MENU_GIVING_VIP;
			choosePlayer(id, 0);
		}
		case 1:{
			userMenuPlayer[id] = MENU_GIVING_SVIP;
			choosePlayer(id, 0);
		}
		case 2:{
			userMenuPlayer[id] = MENU_GIVING_LUZCOIN;
			choosePlayer(id, 0);
		}
		case 3:{
			userMenuPlayer[id] = MENU_GIVING_NUGGET;
			choosePlayer(id, 0);
		}
		case 4:{
			userMenuPlayer[id] = MENU_GIVING_LVL;
			choosePlayer(id, 0);
		}
		case 5:{
			userMenuPlayer[id] = MENU_GIVING_TIME;
			choosePlayer(id, 0);
		}
		case 6:{
			userMenuPlayer[id] = MENU_GIVING_RESET;
			choosePlayer(id, 0);
		}
		case 7:{
			userMenuPlayer[id] = MENU_GIVING_EXP;
			choosePlayer(id, 0);
		}
		case 8:{
			userMenuPlayer[id] = MENU_PLAYER_AWARD;
			choosePlayer(id, 0);
		}
		case 9:{
			userMenuPlayer[id] = MENU_GIVING_BONES;
			choosePlayer(id, 0);
		}
		case 10:{
			menuCreateCase(id);
		}
		case 11:{
			userMenuPlayer[id] = MENU_GIVING_EXP_ALL;
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case 12:{
			userMenuPlayer[id] = MENU_GIVING_BONES_ALL;
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case 13:{
			userMenuPlayer[id] = MENU_GIVING_NUGGET_ALL;
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case 14:{
			userMenuPlayer[id] = MENU_GIVING_VIP_ALL;
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case 15:{
			userMenuPlayer[id] = MENU_GIVING_SVIP_ALL;
			cmd_execute(id, "messagemode Amount_to_add");
		}
	}
	return PLUGIN_CONTINUE;
}
public addCash(id){

	if(!is_user_connected(id)) return;

	new gText[128];
	format(gText, sizeof(gText), "How many\r coins?^n\dYou have\r %d\d coins", userLuzCoin[id]);
	new menu = menu_create(gText, "addCash_2");
	for(new i = 0; i < sizeof(pricesMenu) ; i ++ ){
		
		format(gText, sizeof(gText), "\y%s\r coins\d [\w %s PLN\d | SMS ]", pricesMenu[i][4], pricesMenu[i][2] );
		menu_additem(menu, gText);
	}
	menu_setprop(menu,MPROP_NEXTNAME,"More");
	menu_setprop(menu,MPROP_BACKNAME,"Back");
	menu_setprop(menu,MPROP_EXITNAME,"Exit");
	
	menu_display(id, menu, 0);
}
public addCash_2(id, menu, item){
	if( item == MENU_EXIT ){
		smsMainMenu(id);
		return PLUGIN_HANDLED;
	}
	userService[id] = item;
	displayBuy(id);
	return PLUGIN_HANDLED;
}
public displayBuy(id){
	new item = userService[id] ;
	new gText[512];
	new iLen;
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "Text message for\y %s\r coins", pricesMenu[item][4] );
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\wPrice:\r %s PLN", pricesMenu[item][2] );
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\wText\r %s\w to the number\r %s\w", pricesMenu[item][0], pricesMenu[item][1] );
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^nMake sure the\r text\w and the\r number\w are right" );
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n^n\n\y1.\w Type the code from the\r text message" );
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\y2.\w Back" );
	showMenu(id, B1 | B2 , gText, -1, "displayBuy");
}
public displayBuy_2(id, item){
	switch(item){
		case 0:{
			cmd_execute(id, "messagemode SMS_code");
			displayBuy(id);
		}
		case 1: addCash(id);
	}
}
public yourBuyService(id){
	new gText[512];
	new iLen;
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\dHello\r %s\d, this is what you have left^n^n", userName[id]);
	
	new daysLeft = 0;
	if(!isSVip(id)){
		daysLeft = (timeVip[id] - get_systime());
		if( daysLeft > 0 || isVip(id) ){
			if( has_flag(id, flagVip)) iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\dLeft:\y [VIP, no limit]^n");
			else iLen += format(gText[iLen], sizeof(gText)-iLen-1,"\dLeft:\y [%d:%s%d:%s%d]\d of VIP^n",( daysLeft / HOUR ),(daysLeft / MINUTE % MINUTE)<10?"0":"", ( daysLeft / MINUTE % MINUTE ), (daysLeft%MINUTE)<10?"0":"", ( daysLeft %MINUTE ));	
		} else iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\dLeft:\y [No VIP]^n");
	} else {
		daysLeft = (timeSVip[id] - get_systime());
		if( daysLeft > 0 || isSVip(id) ){
			if( has_flag(id, flagSVip)) iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\dLeft:\y [SVIP, no limit]^n");
			else iLen += format(gText[iLen], sizeof(gText)-iLen-1,"\dLeft:\y [%d:%s%d:%s%d]\d of SVIP^n",( daysLeft / HOUR ),(daysLeft / MINUTE % MINUTE)<10?"0":"", ( daysLeft / MINUTE % MINUTE ), (daysLeft%MINUTE)<10?"0":"", ( daysLeft %MINUTE ));	
		} else iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\dLeft:\y [No SVIP]^n");
	}
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r0.\w Exit");	
	showMenu(id,  B0  , gText, -1, "yourBuyService"  );
	
}
public yourBuyService_2(id, item){
	switch(item){
		default:{ return;}
	}
}
public addValue(id){
	if(!isSuperAdmin(id)) return PLUGIN_CONTINUE;
	new szArg[9];
	read_argv(1, szArg, sizeof(szArg));
	remove_quotes(szArg);
	new target = userService[id];
	new value = str_to_num(szArg);
	
	
	new gText[128];
	
	switch(userMenuPlayer[id]){
				
		case MENU_GIVING_VIP:{
				
			if(has_flag(target, flagVip)){
				chatPrint(id, PREFIX_LINE, "Player^3 %s^1 has the flag^3 't'^1, so^1 VIP^1 with no limit", userName[target]);
				choosePlayer(id, 0);
				return PLUGIN_CONTINUE;
			}
			timeVip[target] = max( timeVip[target] + (value*60), get_systime() + (value*60) );
			new daysLeft = (timeVip[target] - get_systime());
			userVip[target] = !!(daysLeft>0);
			
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d min of VIP^4][^3to %s^4] ", value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d min of VIP^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added VIP [%s] for [%d min]", userName[target], (daysLeft /60) );	
		} 
		case MENU_GIVING_SVIP:{
			if(has_flag(target, flagSVip)){
				chatPrint(id, PREFIX_LINE, "Player^3 %s^1 has the flag^3 's'^1, so^1 SVIP^1 with no limit", userName[target]);
				choosePlayer(id, 0);
				return PLUGIN_CONTINUE;
			}
			timeSVip[target] = max( timeSVip[target] + (value*60), get_systime() + (value*60) );
			new daysLeft = (timeSVip[target] - get_systime());
			userSVip[target] = !!(daysLeft>0);
			
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d min of VIP^4][^3to %s^4] ", value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d min of VIP^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added VIP [%s] for [%d min]", userName[target], (daysLeft /60) );	
		}
		case MENU_GIVING_LUZCOIN:{
			userLuzCoin[target] += value;
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d coins^4][^3to %s^4] ", value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d coins^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added coins [%s] amount [%d]", userName[target], value);
		}
		case MENU_GIVING_NUGGET:{
			addNuggetToFinal(target, value);
			//userNugget[target] += value
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d nuggets^4][^3to %s^4] ", value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d nuggets^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added nuggets [%s] amount [%d]", userName[target], value);	
		}
		case MENU_GIVING_LVL:{
			userLevel[target] += value;
			userLevel[target] = clamp(userLevel[target], 0, MAXLVL);
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d levels^4][^3to %s^4] ",value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d levels^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added levels [%s] amount [%d ]", userName[target], value);	
		}
		case MENU_GIVING_TIME:{
			userTime[target] += value *60;
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d min of play time^4][^3to %s^4] ", value, userName[target]);			
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d min of play time^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added play time [%s] for [%d min]", userName[target], value);
		}
		case MENU_GIVING_RESET:{
			userReset[target] += value;
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d resets^4][^3to %s^4] ", value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d resets^4][^3from admin %s^4] ", value, userName[id]);	
			format(gText, sizeof(gText), "added resets [%s] amount [%d]", userName[target], value);
		}
		case MENU_GIVING_EXP:{
			addExpToFinal(target, float(value));
			//userExp[target] += float(value);
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d XP^4][^3to %s^4] ",value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d XP^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added XP [%s] amount [%d]", userName[target], value);
		}
		case MENU_GIVING_BONES:{
			userBone[target] += value;
			chatPrint(id, PREFIX_LINE, "You added^4 [^3%d bones^4][^3to %s^4] ", value, userName[target]);
			chatPrint(target, PREFIX_LINE, "You got^4 [^3%d bones^4][^3from admin %s^4] ", value, userName[id]);
			format(gText, sizeof(gText), "added bones [%s] amount [%d]", userName[target], value);	
		}
		case MENU_GIVING_EXP_ALL, MENU_GIVING_BONES_ALL, MENU_GIVING_NUGGET_ALL, MENU_GIVING_VIP_ALL, MENU_GIVING_SVIP_ALL:{
			for(new i = 1; i < maxPlayers; i ++){
				if(!is_user_connected(i) || is_user_bot(i) || is_user_hltv(i)) continue;
				
				if(userMenuPlayer[id] == MENU_GIVING_EXP_ALL)
					addExpToFinal(i, float(value));
				else if(userMenuPlayer[id] == MENU_GIVING_BONES_ALL)
					addBoneToFinal(i, value);
				else if(userMenuPlayer[id] == MENU_GIVING_NUGGET_ALL)
					addNuggetToFinal(i, value);
				else if(userMenuPlayer[id] == MENU_GIVING_VIP_ALL){
					if(!has_flag(i, flagVip)){
						timeVip[i] = max( timeVip[i] + (value*60), get_systime() + (value*60) );
						new daysLeft = (timeVip[i] - get_systime());	
						userVip[i] = !!(daysLeft>0);
					}
				} else if(userMenuPlayer[id] == MENU_GIVING_SVIP_ALL){
					if(!has_flag(i, flagSVip)){
						timeSVip[i] = max( timeSVip[i] + (value*60), get_systime() + (value*60) );
						new daysLeft = (timeSVip[i] - get_systime());	
						userSVip[i] = !!(daysLeft>0);
					}
				}
						
			}
			if(userMenuPlayer[id] == MENU_GIVING_EXP_ALL){
				chatPrint(0, PREFIX_LINE, "Everyone got^4 [^3%d XP^4][^3from admin %s^4] ", value, userName[id]);
				format(gText, sizeof(gText), "added XP [%s] amount [%d]", "everyone", value);
			}
			else if(userMenuPlayer[id] == MENU_GIVING_BONES_ALL){
				chatPrint(0, PREFIX_LINE, "Everyone got^4 [^3%d bones^4][^3from admin %s^4] ", value, userName[id]);
				format(gText, sizeof(gText), "added bones [%s] amount [%d]", "everyone", value);
			}
			else if(userMenuPlayer[id] == MENU_GIVING_NUGGET_ALL){
				chatPrint(0, PREFIX_LINE, "Everyone got^4 [^3%d nuggets^4][^3from admin %s^4] ", value, userName[id]);
				format(gText, sizeof(gText), "added nuggets [%s] amount [%d]", "everyone", value);
			}
			else if(userMenuPlayer[id] == MENU_GIVING_VIP_ALL){
				chatPrint(0, PREFIX_LINE, "Everyone got^4 [^3%d min of VIP^4][^3from admin %s^4] ", value, userName[id]);
				format(gText, sizeof(gText), "added VIP [%s] amount [%d min]", "everyone", value);
			}
			else if(userMenuPlayer[id] == MENU_GIVING_SVIP_ALL){
				chatPrint(0, PREFIX_LINE, "Everyone got^4 [^3%d min of SVIP^4][^3from admin %s^4] ", value, userName[id]);
				format(gText, sizeof(gText), "added SVIP [%s] amount [%d min]", "everyone", value);
			}
				
			addValueMenu(id);
			return PLUGIN_CONTINUE;
		}
	}
	logBB(id, LOG_SMS, "add", gText);
	
	choosePlayer(id, 0);
	return PLUGIN_CONTINUE;
}
public addValueTransfer(id){
	new szArg[9];
	read_argv(1, szArg, sizeof(szArg));
	remove_quotes(szArg);
	new target = userService[id];
	new value = str_to_num(szArg);
	
	if(!is_user_connected(target)){
		chatPrint(id, PREFIX_LINE, "The player you wanted to give nuggets to isn't on the server");
		return PLUGIN_CONTINUE;
	}
	switch(userMenuPlayer[id]){	
		case MENU_PLAYER_NUGGET:{
				
			value = abs(str_to_num(szArg));
			if( value == 0){
				chatPrint(id, PREFIX_NORMAL, "You can't give 0 nuggets!");
				return PLUGIN_CONTINUE;
			}
			if( value > userNugget[id] ){
				chatPrint(id, PREFIX_NORMAL, "You don't have that many nuggets!");
				return PLUGIN_CONTINUE;
			}
	
			logBB(id, LOG_TRANSFER, "send", "sent [%d] nuggets to [%s]", value, userName[target]);
			
			userNugget[id]		-=	value;
			userNugget[target]	+=	value;
			chatPrint(id, PREFIX_NORMAL, "You sent^3 %s^1 nuggets to^4 %s!", formatNumber(value), userName[target] ) ;
			chatPrint(target, PREFIX_NORMAL, "%s You got^3 %s^1 nuggets from^4 %s!", formatNumber(value), userName[id] ) ;
		}
	}
	choosePlayer(id, 0);
	return PLUGIN_CONTINUE;
}

public codeCheck(id){
	if( get_gametime() - fCodeCheckTime < 5.0 ){		
		chatPrint(id, PREFIX_NONE, "[SHOP]^1 Your code is already being checked, one moment!");
		return PLUGIN_HANDLED;
	}
	fCodeCheckTime=get_gametime();
	read_argv(1, szSmsCode, sizeof(szSmsCode));
	remove_quotes(szSmsCode);
	
	lastBuyer=id;
	
	new API[33];
	get_cvar_string("bb_api_cssetti", API, sizeof(API));
	
	chatPrint(id, PREFIX_NONE, "[SHOP]^1 Checking your code, please wait...");
	new szLink[512];	
	format(szLink, sizeof(szLink), "http://cssetti.pl/Api/SmsApiV2CheckCode.php?UserId=%s&Code=%s", API, szSmsCode);

	HTTP2_Download(szLink, _, _, "checkCodeSmsSeti");
	return PLUGIN_CONTINUE;
}
public checkCodeSmsSeti(idHandler, error){	
	
	if(!is_user_connected(lastBuyer)){
		
		logBB(lastBuyer, LOG_SMS, "disconnect", "typed an SMS code and left the server!");
			
		return PLUGIN_HANDLED;
	}
	
	fCodeCheckTime	=	0.0;
	new szData[64], iLen;
	
	HTTP2_getData(szData, sizeof(szData)-1, iLen);
	log_amx("Answer : %s | %", szData, userName[lastBuyer]);
	
	if( equal(szData, "-3", 2)){
		cmd_execute(lastBuyer, "messagemode SMS_code");
		chatPrint(lastBuyer, PREFIX_NONE, "[SHOP]^1 No SMS code! Try again.");			
		return PLUGIN_HANDLED;
	}
	else if( equal(szData, "-2", 2) ){
		cmd_execute(lastBuyer, "messagemode SMS_code");
		chatPrint(lastBuyer, PREFIX_NONE, "[SHOP]^1 That SMS code has characters that can't be in one! Try again.");			
		return PLUGIN_HANDLED;
	}
	else if( equal(szData, "-1", 2) ){
		chatPrint(lastBuyer, PREFIX_NONE, "[SHOP]^1 The shop has a problem, try again later.");
		log_amx("Shop: wrong user ID");			
		return PLUGIN_HANDLED;
	}
	else if( equal(szData, "0", 1) ){
		cmd_execute(lastBuyer, "messagemode SMS_code");
		chatPrint(lastBuyer, PREFIX_NONE, "[SHOP]^1 That SMS code is wrong! Try again.");
		return PLUGIN_HANDLED;
	}
	else {
		for( new i = sizeof(pricesMenu)-1 ; i >= 0 ; i -- ){
			if( str_to_float(pricesMenu[i][3]) == str_to_float(szData) ){
				chatPrint(lastBuyer, PREFIX_NONE, "(:^1 You got^4 %s^1 coins^4 :)", pricesMenu[i][4]);
				chatPrint(0, PREFIX_NORMAL, "(:^1 Thank you!^3 %s^1 bought^3 coins^4 :)", userName[lastBuyer]);
				userLuzCoin[lastBuyer] += str_to_num(pricesMenu[i][4]);
				
				logBB(lastBuyer, LOG_SMS, "buy", "top-up [%s PLN][%s price][Code: %s][Amount: %s]", pricesMenu[i][3], pricesMenu[i][2], szSmsCode, pricesMenu[i][4]);
				
				return PLUGIN_HANDLED;
			}
		}
	}
	return PLUGIN_HANDLED;
}
public luzaczkiShop(id){

	if(!is_user_connected(id)) return PLUGIN_CONTINUE;

	if( !playerLogged(id) ){
		chatPrint(id, PREFIX_NORMAL, "Log in to use this menu!");
		return PLUGIN_HANDLED;
	}
	
	new gText[128];
	
	if(!isSVip(id)){
		new daysLeft = (timeVip[id] - get_systime());	
		if( daysLeft > 0 ||isVip(id)){
			if(has_flag(id, flagVip)) format(gText, sizeof(gText), "\dYou have\r %d\d coins^nLeft:\y [VIP, no limit]", userLuzCoin[id]);
			else format(gText, sizeof(gText), "\dYou have\r %d\d coins^nLeft:\y %d:%s%d:%s%d\d of VIP",userLuzCoin[id], ( daysLeft / HOUR ),(daysLeft / MINUTE % MINUTE)<10?"0":"", ( daysLeft / MINUTE % MINUTE ), (daysLeft%MINUTE)<10?"0":"", ( daysLeft %MINUTE ));
		} else  format(gText, sizeof(gText), "\dYou have\r %d\d coins^nLeft:\y [No VIP]", userLuzCoin[id]);
	} else {
		new daysLeft = (timeSVip[id] - get_systime());	
		if( daysLeft > 0 ||isSVip(id)){
			if(has_flag(id, flagSVip)) format(gText, sizeof(gText), "\dYou have\r %d\d coins^nLeft:\y [SVIP, no limit]", userLuzCoin[id]);
			else format(gText, sizeof(gText), "\dYou have\r %d\d coins^nLeft:\y %d:%s%d:%s%d\d of SVIP",userLuzCoin[id], ( daysLeft / HOUR ),(daysLeft / MINUTE % MINUTE)<10?"0":"", ( daysLeft / MINUTE % MINUTE ), (daysLeft%MINUTE)<10?"0":"", ( daysLeft %MINUTE ));
		} else  format(gText, sizeof(gText), "\dYou have\r %d\d coins^nLeft:\y [No SVIP]", userLuzCoin[id]);
	}

	
	new menu = menu_create(gText, "luzaczkiShop_2");
	
	for( new i = 0; i < sizeof(itemsShop); i ++ ){
		format(gText, sizeof(gText), "%s\d [\y %s\r coins\d ]", itemsShop[i][0], itemsShop[i][1]);
		menu_additem(menu, gText);
	}
	
	menu_setprop(menu,MPROP_NEXTNAME,"More");
	menu_setprop(menu,MPROP_BACKNAME,"Back");
	menu_setprop(menu,MPROP_EXITNAME,"Exit");
	
	menu_display(id, menu, 0);
	return PLUGIN_CONTINUE;
}
public luzaczkiShop_2(id, menu, item){
	if( item == MENU_EXIT ){
		smsMainMenu(id);
		return PLUGIN_HANDLED;
	}
	if( userLuzCoin[id] < str_to_num(itemsShop[item][1]) ){
		chatPrint(id, PREFIX_LINE, "You don't have the^3 coins^1 for that");
		luzaczkiShop(id);
		return PLUGIN_HANDLED;
	}
	userService[id] = item;
	luzaczkiFinal(id);
	return PLUGIN_CONTINUE;
}

public luzaczkiFinal(id){
	new item = userService[id] ;
	new gText[512];
	new iLen;
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "Are you sure you want to buy:^n^n");
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\y%s^t^t\dItem:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW],itemsShop[item][0]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\y%s^t^t\dPrice:\r %s coins^n", symbolsCustom[SYMBOL_DR_ARROW],itemsShop[item][1]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\y%s^t^t\dAbout:\r %s",symbolsCustom[SYMBOL_DR_ARROW], itemsShop[item][2]);
	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n^n\y1.\w Yes, buy it !");
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\y2.\r No, not that !");
	
	showMenu(id, B1 | B2 | B3, gText, -1, "luzaczkiFinal");
}


public luzaczkiFinal_2(id, item){
	if( item != 0 ){
		luzaczkiShop(id);
		return PLUGIN_CONTINUE;
	}
	if( !playerLogged(id) ){	
		chatPrint(id, PREFIX_NONE, "[SHOP]^1 Log in to buy!");
		return PLUGIN_CONTINUE;
	}
	
	item = userService[id];
	switch(item){
		case 0:{
			timeVip[id]	= 	max( timeVip[id] + (DAY*30), get_systime() + (DAY*30) );
		}	
		case 1:{
			timeSVip[id]	= 	max( timeSVip[id] + (DAY*30), get_systime() + (DAY*30) );
		}
		case 2:{
			new newLeftExp  =  userScrollExp[id] - playedTime(id);
			if(newLeftExp <= 0){
				userScrollExp[id] = playedTime(id);
				userScrollExp[id] += (HOUR*6);	
			} else userScrollExp[id] += (HOUR*6);		
	
		}
		case 3:{
			new newLeftNugget  =  userScrollNugget[id] - playedTime(id);
			if(newLeftNugget <= 0){
				userScrollNugget[id] = playedTime(id);
				userScrollNugget[id] += (HOUR*6);	
			} else userScrollNugget[id] += (HOUR*6);		
			
		}
		case 4:{
			
			new newLeftMine  =  userBoostMine[id] - playedTime(id);
			if(newLeftMine <= 0){
				userBoostMine[id] = playedTime(id);
				userBoostMine[id] += (MINUTE*55);
			} else userBoostMine[id] += (MINUTE*55);
			
		}
	}
	userLuzCoin[id] -= str_to_num(itemsShop[item][1]);
	chatPrint(id, PREFIX_LINE, "You bought^3 %s^1 for^3 %s coins", itemsShop[item][0], itemsShop[item][1] );
	Display_Fade(id, 4096,4096, 4096, 64, 255, 64, 80);
	set_dhudmessage(30, 160, 30, -1.0, 0.20, 0, 0.5, 2.0, 0.5, 0.5);
	show_dhudmessage(id, "Bought %s for %s coins", itemsShop[item][0], itemsShop[item][1]);
	
	logBB(id, LOG_SMS, "buy", "bought [%s] for [%s coins]", itemsShop[item][0], itemsShop[item][1]);
			
	
	luzaczkiShop(id);
	
	
	
	
	return PLUGIN_HANDLED;
	
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
