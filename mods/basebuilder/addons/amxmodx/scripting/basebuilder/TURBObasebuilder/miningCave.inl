#include <amxmodx>
#include <amxmisc>
#include <cstrike>
#include <fun>
#include <hamsandwich>
#include <fakemeta>
#include <fakemeta_util>
#include <engine>


public globalMenuCave(id){	
	if(unlockCave[id]) miningMenu(id);	
	else buyCave(id);
	
}
public buyCave(id){
	new gText[556], iLen;
	new size = sizeof(gText)-iLen-1;
	
	new newUpgradeLeft  =  userLastUpgradeTime[id] + upgradeCave - playedTime(id);
	iLen += format(gText[iLen], size, "\dThe mine has to be bought first!^n");
	iLen += format(gText[iLen], size, "\dBuying takes:\r %d h %s%d min %s%d s\d, after that^n", ( upgradeCave / HOUR ), ( upgradeCave / MINUTE % MINUTE )<10?"0":"", ( upgradeCave / MINUTE % MINUTE ), (upgradeCave%MINUTE)<10?"0":"", ( upgradeCave %MINUTE ));
	iLen += format(gText[iLen], size, "\dthe mine is yours, and you can start earning!^n^n");
	
	if(newUpgradeLeft > 0) iLen += format(gText[iLen], size, "\dTime left:\r %d h %s%d min %s%d s^n",  ( newUpgradeLeft / HOUR ), ( newUpgradeLeft / MINUTE % MINUTE )<10?"0":"", ( newUpgradeLeft / MINUTE % MINUTE ), (newUpgradeLeft%MINUTE)<10?"0":"", ( newUpgradeLeft %MINUTE ));
	else if(startUpgrade[id] && newUpgradeLeft <= 0) iLen += format(gText[iLen], size, "\wThe mine is ready: press\r (1.)\w to take it^n^n");
	
	iLen += format(gText[iLen], size, "\dLevel needed:\r %d^n",levelMiner);
	iLen += format(gText[iLen], size, "\dPrice:\r %d nuggets^n", costMiner);
	
	if(startUpgrade[id] && newUpgradeLeft <= 0) 
		iLen += format(gText[iLen], size, "^n\r1.\y Take the mine");
	else if(newUpgradeLeft > 0 && startUpgrade[id])  
		iLen += format(gText[iLen], size, "^n\d1. Locked [ BUYING ]");
	else if(userLevel[id] < levelMiner && userNugget[id] < costMiner)
		iLen += format(gText[iLen], size, "^n\d1. Locked [ %d levels, %d nuggets short ]", levelMiner, costMiner);
	else if(userLevel[id] < levelMiner )
		iLen += format(gText[iLen], size, "^n\d1. Locked [ %d levels short ]", levelMiner);
	else if(userNugget[id] < costMiner )
		iLen += format(gText[iLen], size, "^n\d1. Locked [ %d nuggets short ]", costMiner);
	else
		iLen += format(gText[iLen], size, "^n\r1.\y Buy the mine");
	
	iLen += format(gText[iLen], size, "^n\r2.\y Back");	
	
	showMenu(id, B1 | B2, gText, -1, "buyCave" );
}
public buyCave_2(id, item){
	new newUpgradeLeft  =  userLastUpgradeTime[id] + upgradeCave - playedTime(id);
	switch(item){
		case 0:{
			if(startUpgrade[id] && newUpgradeLeft <= 0){
				userLastStaminaTime[id] 	= playedTime(id);
				unlockCave[id] = 1;
				
				logBB(id, LOG_CAVE, "unlock", "unlocked the mine");
				
				chatPrint(id, PREFIX_NORMAL, "The mine is yours!");
				return PLUGIN_CONTINUE;
			}
			else if(newUpgradeLeft > 0 && startUpgrade[id]){
				chatPrint(id, PREFIX_NORMAL, "It's being upgraded!");
				return PLUGIN_CONTINUE;
			}
			else if(userLevel[id] < levelMiner && userNugget[id] < costMiner){
				chatPrint(id, PREFIX_NORMAL, "You can't upgrade that!^4 |^3 You're %d levels and %d nuggets short!", levelMiner, costMiner);
				return PLUGIN_CONTINUE;
			}
			else if(userLevel[id] < levelMiner){
				chatPrint(id, PREFIX_NORMAL, "You can't upgrade that!^4 |^3 You're %d levels short!", levelMiner);
				return PLUGIN_CONTINUE;
			}
			else if(userNugget[id] < costMiner){
				chatPrint(id, PREFIX_NORMAL, "You can't upgrade that!^4 |^3 You don't have the nuggets!");
				return PLUGIN_CONTINUE;
			}
			globalMenuCave(id);
			userNugget[id] -= costMiner;
			startUpgrade[id] = 1;
			chatPrint(id, PREFIX_NORMAL, "The mine is yours in:^3 %d h %s%d min %s%d s",  ( upgradeCave / HOUR ), ( upgradeCave / MINUTE % MINUTE )<10?"0":"", ( upgradeCave / MINUTE % MINUTE ), (upgradeCave%MINUTE)<10?"0":"", ( upgradeCave %MINUTE ));
			userLastUpgradeTime[id] = playedTime(id);
		}
	}
	return PLUGIN_CONTINUE;
}
public miningMenu(id){
	new gText[556], iLen;
	new size = sizeof(gText)-iLen-1;
	iLen += format(gText[iLen], size, "\
					\dPay the goblins every day to keep them digging!^n\
					Their stamina runs down even when you don't^n^n"
	);
	new newLeftMine  =  userBoostMine[id] - playedTime(id);
	new newStaminaLeft  =  userLastStaminaTime[id] + staminaTime + ( userUpgradeMine[id][up_STAMINA] * 720  ) - playedTime(id);
	if(newLeftMine > 0 )
	iLen += format(gText[iLen], size, "\yYour BOOST:\w %d h %s%d min %s%d s^n^n", ( newLeftMine / HOUR ), ( newLeftMine / MINUTE % MINUTE )<10?"0":"", ( newLeftMine / MINUTE % MINUTE ), (newLeftMine%MINUTE)<10?"0":"", ( newLeftMine %MINUTE ));
	
	if( newStaminaLeft > 0)
		iLen += format(gText[iLen], size, "\dStamina left:\r %d h %s%d min %s%d s^n", ( newStaminaLeft / HOUR ), ( newStaminaLeft / MINUTE % MINUTE )<10?"0":"", ( newStaminaLeft / MINUTE % MINUTE ), (newStaminaLeft%MINUTE)<10?"0":"", ( newStaminaLeft %MINUTE ));
	else iLen += format(gText[iLen], size, "\dStamina left:\r The goblins are asleep! They're back at work at midnight!^n");
	
	iLen += format(gText[iLen], size, "\dDigging now:\r %s^n", mineOre[userTypeMine[id]][0]);
	iLen += format(gText[iLen], size, "\dOre done:\r %d/%d\w |\r (\y %0.1f%%\r )^n", userDigging[id][userTypeMine[id]], str_to_num(mineOre[userTypeMine[id]][1]), userDigging[id][userTypeMine[id]] * 100.0 / str_to_num(mineOre[userTypeMine[id]][1]));
	iLen += format(gText[iLen], size, "\dDigging power:\r %d^n", powerMine + ( userUpgradeMine[id][up_POWER] * 2) );
	
	if(newLeftMine > 0 )  iLen += format(gText[iLen], size, "\dDigging speed:\r %0.1f s\y ( BOOST )^n", speedMine/boostAmount - float(userUpgradeMine[id][up_GOBLIN]));
	else iLen += format(gText[iLen], size, "\dDigging speed:\r %0.1f s^n", speedMine - float(userUpgradeMine[id][up_GOBLIN]) );
	
	iLen += format(gText[iLen], size, "\dGoblins:\r %d^n", userUpgradeMine[id][up_GOBLIN] + 1);
	
	iLen += format(gText[iLen], size, "\wMinerals dug up:\r %d/%d^n", userMineNugget[id],  mineralMax + ( userUpgradeMine[id][up_TRUCK] * truckMine));
	
	iLen += format(gText[iLen], size, "^n%s1.%s Sell the minerals!^n", userMineNugget[id] == 0 ? "\d" : "\r", userMineNugget[id] == 0 ? "\d" : "\y");
	iLen += format(gText[iLen], size, "\r2.\y Upgrades!^n");
	
	if(userMinePayGoblin[id]) iLen += format(gText[iLen], size, "\r3.\y Pay your goblins: %d nuggets!^n", 25 * (userUpgradeMine[id][up_GOBLIN] + 1 ));		
	else  iLen += format(gText[iLen], size, "\d3. Pay your goblins: %d nuggets!^n",25 * (userUpgradeMine[id][up_GOBLIN] + 1 ));
	 
	iLen += format(gText[iLen], size, "^n\r0.\y Exit!");
	 
	showMenu(id, B1 | B2 | B3 | B4 | B5 | B6 | B7 | B8 | B9 | B0, gText, -1, "miningMenu" );
}

public miningMenu_2(id, item){
	new newStaminaLeft  =  userLastStaminaTime[id] + staminaTime + ( userUpgradeMine[id][up_STAMINA] * 720 )  - playedTime(id);
	switch(item){
		
		case 0:{
			if(userMineNugget[id] == 0){
				chatPrint(id, PREFIX_NORMAL, "Your goblins haven't dug anything up");
				return PLUGIN_CONTINUE;
			}
			if(newStaminaLeft < 0){
				chatPrint(id, PREFIX_NORMAL, "Your goblins are resting! You can sell the minerals tomorrow!");	
				return PLUGIN_CONTINUE;
			}
			chatPrint(id, PREFIX_NORMAL, "Minerals sold!^4 |^1 You got:^3 %d nuggets", userMineNugget[id]);
			new value = userMineNugget[id];
			userNugget[id] += value;
			userNuggetAll[id] += value;
			userMineNugget[id] = 0;
			miningMenu(id);
		}
		case 1:miningUpgrade(id);
		case 2:{
			new cost = 25  * (userUpgradeMine[id][up_GOBLIN] + 1 );
			if(userNugget[id] < cost ){
				chatPrint(id, PREFIX_NORMAL, "You don't have the nuggets to pay the goblins");
				miningMenu(id);
				return PLUGIN_CONTINUE;
			}
			if(userMinePayGoblin[id] ){
				userNugget[id] -= cost;
				userMinePayGoblin[id] = false;
				chatPrint(id, PREFIX_NORMAL, "You paid your goblins!^4 |^1 It cost:^3 %d nuggets!", cost);
				miningMenu(id);
				return PLUGIN_CONTINUE;
			}
			chatPrint(id, PREFIX_NORMAL, "You've already paid your goblins");
			miningMenu(id);
		}
		case 3.. 8: miningMenu(id);
		default:{ return PLUGIN_HANDLED; }
	}
	return PLUGIN_CONTINUE;
}
public miningUpgrade(id){

	if(!is_user_connected(id)) return;

	new menu = menu_create("\r[BaseBuilder]\y Mine upgrades:", "miningUpgrade_2");
	new gText[128];
	for(new i = 0;i < sizeof(upgradeMine); i++){
		format(gText, sizeof(gText), "\y%s\d [\r%d/%s\d]", upgradeMine[i][0],userUpgradeMine[id][i],  upgradeMine[i][2]);
		menu_additem(menu, gText);
		
	}
	menu_display(id, menu, 0);
	
}
public miningUpgrade_2(id,menu, item){
	if(item == MENU_EXIT){
		miningMenu(id);
		return PLUGIN_CONTINUE;
	}

	userVarMenu[id] = item;
	
	viewUpgradeMine(id, item);
	
	return PLUGIN_CONTINUE;	
}

public viewUpgradeMine(id, item){	
	new gText[556], iLen;
	new size = sizeof(gText)-iLen-1;
	new target = userVarMenu[id];
	
	iLen += format(gText[iLen], size, "\r[BaseBuilder]\y Mine:^n");
	
	iLen += format(gText[iLen], size, "\dName:\r %s^n", upgradeMine[target][0]);
	iLen += format(gText[iLen], size, "\dAbout:\r %s^n", upgradeMine[target][1]);
	iLen += format(gText[iLen], size, "\dPrice:\r %s^n", upgradeMine[target][3]);
	iLen += format(gText[iLen], size, "\dUpgrade:\r %d/%s^n",userUpgradeMine[id][target],  upgradeMine[target][2]);
	
	iLen += format(gText[iLen], size, "^n\r1.\y Upgrade");
	iLen += format(gText[iLen], size, "^n\r2.\y Back");	
	
	showMenu(id, B1 | B2, gText, -1, "viewUpgradeMine" );
}
public viewUpgradeMine_2(id, item){
	new target = userVarMenu[id];
	switch(item){
		case 0:{
			
			if(userUpgradeMine[id][target] >= str_to_num(upgradeMine[target][2])){
				chatPrint(id, PREFIX_NORMAL, "^3 '%s'^1 is already at the top level!", upgradeMine[target][0]);
				viewUpgradeMine(id, target);
				return PLUGIN_CONTINUE;
			}
			if(userNugget[id] < str_to_num(upgradeMine[target][3])){
				chatPrint(id, PREFIX_NORMAL, "You can't upgrade that! You don't have the nuggets!");
				viewUpgradeMine(id, target);
				return PLUGIN_CONTINUE;
			}
			
			userUpgradeMine[id][target] += 1;
			userNugget[id] -= str_to_num(upgradeMine[target][3]);
			chatPrint(id, PREFIX_NORMAL, "You upgraded^3 %s^1 to level:^3 %d/%s",  upgradeMine[target][0], userUpgradeMine[id][target],  upgradeMine[target][2]);
			
			logBB(id, LOG_CAVE, "upgrade", "upgraded [%s] to level [%d/%d] ",upgradeMine[target][0], userUpgradeMine[id][target],  upgradeMine[target][2]);
				
			
			viewUpgradeMine(id, target);
		}
		case 1: miningMenu(id);
		default:{}
	}
	return PLUGIN_CONTINUE;
}
public miningNugget(id){
	id -= TASK_MINER;
	
	if(unlockCave[id]){
		if(userMineNugget[id] < mineralMax + ( userUpgradeMine[id][up_TRUCK] * truckMine)){
			if(!userMinePayGoblin[id]){	
				new newStaminaLeft  =  userLastStaminaTime[id] + staminaTime + ( userUpgradeMine[id][up_STAMINA] * 720  ) - playedTime(id);
				if(newStaminaLeft > 0){
								
					removePointCave(id);
					
					userDigging[id][userTypeMine[id]] += powerMine + ( userUpgradeMine[id][up_POWER] * 2);
					userDigging[id][userTypeMine[id]] = clamp(userDigging[id][userTypeMine[id]], 0, str_to_num(mineOre[userTypeMine[id]][1]));
						
					if(str_to_num(mineOre[userTypeMine[id]][1]) == userDigging[id][userTypeMine[id]]){
						new value, bonusValue;
						switch(userTypeMine[id]){
							case mine_STONE: value = random_num(10,50);
							case mine_COAL: value = random_num(20,100);
							case mine_IRON: value = random_num(30,150);
							case mine_GOLD: value = random_num(40,200);
							case mine_DIAMOND: value = random_num(50,250);
							
						}
						if(userUpgradeMine[id][up_PICKAXE]){
							bonusValue += userUpgradeMine[id][up_PICKAXE] * random_num(1,3);
						}
						
						if( userUpgradeMine[id][up_LUCK]){
							if(random(100) <= userUpgradeMine[id][up_LUCK]){
								if( hasOption(userSaveOption[id], save_CAVE) ){
									chatPrint(id, PREFIX_NORMAL, "You found a very rich ore^3 ( x4 )");
								}
								value *= 4;
							}
						}
						userMineNugget[id] += value + bonusValue;
						userMineNugget[id] = clamp(userMineNugget[id], 0, mineralMax + ( userUpgradeMine[id][up_TRUCK] * truckMine));
						
						if( hasOption(userSaveOption[id], save_CAVE) ){
							chatPrint(id, PREFIX_NORMAL, "You dug up^3 %s^4 |^1 Minerals:^3 %d", mineOre[userTypeMine[id]][0], value);
							if(bonusValue) chatPrint(id, PREFIX_NORMAL, "Bonus minerals:^3 %d", bonusValue);
						}
						userDigging[id][userTypeMine[id]] = 0;
							
							
						new typeMine = random_num(0, userUpgradeMine[id][up_SEARCH]);
						userTypeMine[id] = typeMine;
					}
				}
			}
		}
	}
	new newLeftMine  =  userBoostMine[id] - playedTime(id);
	if(newLeftMine > 0 ) set_task(speedMine/boostAmount - float(userUpgradeMine[id][up_GOBLIN]), "miningNugget", id + TASK_MINER);
	else set_task(speedMine - float(userUpgradeMine[id][up_GOBLIN]), "miningNugget", id + TASK_MINER);
}
public removePointCave(id){
	if(random_float(0.00, 100.00) <= 0.05){
					
		new randomRemove = random(up_TOTAL);
					
		if(userUpgradeMine[id][randomRemove] <= 0)		
			return PLUGIN_CONTINUE;			
		
		
		if( hasOption(userSaveOption[id], save_CAVE) ){		
			switch(randomRemove){
				case 0: chatPrint(id, PREFIX_NORMAL, "The goblins broke the pickaxe^4 |^3 ( -1 level 'Pickaxe' )");
				case 1: chatPrint(id, PREFIX_NORMAL, "A goblin broke its bed^4 |^3 ( -1 level 'Stamina' )");
				case 2: chatPrint(id, PREFIX_NORMAL, "A goblin lost its magnifying glass^4 |^3 ( -1 level 'Luck' )");
				case 3:chatPrint(id, PREFIX_NORMAL, "A goblin took a fall^4 |^3 ( -1 level 'Goblins' )");	
				case 4:chatPrint(id, PREFIX_NORMAL, "A goblin chipped the pickaxe^4 |^3 ( -1 level 'Pickaxe tip' )");
				case 5:chatPrint(id, PREFIX_NORMAL, "A goblin forgot where to dig^4 |^3 ( -1 level 'Searching' )");
				case 6:chatPrint(id, PREFIX_NORMAL, "A goblin tipped the cart over^4 |^3 ( -1 level 'Cart' )");	
			}
		}
		
		logBB(id, LOG_CAVE, "lose", "lost [1 level] of the upgrade [%s]",upgradeMine[randomRemove][0]);	
		
		userUpgradeMine[id][randomRemove] --;
					
	}
	return PLUGIN_CONTINUE;
}
/* AMXX-Studio Notes - DO NOT MODIFY BELOW HERE
*{\\ rtf1\\ ansi\\ deff0{\\ fonttbl{\\ f0\\ fnil Tahoma;}}\n\\ viewkind4\\ uc1\\ pard\\ lang1045\\ f0\\ fs16 \n\\ par }
*/
