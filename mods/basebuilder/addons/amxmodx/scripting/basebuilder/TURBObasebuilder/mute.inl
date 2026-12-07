#include <amxmodx>
#include <amxmisc>


// sqlFile.inl
// adminOptions.inl 

// - FUNCTION

public muteTrie(){
	for (new i = 1; i < 33; i++) userMutes[i] = TrieCreate();
}


public mutePlayerMenu(id){
	new menu = menu_create("Mute menu:", "mutePlayerMenu_2");
	
	menu_additem(menu, "\wMute a \yPlayer");
	menu_additem(menu, "\wUnmute a \yPlayer");

	menu_setprop(menu, MPROP_EXITNAME, "Exit");

	menu_display(id, menu, 0);
	
}
public mutePlayerMenu_2(id, menu, item){
	if(item != MENU_EXIT){
		
		userMenuPlayer[id] = !item ? MENU_PLAYER_MUTE : MENU_PLAYER_UNMUTE;
		
		choosePlayer(id, 0);
		
			
	} else menu_destroy(menu);
}

public muteMenuType(id){

	new target = userService[id];

	new menu = menu_create(fmt("\yHow long to mute\r %s", userName[target]), "muteMenuType_2");

	menu_additem(menu, "This\y Map");
	menu_additem(menu, "For\r Good");
		
	menu_setprop(menu, MPROP_EXITNAME, "Exit");

	menu_display(id, menu, 0);
			
}
public muteMenuType_2(id, menu, item){
	
	
	if(item != MENU_EXIT){
		
		new target = userService[id];
			
		if (!is_user_connected(target)) {
			chatPrint(id, PREFIX_LINE, "That player has left the server!");
			return;
		}
		
		switch(item){
			case 0:{
				TrieSetCell(userMutes[id], userName[target], 0);

				chatPrint(id, PREFIX_LINE, "You muted^4 for this map^1 the player^3 %s^1.", userName[target]);
				
				logBB(id, LOG_MUTE, "mute_player", "muted player [%s] for the MAP", userName[target]);
			}
			case 1:{
				new queryData[256], safeName[67], safeTarget[67], tempId[2];
				tempId[0] = id;
				tempId[1] = target;
				
				sqlQuote(userName[id], safeName, sizeof(safeName) - 1);
				sqlQuote(userName[target], safeTarget, sizeof(safeTarget) - 1);
				
				format(queryData, sizeof(queryData) - 1, "INSERT INTO `mutedplayers` (`nameplayer`, `mutedplayer`) VALUES ('%s', '%s');", safeName, safeTarget);
	
				SQL_ThreadQuery(sql, "saveStatsHandlerSql", queryData, tempId, sizeof(tempId));
				
				TrieSetCell(userMutes[id], userName[target], 1);
	
				chatPrint(id, PREFIX_LINE,  "You muted^4 for good^1 the player^3 %s^1.", userName[target]);
				
				logBB(id, LOG_MUTE, "mute_player", "muted player [%s] for GOOD", userName[target]);
			}
		}
			
	} else menu_destroy(menu);
	
}

public fw_SetClientListening(iReceiver, iSender, bool:bListen){
	
	if (iReceiver == iSender || !is_user_connected(iSender)) return FMRES_IGNORED;
	
	if(TrieKeyExists(userMutes[iReceiver], userName[iSender])){
		engfunc(EngFunc_SetClientListening, iReceiver, iSender, false);
		forward_return(FMV_CELL, false);
		return FMRES_SUPERCEDE;
	}
	
	if (get_systime() < userMute[iSender]){
		engfunc(EngFunc_SetClientListening, iReceiver, iSender, false);
		forward_return(FMV_CELL, false);
		return FMRES_SUPERCEDE;
	}
	
	if(OX[OX_MICRO] && (!isSuperAdmin(iSender))){
		engfunc(EngFunc_SetClientListening, iReceiver, iSender, false);
		forward_return(FMV_CELL, false);
		return FMRES_SUPERCEDE;
	}
	
	engfunc(EngFunc_SetClientListening, iReceiver, iSender, true);
	forward_return(FMV_CELL, true);
	return FMRES_SUPERCEDE;
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
