/*================================================================================
	
	--------------------------------
	-*- [ZP] Server Broswer Info -*-
	--------------------------------
	
	This plugin is part of Zombie Plague Mod and is distributed under the
	terms of the GNU General Public License. Check ZP_ReadMe.txt for details.
	
================================================================================*/

#include <amxmodx>
#include <fakemeta>
#include <zp50_core>

new g_ModName[64]

public plugin_init()
{
	register_plugin("[ZP] Server Browser Info", ZP_VERSION_STRING, "ZP Dev Team")
	
	register_forward(FM_GetGameDescription, "fw_GetGameDescription")
	formatex(g_ModName, charsmax(g_ModName), "Zombie Plague %s", ZP_VERSION_STR_LONG)
}

// Loner-Strike: Zombie Escape (gm_ze) runs on this core and is listed by its own name
// (its library is registered by now: every plugin's natives come before any plugin_init)
public plugin_cfg()
{
	if (LibraryExists("gm_ze", LibType_Library))
		formatex(g_ModName, charsmax(g_ModName), "Zombie Escape")
}

// Forward Get Game Description
public fw_GetGameDescription()
{
	// Return the mod name so it can be easily identified
	forward_return(FMV_STRING, g_ModName)
	
	return FMRES_SUPERCEDE;
}