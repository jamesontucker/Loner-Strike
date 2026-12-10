// Career switches for things that wait on another branch. Turn one on when its branch is merged.

/** "Logo on your players" on the Clan tab: the save works, but the in-game patch on the players'
 *  models comes with skins-120 (night.rs write_clan_model, looks::jersey_patch). Until that's
 *  merged the switch would promise something a night doesn't do, so it's hidden. */
export const LOGO_ON_PLAYERS = false;
