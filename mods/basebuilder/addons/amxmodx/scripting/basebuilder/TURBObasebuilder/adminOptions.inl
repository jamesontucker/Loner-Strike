#include <amxmodx>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <hamsandwich>
#include <fakemeta>
#include <fakemeta_util>
#include <engine>

new bool:userHelpAdmin[33];
new userPageHelp[33];

new needHelp[33];
new menuList[33][33];
new Float:userTimeAdmin[33];

new viewBlock[33];
new bool:selectBlock[33];

new typeMoveBlock[33];

new lightCharacter[] = "abcdefghijklmnopqrstuvwxyz";
new lightType[2];


public mainMenuAdmin(id){
	
	if(!playerLogged(id) || !isAdmin(id)){
		mainMenuAccount(id);
		return PLUGIN_CONTINUE;
	}
	
	new gText[1756], iLen;

	iLen = format(gText[iLen], sizeof(gText)-iLen-1, "\r[BaseBuilder]\y Admin menu:^n");

	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r1.\y NoClip:\w [ %s%s\w ]", userNoClip[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r2.\y GodMod:\w [ %s%s\w ]", userGodMod[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r3.\y Build:\w [ %s%s\w ]", userAllowBuild[id] ? "\r" : "\d",symbolsCustom[SYMBOL_DOT]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r4.\y Push:\w [ %s%s\w ]^n", userPush[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	
	new iNum = 0;
	for( new i = 0; i < sizeof(needHelp); i ++ ){
		if( needHelp[i] == 0 ) break;
		if( needHelp[i] == -1 ) continue;
		iNum++;
	}

	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r5.%s Help%s (%d players)", iNum > 0 ?"\y":"\d",iNum > 0 ?"\r":"\d",  iNum);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r6.\w Moving blocks as:\r %s^n", userMoveAs[id] ? userName[userMoveAs[id]] : userName[id]);
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r7.\y Powers\d ( start helping )");
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r8.\y Change team");
	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r9.\y Settings^n");
	
	
	
	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r0.\w Exit");
	
	showMenu(id, B1 | B2 | B3 | B4 | B5 | B6 | B7 | B8 | B9 | B0, gText, -1, "mainMenuAdmin", 1  );
	return PLUGIN_HANDLED;

	
}

public mainMenuAdmin_2(id, item){
	
	switch(item){
		case 0:{
			userNoClip[id] =! userNoClip[id];
			set_user_noclip(id, userNoClip[id]);
			mainMenuAdmin(id);
		}
		case 1:{
			userGodMod[id] =! userGodMod[id];
			set_user_godmode(id, userGodMod[id]);
			mainMenuAdmin(id);
		}
		case 2:{
			userAllowBuild[id] =! userAllowBuild[id]	;
			if( !userAllowBuild[id] ){
				stopEnt(id);
			}
			mainMenuAdmin(id);
		}
		case 3:{
			if(buildTime || prepTime){
				chatPrint(id, PREFIX_LINE, "That only^3 works^1 during the round!");
				mainMenuAdmin(id);
				return PLUGIN_CONTINUE;
			}
			userPush[id] =! userPush[id];	
			
			if( task_exists(id+TASK_PUSH) && userPush[id] )
				remove_task(id+TASK_PUSH);
			else set_task(0.1, "adminHelpPush", id+TASK_PUSH);
			
			mainMenuAdmin(id);
		}
		case 4:{
			if( menuAdminHelp(id) == 0 ){				
				chatPrint(id, PREFIX_LINE, "Nobody needs help");	
				mainMenuAdmin(id);
			}
		}
		case 5:{
			userMenuPlayer[id] = MENU_VIEW_BLOCK;
			choosePlayer(id, 0);
		}
		case 6:{

			selectAimingMoveAs(id);
			if (id != userMoveAs[id] && userMoveAs[id]){
				menuPerrmissions(id);
			}else{
				chatPrint(id, PREFIX_LINE, "Aim at a^3 player^1 or a player's^3 block^1 first!");
				mainMenuAdmin(id);
			}
		}
		case 7:{
			userMenuPlayer[id] = MENU_CHANGE_TEAM;
			choosePlayer(id, 0);
			
		}
		case 8:{
			settingAdmin(id);
		}
		
		default:{return PLUGIN_HANDLED;}
	}
	
	if(userNoClip[id] || userGodMod[id] || userAllowBuild[id] || userPush[id]){
		set_rendering(id, kRenderFxGlowShell, accentColorHud[0], accentColorHud[1], accentColorHud[2], kRenderNormal, 5);		
	} else set_rendering(id, kRenderFxGlowShell, 0, 0, 0, kRenderNormal, 0);
	
	return PLUGIN_CONTINUE;
}

public selectAllBlock(id){
	
		
	new szClass[10], szTarget[10];
		
	for(new ent = firstWorldEnt(); ent < 1024; ent  ++){
						
		if(!pev_valid(ent) ) continue;	
		if(getOwner(ent) != viewBlock[id]) continue;
		
							
		entity_get_string(ent, EV_SZ_classname, szClass, sizeof(szClass));
		entity_get_string(ent, EV_SZ_targetname, szTarget, sizeof(szTarget));
						
		if( !equal(szClass, "func_wall") || containi(szTarget, "ignore")!=-1 || containi(szTarget, "JUMP")!=-1) continue;	
		
		if(selectBlock[id]){
			set_pev(ent, pev_rendermode,kRenderTransColor);
			set_pev(ent,pev_rendercolor, Float:{255.0, 37.0, 37.0} );
			set_pev(ent,pev_renderamt, 255.0 );
		} else {
			set_pev(ent,pev_rendermode,kRenderNormal);
			set_pev(ent,pev_rendercolor,0.0,0.0,0.0);
			set_pev(ent,pev_renderamt,255.0);
		}			
	}
}



public settingAdmin(id){
	
	if(!is_user_connected(id)) return;

	new menu = menu_create("\r[BaseBuilder]\y Settings:", "settingAdmin_2");
	new gText[128];	
	menu_additem(menu, "Put the blocks back");
	menu_additem(menu, "Remove the blocks");
	
	format(gText, sizeof(gText), "Countdown: %s^n^n", !clockStop ? "\rRunning" : "\dStopped");
	menu_additem(menu, gText);

	if(isSuperAdmin(id)){
	
		menu_additem(menu, "A player's blocks");
		menu_additem(menu, "\rClear a password");
		menu_additem(menu, "\yBring back");
	}
	menu_display(id, menu, 0);
}
	 
public settingAdmin_2(id, menu, item){
	if( item == MENU_EXIT){
		menu_destroy(menu);
		mainMenuAdmin(id);
		return PLUGIN_CONTINUE;
	}
	
	switch(item){
		case 0:{
			adminResetBlock(1, 0, 0);
			mainMenuAdmin(id);
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 put the map's^4 blocks^1 back", userName[id]);
			settingAdmin(id);
		}
		case 1:{
			adminResetBlock(0, 0, 0);
			mainMenuAdmin(id);
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 removed the map's^4 blocks^1",  userName[id]);
			settingAdmin(id);
		}
		case 2:{
			clockStop =! clockStop;
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 %s the countdown",  userName[id], clockStop ? "stopped" : "resumed");
			settingAdmin(id);
		}
		case 3:{
			if(!isSuperAdmin(id)){
				mainMenuAdmin(id);
				return PLUGIN_CONTINUE;	
			}

			new ent; 
			get_user_aiming(id, ent);
		
			if(getOwner(ent) == 0){
				chatPrint(id, PREFIX_NORMAL, "You can't select that!");
				settingAdmin(id);
				return PLUGIN_CONTINUE;	
			}
			if(!canBeMoved(id, ent)){
				chatPrint(id, PREFIX_NORMAL, "You can't select that!");
				settingAdmin(id);
				return PLUGIN_CONTINUE;
			}
			viewBlock[id] = getOwner(ent);
			selectAllBlockMenu(id);
			
		}
		case 4:{
			if(!isSuperAdmin(id)){
				mainMenuAdmin(id);
				return PLUGIN_CONTINUE;	
			}
			userMenuPlayer[id] = MENU_PASSWORD;
			choosePlayer(id, 0);
		}
		case 5:{
			if(!isSuperAdmin(id)){
				mainMenuAdmin(id);
				return PLUGIN_CONTINUE;	
			}
			userMenuPlayer[id] = MENU_PLAYER_CAMP;
			choosePlayer(id, 0);
		}
	}
	return PLUGIN_CONTINUE;
}

new timeHelpGod = 20;

public menuPerrmissions(id){
	
	if(!is_user_connected(id)) return PLUGIN_CONTINUE;
	
	new gText[512];

	new target = userMoveAs[id];

	format(gText, sizeof(gText), "\r[BaseBuilder]\y Helping:\r %s\d", userName[target]);
	
	new menu = menu_create(gText, "menuPerrmissions_2");
	
	format(gText, sizeof(gText), "\yNoClip:\w [ %s%s\w ]", userNoClip[target] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	format(gText, sizeof(gText), "\yGodMod:\w [ %s%s\w ]", userGodMod[target] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	format(gText, sizeof(gText), "\yBuild:\w [ %s%s\w ]^n^n\d[Your own]", userAllowBuild[target] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	format(gText, sizeof(gText), "\wNoClip:\w [ %s%s\w ]", userNoClip[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	format(gText, sizeof(gText), "\wGodMod:\w [ %s%s\w ]", userGodMod[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	format(gText, sizeof(gText), "\wBuild:\w [ %s%s\w ]", userAllowBuild[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	format(gText, sizeof(gText), "\wPush:\w [ %s%s\w ]^n", userPush[id] ? "\r" : "\d", symbolsCustom[SYMBOL_DOT]);
	menu_additem(menu, gText);
	
	menu_additem(menu, "\wPut the blocks back");
	menu_additem(menu, "\wRemove the blocks");
	
	format(gText, sizeof(gText), "\yGod + push\d (\w%d s\d)", timeHelpGod);
	menu_additem(menu, gText);
	menu_additem(menu, "\rStop helping!");
	

	menu_setprop(menu, MPROP_EXITNAME, "Exit");
	menu_setprop(menu, MPROP_BACKNAME, "Back");
	menu_setprop(menu, MPROP_NEXTNAME, "More");
	
	menu_display(id, menu, userPageHelp[id]/7);
	return PLUGIN_HANDLED;
}
public menuPerrmissions_2(id, menu, item){
	new target = userMoveAs[id];
	
	
	if(!is_user_connected(target)){
		stopHelp(id);
		mainMenuAdmin(id);
		chatPrint(id, PREFIX_LINE, "The player you were helping left!");
		menu_destroy(menu);
		return PLUGIN_CONTINUE;
	}
	
	if(item == MENU_EXIT){
		menu_destroy(menu);
		return PLUGIN_CONTINUE;
	}
	userPageHelp[id] = item;
	
	switch(item){
		case 0:{
			userNoClip[target] =! userNoClip[target];
			set_user_noclip(target, userNoClip[target]);
					
			chatPrint(target, PREFIX_LINE, "Your^4 noclip^1 was turned %s by admin^3 %s", userNoClip[target] ? "on" : "off" , userName[id]);
			menuPerrmissions(id);
		}
		case 1:{
			userGodMod[target] =! userGodMod[target];
			set_user_godmode(target, userGodMod[target]);
			
			chatPrint(target, PREFIX_LINE, "Your^4 god mode^1 was turned %s by admin^3 %s", userGodMod[target] ? "on" : "off" , userName[id]);
			menuPerrmissions(id);
		}
		case 2:{
			userAllowBuild[target] =! userAllowBuild[target];
			
			chatPrint(target, PREFIX_LINE, "Your^4 building^1 was turned %s by admin^3 %s", userAllowBuild[target] ? "on" : "off" , userName[id]);
			
			stopEnt(target);
			menuPerrmissions(id);
		}
		
		case 3:{
			userNoClip[id] =! userNoClip[id];
			set_user_noclip(id, userNoClip[id]);
			menuPerrmissions(id);
			
		}
		case 4:{
			userGodMod[id] =! userGodMod[id];
			set_user_godmode(id, userGodMod[id]);
			menuPerrmissions(id);
		}
		case 5:{
			userAllowBuild[id] =! userAllowBuild[id];
			menuPerrmissions(id);
		}
		case 6:{
			if(buildTime || prepTime){
				chatPrint(id, PREFIX_LINE, "That only^3 works^1 during the round!");
				menuPerrmissions(id);
				return PLUGIN_CONTINUE;
			}
			userPush[id] =! userPush[id];
			
			if( task_exists(id+TASK_PUSH) && userPush[id] )
				remove_task(id+TASK_PUSH);
			else set_task(0.1, "adminHelpPush", id+TASK_PUSH);
			
			menuPerrmissions(id);
			
		}
		
		case 7:{
			adminResetBlock(1, 0, 0);
			menuPerrmissions(id);
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 put the map's^4 blocks^1 back", userName[id]);
			
			menuPerrmissions(id);
		}
		case 8:{
			adminResetBlock(0, 0, 0);
			menuPerrmissions(id);
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 removed the map's^4 blocks^1",  userName[id]);
			
			menuPerrmissions(id);
		}
		case 9:{
			
			if(get_gametime() < userTimeAdmin[target]){
				new Float:got = floatsub(userTimeAdmin[target], get_gametime());
				chatPrint(id, PREFIX_LINE, "Player^3 %s^1 already has that^4 |^1 Time:^3 %0.1f", userName[target], got);
				return PLUGIN_CONTINUE;
				
			}
			
			userGodMod[target] = true;
			set_user_godmode(target, userGodMod[target]);
			
			userPush[target] = true;
			
			if( task_exists(target+TASK_PUSH) && userPush[target] )
				remove_task(target+TASK_PUSH);
			else set_task(0.1, "adminHelpPush", target+TASK_PUSH);
			
			chatPrint(id, PREFIX_LINE, "You turned on^3 god mode + push^1 for^3 %d s^1 for^3 %s", timeHelpGod, userName[target]);
			chatPrint(target, PREFIX_LINE, "Admin^3 %s^1 turned on god mode + push^1 for you for^3 %d s!", userName[id], timeHelpGod);
			
			userTimeAdmin[target] = get_gametime() + float(timeHelpGod);
			
			
			set_task(float(timeHelpGod), "offHelp", target);
			
			menuPerrmissions(id);
			
		}
		case 10:{
			
			if(is_user_connected(target)){
				userAllowBuild[target] 	=	false;
				userGodMod[target] 	=	false;
				userNoClip[target] 	=	false;
				
				set_user_godmode(target, false);
				set_user_noclip(target, false);
				
				stopEnt(target);
				
				stopHelp(id);
			
				mainMenuAdmin(id);
				
				chatPrint(target, PREFIX_LINE, "Admin^3 %s^1 stopped helping you", userName[id]);
				chatPrint(id, PREFIX_LINE, "You stopped helping^3 %s", userName[target]);
			}
		} 
		default:{}
	}
	
	if(userNoClip[target] || userGodMod[target] || userAllowBuild[target] || userPush[target]){
		set_rendering(target, kRenderFxGlowShell, accentColorHud[0], accentColorHud[1], accentColorHud[2], kRenderNormal, 5);		
	} else set_rendering(target, kRenderFxGlowShell, 0, 0, 0, kRenderNormal, 0);
	
	return PLUGIN_CONTINUE;
}

public stopHelp(id){
	
	userHelpAdmin[id] 	= 	false;
	userMoveAs[id] 		= 	id;
	userPageHelp[id]	=	0;
			
	stopEnt(id);
}

public offHelp(id){
	if( task_exists(id+TASK_PUSH) && userPush[id] ) remove_task(id+TASK_PUSH);
	
	userPush[id] = false;
	userGodMod[id] = false;
	
	set_user_godmode(id, userGodMod[id]);
	
	chatPrint(id, PREFIX_LINE, "Your^3 god mode + push^1 is off!");
	
	set_rendering(id, kRenderFxGlowShell, 0, 0, 0, kRenderNormal, 0);
}

new userClearPassword[33];

public clearPasswordMenu(id, target){
	
	if(!isSuperAdmin(id) || !is_user_connected(target)) return;
	
	if(strlen(userPassword[target]) < 2){
		chatPrint(id, PREFIX_LINE, "^3%s^1 doesn't have a password", userName[target]);
		return;
	}
	userClearPassword[id] = get_user_userid(target);
	
	new menu = menu_create(fmt("\r[BaseBuilder]\y Clear the password of\r %s\y?^n\wWhoever is playing under that name now gets the account", userName[target]), "clearPasswordMenu_2");
	
	menu_additem(menu, "Yes");
	menu_additem(menu, "No");
	
	menu_display(id, menu, 0);
}
public clearPasswordMenu_2(id, menu, item){
	
	menu_destroy(menu);
	
	if(item != 0 || !isSuperAdmin(id) || !playerLogged(id)) return PLUGIN_HANDLED;
	
	new target = find_player("k", userClearPassword[id]);
	
	if(!target || !is_user_connected(target)){
		chatPrint(id, PREFIX_LINE, "That player has left the server!");
		return PLUGIN_HANDLED;
	}
	if(!sqlConnected || !userLoaded[target]){
		chatPrint(id, PREFIX_LINE, "That account isn't loaded yet, try again");
		return PLUGIN_HANDLED;
	}
	
	// the automatic login goes with it
	copy(userPassword[target], sizeof(userPassword[]) - 1, "_");
	copy(userIp[target], sizeof(userIp[]) - 1, "_");
	copy(userSid[target], sizeof(userSid[]) - 1, "_");
	userPasswordSave[target] = true;
	userLogged[target] = false;
	saveStatsSql(target, 1);
	
	logBB(id, LOG_ACCOUNT, "clear", "cleared the password of [%s]", userName[target]);
	
	chatPrint(target, PREFIX_LINE, "Admin^3 %s^1 cleared your password, set a new one with^3 /account", userName[id]);
	chatPrint(id, PREFIX_LINE, "You cleared the password of^3 %s", userName[target]);
	
	return PLUGIN_HANDLED;
}

public choosePlayer(id, item){
	
	if(!is_user_connected(id)) return;
	
	new gText[128];
	new menu=menu_create("\r[BaseBuilder]\y Choose a player:", "choosePlayer_2");
	
	new daysLeft = 0;	
	new players;
	new typeMute;
	
	for( new i = 1, x= 0; i < maxPlayers; i ++ ){
		if( !is_user_connected(i) || is_user_hltv(i)) continue;
		
		switch( userMenuPlayer[id]){
			
			case MENU_VIEW_BLOCK:{
				format(gText, sizeof(gText), "\w%s\d [%s\d]", userName[i], teamNames[get_user_team(i)][1]);
			}
			case MENU_CHANGE_TEAM:{
				format(gText, sizeof(gText), "\w%s\d [%s%s\d]", userName[i], (get_user_team(i) == USER_ZOMBIE) ? "\y" : (get_user_team(i) == USER_HUMAN ) ? "\r" : "\d", teamNames[get_user_team(i)][1]);
			}
			case MENU_PASSWORD:{ 
				format(gText, sizeof(gText), "\y%s -\d [\r%s\d]", userName[i], strlen(userPassword[i])>1?"password set":"no password");
			}
			case MENU_GIVING_VIP:{
				daysLeft = (timeVip[i] - get_systime());
			
				if(has_flag(i, flagVip))	format(gText, sizeof(gText), "\y%s -\w [No limit]", userName[i]);
				else if( daysLeft <= 0)	format(gText, sizeof(gText), "\d%s - [No VIP]", userName[i]);
				else 			format(gText, sizeof(gText), "\y%s -\d [Left:\r %d:%s%d:%s%d\d]", userName[i],  (daysLeft / HOUR ), ( daysLeft / MINUTE % MINUTE )<10?"0":"", ( daysLeft / MINUTE % MINUTE ), (daysLeft%MINUTE)<10?"0":"", ( daysLeft %MINUTE ));	
			}
			case MENU_GIVING_SVIP:{
				daysLeft = (timeSVip[i] - get_systime());
			
				if(has_flag(i, flagSVip))	format(gText, sizeof(gText), "\y%s -\w [No limit]", userName[i]);
				else if( daysLeft <= 0)	format(gText, sizeof(gText), "\d%s - [No SVIP]", userName[i]);
				else 			format(gText, sizeof(gText), "\y%s -\d [Left:\r %d:%s%d:%s%d\d]", userName[i],  (daysLeft / HOUR ), ( daysLeft / MINUTE % MINUTE )<10?"0":"", ( daysLeft / MINUTE % MINUTE ), (daysLeft%MINUTE)<10?"0":"", ( daysLeft %MINUTE ));	
			}
			case MENU_GIVING_LUZCOIN:{
				format(gText, sizeof(gText), "\w%s -\d [\r%d coins\d]", userName[i], userLuzCoin[i] );
			}
			case MENU_GIVING_NUGGET:{
				format(gText, sizeof(gText), "\w%s -\d [\r%d nuggets\d]", userName[i], userNugget[i] );
			}
			case MENU_GIVING_SKILLPOINT:{
				format(gText, sizeof(gText), "\w%s -\d [\r%d skill points\d]", userName[i], userClassPoint[i] );
			}
			case MENU_GIVING_LVL:{
				format(gText, sizeof(gText), "\w%s -\d [\r%d Lv.\d]", userName[i], userLevel[i] );
			}
			case MENU_GIVING_TIME:{
				format(gText, sizeof(gText), "\y%s -\d [\r%d:%s%d:%s%d\d]", userName[i],  (playedTime(i) / HOUR ), ( playedTime(i)  / MINUTE % MINUTE )<10?"0":"", ( playedTime(i)  / MINUTE % MINUTE ), (playedTime(i) %MINUTE)<10?"0":"", ( playedTime(i) %MINUTE ));
			}
			case MENU_GIVING_RESET:{
				format(gText, sizeof(gText), "\w%s -\d [\r%d resets\d]", userName[i], userReset[i] );
			}
			case MENU_GIVING_EXP:{
				format(gText, sizeof(gText), "\w%s", userName[i]);
			}
			case MENU_PLAYER_NUGGET:{
				if( i == id ) continue;
				format(gText, sizeof(gText), "\w%s", userName[i]);
			}
			case MENU_PLAYER_AWARD:{
				new newAwardLeft 	= 	userLastAwardTime[i] + userAwardTime - playedTime(i);
				format(gText, sizeof(gText), "\y%s -\d [\r%d:%s%d:%s%d\d]", userName[i],  (newAwardLeft / HOUR ), ( newAwardLeft  / MINUTE % MINUTE )<10?"0":"", ( newAwardLeft  / MINUTE % MINUTE ), (newAwardLeft %MINUTE)<10?"0":"", (newAwardLeft %MINUTE ));
			}
			
			case MENU_PLAYER_STAMINA:{
				if(!unlockCave[i]) continue;
				new newStaminaLeft  =  userLastStaminaTime[i] + staminaTime + ( userUpgradeMine[i][up_STAMINA] * 720 )  - playedTime(i);
				if(newStaminaLeft <= 0) format(gText, sizeof(gText), "\y%s -\d [\rNo stamina\d]", userName[i]);
				else format(gText, sizeof(gText), "\y%s -\d [\r%d:%s%d:%s%d\d]", userName[i],  (newStaminaLeft / HOUR ), ( newStaminaLeft  / MINUTE % MINUTE )<10?"0":"", ( newStaminaLeft  / MINUTE % MINUTE ), (newStaminaLeft %MINUTE)<10?"0":"", (newStaminaLeft %MINUTE ));
			}
			
			case MENU_PLAYER_MUTE:{
					
				if(TrieKeyExists(userMutes[id], userName[i]) || i == id) continue;	
				
				if(isSuperAdmin(i)) format(gText, sizeof(gText), "\d%s\r*", userName[i]);
				else if(isAdmin(i)) format(gText, sizeof(gText), "\d%s\y[Admin]", userName[i]);
				else format(gText, sizeof(gText), "\w%s", userName[i]);
				
					
			}
			
			case MENU_PLAYER_UNMUTE:{
				
				if (!TrieKeyExists(userMutes[id], userName[i])) continue;
				
				TrieGetCell(userMutes[id], userName[i], typeMute);
				
				format(gText, sizeof(gText) - 1, "\w%s %s", userName[i], typeMute ? "\r[For good]" : "\r[This map]");
			}
			
			
			
			
			case MENU_PLAYER_WARNING:{
				if(userWarningAmount[i] == 0) format(gText, sizeof(gText), "\w%s\d |\r No warnings", userName[i]);
				else format(gText, sizeof(gText), "\w%s\d |\r %d\w/\r%d", userName[i] ,userWarningAmount[i], MAXWAR);
			}	
			
			case MENU_PLAYER_CAMP:{
				if(!userCheckCamp[i]) continue;
				
				format(gText, sizeof(gText), "%s", userName[i]);
			}
			
			case MENU_SELECT_PLAYER:{
				format(gText, sizeof(gText), "%s", userName[i]);
			}
			case MENU_GIVING_BONES:{
				format(gText, sizeof(gText), "\w%s -\d [\r%d bones\d]", userName[i], userBone[i]);
			}
			case MENU_CASE_CREATE:{
				format(gText, sizeof(gText), "%s", userName[i]);
			}
		}
		menu_additem(menu, gText);
		userPlayerList[id][x++] = i;
		players++;
		
	}
	if (!players) {
		menu_destroy(menu);
		chatPrint(id, PREFIX_LINE, "That player isn't on the server!");
	} else menu_display(id, menu, item/7);
}
public choosePlayer_2(id, menu, item){
	if( item == MENU_EXIT ){
		menu_destroy(menu);
		return PLUGIN_HANDLED;
	}
	new target = userPlayerList[id][item];
	userService[id] = userPlayerList[id][item];
	
	switch(userMenuPlayer[id]){
		case MENU_VIEW_BLOCK:{
			userMoveAs[id] = target;
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 is moving blocks as^3 %s!", userName[id], userName[target]);
			return PLUGIN_CONTINUE;
		}
		case MENU_CHANGE_TEAM:{
			
			cs_set_user_team(target, get_user_team(target) == USER_ZOMBIE ? USER_HUMAN : USER_ZOMBIE );
			respawnPlayerAdmin(target);
			userRoundTeam[target] = get_user_team(target);			
			chatPrint(0, PREFIX_NORMAL, "^4 %s^1 was moved to^4 %s^1 by^4 %s ", userName[target], teamNames[get_user_team(target)][1], userName[id]);
			choosePlayer(id, item);
		
		}
		case MENU_PASSWORD:{
			clearPasswordMenu(id, target);
			return PLUGIN_CONTINUE;
		}
		case MENU_GIVING_VIP:{
			cmd_execute(id, "messagemode Amount_to_add");
		} 
		case MENU_GIVING_SVIP:{
			cmd_execute(id, "messagemode Amount_to_add");
		} 
		case MENU_GIVING_LUZCOIN:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_GIVING_NUGGET:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_GIVING_SKILLPOINT:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_GIVING_LVL:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_GIVING_TIME:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_GIVING_RESET:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_GIVING_EXP:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_PLAYER_NUGGET:{
			cmd_execute(id, "messagemode Nuggets_to_send");
		}
		case MENU_PLAYER_AWARD:{
		
			userLastAwardTime[target]		=	playedTime(target);
			chatPrint(id, PREFIX_NORMAL, "You reset the reward of^4 %s!", userName[target] ) ;
			chatPrint(target, PREFIX_NORMAL, "Your reward was reset by admin^4 %s!", userName[id] ) ;
			logBB(id, LOG_SMS, "reset", "reset the reward of [%s]", userName[target]);
	
			
		}
		case MENU_PLAYER_STAMINA:{
			if(!unlockCave[target]) {
				choosePlayer(id, target);
				return PLUGIN_CONTINUE;
			}
			
			userLastStaminaTime[target] 	= playedTime(target);
			chatPrint(id, PREFIX_NORMAL, "You reset the stamina of^4 %s!", userName[target] ) ;
			chatPrint(target, PREFIX_NORMAL, "Your goblins' stamina was reset by admin^4 %s!", userName[id] ) ;
			logBB(id, LOG_SMS, "reset", "reset the stamina of [%s]", userName[target]);
	
			
		}
		case MENU_PLAYER_MUTE:{
			
			if(!is_user_connected(target)){
				chatPrint(id, PREFIX_NORMAL, "That player has left the server!");
				choosePlayer(id, 0);
				return PLUGIN_CONTINUE;
			}
			
			if(isSuperAdmin(target)){
				chatPrint(id, PREFIX_NORMAL, "You can't mute the server's keeper!");
				choosePlayer(id, 0);
				return PLUGIN_CONTINUE;
			}
			
			muteMenuType(id);
			return PLUGIN_CONTINUE;
			/*if(isSuperAdmin(target)){
				chatPrint(id, PREFIX_NORMAL, "Nie mozesz wyciszyc opiekuna!");
				choosePlayer(id, 0);
				return PLUGIN_CONTINUE;
			}
			
			userMutePlayer[id][target] =! userMutePlayer[id][target];
			chatPrint(id, PREFIX_NORMAL, "%s sobie gracza:^3 %s", userMutePlayer[id][target] ? "Wyciszyles" : "Odciszyles", userName[target]);*/
			
			
		}
		
		case MENU_PLAYER_UNMUTE:{
			
			if(!is_user_connected(target)){
				chatPrint(id, PREFIX_NORMAL, "That player has left the server!");
				choosePlayer(id, 0);
				return PLUGIN_CONTINUE;
			}
			
			TrieDeleteKey(userMutes[id], userName[target]);
			
			new queryData[256], safeName[67], safeTarget[67], tempId[2];
			tempId[0] = id;
			tempId[1] = target;
				
			sqlQuote(userName[id], safeName, sizeof(safeName) - 1);
			sqlQuote(userName[target], safeTarget, sizeof(safeTarget) - 1);
			
			format(queryData, sizeof(queryData) - 1, "DELETE FROM `mutedplayers` WHERE `nameplayer` = '%s' AND `mutedplayer` = '%s';", safeName, safeTarget);
	
			SQL_ThreadQuery(sql, "saveStatsHandlerSql", queryData, tempId, sizeof(tempId));
			
			logBB(id, LOG_MUTE, "unmute_player", "unmuted player [%s] for themselves", userName[target]);
			
			chatPrint(id, PREFIX_LINE,  "You unmuted^3 %s^1.", userName[target]);
			
			return PLUGIN_CONTINUE;
			
		}	
		
		case MENU_PLAYER_WARNING:{
		
			userWarningInfo[id] = target;
			warningInfo(id);
			return PLUGIN_CONTINUE;
			
		}
		case MENU_PLAYER_CAMP:{
			adminResetBlock(4, id, target);
			userCheckCamp[target] = false;
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 brought back the base of^3 %s", userName[id], userName[target]);
		}
		case MENU_SELECT_PLAYER:{
			viewBlock[id] = target;
			mainMenuAdmin(id);
			return PLUGIN_CONTINUE;
		}
		case MENU_GIVING_BONES:{
			cmd_execute(id, "messagemode Amount_to_add");
		}
		case MENU_CASE_CREATE:{
			caseCreate[id][CREATE_CASE_PLAYER] = target;
			menuCreateCase(id);
			return PLUGIN_CONTINUE;
		}
	}
	choosePlayer(id, 0);
	return PLUGIN_HANDLED;
}
public reWriteBlocksParty(id, team){
	adminResetBlock(3, team, id);
}	

new Float:saveEntOrigin[4096][3];	// CZ panel: maxEnts is now glb_maxEntities

public adminResetBlock(type, id1, id2){
	new szClass[10], szTarget[7];
	new Float:fOrigin[3];
	for(new ent=firstWorldEnt(); ent<maxEnts;ent ++){
	
		if( ent >= sizeof(saveEntOrigin) ) break;
		if( !pev_valid(ent) ) continue;
		if( ent == gBarrier )  continue;
			
		entity_get_string(ent, EV_SZ_classname, szClass, sizeof(szClass));
		entity_get_string(ent, EV_SZ_targetname, szTarget, sizeof(szTarget));
		
		if( !equal(szClass, "func_wall") || containi(szTarget, "ignore") !=-1 || containi(szTarget, "JUMP")!=-1 ) continue;
		
		if( type == 0 ){			
			if( getOwner(ent) != 0 ) continue;
			engfunc( EngFunc_SetOrigin, ent, Float:{ -8192.0, -8192.0, -8192.0 } );
			unSetBlock( ent );
		}else if( type == 1 ){			
			if( getOwner(ent) != 0 ) continue ;
			entity_get_vector(ent, EV_VEC_vuser3, fOrigin );
			engfunc( EngFunc_SetOrigin, ent, fOrigin );
			unSetBlock( ent );
		}
		else if( type == 2 ){			
			if( getOwner(ent) != id1 && getOwner(ent) != id2 ) continue ;
			
			entity_get_vector(ent, EV_VEC_origin, fOrigin );
			
			userCheckCamp[id2] = true;
			
			for(new i = 0; i < 3; i ++) saveEntOrigin[ent][i] = fOrigin[i];
				
			engfunc( EngFunc_SetOrigin, ent, Float:{ -8192.0, -8192.0, -8192.0 } );
		}
		else if( type == 3 ){			
			if( getOwner(ent) != id2  ) continue;
				
			setOwner(ent, id1);
		}
		else if( type == 4){
			
			
			if( getOwner(ent) != id2 ) continue;
				
			engfunc( EngFunc_SetOrigin, ent, saveEntOrigin[ent] );	
				
			setOwner(ent, id1);
			setLastMover(ent, id1);
		}
	}	
}

public adminCommands(id, szMessage[]){
	if(isSuperAdmin(id)){			
		if( equal(szMessage, "/swiatlo")){
			light(id);
			return PLUGIN_HANDLED;
		}
		if( equal(szMessage, "/clone", 6)){
			adminLockBlock(id);
			return PLUGIN_HANDLED;
		}
		if(equal(szMessage, "/runhappy")){
			happyMenu(id);
			return PLUGIN_HANDLED;
		}
		if(equal(szMessage, "/hp", 3)){	
			new szName[33], szCommand[10], szValue[11];
			parse( szMessage,
				szCommand, 	sizeof(szCommand),
				szName, 		sizeof(szName),
				szValue,	sizeof(szValue)
			);
			new target = cmd_target(id, szName, 0);
			new gValue = str_to_num(szValue);
				
			if(!target){
				chatPrint(id, PREFIX_NORMAL, "No such player!");
				return PLUGIN_HANDLED;
			}
			if(!gValue){
				chatPrint(id, PREFIX_NORMAL, "Type how much to add!");
				return PLUGIN_HANDLED;
			}
			set_user_health(target, get_user_health(target) + gValue);			
			chatPrint(0, PREFIX_LINE, "Player^3 %s^1 got^4 %d HP^1 from^3 %s", userName[target], gValue, userName[id]);
			
			logBB(id, LOG_ADMIN, "health", "added [+%dHP] to [%s] | now has [%dHP]", gValue, userName[target], get_user_health(target));
			
			return PLUGIN_HANDLED;
		}
		if( 0 <= contain(szMessage, "/tp")){
			new szName[33], szCommand[10];
			parse( szMessage,
				szCommand, 	sizeof(szCommand),
				szName, 		sizeof(szName)
			);
			new target = cmd_target(id, szName, 0);
			if(!target){
				chatPrint(id, PREFIX_NORMAL, "No such player!");
				userVarMenu[id] = 1 ;
				menuSpecifyUser(id, szName);
				return PLUGIN_HANDLED;
			}
			userNoClip[id] = true;
			set_user_noclip(id, userNoClip[id]);
			mainMenuAdmin(id);
			new Float:fOrigin[3] = 0.0;
			pev(target, pev_origin, fOrigin);
			set_pev(id, pev_origin, fOrigin);
			
			logBB(id, LOG_ADMIN, "teleport", "teleported to player [%s]", userName[target]);
			
			return PLUGIN_HANDLED;
		}
		if( 0 <= contain(szMessage, "/tome")){
			new szName[33], szCommand[10];
			parse( szMessage,
				szCommand, 	sizeof(szCommand),
				szName, 		sizeof(szName)
			);
			
			if(equal(szName, "#all")){
				for(new i = 1; i < maxPlayers; i++){
					if(!is_user_connected(i) || !is_user_alive(i))  continue;
					
					new Float:fOrigin[3] = 0.0;
					pev(id, pev_origin, fOrigin);
					set_pev(i, pev_origin, fOrigin);	
					
				}
				logBB(id, LOG_ADMIN, "teleport", "teleported to themselves [@ALL]");
				return PLUGIN_CONTINUE;
			} else if(equal(szName, "#tt")){
				for(new i = 1; i < maxPlayers; i++){
					if(!is_user_connected(i) || !is_user_alive(i)) continue; 
					
					if(get_user_team(i) != USER_ZOMBIE) continue; 
						
					new Float:fOrigin[3] = 0.0;
					pev(id, pev_origin, fOrigin);
					fOrigin[2] += 50.0;
					set_pev(i, pev_origin, fOrigin);	
						
				}
				logBB(id, LOG_ADMIN, "teleport", "teleported to themselves [@TT]");
				return PLUGIN_CONTINUE;
			} else if(equal(szName, "#ct")){
				for(new i = 1; i < maxPlayers; i++){
					
					if(!is_user_connected(i) || !is_user_alive(i)) continue; 
					if(get_user_team(i) != USER_HUMAN) continue; 
							
					new Float:fOrigin[3] = 0.0;
					pev(id, pev_origin, fOrigin);
					set_pev(i, pev_origin, fOrigin);		
				}
				
				logBB(id, LOG_ADMIN, "teleport", "teleported to themselves [@CT]");
	
				
				return PLUGIN_CONTINUE;
			} 
			new target = cmd_target(id, szName, 0);
			if(!target){
				chatPrint(id, PREFIX_NORMAL, "No such player!");
				userVarMenu[id] = 2;
				menuSpecifyUser(id, szName);
				return PLUGIN_HANDLED;
			}
			
			if(target){
				userNoClip[id] = true;
				set_user_noclip(id, userNoClip[id]);
				mainMenuAdmin(id);
				new Float:fOrigin[3] = 0.0;
				pev(id, pev_origin, fOrigin);
				set_pev(target, pev_origin, fOrigin);
				
				logBB(id, LOG_ADMIN, "teleport", "teleported to themselves [%s]", userName[target]);
	
				
			}
			return PLUGIN_HANDLED;
		}
	}
	if(equal(szMessage, "/warn")||equal(szMessage, "/ostrzez", 8)){	
		userMenuPlayer[id] = MENU_PLAYER_WARNING;
		choosePlayer(id, 0);
		return PLUGIN_HANDLED;
	}
	if(equal(szMessage, "/a")||equal(szMessage, "/admin")){	
		if(userHelpAdmin[id]) menuPerrmissions(id);
		else mainMenuAdmin(id);
		
		return PLUGIN_HANDLED;
	}
	if(equal(szMessage, "/release")){	
		if( buildTime || prepTime ){
			Release_Zombies();	
			chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 started the round early^4  ", userName[id]);
			logBB(id, LOG_ADMIN, "release", "started the round early");
		}else chatPrint(id, PREFIX_LINE, "The round has already started^4  ");
		return PLUGIN_HANDLED;
	}
	if(equal(szMessage, "/revive", 7)){	
		new szName[33], szCommand[10];
		parse( szMessage,
			szCommand, 	sizeof(szCommand),
			szName, 		sizeof(szName)
		);
		new target = cmd_target(id, szName, 0);
		if( !target ) {
			userVarMenu[id] = 0;
			menuSpecifyUser(id, szName);
			return PLUGIN_HANDLED;
		}
		
		respawnPlayerAdmin(target);
		chatPrint(0, PREFIX_LINE, "Player^3 %s^1 was revived by^3 %s", userName[target], userName[id]);
		
		logBB(id, LOG_ADMIN, "revive", "revived: [%s]", userName[target]);
		
		
		return PLUGIN_HANDLED;
	}
	if(equal(szMessage, "/swap", 5)){	
		new szName[33], szCommand[10];
		parse( szMessage,
			szCommand, 	sizeof(szCommand),
			szName, 		sizeof(szName)
		);
		new target = cmd_target(id, szName, 0);
		if( !target ) {
			userVarMenu[id] = 0;
			menuSpecifyUser(id, szName);
			return PLUGIN_HANDLED;
		}
		
		cs_set_user_team(target, get_user_team(target) == USER_ZOMBIE ? USER_HUMAN : USER_ZOMBIE );
		respawnPlayerAdmin(target);
		userRoundTeam[target] = get_user_team(target);				
		chatPrint(0, PREFIX_LINE, "Player^3 %s^1 was moved to^4 %s^1 by^3 %s", userName[target], teamNames[get_user_team(target)][1], userName[id]);
		
		logBB(id, LOG_ADMIN, "swap", "moved player [%s] to [%s]", userName[target], teamNames[get_user_team(target)][1]);
		
		return PLUGIN_HANDLED;
	}
	if(equal(szMessage, "/mute", 5)){	
		new szName[33], szCommand[10], szValue[11];
		parse( szMessage,
			szCommand, 	sizeof(szCommand),
			szName, 		sizeof(szName),
			szValue, 	sizeof(szValue)
		);
		new target = cmd_target(id, szName, 0);
		new gValue = str_to_num(szValue);
			
		if(!target){
			chatPrint(id, PREFIX_NORMAL, "No such player!");
			return PLUGIN_CONTINUE;
		}
		if(gValue){
		
			logBB(id, LOG_MUTE, "mute", "was muted for [%d min] by [%s]", gValue, userName[target]);
			
			userMute[target]	= 	max( userMute[target] + (MINUTE*gValue), get_systime() + (MINUTE*gValue) );
			
			chatPrint(target, PREFIX_NORMAL, "You're^4 muted^1 for^4 %d^1 minutes! [Admin:^4 %s^1]", gValue, userName[id]);
			chatPrint(id, PREFIX_NORMAL, "Player^4 %s^1 is^4 muted^1 for^4 %d^1 minutes", userName[target], gValue);
		} else {
			
			logBB(id, LOG_MUTE, "unmute", "was unmuted by [%s]", userName[target]);
	
			chatPrint(target, PREFIX_NORMAL, "You're^4 unmuted^1! [Admin:^4 %s^1]", userName[id]);
			chatPrint(id, PREFIX_NORMAL, "Player^4 %s^1 is^4 unmuted", userName[target]);
			userMute[target] = 0;
		}
		return PLUGIN_HANDLED;
	}
	return PLUGIN_CONTINUE;
}
public menuSpecifyUser(id, szName[]){
	
	if(!is_user_connected(id)) return;
	
	new gText[128], szNameEdit[48];
	new menu = menu_create("\r[BaseBuilder]\y Which one?", "menuSpecifyUser_2");
	strToLower(szName);
	for( new i = 1, x = 0;  i < maxPlayers; i ++ ){
		
		if( !is_user_connected(i) || is_user_hltv(i)) continue;	
		if( containi(userName[i], szName) == -1) continue;
		
		format(szNameEdit, sizeof(szNameEdit), "\r%s\w", szName);	
		strToLower(szName);
		format(gText, sizeof(gText), "%s", userName[i]);
		strToLower(gText);
		replace_all(gText, sizeof(gText)-1, szName, szNameEdit);
		strFix(gText, userName[i]);
		menu_additem(menu, gText);
		userVarList[id][x++] = i ;
	}
	menu_display(id, menu, 0);
}
public strFix(szString[], szName[]){
	for( new i = 0, x = 0 ; i < strlen(szString); i ++){
		if(szString[i] == 92){
			i++;
			continue;
		}
		szString[i] = szName[x++];
	}
}

public strToUpper( szString[]){
	for( new i = 0 ; i < strlen(szString) ; i ++ ){		
		szString[i] = toupper(szString[i]);
	}
}
public strToLower( szString[]){
	for( new i = 0 ; i < strlen(szString) ; i ++ ){
		szString[i] = tolower(szString[i]);
	}
}
public menuSpecifyUser_2(id, menu, item){
	if( item == MENU_EXIT ){
		menu_destroy(menu);
		return;
	}
	new target = userVarList[id][item];
	switch(userVarMenu[id]){
		case 0:{
			respawnPlayerAdmin(target);
			chatPrint(0, PREFIX_LINE, "Player^3 %s^1 was revived by^3 %s", userName[target], userName[id]);
			
			logBB(id, LOG_ADMIN, "respawn", "revived player [%s] ", userName[target]);
		
		}
		case 1:{
			userNoClip[id] = true;
			set_user_noclip(id, userNoClip[id]);
			mainMenuAdmin(id);
			new Float:fOrigin[3] = 0.0;
			pev(target, pev_origin, fOrigin);
			set_pev(id, pev_origin, fOrigin);
		}
		case 2:{
			userNoClip[id] = true;
			set_user_noclip(id, userNoClip[id]);
			mainMenuAdmin(id);
			new Float:fOrigin[3] = 0.0;
			pev(id, pev_origin, fOrigin);
			set_pev(target, pev_origin, fOrigin);
		}
	}
}

public adminHelp(id){
	
	if(!bbCvar[cvarHelpEnable]){
		chatPrint(id, PREFIX_NORMAL, "Asking for help is off. The server's owner can turn it on.");
		return 1;
	}
	
	if (!prepTime){
		chatPrint(id, PREFIX_NORMAL, "Wait for the prep time");
		return 1;
	}
	if (gameTime){
		chatPrint(id, PREFIX_NORMAL, "It's too late to ask for help!");
		return 1;
	}
	if (get_user_team(id) != USER_HUMAN){
		chatPrint(id, PREFIX_NORMAL, "You have to be a builder");
		return 1;
	}
	
	if(userMaxHelp[id] <= 0){
		chatPrint(id, PREFIX_NORMAL, "You can't ask for help any more today");
		return 1;
	}
	if(userHelp[id]){
		chatPrint(id, PREFIX_NORMAL, "You've already asked for help!");
		return 1;
	}
	new space = firstFree();
	
	if(space == -1){
		chatPrint(id, PREFIX_NORMAL, "Too many players have asked for help");
		return 1;
		
	}
	userHelp[id] 		= 	true;
	needHelp[space] 		= 	id ;
	chatPrint(id, PREFIX_NORMAL, "You can ask for help^4 %d^1 more times today", userMaxHelp[id]);
	chatPrint(0, PREFIX_NORMAL, "Player^3 %s^1 is asking for help!", userName[id]);
	return 0;
}
public bool:isInHelp(id){
	
	for( new i = 0 ; i< sizeof( needHelp ) ; i ++ ){
		if( needHelp[i] == 0 ) break;
		if( needHelp[i] == id) return true;
	}
	return false;
}
public firstFree(){
	for( new i = 0 ; i< sizeof( needHelp ) ; i ++ ){
		if( needHelp[i] != 0 ) continue;
		return i;
	}
	return -1;
}	
public findHelp(index){
	for( new i = 0 ; i< sizeof( needHelp ) ; i ++ ){
		if( needHelp[i] != index ) continue;
		
		return i;
	}
	return 1;	
}
public menuAdminHelp(id){
	
	if(!is_user_connected(id)) return 0;
	
	new menu = menu_create("Who asked:", "menuAdminHelp_2");
	new target =  0;
	for( new i = 0, x = 0; i < sizeof( needHelp ); i++ ){
		if( needHelp[i] == 0 ) break;
		if( needHelp[i] == -1 ) continue;
			
		target = needHelp[i];
		menu_additem(menu, userName[target]);
		menuList[id][x++] = target;
			
	}
	menu_display(id, menu, 0);
	
	return target;
}
public menuAdminHelp_2(id,menu,item){
	if( item == MENU_EXIT ){
		menu_destroy(menu);
		return;
	}
	
	new target 	= 	menuList[id][item];
	new in 		= 	findHelp(target);
	
	new Float:fOrigin[3];
	pev(target, 	pev_origin, 	fOrigin);
	set_pev(id, 	pev_origin, 	fOrigin);
		
	needHelp[in]		=	-1;
	userHelpPoint[id]	++;
	userMaxHelp[target] 	-=	1;
	userGodMod[target]	=	true;	
	userAllowBuild[id] 	= 	true;	
	userNoClip[id]		=	true;
	userGodMod[id]		=	true;
	userVarMenu[id] 		= 	target;
	userMoveAs[id] 		= 	target;
	userHelpAdmin[id] 	= 	true;
	set_user_godmode(target, userGodMod[id]);
	set_user_noclip(id, userNoClip[id]);
	set_user_godmode(id, userGodMod[id]);
		
	chatPrint(0, PREFIX_LINE, "Admin^3 %s^1 is helping^3 %s", userName[id], userName[target]);
	logBB(id, LOG_ADMIN, "help", "is helping [%s]", userName[target]);
		
	
	menuPerrmissions(id);
	
	return;
}
public light(id){
	
	if(!is_user_connected(id)) return;
	
	new gText[256], bar[256];
	if(!lightType[0] ) format(gText, sizeof(gText),"\dLight:\r Normal");
	else format(gText, sizeof(gText),"\dLight:\r %d%%\w [\d %d/%d\w -\d %c\w ]",  ( lightType[0] * 100 / strlen(lightCharacter)), lightType[0], strlen(lightCharacter), lightCharacter[lightType[0]-1]);
	new menu = menu_create(gText, "light_2");
	barMenu(bar, sizeof(bar), lightType[0] , strlen(lightCharacter), "|", "|") ;   

	format(gText, sizeof(gText), "%s", bar);
	menu_additem(menu, bar);

		
	menu_display(id, menu, 0);
}	
public light_2(id, menu, item){
	if(item == MENU_EXIT){
		menu_destroy(menu);
		return;
	}
	switch(item){
		case 0:{
			new bufferBit[32];
			
			if((lightType[0] ++) >= strlen(lightCharacter)){
				for(new i = 0; i < 2; i ++) lightType[i] = 0;
				set_lights("#OFF");
			}	
			lightType[1] ^= ( 1 << lightType[0] - 1 );
			stringBuffer(lightType[1], bufferBit, sizeof(bufferBit));
			set_lights(bufferBit);
			light(id);
		}	
		
	}
}
stock stringBuffer(flags, buffer[], size) {
	format(buffer, size, "");
	for (new i = 0; i < sizeof(lightCharacter); i++)
	if (flags & (1 << i)) format(buffer, size, "%c", lightCharacter[i]);
}
stock barMenu(gText[], iLen, type, amount, const symbolOne[], const symbolTwo[]){
	new line = 0;
	for(new i = 0; i < type; i++) line += format(gText[line], iLen - line - 1, "\y%s\d", symbolOne);
	for(new i = 0; i < amount-type; i++)  line += format(gText[line], iLen - line - 1, "%s", symbolTwo);        
} 
public  selectAllBlockMenu(id){
	
	if(!is_user_connected(id)) return;
	
	new menu = menu_create(formatm("\r[BaseBuilder]\y Player's blocks:\w %s", userName[viewBlock[id]]), "selectAllBlockMenu_2");
	
	menu_additem(menu, formatm("\yBlocks lit up:\d[ %s\d ]^n", selectBlock[id] ? "\rYes" : "\wNo"));
	menu_additem(menu, "Change player");
	menu_additem(menu, "Remove the blocks^n");
	
	menu_additem(menu, formatm("%s++ \w -%s --^n", typeMoveBlock[id] ? "\d" : "\r", typeMoveBlock[id] ? "\r" : "\d"));
	
	if(typeMoveBlock[id]){
		menu_additem(menu, "Move\y X-");
		menu_additem(menu, "Move\y Y-");
		menu_additem(menu, "Move\y Down");
	} else {
		menu_additem(menu, "Move\r X+");
		menu_additem(menu, "Move\r Y+");
		menu_additem(menu, "Move\r Up");
	}
	menu_display(id, menu, 0);
}
public selectAllBlockMenu_2(id, menu, item){
	if(item == MENU_EXIT){
		menu_destroy(menu);
		return;
	}

	switch(item){
		case 0:{
			selectBlock[id] =! selectBlock[id];
			selectAllBlock(id);
		}
		case 1:{
			new ent; 
			get_user_aiming(id, ent);
		
			if(getOwner(ent) == 0 || !canBeMoved(id, ent)){
				chatPrint(id, PREFIX_NORMAL, "You can't select that!");
				selectAllBlockMenu(id);
				return;	
			}
			selectBlock[id] = false;
			selectAllBlock(id);
			viewBlock[id] = getOwner(ent);
			selectAllBlockMenu(id);
		}
		case 2:{
			if(selectBlock[id]){
				selectBlock[id] = false;
				adminResetBlock(2, viewBlock[id], viewBlock[id]);
			} else chatPrint(id, PREFIX_NORMAL, "Select them first, then remove!");
		}
		case 3:{
			typeMoveBlock[id] =! typeMoveBlock[id];
			selectAllBlockMenu(id);
		}
		case 4..6:{
			new szClass[10], szTarget[10];
			new Float:fOrigin[3];
			for(new ent = firstWorldEnt(); ent < 1024; ent  ++){
								
				if( !pev_valid(ent) ) continue;	
				
				entity_get_string(ent, EV_SZ_classname, szClass, 9);
				entity_get_string(ent, EV_SZ_targetname, szTarget, 9);
								
				if( !equal(szClass, "func_wall") || containi(szTarget, "ignore")!=-1 || containi(szTarget, "JUMP")!=-1) continue;
				if(getOwner(ent) != viewBlock[id]) continue;
				
				
				entity_get_vector(ent, EV_VEC_origin, fOrigin);
				pev(ent, pev_origin, fOrigin);
						
				if(item == 4){
					if(typeMoveBlock[id]) fOrigin[0] -= 10.0;
					else fOrigin[0] += 10.0;
				}
				if(item == 5){
					if(typeMoveBlock[id]) fOrigin[1] -= 10.0;
					else fOrigin[1] += 10.0;
				}
				if(item == 6){
					if(typeMoveBlock[id]) fOrigin[2] -= 10.0;
					else fOrigin[2] += 10.0;
				}
				entity_set_vector(ent, EV_VEC_origin, fOrigin);				
			}
			selectAllBlockMenu(id);
		}
		
	}
	selectAllBlockMenu(id);
}	

public adminHelpPush(id){
	
	id -= TASK_PUSH;
	
	if(!userPush[id]) return;
		
	new Float:fOrigin[3], Float:fOriginTarget[3], iOrigin[3], Float:fVelocity[3];	
	entity_get_vector(id, EV_VEC_origin, fOrigin);
		
	for( new i = 1; i < maxPlayers; i ++ ){
		
		if( i == id ) continue;
		if(isAdmin(i)) continue;
		if(buildTime || prepTime) continue;
		if(!is_user_alive(i) || get_user_team(i) != USER_ZOMBIE)  continue;
			
		entity_get_vector(i, EV_VEC_origin, fOriginTarget);

		if( get_distance_f(fOriginTarget, fOrigin) >= 200.0) continue;
			
		get_user_origin(id, iOrigin, 2);
		IVecFVec(iOrigin, fOrigin);
		entity_get_vector(id, 	EV_VEC_origin, 	fOrigin);
		entity_get_vector(i, 	EV_VEC_origin, 	fOriginTarget);
		fOriginTarget[2] = fOrigin[2];
		xs_vec_sub(fOrigin, fOriginTarget, fVelocity);
		xs_vec_normalize( fVelocity , fVelocity );		
		xs_vec_mul_scalar( fVelocity , -700.0 , fVelocity );
		fVelocity[2] *= 1.5;
		entity_set_vector(i, 	EV_VEC_velocity, 	fVelocity);
	}
	set_task(0.3, "adminHelpPush", id + TASK_PUSH);
}

public adminsPointHelp(id){	
		
	new gText[2048], iLen=0;
	
	new sizeText = sizeof(gText)-iLen-1;
	
	iLen += format(gText[iLen], sizeText, "\
					<style>\
							*{ font-size: 16px; font-family: Montserrat; color: white; text-align: center; padding: 0; margin: 0;}\
							body{border: 1px solid %s; background: #111}\
			 				b{color:%s; text-shadow: 0 0 5px %s;}\
					</style>",accentMotdColor,accentMotdColor,accentMotdColor);		
									
	iLen += format(gText[iLen], sizeText, "<p>Help by admins ( online )</p><hr size=1 color=%s>",accentMotdColor);
	iLen += format(gText[iLen], sizeText, "<table style=^"margin: 20px;width:710%^">");	
	iLen += format(gText[iLen], sizeText, "<tr><td><b>Admin</b></td><td><b>Helped</b></td></tr></br>");

	for(new i = 1; i < maxPlayers; i++){
		if(!is_user_connected(i) || is_user_hltv(i) || is_user_bot(i) || !isAdmin(i)) continue;
		
		iLen += format(gText[iLen], sizeText, "<tr><td>%s</td><td>%d</td></tr>",userName[i], userHelpPoint[i]);
	}
	iLen += format(gText[iLen], sizeText, "</table>");
	show_motd(id, gText, "Admins");
}

public lastPlayerMenu(id){

	new menu = menu_create("Players who left:", "lastPlayerMenu_2");
	
	new szName[33];
	new szDate[10];
	
	new i = 0;
	while (ArraySize(lastPlayerName) > i){
		
		ArrayGetString(lastPlayerName, i, szName, sizeof(szName) -1 );
		ArrayGetString(lastPlayerTime, i, szDate, sizeof(szDate) -1 );
		
		menu_additem(menu, fmt("%s\d -\r %s", szName, szDate));
		
		i ++;
	}
	
	if(!i) chatPrint(id, PREFIX_LINE, "Nobody has left!"); 
	else menu_display(id, menu, 0);
}	

public lastPlayerMenu_2(id, menu, item){
	
	if(item != MENU_EXIT){
		new getTime[10];
		
		ArrayGetString(lastPlayerTime, item, getTime, sizeof(getTime) -1 );
		chatPrint(id, PREFIX_NORMAL, "%s", getTime); 
		
	} else menu_destroy(menu);
}	
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
