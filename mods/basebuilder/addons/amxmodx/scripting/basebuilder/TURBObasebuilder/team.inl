#include <amxmodx>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <hamsandwich>
#include <fakemeta>
#include <fakemeta_util>
#include <engine>

public menuTeamOption(id){
	
	if(!is_user_connected(id)) return;

	new gText[256], iLen = 0;
	if(userTeam[id] == 0){
		chatPrint(id, PREFIX_LINE, "You're not teamed up with that player any more!");
		return;	
	}
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "\r[BaseBuilder]\y Team menu^n^n");
	
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dTeamed up with:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], userName[userTeam[id]]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dTeam bonus:\r %0.2f%%\d more XP^n", symbolsCustom[SYMBOL_DR_ARROW], bonusExpTeam);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dIt changes every round!^n", symbolsCustom[SYMBOL_DR_ARROW]);
	
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n\y%s^t^t\dTo teleport\r ( crouch and press 1 )", symbolsCustom[SYMBOL_DR_ARROW]);
	
	new menu = menu_create(gText, "menuTeamOption_2");
	
	menu_additem(menu, "Teleport\d [\y Crouch\d ]");
	
	format(gText,sizeof(gText), "\wXP:\r %s", typeExpParty[userTeamExp[id]][0]);
	menu_additem(menu, gText);
	
	format(gText,sizeof(gText), "\wNuggets:\r %s^n", typeNuggetParty[userTeamNugget[id]][0]);
	menu_additem(menu, gText);
	
	if( buildTime || prepTime || (get_user_team(id) != get_user_team(userTeam[id])))
		menu_additem(menu, "Split up");
	else menu_additem(menu, "\dSplit up");
	
	menu_display(id, menu, 0);
}
public menuTeamOption_2(id, menu, item){
	if( item == MENU_EXIT){
		menu_destroy(menu);
		return;
	}
	switch(item){
		case 0:{
			if (buildTime || prepTime){
				if (userTeam[id] && get_user_team(id) == USER_HUMAN){
					if (is_user_alive(userTeam[id]) && is_user_connected(userTeam[id]) && get_user_team(userTeam[id]) == get_user_team(id)){
						if (pev(id, pev_button) & IN_DUCK){
							new Float:fOrigin[3] = 0.0;
							pev(userTeam[id], pev_origin, fOrigin);
							set_pev(id, pev_origin, fOrigin);
							menuTeamOption(id);
							return;
						}
						menuTeamOption(id);
						chatPrint(id, PREFIX_NORMAL, "Crouch to teleport");
					}
				}
			} else {
				chatPrint(id, PREFIX_NORMAL, "No teleporting during the round!");
				menuTeamOption(id);
			}
		}
		case 1:{
			userTeamExp[id] 		= (userTeamExp[id]+1) 	% sizeof(typeExpParty);
			chatPrint(userTeam[id], PREFIX_NORMAL, "Player^3 %s^1 %s", userName[id], typeExpParty[userTeamExp[id]][1]);
			menuTeamOption(id);	
		}
		case 2:{
			userTeamNugget[id] 	= (userTeamNugget[id]+1) % sizeof(typeNuggetParty);
			chatPrint(userTeam[id], PREFIX_NORMAL, "Player^3 %s^1 %s", userName[id], typeNuggetParty[userTeamNugget[id]][1]);
			menuTeamOption(id);	
		}
		case 3:{
			if( buildTime || prepTime ||(get_user_team(id) != get_user_team(userTeam[id]))){
				new target = userTeam[id];
				
				if( target == 0 ) return;
				
				userTeam[target] = 0;
				userTeam[id] 	 = 0;
				
				chatPrint(id, PREFIX_LINE, "Your team was split up");
				chatPrint(target, PREFIX_LINE, "Your team was split up");
			}else{
				chatPrint(id, PREFIX_LINE, "You can't split up during the round");
			}	
		}
	}
}
public teamOption(id){
	if( userTeam[id] == 0 ){
		if( menuTeam(id) == 0 ){				
			chatPrint(id, PREFIX_LINE, "Not enough players");
			return;
		}	
	} else menuTeamOption(id);
}
public menuTeam(id){

	if(!is_user_connected(id)) return 0;

	new gText[128];
	new menu = menu_create("\r[BaseBuilder]\y Who do you want to invite?", "menuTeam_2");
	
	format(gText, sizeof(gText), "\yBlock invites: %s^n", hasOption(userSaveOption[id], save_TEAM) ? "\rYES" : "\dNO");
	menu_additem(menu, gText);
	
	new x = 1;
	for( new i = 1; i < maxPlayers; i++ ){
		if( !is_user_connected(i) || !is_user_alive(i) || i == id || userRoundTeam[id] != userRoundTeam[i] || userTeamBlock[i] || hasOption(userSaveOption[i], save_TEAM)|| userTeam[i] != 0 || get_user_team(id) != get_user_team(i))  continue;
		
		format(gText, sizeof(gText), "%s", userName[i] );
		menu_additem(menu, gText);
		userVarList[id][x++] = i;
	}
	menu_display(id, menu, 0);
	return x;
}
public menuTeam_2(id,menu,item){
	if( item == MENU_EXIT ){
		menu_destroy(menu);
		return;
	}
	switch(item){
		case 0:{
			if( hasOption(userSaveOption[id], save_TEAM) ){
				removeOption(userSaveOption[id], save_TEAM);
				chatPrint(id, PREFIX_LINE, "Team invites are on");
			}else{
				addOption(userSaveOption[id], save_TEAM);
				chatPrint(id, PREFIX_LINE, "Team invites are blocked");
			}
			menuTeam(id);
		}
		default:{
			userMenuId++;
			new target = userVarList[id][item];
			
			if( !is_user_connected(target) || userRoundTeam[target] != userRoundTeam[id] || userTeamBlock[target] || userTeam[target] != 0 || get_user_team(target) != get_user_team(id)) {
				chatPrint(id, PREFIX_NORMAL, "You can't team up with that player!");
				menuTeam(id);
			}
			userTeamMenu[id] 	= userMenuId;
			userTeamMenu[target] 	= userMenuId;
			userTeamSend[target] 	= id;
			
			chatPrint(id, PREFIX_LINE, "You asked^3 %s^1 to team up", userName[target]);
			chatPrint(target, PREFIX_LINE, "You're asked to team up by^3 %s", userName[id]);
			
			menuConfirmationTeam(target);
		}
	}
}
public menuConfirmationTeam(id){

	if(!is_user_connected(id)) return;

	new gText[256], iLen = 0;
	new target = userTeamSend[id];
	
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\r[BaseBuilder]\y Someone wants to team up!^n^n");
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dThe invite is from\r %s!^n", symbolsCustom[SYMBOL_DR_ARROW], userName[target] );
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dDo you want to team up?^n", symbolsCustom[SYMBOL_DR_ARROW]);

	new menu = menu_create(gText, "menuConfirmationTeam_2");
	
	menu_additem(menu, "Yes, sure ");
	menu_additem(menu, "No, I'd rather not");
	menu_display(id, menu, 0);
}
public menuConfirmationTeam_2(id,menu,item){
	
	new target = userTeamSend[id];
	
	if( item == MENU_EXIT ){
		menu_destroy(menu);
		return;
	}
	switch(item){
		case 0:{
			if( userTeamMenu[id] != userTeamMenu[target] ){
				chatPrint(id, PREFIX_LINE, "Too late to accept");
				return;
			}
			
			if(get_user_team(id) != get_user_team(target)){
				chatPrint(id, PREFIX_LINE, "That player is in another team");
				return;
			}
			if(userTeam[id] == 0 && userTeam[target] == 0){
			
				userTeam[id]		= target;
				userTeam[target] 	= id;
				
				chatPrint(id, PREFIX_LINE, "You're teamed up with^4 %s^1 now", userName[target]);
				chatPrint(target, PREFIX_LINE, "You're teamed up with^4 %s^1 now", userName[id]);
				
				menuTeamOption(id);
				menuTeamOption(target);
				
			} else  chatPrint(id, PREFIX_LINE, "You already have a team");
		}
		case 1:{
			chatPrint(id, PREFIX_LINE, "You turned down^4 %s^1's team", userName[target]);
			chatPrint(target, PREFIX_LINE, "^4 %s^1 turned down your team", userName[id]);
			userTeam[id]		= 0;
			userTeam[target] 	= 0;
		}
	}
}
public leaveParty(id){
	new target = userTeam[id];
	if( target == 0 ) return;
	userTeam[id] 		= 0 ;
	userTeam[target] 	= 0;
	reWriteBlocksParty(id, target);
	chatPrint(target, PREFIX_LINE, "Team split up");
}
public teamLineOrSprite(id){
	if (userTeam[id] && !gameTime && !hasOption(userSaveOption[id], save_INVIS) ){
		if (teamWorks(id) && get_user_team(id) == USER_HUMAN){
			new Float:fOriginId[3] = 0.0;
			new Float:fOriginTeam[3] = 0.0;
			pev(id, pev_origin, fOriginId);
			pev(userTeam[id], pev_origin, fOriginTeam);
			if (get_distance_f(fOriginId, fOriginTeam) > 350) Create_TE_PLAYERATTACHMENT(id, userTeam[id], 40, team_spr, 10);
			if (floatsub(get_gametime(), userTeamLine[id]) > 3.55){
				userTeamLine[id] = get_gametime();
				if (get_distance_f(fOriginId, fOriginTeam) > 350) drawLine(id, fOriginId, fOriginTeam, 25,65,170, 3, 10, 0);
			}
		}
	}
}
public bool:teamWorks(id){
	return userTeam[id] && get_user_team(userTeam[id]) == get_user_team(id);
}
public bool:isWithParty(id, id2){
	if(!pev_valid(id) || !pev_valid(id2)) return false;
	if (id2 != userTeam[id]) return false;
	if (id != userTeam[id2]) return false;
	return true;
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
