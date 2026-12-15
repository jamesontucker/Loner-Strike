#include <amxmodx>
#include <amxmisc>
#include <engine>
#include <fakemeta>

public mainMenuAccount(id){
	
	if(!is_user_connected(id)) return;
	
	new gText[256];
	
	new hideIp[32]; copy(hideIp, sizeof(userIp[])-1, userIp[id]);
	for(new i = 0;  i < strlen(hideIp); i ++){
		if (i % 3 || i < 2) hideIp[i] = '*';
	}
	if(!userLogged[id] && strlen(userPassword[id]) > 1){
		format(gText, sizeof(gText), "\r[BaseBuilder]\y Accounts:^n\wLog in to use your account^n");
	} else {
		if( 1 >= strlen(userPassword[id])){
			format(gText, sizeof(gText), "\r[BaseBuilder]\y Accounts:^n\wRegister to use an account^n");
		} else {
			format(gText, sizeof(gText), "\r[BaseBuilder]\y Account:^n^n\
						  \dHello\y [\r%s\y]\d, your account's settings are here!^n^n\
						  \y%s^t^t\dYour SID:\r %s^n\y%s^t^t\dYour IP:\r %s", userName[id], symbolsCustom[SYMBOL_DR_ARROW], userSid[id],symbolsCustom[SYMBOL_DR_ARROW], hideIp);
		}
	}
	new menu = menu_create(gText, "mainMenuAccount_2");

	if(!userLogged[id] && strlen(userPassword[id]) > 1){
		format(gText, sizeof(gText), "Log in");
	} else {
		if( 1 >= strlen(userPassword[id])) format(gText, sizeof(gText), "Register");
		else format(gText, sizeof(gText), "Change password");
	}
	menu_additem(menu, gText);
	
	if(playerLogged(id)){
		menu_additem(menu, "Log out");
		menu_additem(menu, "Settings^n");
		new szSavedIP[MAXBITIP], szSavedSID[MAXBITAUTHID];
		get_user_ip(id, szSavedIP, sizeof(szSavedIP)-1, 1);
		get_user_authid(id, szSavedSID, sizeof(szSavedSID)-1);
					
		if( equal(szSavedIP, userIp[id] ) && equal(szSavedSID, userSid[id] ) )	
			menu_additem(menu, "\rAutomatic login");
		else menu_additem(menu, "\yAutomatic login\d |\w Off");
		
	}
	menu_display(id,menu,0);
}
public mainMenuAccount_2(id, menu, item){

	if( item == MENU_EXIT ){
		menu_destroy(menu);
		return PLUGIN_HANDLED;
	}
	
	switch(item){
		case 0: cmd_execute(id, "messagemode Your_password");
		case 1:{	
			if( !playerLogged(id) ){
				mainMenuAccount(id);
				return PLUGIN_HANDLED;
			}
			userLogged[id] = false;
			
			logBB(id, LOG_ACCOUNT, "logout", "logged out !!");
			
			chatPrint(id, PREFIX_NORMAL, "You're logged out!" );
		}
		case 2:{
			settingAccount(id);	
		}
		case 3:{
			if(userLogged[id]){
				new szSavedIP[MAXBITIP], szSavedSID[MAXBITAUTHID];
				get_user_ip(id, szSavedIP, sizeof(szSavedIP)-1, 1);
				get_user_authid(id, szSavedSID, sizeof(szSavedSID)-1);
				if(equal(szSavedIP, userIp[id] ) && equal(szSavedSID, userSid[id] ) ){
					chatPrint(id, PREFIX_LINE, "^3 Automatic^1 login is already on!");
					mainMenuAccount(id);
					return PLUGIN_CONTINUE; 
				}
				
				logBB(id, LOG_ACCOUNT, "update", "turned on automatic login! (IP: %s | SID: %s)", userIp[id], userSid[id]);
			
				
				chatPrint(id, PREFIX_LINE, "Your^3 automatic^1 login is updated!");
				new ip[MAXBITIP], sid[MAXBITAUTHID];
				get_user_ip(id, ip, sizeof(ip)-1, 1);
				get_user_authid(id, sid, sizeof(sid)-1);
				userIp[id] = ip;
				userSid[id] = sid;
				mainMenuAccount(id);
			}
		}
		default:  return PLUGIN_CONTINUE;
	}
	return PLUGIN_HANDLED;
}
public readPassword(id){		
	
	if(!userLoaded[id]){
		chatPrint(id, PREFIX_NORMAL, "Your account isn't loaded yet, try again" );
		return PLUGIN_HANDLED;
	}
	// (a try a second)
	static Float:lastTry[33];
	if(0.0 <= get_gametime() - lastTry[id] < 1.0){
		chatPrint(id, PREFIX_NORMAL, "Wait a second and try again" );
		return PLUGIN_HANDLED;
	}
	lastTry[id] = get_gametime();
	
	new szArg[32];

	read_argv(1, szArg, sizeof(szArg) - 1);
	replace_all(szArg, sizeof(szArg) - 1, "^"", "");
	replace_all(szArg, sizeof(szArg) - 1, " ", "");
	
	if( strlen(szArg) < 3 ){
		chatPrint(id, PREFIX_NORMAL, "That password is too short^3 ( 3 to 11 characters )" );
		mainMenuAccount(id);
		return PLUGIN_HANDLED;
	}
	if( strlen(szArg) > 11 ){
		chatPrint(id, PREFIX_NORMAL, "That password is too long^3 ( 3 to 11 characters )" );
		mainMenuAccount(id);
		return PLUGIN_HANDLED;
	}
	if (!userLogged[id] && strlen(userPassword[id]) > 1){
		if( pwCheck(szArg, userPassword[id]) ){
			userLogged[id]=true;			
			
			logBB(id, LOG_ACCOUNT, "succes", "logged in");
			
			chatPrint(id, PREFIX_NORMAL, "You're logged in" );
			mainMenuAccount(id);
		}else{
			
			logBB(id, LOG_ACCOUNT, "fail", "wrong password !!");
			
			chatPrint(id, PREFIX_NORMAL, "Wrong password!" );
		}
	} else {
		new hash[PW_SIZE];
		if(!pwMake(szArg, hash, charsmax(hash))){
			chatPrint(id, PREFIX_NORMAL, "Your password couldn't be set, try again" );
			return PLUGIN_HANDLED;
		}
		userLogged[id]=true;	
		chatPrint(id, PREFIX_NORMAL, "Your password is set" );		

		logBB(id, LOG_ACCOUNT, "change", "set a password");
		
		copy(userPassword[id], sizeof(userPassword[]) - 1, hash);
		userPasswordSave[id] = true;
		saveStatsSql(id, 1);
		mainMenuAccount(id);
	}
	
	// (handled: the password goes no further)
	return PLUGIN_HANDLED;
}

public settingAccount(id){
	
	if(!is_user_connected(id)) return;
	
	new gText[64];
	
	format(gText, sizeof(gText), "\r[BaseBuilder]\y Account settings:");
	new menu = menu_create(gText, "settingAccount_2");	
	
	menu_additem(menu, "HUD settings");
	
	
	format(gText, sizeof(gText), "Jetpack speed:\r %d", userJetpackSpeed[id]);
	menu_additem(menu, gText);
	
	
	format(gText, sizeof(gText), "Rendering: %s", userMoverBlockColor[id] == BLOCK_COLOR ? "\rColor" : userMoverBlockColor[id] == BLOCK_RENDER ? "\yRendering" : "\dTexture");
	menu_additem(menu, gText);
	
	format(gText, sizeof(gText), "Knife models: %s", hasOption(userSaveOption[id], save_MODELS) ? "\rOn" : "\dOff");
	menu_additem(menu, gText);
	
	if(userFov[id] == 90) format(gText, sizeof(gText), "Gun FOV:\y Normal^n");
	else format(gText, sizeof(gText), "Gun FOV:\r %d^n", userFov[id]);
	menu_additem(menu, gText);
	
	//format(gText, sizeof(gText), "Wiadomosci Kopalni: %s", hasOption(userSaveOption[id], save_CAVE) ? "\rWlaczone" : "\dWylaczone");
	//menu_additem(menu, gText);
	
	format(gText, sizeof(gText), "Players: %s", hasOption(userSaveOption[id], save_INVIS) ? "\rOn" : "\dOff");
	menu_additem(menu, gText);
	
	
	format(gText, sizeof(gText), "Third person view: %s", userViewCamera[id] ? "\rOn" : "\dOff");
	menu_additem(menu, gText);
	
	menu_display(id, menu, 0);
	return;
}




public settingAccount_2(id, menu, item){
	if( item == MENU_EXIT){
		menu_destroy(menu);
		return PLUGIN_CONTINUE;
	}	
	switch(item){
		case 0: {
			changeHud(id);
		}
		case 1:{
			
			if ((userJetpackSpeed[id] += 100) > 1000) 
				userJetpackSpeed[id] = 100;
			
			settingAccount(id);
		}
		case 2:{
			
			userMoverBlockColor[id] 	= (userMoverBlockColor[id]+1) 	% 3;
			settingAccount(id);
		}
		case 3:{
			if( hasOption(userSaveOption[id], save_MODELS) ){
				removeOption(userSaveOption[id], save_MODELS);
				chatPrint(id, PREFIX_LINE, "Knife models^3 on");
			}else{
				addOption(userSaveOption[id], save_MODELS);
				chatPrint(id, PREFIX_LINE, "Knife models^3 off");
			}
			settingAccount(id);
		}
		case 4:{
			if(cs_get_user_zoom(id) == CS_SET_AUGSG552_ZOOM || cs_get_user_zoom(id) == CS_SET_FIRST_ZOOM || cs_get_user_zoom(id)  == CS_SET_SECOND_ZOOM){
				chatPrint(id, PREFIX_LINE, "Turn off the^3 zoom^1 to change the^3 FOV");
				settingAccount(id);
				return PLUGIN_CONTINUE;
			}
			
			if ((userFov[id] += 5) > 150 || userFov[id] < 90) 
				userFov[id] = 90;
		
			setFov(id, userFov[id]);
			
			settingAccount(id);
		}
		case 5:{
			if( hasOption(userSaveOption[id], save_INVIS) ){
				removeOption(userSaveOption[id], save_INVIS);
				chatPrint(id, PREFIX_LINE, "Other players are shown");
			}else{
				addOption(userSaveOption[id], save_INVIS);
				chatPrint(id, PREFIX_LINE, "Other players are hidden");
			}
			settingAccount(id);
			
		}
		case 6:{
			userViewCamera[id] =! userViewCamera[id];
			if(userViewCamera[id])
				set_view(id,CAMERA_3RDPERSON);
			else set_view(id, CAMERA_NONE);
			settingAccount(id);
		}
		
	}
	return PLUGIN_CONTINUE;
}
public startLogin(id){
		
	id -= TASK_LOGIN;
	if( !is_user_connected(id) ) return;
			
	if(!playerLogged(id)){
		if(!is_user_hltv(id)){
			userSpeedAdmin[id] = 1000.0;
			
			if(!userWarningHudStart[id]){
				Display_Fade(id, 4096,4096, 4096,1, 1, 1,255);
				set_dhudmessage(255, 102, 0, -1.0, 0.2, 0, 0.5, 0.9, 0.5, 0.5);
				
				if( strlen(userPassword[id]) < 2 )
					show_dhudmessage(id, "[ Register ]^n[ Say /account | /register ]");
				else show_dhudmessage(id, "[ Log in ]^n[ Say /account | /login ]");
			}
		} else {
			
			new szCurrentTime[9];
			new szData[11];
			
			get_time("%H:%M:%S",szCurrentTime,sizeof(szCurrentTime));
			get_time("%d.%m.%Y",szData,sizeof(szData));
	
			set_dhudmessage(255, 102, 0, -1.0, 0.0, 0, 0.5, 0.9, 0.5, 0.5);
			show_dhudmessage(id, "^n[ %s - %s ]^n[ BaseBuilder ]", szCurrentTime, szData);
		}
		
			
	} else {
		userSpeedAdmin[id] = 0.0;
		remove_task(id + TASK_LOGIN);
		
	}
	set_task(0.85, "startLogin", id + TASK_LOGIN);
}

new const pointAdd[] = { 1, 3, 5, 10, 15, 25, 255 };
new userHudAdd[33][4];

public changeHud(id){
	if (!is_user_connected(id)) return PLUGIN_HANDLED;

	missionHud(id);
		
	new gText[128];
	new menu 	= 	menu_create("\r[BaseBuilder]\y HUD color\w", "changeHud_2");
	new cb 	= 		menu_makecallback("changeHud_3");
	
	format(gText, sizeof(gText), "\wColor \yRed: \r%d", userHud[id][PLAYER_HUD_RED]);
	menu_additem(menu, gText, .callback=cb);

	format(gText, sizeof(gText), "\wColor \yGreen: \r%d", userHud[id][PLAYER_HUD_GREEN]);
	menu_additem(menu, gText, .callback=cb);

	format(gText, sizeof(gText), "\wColor \yBlue: \r%d^n", userHud[id][PLAYER_HUD_BLUE]);
	menu_additem(menu, gText, .callback=cb);
	
	format(gText, sizeof(gText), "\wHow to change it: \r%s", userHudAdd[id][2] == 1 ? "Press" : "Type");
	menu_additem(menu, gText, .callback=cb);
	
	format(gText, sizeof(gText), "\%cStep: \%c%d",  userHudAdd[id][2] == 1 ? 'w' : 'd',  userHudAdd[id][2] == 1 ? 'r' : 'd', pointAdd[userHudAdd[id][0]]);
	menu_additem(menu, gText, .callback=cb);
	
	format(gText, sizeof(gText), "\%cDirection: \%c%s^n", userHudAdd[id][2] == 1 ? 'w' : 'd', userHudAdd[id][2] == 1 ? 'r' : 'd',  userHudAdd[id][1] == 0 ? "Down" : "Up");
	menu_additem(menu, gText, .callback=cb);
	
	format(gText, sizeof(gText), "\yDefault colors");
	menu_additem(menu, gText, .callback=cb);


	menu_setprop(menu, MPROP_EXITNAME, "Exit");

	menu_display(id, menu);

	return PLUGIN_HANDLED;
}
public changeHud_3(id, menu, item) {
	switch(item){
		case 4,5: {
			if(userHudAdd[id][2] == 1)
				return ITEM_ENABLED;
			else return ITEM_DISABLED;	
		}
	}	
	return ITEM_ENABLED;
}
public changeHud_2(id, menu, item){
	if (!is_user_connected(id)) return PLUGIN_HANDLED;

	if (item == MENU_EXIT) {
		menu_destroy(menu);
		return PLUGIN_HANDLED;
	}
	
	new addHud =  pointAdd[userHudAdd[id][0]];
	
	switch (item) {
		case 0: {
			if(userHudAdd[id][2]){
				if(userHudAdd[id][1]){
					if ((userHud[id][PLAYER_HUD_RED] += addHud) > 255) 
						userHud[id][PLAYER_HUD_RED] = 0;
				} else {
					if ((userHud[id][PLAYER_HUD_RED] -= addHud) < 0) 
						userHud[id][PLAYER_HUD_RED] = 255;
				}
			} else {
				userHudAdd[id][3] =0;
				client_cmd(id, "messagemode Color_value");
			}
			changeHud(id);
		}
		case 1:{
			if(userHudAdd[id][2]){
				if(userHudAdd[id][1]){
					if ((userHud[id][PLAYER_HUD_GREEN] += addHud) > 255) 
						userHud[id][PLAYER_HUD_GREEN] = 0;
				} else {
					if ((userHud[id][PLAYER_HUD_GREEN] -= addHud) < 0) 
						userHud[id][PLAYER_HUD_GREEN] = 255;
				} 
			} else {
				userHudAdd[id][3] =1;
				client_cmd(id, "messagemode Color_value");
			}
			changeHud(id);
		}
		case 2:{
			if(userHudAdd[id][2]){
				if(userHudAdd[id][1]){
					if ((userHud[id][PLAYER_HUD_BLUE] += addHud) > 255) 
						userHud[id][PLAYER_HUD_BLUE] = 0;
				} else {
					if ((userHud[id][PLAYER_HUD_BLUE] -= addHud) < 0) 
						userHud[id][PLAYER_HUD_BLUE] = 255;
				}
			} else {
				userHudAdd[id][3] =2;
				client_cmd(id, "messagemode Color_value");
			}
			changeHud(id);
		}
		case 3:{
			if(userHudAdd[id][2] == 0){
				userHudAdd[id][2] ++;
			} else {
				userHudAdd[id][2] --;
			}
			
			changeHud(id);
		}
		case 4:{
			if (++userHudAdd[id][0] >= sizeof(pointAdd)) {
				userHudAdd[id][0] = 0;
			}
			changeHud(id);
		}
		case 5:{
			if(userHudAdd[id][1] == 0){
				userHudAdd[id][1] ++;
			} else {
				userHudAdd[id][1] --;
			}
			
			changeHud(id);
		}
		case 6: {
			userHud[id][PLAYER_HUD_RED] = 255;//120;
			userHud[id][PLAYER_HUD_GREEN] = 0;// 255;
			userHud[id][PLAYER_HUD_BLUE] = 60;//60;
			
			userHudAdd[id][0] = 4;
			userHudAdd[id][1] = 1;
			userHudAdd[id][2] = 1;
			userHudAdd[id][3] = 0;
			
			changeHud(id);
		}
	}
	menu_destroy(menu);
	return PLUGIN_CONTINUE;
}
public readColor(id){

	new szArg[7];
	read_argv(1, szArg, sizeof(szArg)-3);
	
	new color = str_to_num(szArg)%256;
	
	switch(userHudAdd[id][3]){
		case 0: userHud[id][PLAYER_HUD_RED] = color;
		case 1: userHud[id][PLAYER_HUD_GREEN] = color;		
		case 2: userHud[id][PLAYER_HUD_BLUE] = color;		
	}
	changeHud(id);
}
public missionHud(id){
	if(userHud[id][PLAYER_HUD_RED] == 1 && userHud[id][PLAYER_HUD_GREEN] == 1 && userHud[id][PLAYER_HUD_BLUE] == 1 ){
		addSecretMission(id, mission_secret_COLOR, 1);
	}
	
}


public bool:playerLogged(id){
	// CZ panel: bots are always "logged in"; the account password is optional (a player who never set
	// one plays straight away), and if the database isn't available nobody is locked out.
	if(is_user_bot(id)) return true;
	if(!sqlConnected) return true;
	if(!userLoaded[id]) return false;
	if(strlen(userPassword[id]) < 2) return true;
	return userLogged[id];
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
