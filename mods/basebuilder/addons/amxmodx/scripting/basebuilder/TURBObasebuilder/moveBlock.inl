#include <amxmodx>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <hamsandwich>
#include <fakemeta>
#include <fakemeta_util>
#include <engine>

stock canBeMoved(id, ent){
	if(ent == gBarrier) return 0;
	if(!pev_valid(ent)) return 0;
		
	new szClass[32], szTarget[64];
	entity_get_string(ent, EV_SZ_classname, szClass, charsmax(szClass));
	entity_get_string(ent, EV_SZ_targetname, szTarget, charsmax(szTarget));
	if( isAdmin(id) ){
		if( isPlayer(ent) || ( equal(szClass, "func_wall") && containi(szTarget, "ignore")==-1 &&  !equal(szTarget, "barrier") && !equal(szTarget, "JUMP"))) 
			return ent;
	}else 
		if( equal(szClass, "func_wall") && containi(szTarget, "ignore")==-1 &&  !equal(szTarget, "barrier") && !equal(szTarget, "JUMP") ) 
			return ent;
	return 0;		
}
stock bool:canIMoveIt(id,ent){
	if( getOwner(ent) == 0 || getOwner(ent) == id || userClone[id] || ( isAdmin(id) && userAllowBuild[id] ) || userTeam[id] == getOwner(ent))
		return true;
	return false;
}
public buildingMain(id){	
	buildingInfo(id);
	buildingBuild(id);
}
public buildingInfo(id){	
	new gText[256], iLen;
	
	if(!playerLogged(id)) return PLUGIN_CONTINUE;
	
	new ent;
	get_user_aiming(id, ent);

	new Float:cordy =  0.15, Float:cordx =  -1.0;
	
	#if defined CHRISTMAS_ADDON
		openMenuTree(id, ent, cordx, cordy);
	#endif
	
	caseInfo(id, ent, cordx, cordy);

	if( ent != 0 && !userWarningHudStart[id]){
		if( get_gametime()-userAimingHud[id] >= 0.2){
			
			if( canBeMoved(id, ent) && !isPlayer(ent)){
				
				if(userMoveAs[id] != id && isAdmin(id)) iLen += format(gText[iLen], sizeof(gText)-1-iLen,  "[ Moving blocks as: %s ]^n",userName[userMoveAs[id]] );
				
				if( getOwner(ent) == 0 ){
					iLen += format(gText[iLen], sizeof(gText)-1-iLen,  "Press 'F' to copy^n");
					iLen += format(gText[iLen], sizeof(gText)-1-iLen, "-- ! --",pev(ent, pev_team) );
					
				}else{
					if( getMover(ent) == 0 ){
						iLen += format(gText[iLen], sizeof(gText)-1-iLen, "[ %s ]", userName[getOwner(ent)]);
						iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n[ %s ]", userName[getLastMover(ent)]);
					}else{
						if( !isPlayer(ent) && getRotateBlock(ent, 0))					
							iLen += format(gText[iLen], sizeof(gText)-1-iLen, "Press 'Q' to turn it^n");
						iLen += format(gText[iLen], sizeof(gText)-1-iLen, "[ %s ]", userName[getMover(ent)]);
					}
				}
				if( userClone[id] ) iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n[ Copying ]", userName[getMover(ent)]);
				
				if(userPushBlock[id]) iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n[ %s ]", userPushBlock[id] > 0 ? formatm("%d times slower", floatround(userPushBlock[id])) : "");
				if( userBlocksUsed[id] > 0 && buildTime) iLen += format(gText[iLen], sizeof(gText)-1-iLen, "^n[ %d/%d ]", userBlocksUsed[id], (isSVip(id) ? bbCvar[cvarMoveMaxBlockSVip] : isVip(id) ? bbCvar[cvarMoveMaxBlockVip] : bbCvar[cvarMoveMaxBlock]));
		
				set_hudmessage(userHud[id][PLAYER_HUD_RED], userHud[id][PLAYER_HUD_GREEN], userHud[id][PLAYER_HUD_BLUE], cordx, cordy, 0, 0.1, 0.1, 0.1, 0.1);
				show_hudmessage(id, "%s", gText);
			}
			if(isPlayer(ent)){
				if( is_user_connected( ent) && is_user_alive( ent)){
			
					if(get_user_team( ent) == USER_HUMAN) set_hudmessage(25, 125, 255, cordx, cordy, 0, 0.1, 0.1, 0.1, 0.1)	;
					else set_hudmessage(255, 125, 25, cordx, cordy, 0, 0.1, 0.1, 0.1, 0.1);
						
					new zombie[33], human[33];
					format(zombie, sizeof(zombie), "[ Class: %s ]", classesZombies[userClass[ent]][0]);
					format(human, sizeof(human), "[ Class: %s ]", classesHuman[userClassHuman[ent]][0]);
						
					iLen += format(gText[iLen], sizeof(gText)-iLen-1, "[ %s: %s#%04d | Health: %d ]^n%s", isVip(ent) ? "Vip" : "Player", userName[ent],userSqlId[ent],  get_user_health(ent), get_user_team( ent) == USER_ZOMBIE ? zombie : human);
					if(has_flag(id, "a")) iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n~ [AFK: %0.2f%%] ~^n", userAfkValue[ ent ]);
					if(userDeathPrice[ent][PRICE_START] && !userDeathPrice[ent][PRICE_LOST]){
						iLen += format(gText[iLen], sizeof(gText)-iLen-1, "^n[ Pays: %d nuggets | God spots: %s ]^n", userDeathPrice[ent][PRICE_DEATH], userDeathPrice[ent][PRICE_GOD] ? "Yes" : "No");
						if(userDeathPrice[ent][PRICE_CLASS] == class_TOTAL)
							iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "[ All zombies | ");
						else iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "[ Zombie: %s | ", classesZombies[userDeathPrice[ent][PRICE_CLASS]][0]);
						if(userDeathPrice[ent][PRICE_TIME] == 0)
							iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "Time: whole round ]^n");
						else iLen += format(gText[iLen], sizeof(gText) - iLen - 1, "Time: %d:%s%d ]^n",userDeathPrice[ent][PRICE_TIME]/60, (userDeathPrice[ent][PRICE_TIME]%60 < 10 ? "0" : ""), userDeathPrice[ent][PRICE_TIME]%60);
					}
					show_hudmessage(id, "%s", gText);
				}
			}
			userAimingHud[id] = get_gametime();
		}
	}
	return PLUGIN_CONTINUE;
}
public hookEnt(id){
	new ent, body;
	get_user_aiming(id, ent, body);
	
	
	if(!buildTime && roundGood){
		if(!userAllowBuild[id]) return PLUGIN_CONTINUE;
	}
	
	if (id != userMoveAs[id] && userMoveAs[id] && userAllowBuild[id]){
		chatPrint(id, PREFIX_NORMAL, "You're moving blocks as^3 %s", userName[userMoveAs[id]]);
	}
	
	
	if( canBeMoved(id, ent) && canIMoveIt(id,ent)){
		if( !isPlayer(ent) ){
			if( getOwner(ent) == 0 || userClone[id] ){
				if( userBlocksUsed[id] >= (isSVip(id) ? bbCvar[cvarMoveMaxBlockSVip] : isVip(id) ? bbCvar[cvarMoveMaxBlockVip] : bbCvar[cvarMoveMaxBlock]) ){
					set_dhudmessage(255, 0, 0, -1.0, 0.40, 0, 6.0, 3.0);
					show_dhudmessage(id, " You've used every block you can ");				
					return PLUGIN_CONTINUE;
				}
				if(!isSuperAdmin(id) && buildTime)
					userBlocksUsed[id] ++ ;
			}
			if( userClone[id] || getLock(ent) == 2 ||  extraClone ){
				new cloneEnt = createClone(ent);
				if( pev_valid(cloneEnt) ){	
					new mover;
					if (userMoveAs[id])  mover = userMoveAs[id];
					else mover = id;
					setOwner(cloneEnt, getOwner(mover));
					addMission(id, mission_CLONE, 1);
					ent = cloneEnt;				
				}
				userClone[id]=false;
			}
			if( getOwner(ent) == 0 ){
				new mover;
				if (userMoveAs[id])  mover = userMoveAs[id];
				else mover = id;
				setOwner(ent, mover);
			}
			setMover(ent, id);
		}
		userGrab[id] = ent;
		grabEnt(id, ent, body);
		emitGameSound(id, sound_MOVESTART);
	}
	return PLUGIN_CONTINUE;
}

public selectAimingMoveAs(id){
	if (isAdmin(id)){
		new ent, body;
		
		get_user_aiming(id, ent, body, 9999);
		if (!isPlayer(ent)){
			new szClass[10], szTarget[7];
			entity_get_string(ent, EV_SZ_classname, szClass, sizeof(szClass));
			entity_get_string(ent, EV_SZ_targetname, szTarget, sizeof(szTarget));
			if (equal(szClass, "func_wall") && !equal(szTarget, "ignore")){
				if (getOwner(ent)) ent = getOwner(ent);
				else ent = id;
			} else ent = id;
		}
		if (userMoveAs[id] != ent){
			userMoveAs[id] = ent;
			chatPrint(id, PREFIX_NORMAL, "You're moving blocks as^3 %s", userName[userMoveAs[id]]);
		}
		return PLUGIN_CONTINUE;
	}
	return PLUGIN_CONTINUE;
}

public grabEnt(id, ent, body){
	
	new Float:fOrigin[3], iAiming[3], Float:fAiming[3];
	
	
	get_user_origin(id, iAiming, 3);
	IVecFVec(iAiming, fAiming);
	
	entity_get_vector(ent, EV_VEC_origin, fOrigin);
	entity_set_vector(ent, EV_VEC_vuser4, fOrigin);

	fOffset[id][0] = fOrigin[0] - fAiming[0];
	fOffset[id][1] = fOrigin[1] - fAiming[1];
	fOffset[id][2] = fOrigin[2] - fAiming[2];
	
	new ent2, body2;
	userLength[id] = get_user_aiming(id, ent2, body2);
	
	if( userPushBlock[id] > 0 ) entity_get_vector(ent, EV_VEC_origin, fOriginSave[id]);
	
	if( !isPlayer(ent) ){
		set_pev(ent, pev_movetype, 	MOVETYPE_FLY);
		set_pev(ent, pev_solid, 	SOLID_SLIDEBOX);
		addMission(id, mission_BUILD, 1);
		colorBlock(id);
	}else{
		userHudMoving[ent] = id;
		set_user_noclip(ent, 1);
	}		
}
public colorBlock(id){
	new ent = userGrab[id];
	if(userMoverBlockColor[id] == BLOCK_COLOR){
		new Float:fColor[3];
		fColor[0] = random_float(0.0, 255.0);
		fColor[1] = random_float(0.0, 255.0);
		fColor[2] = random_float(0.0, 255.0);
	
		set_pev(ent,pev_renderfx, kRenderFxPulseFast);
		set_pev(ent,pev_rendermode,kRenderTransColor);
		set_pev(ent,pev_rendercolor, fColor );	
		set_pev(ent,pev_vuser2, fColor);
		set_pev(ent,pev_renderamt, 200.0 );
		
	} else if(userMoverBlockColor[id] == BLOCK_RENDER){
		set_pev(ent,pev_renderfx, kRenderFxNone);
		set_pev(ent,pev_rendermode,kRenderTransTexture);
		set_pev(ent,pev_renderamt, 200.0 );
		
	} else if(userMoverBlockColor[id] == BLOCK_NORENDER){
		set_pev(ent,pev_renderfx, kRenderFxNone);
		set_pev(ent,pev_rendermode,kRenderNormal);	
	}
}
public moveEnt(id){
	new iOrigin[3], iLook[3], Float:fOrigin[3], Float:fLook[3], Float:vMoveTo[3], Float:fLength;
	    
	get_user_origin(id, iOrigin, 1);
	IVecFVec(iOrigin, fOrigin);
	get_user_origin(id, iLook, 3);
	IVecFVec(iLook, fLook);
		
	fLength = get_distance_f(fLook, fOrigin);
	if (fLength == 0.0) fLength = 1.0;

	vMoveTo[0] = (fOrigin[0] + (fLook[0] - fOrigin[0]) * userLength[id] / fLength) + fOffset[id][0];
	vMoveTo[1] = (fOrigin[1] + (fLook[1] - fOrigin[1]) * userLength[id] / fLength) + fOffset[id][1];
	vMoveTo[2] = (fOrigin[2] + (fLook[2] - fOrigin[2]) * userLength[id] / fLength) + fOffset[id][2];
	vMoveTo[2] = float(floatround(vMoveTo[2], floatround_floor));

	
	if( userPushBlock[id] > 0 ){
		new Float:vecMoved[3];
		vecMoved[0]	=	fOriginSave[id][0]+((vMoveTo[0]-fOriginSave[id][0])/userPushBlock[id]);
		vecMoved[1]	=	fOriginSave[id][1]+((vMoveTo[1]-fOriginSave[id][1])/userPushBlock[id]);
		vecMoved[2]	=	fOriginSave[id][2]+((vMoveTo[2]-fOriginSave[id][2])/userPushBlock[id]);
		entity_set_origin(userGrab[id], vecMoved);
	}else entity_set_origin(userGrab[id], vMoveTo);
}
public stopEnt(id){
	if( userGrab[id] != 0 ){
				
		new ent=userGrab[id];		
		userGrab[id] = 0;
					
		if( pev_valid(ent) && !isPlayer(ent)){
			
			set_pev(ent,pev_rendermode,kRenderNormal);		
				
			delMover(ent);
			setLastMover(ent, id);
		}
		
		if( !isPlayer(ent) ) set_task(0.1, "prev", ent);	
		else{
			userHudMoving[ent] = 0;
			set_user_noclip(ent, 0);
		}
		emitGameSound(id, sound_MOVESTOP);
	}
}
public prev(ent){
	if(!pev_valid(ent)) return;
	if(ent == 0) return;
	if( getMover(ent) == 0 ){	
		set_pev(ent, pev_movetype, MOVETYPE_PUSH);
		set_pev(ent, pev_solid, SOLID_BSP);		
	}
}

public buildingBuild(id){	
	
	if( !userAllowBuild[id] ){
		if( ( get_user_team(id) != USER_HUMAN || ( !buildTime && roundGood )) ) return PLUGIN_CONTINUE;
	}
	if( pev(id, pev_button) & IN_USE ) {	
		
		if( userGrab[id] == 0 ){		
			if( !userCanGrab[id] ) hookEnt(id);
		}else{
			if( userClone[id] && !isPlayer(userGrab[id])){
				if( userBlocksUsed[id] >= (isSVip(id) ? bbCvar[cvarMoveMaxBlockSVip] : isVip(id) ? bbCvar[cvarMoveMaxBlockVip] : bbCvar[cvarMoveMaxBlock])){
					set_dhudmessage(255, 0, 0, -1.0, 0.40, 0, 6.0, 3.0);
					show_dhudmessage(id, " You've used every block you can ");	
				}else {
					
					new cloneEnt = createClone(userGrab[id]);
				
					if( pev_valid(cloneEnt) ){				
						new ent;
						get_user_aiming(id, ent);
					
						new mover;
						if (userMoveAs[id])  mover = userMoveAs[id];
						else mover = id;
						stopEnt(id);
						ent = cloneEnt;					
						userGrab[id] = ent;
						
						if(!isSuperAdmin(id) && buildTime)
							userBlocksUsed[id] ++ ;
							
						setOwner(ent, mover);
						setMover(ent, mover);	
						colorBlock(id);
						addMission(id, mission_CLONE, 1);
					}
					
					
					
				}
				userClone[id]=false;
			}
			moveEnt(id);
		}
		userCanGrab[id] = true;
	}else{
		userCanGrab[id] = false;
		if (userGrab[id] != 0 ) stopEnt(id);
	}
	if( (pev(id, pev_button)& IN_RELOAD) ){
		if( userGrab[id] != 0 ) userLength[id] = 150.0;
	}
	if( (pev(id, pev_button)& IN_ATTACK) ){
		if( userGrab[id] != 0 ){
			if(!userWarningHudStart[id]) client_print(id, print_center, "--Further--");
			userLength[id] += userLength[id] > 150 ? (userLength[id] > 700? 10.0:7.0) : 1.5;
		}
	}
	if( (pev(id, pev_button) & IN_ATTACK2) ){
		if( userGrab[id] != 0 ){
			if(!userWarningHudStart[id]) client_print(id, print_center, "--Closer--");
			userLength[id] -= userLength[id] > 150 ? (userLength[id] > 700? 10.0:7.0) : 1.5;		
		}
	}
	return PLUGIN_CONTINUE;
}
// Loner-Strike fix: the clone limit was per human only (16 humans could exhaust the edicts);
// also cap clones server-wide and keep headroom below the engine's edict limit
#define BB_MAX_CLONES		300
#define BB_EDICT_HEADROOM	150
stock bool:cloneAllowed(){
	if( engfunc(EngFunc_NumberOfEntities) >= maxEnts - BB_EDICT_HEADROOM ) return false;
	new count;
	for(new ent=firstWorldEnt(); ent<maxEnts; ent ++){
		if( pev_valid(ent) && getLock(ent) == 3 && ++count >= BB_MAX_CLONES ) return false;
	}
	return true;
}
public createClone(entView){
	if( !cloneAllowed() ) return -1;
	new ent=create_entity("func_wall");
	if( !pev_valid(ent) ) return -1;
	
	new szClassName[16];
	pev(entView, pev_classname, szClassName, sizeof(szClassName));
	set_pev(ent,pev_classname, szClassName);
	
	pev(entView, pev_model, szClassName, sizeof(szClassName));
	set_pev(ent,pev_model, szClassName);
	
	set_pev(ent,pev_solid, pev(entView, pev_solid));
	set_pev(ent,pev_movetype, pev(entView, pev_movetype));
	set_pev(ent,pev_modelindex, pev(entView, pev_modelindex));
	set_pev(ent,pev_body, pev(entView, pev_body));
	set_pev(ent,pev_skin, pev(entView, pev_skin));
	set_pev(ent,pev_flags, pev(entView, pev_flags));
	set_pev(ent,pev_spawnflags, pev(entView, pev_spawnflags));
	set_pev(ent,pev_team, pev(entView, pev_team));
	
	new Float:fFloat[3];
	pev(entView, pev_mins, fFloat);
	set_pev(ent, pev_mins, fFloat);
	
	pev(entView, pev_maxs, fFloat);
	set_pev(ent, pev_maxs, fFloat);	
	
	pev(entView, pev_vuser3, fFloat);
	set_pev(ent, pev_vuser3, fFloat);
	
	pev(entView, pev_vuser1, fFloat);
	set_pev(ent, pev_vuser1, fFloat);
	
	setOwner(ent, getOwner(entView));
	pev(entView, pev_origin, fFloat);
	entity_set_origin(ent, fFloat);
	setLock(ent, 3);

	return ent;	
}

public impulsePush(id){
	userPushBlock[id] += 2.0;
	if(userPushBlock[id] > 6.0){
		userPushBlock[id]  = 0.0;
		chatPrint(id, PREFIX_LINE, "You move blocks at normal speed ");
	} else chatPrint(id, PREFIX_LINE, "You move blocks^3 %d times^1 slower", floatround(userPushBlock[id]));
	
	return PLUGIN_HANDLED;
}


public impulseClone(id){
	if(isPlayer(userGrab[id])) return PLUGIN_CONTINUE;
	
	if (!isAdmin(id) && userCloned[id] >= (isSVip(id) ? bbCvar[cvarMoveMaxBlockSVip] : isVip(id) ? bbCvar[cvarMoveMaxBlockVip] : bbCvar[cvarMoveMaxBlock])){
		chatPrint(id, PREFIX_NORMAL, "You've reached the block limit!");
		return PLUGIN_HANDLED;
	}
	userClone[id] = !userClone[id];
	return PLUGIN_HANDLED;
}

stock unSetBlock(ent){
	delOwner(ent);
	delLastMover(ent);
	delMover(ent);
}

stock setOwner(ent,id)		set_pev(ent, pev_iuser1, id);
stock getOwner(ent)		return pev(ent, pev_iuser1);		
stock delOwner(ent)		set_pev(ent, pev_iuser1, 0);

// Loner-Strike fix: the first entity after the player slots. The loops over the map's blocks started at
// a fixed 33 (maxPlayers), so on a server with fewer than 32 slots the blocks numbered from maxplayers+1
// to 32 were never reset at a new round: they stayed where the last round put them, still owned by the
// player who moved them, and nobody else could take them
stock firstWorldEnt()		return get_maxplayers() + 1;

stock setLastMover(ent,id)	set_pev(ent, pev_iuser2, id);
stock getLastMover(ent)		return pev(ent, pev_iuser2);
stock delLastMover(ent)		set_pev(ent, pev_iuser2, 0); 

stock setMover(ent,id)		set_pev(ent, pev_iuser3, id);
stock getMover(ent)		return pev(ent, pev_iuser3); 
stock delMover(ent)		set_pev(ent, pev_iuser3, 0);

stock setLock(ent, type)		set_pev(ent, pev_iuser4, type);
stock getLock(ent)		return pev(ent, pev_iuser4);
stock delLock(ent)		set_pev(ent, pev_iuser4, 0);

stock getRotateBlock(ent, type)	return pev(ent, pev_team) != type;

public checkRemove(ent){
	if( !pev_valid(ent) )
		return PLUGIN_CONTINUE;
	if(  getMover(ent) == 0  ){		
		set_pev(ent,pev_rendermode,kRenderNormal);	
	}else{		
		new Float:fColors[3];	
		pev(ent,pev_vuser2,fColors);
		set_pev(ent,pev_rendermode,kRenderTransColor);
		set_pev(ent,pev_rendercolor, fColors );
		set_pev(ent,pev_renderamt, 200.0 );
		
	}
	return PLUGIN_CONTINUE;
}

public resetBlocks(){

	new szClass[10], szTarget[10];
	new Float:fOrigin[3];		
	for(new ent=firstWorldEnt(); ent < maxEnts;ent ++){
		 
		if( !pev_valid(ent) ) continue;
		if( ent == gBarrier )  continue;
			
		entity_get_string(ent, EV_SZ_classname, szClass, sizeof(szClass) - 1);
		entity_get_string(ent, EV_SZ_targetname, szTarget, sizeof(szTarget) - 1);
		
		if( !equal(szClass, "func_wall") || containi(szTarget, "ignore") !=-1 || equal(szTarget, "barrier")) continue;
		
		unSetBlock( ent );
		
		if( getLock(ent) == 3 ) remove_entity(ent);
		else if(getLock(ent) ==  2){			
			entity_get_vector(ent, EV_VEC_vuser3, fOrigin );
			entity_set_vector(ent, EV_VEC_vuser4, fOrigin );
			engfunc( EngFunc_SetOrigin, ent, fOrigin );
		}else{	
			engfunc( EngFunc_SetOrigin, ent, Float:{0.0,0.0,0.0} );			
			set_pev(ent,pev_rendermode,kRenderNormal);
			set_pev(ent,pev_rendercolor, Float:{ 0.0, 0.0, 0.0 });
			set_pev(ent,pev_renderamt, 255.0 );
		}
		
	}
	return PLUGIN_CONTINUE;
}


public removeNotUsedBlock(){

	new szClass[10], szTarget[10];
	for(new ent=firstWorldEnt(); ent<maxEnts;ent ++){
		
		if( !pev_valid(ent) ) continue;
		if( ent == gBarrier )  continue;
		
		entity_get_string(ent, EV_SZ_classname, szClass, sizeof(szClass) - 1);
		entity_get_string(ent, EV_SZ_targetname, szTarget, sizeof(szTarget) - 1);
		
		if(!equal(szClass, "func_wall") || containi(szTarget, "ignore")!=-1 || containi(szTarget, "JUMP")!=-1) continue;			
		if(getOwner(ent) != 0 ) continue;
		
		if( getLock(ent) == 3 ) remove_entity(ent);
		else engfunc( EngFunc_SetOrigin, ent, Float:{ -8192.0, -8192.0, -8192.0 } );
	}
	return PLUGIN_CONTINUE;
}

// CZ panel: while the map has no bot navigation file yet, keep the zombie barrier open so CZ's
// nav generator connects the zombie spawn to the rest of the map (otherwise zombie bots can never
// find a path to the humans). Damage is blocked during build/prep anyway.
stock bool:bbNavLearning(){
	static iState = -1;
	if (iState == -1){
		new szMap[64], szPath[128];
		get_mapname(szMap, sizeof(szMap) - 1);
		formatex(szPath, sizeof(szPath) - 1, "maps/%s.nav", szMap);
		iState = 1;
		if (file_exists(szPath)) iState = 0;
		else {
			formatex(szPath, sizeof(szPath) - 1, "../cstrike/maps/%s.nav", szMap);
			if (file_exists(szPath)) iState = 0;
		}
		if (iState) log_amx("[BB] No bot navigation for %s yet - barrier stays open this map so bots can learn it.", szMap);
	}
	return iState == 1;
}
public makeBarrierSolid(){
	if (gBarrier && bbNavLearning()){
		makeBarrierNoSolid();
		return;
	}
	if (gBarrier){
		set_pev(gBarrier,pev_solid,SOLID_BSP);
		set_pev(gBarrier,pev_rendermode,kRenderTransColor);
		set_pev(gBarrier,pev_rendercolor, Float:{255.0, 255.0, 64.0} );	
		set_pev(gBarrier,pev_renderamt, Float:{100.0} );
	}
}
public makeBarrierNoSolid(){
	if (gBarrier){
		set_pev(gBarrier,pev_solid,SOLID_NOT);
		set_pev(gBarrier,pev_rendercolor, Float:{64.0, 255.0, 64.0} );
		set_pev(gBarrier,pev_renderamt, Float:{20.0} );
	}
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
