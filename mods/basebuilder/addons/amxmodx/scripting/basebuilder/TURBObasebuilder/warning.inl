#include <amxmodx>
#include <amxmisc>
#include <fun>
#include <cstrike>
#include <fakemeta>
#include <fakemeta_util>
#include <engine>
#include <hamsandwich>
#include <sqlx>


public warningInfo(id){
	
	if(!isAdmin(id)) return PLUGIN_CONTINUE;
	
	userWarningAccept[id] = false;
	
	new target = userWarningInfo[id];
	
	
	new gText[1756], iLen;

	iLen = format(gText[iLen], sizeof(gText)-iLen-1, "\r[BaseBuilder]\y About the player\r %s:^n", userName[target]);
	
	if( userWarningAmount[target] == 0)
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r1.\y Warnings\d [\rNone\d]");
	else iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r1.\y Warnings\d [\w%d\d/\w%d\d]", userWarningAmount[target], MAXWAR);
	
	if( userWarningAmount[target] >= MAXWAR)
		iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\d2. Add a warning");
	else iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r2.\w Add a warning");
	
	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n^n\r0.\w Exit");
	
	showMenu(id, B1 | B2 | B0, gText, -1, "warningInfo"  );
	return PLUGIN_HANDLED;
}

public warningInfo_2(id, item){
	new target = userWarningInfo[id];
	switch(item){
		case 0:{
			loadStatsSql(id,9);
			loadStatsSql(target,9);
			loadStatsSql(id, 10);
		}
		case 1:{
			if(target == id && !isSuperAdmin(id)){
				chatPrint(id, PREFIX_LINE, "You can't warn yourself!");
				warningInfo(id);
				return;
			}
			if(userWarningAmount[target] >= MAXWAR){
				chatPrint(id, PREFIX_LINE, "That player already has^3 %d warnings^1! Remove one to add a new one!", MAXWAR);
				warningInfo(id);
				return;
			}
			client_print(id, print_center, "Type what the warning is for!");
			client_cmd(id, "messagemode warning");
		}		
	}	
}
public writeWarning(id){
	
	new target = userWarningInfo[id];
	
	new szArg[MAXLEN];
	
	read_args(szArg, sizeof(szArg) - 1);
	remove_quotes(szArg);
	trim(szArg);
	
	if(userWarningAmount[target] >= MAXWAR){
		chatPrint(id, PREFIX_LINE, "That player already has^3 %d warnings^1! Remove one to add a new one!", MAXWAR);
		warningInfo(id);
		return;
	}
	if (equal(szArg, "") || strlen(szArg) <  1 ) {
		chatPrint(id, PREFIX_LINE, "You didn't type anything!");
		warningInfo(id);
		return;
	}
	new globalTime[32], map[33]; 
	
	get_time("%d.%m.%Y - %H:%M:%S",globalTime,sizeof(globalTime));
	get_mapname(map, sizeof(map));
	
	userWarningName[target] = szArg;
	userWarningTime[target] = globalTime;
	userWarningMap[target] = map;
	userWarningPlayer[target] = userName[target];
	userWarningAdmin[target] = userName[id];

	warningAddMenu(id);
}
public warningAddMenu(id){
	
	new target = userWarningInfo[id];
	
	new gText[1756], iLen;

	iLen = format(gText[iLen], sizeof(gText)-iLen-1, "\r[BaseBuilder]\y About this warning^n^n");
	
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dPlayer:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], userWarningPlayer[target]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dAdmin:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], userWarningAdmin[target]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dAbout:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], userWarningName[target]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dMap:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], userWarningMap[target]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dTime:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], userWarningTime[target]);

	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r1.\w Save %s", userWarningAccept[id] ? "\r[CONFIRM]":"");
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r2.\y Change the text");
	
	iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n^n\r0.\w Exit");
	
	showMenu(id, B1 | B2| B0, gText, -1, "warningAddMenu"  );
	return PLUGIN_HANDLED;
}
public warningAddMenu_2(id, item){
	new target = userWarningInfo[id];
	
	switch(item){
		case 0:{
			if(!userWarningAccept[id]){
				userWarningAccept[id] = true;
				warningAddMenu(id);
				return;
			}
			
			chatPrint(target, PREFIX_LINE, "You got a warning from^3 %s^1!", userName[id]); 
			chatPrint(target, PREFIX_LINE, "For:^3 %s", userWarningName[target]); 
			chatPrint(id, PREFIX_LINE, "You warned^3 %s", userName[target]); 
			
			userWarningHudTarget[target] = id;
			userWarningHudStart[target] = true;
			userWarningHudTime[target] = 10;
			userWarningHudInfo[target] = userWarningName[target];
			
			userWarningAmount[target] ++;
			
			if(!task_exists(target + TASK_WARNINGHUD)) set_task(0.0, "hudWarning", target + TASK_WARNINGHUD);
			
			saveWarning(id, target);
		}
		case 1:{
			client_print(id, print_center, "Type what the warning is for");
			warningAddMenu(id);
			client_cmd(id, "messagemode warning");
		}
	}
}
public warningList_2(id, menu, item){
	
	if(item == MENU_EXIT){
		menu_destroy(menu);
		return;
		
	}	
	new target = userWarningMenu[id][item];
	userWarningItem[id] = target;

	loadDescWarning(id);
}
public loadDescWarning(id){
	
	if(is_user_hltv(id)) return PLUGIN_CONTINUE;
		
	if (!sqlConnected) {
		log_amx("[SQL-LOG] No connection");
		return PLUGIN_CONTINUE;
	}
	
	new queryData[512];
	new tempId[3];
	
	tempId[0] = id;
	tempId[1] = userWarningInfo[id];
	tempId[2] = userWarningItem[id];

	format(queryData, sizeof(queryData), "\
		SELECT `warnings`.*, `playerWarning`.`name` AS `gracz`, `adminWarning`.`name` AS `admin`\
		FROM `warnings`\
		LEFT JOIN `players` AS `playerWarning` ON `warnings`.`idplayer` = `playerWarning`.`idplayer`\
		LEFT JOIN `players` AS `adminWarning` ON `warnings`.`idadmin` = `adminWarning`.`idplayer`\
		WHERE `warnings`.`idwarning`='%d'", tempId[2]);

	SQL_ThreadQuery(sql, "loadDescWarning_2", queryData, tempId, sizeof(tempId));

	return PLUGIN_CONTINUE;
}
public loadDescWarning_2(failState, Handle:query, error[], errorNum, tempId[], dataSize){
	
	new id 		= 	tempId[0];

	if (failState){
		if (failState == TQUERY_CONNECT_FAILED) log_amx("[SQL-LOG] Couldn't connect to the SQL database. Error: %s (%d)", error, errorNum);
		else if (failState == TQUERY_QUERY_FAILED) log_amx("[SQL-LOG] A threaded query failed. Error: %s (%d)", error, errorNum);
		return PLUGIN_HANDLED;
	}	
	
	new gText[1756], iLen = 0, szInfo[5][70];
	
	SQL_ReadResult(query, SQL_FieldNameToNum(query, "desc"), szInfo[0], sizeof(szInfo[]));
	SQL_ReadResult(query, SQL_FieldNameToNum(query, "gracz"), szInfo[1], sizeof(szInfo[]));
	SQL_ReadResult(query, SQL_FieldNameToNum(query, "admin"), szInfo[2], sizeof(szInfo[]));
	SQL_ReadResult(query, SQL_FieldNameToNum(query, "time"), szInfo[3], sizeof(szInfo[]));
	SQL_ReadResult(query, SQL_FieldNameToNum(query, "map"), szInfo[4], sizeof(szInfo[]));

	iLen = format(gText[iLen], sizeof(gText)-iLen-1, "\r[BaseBuilder]\y About this warning^n^n");
	
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dPlayer:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], szInfo[1]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dAdmin:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], szInfo[2]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dAbout:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], szInfo[0]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dMap:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], szInfo[4]);
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "\y%s^t^t\dTime:\r %s^n", symbolsCustom[SYMBOL_DR_ARROW], szInfo[3]);

	if(isSuperAdmin(id)){
		iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n\r1.\w Remove %s", userWarningAccept[id] ? "\r[CONFIRM]":"");
		iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\r2.\y Change the text");
	} else {
		iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n\d1. Remove");
		iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n\d2. Change the text");
	}
	
	
	iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n^n\r0.\w Exit");
	
	
	showMenu(id, B1 | B2| B0, gText, -1, "warningDesc");	
	return PLUGIN_HANDLED;
}
public warningDesc_2(id, item){
	switch(item){
		case 0:{
			
			if(!isSuperAdmin(id)) {
				chatPrint(id, PREFIX_LINE, "You can't do that!");
				loadDescWarning(id);
				return;
			}
			if(!userWarningAccept[id]){
				userWarningAccept[id] = true;
				loadDescWarning(id);
				return;
			}
			removeWarning(id);
		}
		case 1:{
			if(!isSuperAdmin(id)) {
				chatPrint(id, PREFIX_LINE, "You can't do that!");
				loadDescWarning(id);
				return;
			}
			loadDescWarning(id);
			client_print(id, print_center, "Type the warning's new text!");
			client_cmd(id, "messagemode change_desc");
	
		}
	}
}
public  updateWarning(id){
	
	new queryData[512], tempId[3];
	
	tempId[0] = id;
	tempId[1] = userWarningInfo[id];
	tempId[2] = userWarningItem[id];
	
	new szArg[MAXLEN];
	
	read_args(szArg, sizeof(szArg) - 1);
	remove_quotes(szArg);
	trim(szArg);
	
	if (equal(szArg, "") || strlen(szArg) <  1 ) {
		chatPrint(id, PREFIX_LINE, "You didn't type anything!");
		return ;
	}


	if(is_user_connected(tempId[1])){
		chatPrint(tempId[1], PREFIX_LINE, "Admin^3 %s^1 changed the text of your warning!", userName[id]);
		chatPrint(id, PREFIX_LINE, "You changed the text of the warning of^3 %s", userName[tempId[1]]);
	} else{
		chatPrint(tempId[1], PREFIX_LINE, "The player whose warning you wanted to change isn't on the server");
		return;
	}
	
	new safeDesc[MAXLEN * 2 + 1];
	sqlQuote(szArg, safeDesc, sizeof(safeDesc) - 1);
	
	format(queryData, sizeof(queryData) - 1, "UPDATE `warnings` SET `desc`='%s' WHERE `idplayer`='%d' AND `idwarning`='%d'", safeDesc, userSqlId[tempId[1]], tempId[2]);
	SQL_ThreadQuery(sql, "saveStatsHandlerSql", queryData, tempId, sizeof(tempId));
	
	logBB(id, LOG_WARNING, "update", "updated a warning of [%s], new text [%s]", userName[tempId[1]], szArg);
			

			
	loadDescWarning(id);
}
public  removeWarning(id){
	
	new queryData[256], tempId[3];
	
	tempId[0] = id;
	tempId[1] = userWarningInfo[id];
	tempId[2] = userWarningItem[id];
	
	if(is_user_connected(tempId[1])){
		chatPrint(tempId[1], PREFIX_LINE, "Admin^3 %s^1 removed a warning of yours!", userName[id]);
		chatPrint(id, PREFIX_LINE, "You removed a warning of^3 %s^1 ", userName[tempId[1]]);
	} else{
		chatPrint(tempId[1], PREFIX_LINE, "The player whose warning you wanted to remove isn't on the server");
		return;
	}
	
	userWarningAmount[tempId[1]] --;
	
	format(queryData, sizeof(queryData), "DELETE FROM `warnings` WHERE `idplayer`='%d' AND `idwarning`='%d'", userSqlId[tempId[1]], tempId[2]);
	SQL_ThreadQuery(sql, "saveStatsHandlerSql", queryData, tempId, sizeof(tempId));
	

	logBB(id, LOG_WARNING, "delete", "removed a warning of [%s] ID [%d]", userName[tempId[1]], tempId[2]);
	
	
	userWarningAccept[id] = false;
	warningInfo(id);
}
public saveWarning(id, target){
	new queryData[512], safeDesc[MAXLEN * 2 + 1], safeMap[MAXLEN * 2 + 1], tempId[2];
	
	sqlQuote(userWarningName[target], safeDesc, sizeof(safeDesc) - 1);
	sqlQuote(userWarningMap[target], safeMap, sizeof(safeMap) - 1);
	
	tempId[0] = id;
	tempId[1] = target;
			
	format(queryData, sizeof(queryData), "\
				INSERT INTO `warnings` (`idplayer`, `idadmin`, `desc`, `time`, `map`)\
				VALUES (%d,%d,'%s','%s','%s')", userSqlId[target], userSqlId[id], safeDesc, userWarningTime[target], safeMap);
	
	SQL_ThreadQuery(sql, "saveStatsHandlerSql", queryData, tempId, sizeof(tempId));

	logBB(id, LOG_WARNING, "add", "warned [%s] text [%s] time [%s] map [%s]", userName[tempId[1]], userWarningName[target], userWarningTime[target], userWarningMap[target]);
	
	userWarningAccept[id] = false;
	warningInfo(id);
}

public hudWarning(id){
	id -= TASK_WARNINGHUD;
	
	if(!is_user_connected(id)) return;
	if(!userWarningHudStart[id]) return;
	
	if(entity_get_int(id, EV_INT_button) & IN_JUMP ) userWarningHudTime[id] --;
	else userWarningHudTime[id] = 10;
	
	
	Display_Fade(id,128, 128, 128,200, 0, 0, 150);

	set_dhudmessage(255, userWarningHudTime[id] % 2 == 0 ? 0 : 255, userWarningHudTime[id] % 2 == 0 ? 0 : 255, -1.0, 0.4, 0, 0.0, 1.0, 0.01, 0.02);
	show_dhudmessage(id, "!== WHY YOU WERE WARNED ==!^n%s", userWarningHudInfo[id]);
	
	set_dhudmessage(255, userWarningHudTime[id] % 2 == 0 ? 0 : 255, userWarningHudTime[id] % 2 == 0 ? 0 : 255, -1.0, 0.55, 0, 0.0, 1.0, 0.01, 0.02);
	show_dhudmessage(id, "You got a warning from: %s^nHold space for %d seconds^nto say you've read it!", userName[userWarningHudTarget[id]], userWarningHudTime[id]);
	
	Display_Fade(id,(1<<12),(1<<12),(1<<12),255, 0, 0, 190);
	
	if(userWarningHudTime[id] > 1) set_task(0.9, "hudWarning", id + TASK_WARNINGHUD);
	else {
		userWarningHudInfo[id] = "";
		userWarningHudStart[id] = false;
		userWarningHudTime[id] = 0;
		remove_task(id, TASK_WARNINGHUD);
		return;
	}
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
