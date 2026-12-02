# maps

The Maps page: the list of maps in the game or on a server, with search, filters,
favorites, hiding, removing, copying maps to servers, and teaching bots maps (bots learn a
map's layout before they can play it).

## Terms

- **map**: a CS level (de_dust2, cs_office). Map names never get translated.
- **learn / teach bots a map**: generate the bots' navigation file (.nav). **Re-learn**: generate it again.
- **favorite**: starred map. **hidden**: kept installed but left out of lists and votes.
- **pack**: one download that holds several maps.
- **Community**: Loner-Strike's community browser of user-made maps/modes (a page name). **remix**: a map made from someone else's map.
- **map vote / in-game map menu**: in-game voting and menus.
- Keep: GameBanana, Counter-Strike 1.6, Condition Zero, .nav, Tools, Get more (page names).

## Keys

- `show`/`sort`: labels before dropdowns; `byType`, `aToZ`, `zToA`, `favoritesFirst`, `downloadedFirst`, `recentlyPlayed`: options.
- `hidden`: filter option "Hidden" (also used in `nowHidden`: "Find it with Show: Hidden"; translate both the same).
- `madeByMe`, `addedByYou`, `cameWithTheGame`, `downloaded`, `fromCommunity`: filter options/tags for a map's origin.
- `origin.*`: tooltips on a map's origin icon.
- `card.*`: tooltips/notes on a map card. `card.sendNav`: tooltip of `sendToServers`.
- `reLearn`: button. `teach.*`: the "Teach bots maps" dialog; `teach.pickUnknown`, `teach.relearn`: options.
- `removePackAsk*`: `{{pack}}` pack name, `{{count}}` other maps, `{{list}}` a few map names.
- `searchPlaceholder`: "cobble" is an example of a map nickname (de_cbble); keep it.
- `otherGameMaps`: `{{game}}` = the other game's name ("Condition Zero maps").
- `notLearnedSuffix`: appended text starting with " · ".
- `communityBy`, `fromCommunityBy`, `byAuthor`: `{{author}}` = map maker's name.
- `showMore`: button with `{{count}}` maps left.
