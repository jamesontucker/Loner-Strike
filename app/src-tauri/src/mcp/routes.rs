//! Every route the app window can call, and what an agent may do with each: the same routes
//! and the same handlers the person's clicks reach, under the connector's rules.
//!
//! - GET: reading (works with changes off). Answers are cleaned of secrets (`redact`).
//! - POST: a change (needs "Allow changes"); some ask the person first (deleting, removing,
//!   kicking and banning, stopping or restarting what people play on, closing the game,
//!   anything public or outward), some are the person's alone (`USER_ONLY`): refused even with
//!   changes allowed.
//! - Anything not in `ROUTES` is refused: a route added later stays out until it's listed here
//!   (default deny).

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub enum Policy {
    Read,
    Change,
    /// a change the person is asked about first, with why
    Ask(String),
    /// never for an agent: the person's call
    UserOnly(String),
}

/// (method, path pattern) of every route on the app window's listener (`:x` is one part).
pub const ROUTES: &[(&str, &str)] = &[
    ("GET", "/api/safety/files"),
    ("GET", "/api/safety/version"),
    ("GET", "/api/safety/changed"),
    ("POST", "/api/safety/restore"),
    ("POST", "/api/safety/defaults"),
    // P5 UI, MCP's routes (docs/notes/Roles.md): community roles
    ("GET", "/api/roles/server/:id"),
    ("POST", "/api/roles/server/:id/claim"),
    ("POST", "/api/roles/server/:id/settings"),
    ("POST", "/api/roles/server/:id/owner-code"),
    ("POST", "/api/roles/server/:id/unclaim"),
    ("GET", "/api/roles/server/:id/applications"),
    ("POST", "/api/roles/server/:id/applications/:aid/invite"),
    ("POST", "/api/roles/server/:id/applications/:aid/revoke"),
    ("GET", "/api/admins/supporters"),
    ("POST", "/api/admins/supporters"),
    ("POST", "/api/safety/undo"),
    ("POST", "/api/safety/clear"),
    ("GET", "/api/admins"),
    ("POST", "/api/admins/ban"),
    ("GET", "/api/admins/bans"),
    ("POST", "/api/admins/kick"),
    ("POST", "/api/admins/person"),
    ("POST", "/api/admins/remove"),
    ("POST", "/api/admins/settings"),
    ("POST", "/api/admins/unban"),
    ("GET", "/api/app"),
    ("POST", "/api/app/deep-link"),
    ("GET", "/api/app/diagnostics"),
    ("GET", "/api/app/direct"),
    ("POST", "/api/app/direct"),
    ("POST", "/api/app/game"),
    ("POST", "/api/app/game-folder"),
    ("POST", "/api/app/game-folder/remove"),
    ("GET", "/api/app/lan"),
    ("POST", "/api/app/launch"),
    ("GET", "/api/app/mode-groups"),
    ("POST", "/api/app/mode-groups"),
    ("GET", "/api/app/mode-settings"),
    ("POST", "/api/app/mode-settings"),
    ("GET", "/api/app/mode-tables"),
    ("POST", "/api/app/mode-tables"),
    ("POST", "/api/app/open-folder"),
    ("POST", "/api/app/open-url"),
    ("GET", "/api/app/phone"),
    ("POST", "/api/app/phone"),
    ("POST", "/api/app/phone/reset"),
    ("GET", "/api/app/prefs"),
    ("POST", "/api/app/prefs"),
    ("POST", "/api/app/remove-everything"),
    ("POST", "/api/app/remove-everything/quit"),
    ("POST", "/api/app/restart"),
    ("GET", "/api/app/saved-settings"),
    ("POST", "/api/app/saved-settings"),
    ("POST", "/api/app/saved-settings/addon"),
    ("POST", "/api/app/saved-settings/bots"),
    ("POST", "/api/app/saved-settings/reset"),
    ("GET", "/api/app/servers-folder"),
    ("POST", "/api/app/servers-folder"),
    ("GET", "/api/app/start-options"),
    ("GET", "/api/app/storage"),
    ("POST", "/api/app/storage/clear"),
    ("POST", "/api/app/update/check"),
    ("POST", "/api/app/update/install"),
    ("GET", "/api/app/vlans"),
    ("POST", "/api/backup/app-prefs"),
    ("GET", "/api/backup/auto"),
    ("POST", "/api/backup/estimate"),
    ("POST", "/api/backup/export"),
    ("GET", "/api/backup/info"),
    ("POST", "/api/backup/open"),
    ("POST", "/api/backup/restore"),
    ("POST", "/api/botchat/reply"),
    ("POST", "/api/browser/connect"),
    ("POST", "/api/browser/favorite"),
    ("GET", "/api/browser/list"),
    ("GET", "/api/browser/server"),
    ("POST", "/api/cmd"),
    ("GET", "/api/crashes/summary"),
    ("GET", "/api/community"),
    ("GET", "/api/community/chat"),
    ("POST", "/api/community/gag"),
    ("GET", "/api/community/reports"),
    ("POST", "/api/community/reports"),
    ("POST", "/api/community/settings"),
    ("GET", "/api/community/stats"),
    ("POST", "/api/community/stats/reset"),
    ("POST", "/api/community/ungag"),
    ("POST", "/api/control/accept"),
    ("POST", "/api/control/invite"),
    ("POST", "/api/control/invite/:iid/cancel"),
    ("POST", "/api/control/join"),
    ("GET", "/api/control/me"),
    ("POST", "/api/control/member/:mid"),
    ("POST", "/api/control/member/:mid/remove"),
    ("POST", "/api/control/open-port"),
    ("POST", "/api/control/port"),
    ("POST", "/api/control/redeem"),
    ("GET", "/api/control/server/:id"),
    ("POST", "/api/control/server/:id/invite"),
    ("POST", "/api/control/server/:id/undo"),
    ("POST", "/api/control/shared/:id/join"),
    ("POST", "/api/control/shared/:id/leave"),
    ("GET", "/api/control/whoami"),
    ("GET", "/api/extras"),
    ("POST", "/api/extras/export"),
    ("POST", "/api/extras/rotation"),
    ("POST", "/api/extras/schedule"),
    ("POST", "/api/extras/settings"),
    ("GET", "/api/fastdl/:id"),
    ("POST", "/api/fastdl/:id/check"),
    ("POST", "/api/fastdl/:id/prepare"),
    ("POST", "/api/gb/add-file"),
    ("GET", "/api/gb/browse"),
    ("POST", "/api/gb/install"),
    ("GET", "/api/gb/installed"),
    ("GET", "/api/gb/jobs"),
    ("GET", "/api/gb/mod/:id"),
    ("POST", "/api/gb/uninstall"),
    ("GET", "/api/health"),
    ("GET", "/api/lists"),
    ("POST", "/api/lists"),
    ("GET", "/api/mapcopy"),
    ("POST", "/api/mapcopy"),
    ("GET", "/api/mapcopy/local"),
    ("GET", "/api/mapcopy/missing"),
    ("GET", "/api/mapcopy/servers"),
    ("POST", "/api/mapcopy/stop"),
    ("POST", "/api/mapflag"),
    ("GET", "/api/maps"),
    ("GET", "/api/mcp"),
    ("POST", "/api/mcp"),
    ("POST", "/api/mcp/log/clear"),
    ("POST", "/api/mcp/token"),
    ("GET", "/api/modes/:id/maps"),
    ("GET", "/api/chatwords"),
    ("POST", "/api/chatwords"),
    ("GET", "/api/modevote"),
    ("POST", "/api/modevote"),
    ("GET", "/api/mods/plugins"),
    ("POST", "/api/mods/plugins/add"),
    ("POST", "/api/mods/plugins/cancel"),
    ("POST", "/api/mods/plugins/install"),
    ("POST", "/api/mods/plugins/pick"),
    ("POST", "/api/mods/plugins/remove"),
    ("GET", "/api/navs/learn"),
    ("POST", "/api/navs/learn"),
    ("POST", "/api/navs/learn/stop"),
    ("POST", "/api/navs/send"),
    ("GET", "/api/playvoice"),
    ("POST", "/api/playvoice"),
    ("POST", "/api/playvoice/meter"),
    ("GET", "/api/playvoice/mics"),
    ("GET", "/api/scrim"),
    ("GET", "/api/career"),
    ("POST", "/api/career/new"),
    ("GET", "/api/app/overlay"),
    ("POST", "/api/app/overlay"),
    ("GET", "/api/app/overlay/settings"),
    ("POST", "/api/app/overlay/settings"),
    ("GET", "/api/app/overlay/game"),
    // Career's desktop notifications (careernotify.rs)
    ("GET", "/api/app/notifications"),
    ("POST", "/api/app/notifications"),
    ("POST", "/api/app/notifications/permission"),
    ("POST", "/api/app/notifications/test"),
    // the Steam Deck and Game Mode (deck.rs); its /keyboard is LEFT_OUT
    ("GET", "/api/app/deck"),
    ("POST", "/api/app/deck"),
    ("GET", "/api/career/world"),
    ("GET", "/api/career/hall"),
    // a league of your own (career/custom.rs): templates, the file checked, a career's league
    ("GET", "/api/career/league-template"),
    ("POST", "/api/career/league-check"),
    ("GET", "/api/career/:id/league-file"),
    ("POST", "/api/career/:id/league-file"),
    ("GET", "/api/career/:id"),
    ("POST", "/api/career/:id/answer"),
    ("POST", "/api/career/:id/play"),
    ("POST", "/api/career/:id/skip"),
    ("POST", "/api/career/:id/get-map"),
    ("POST", "/api/career/:id/map-instead"),
    ("POST", "/api/career/:id/stop"),
    ("POST", "/api/career/:id/level"),
    ("POST", "/api/career/:id/decline"),
    ("POST", "/api/career/:id/tryout"),
    ("POST", "/api/career/:id/next-season"),
    ("POST", "/api/career/:id/money"),
    ("POST", "/api/career/:id/recordings"),
    ("POST", "/api/career/:id/worlds"),
    // the world's regions, their cups and the World Cyber Gathering' field (career/regions.rs)
    ("GET", "/api/career/:id/regions"),
    ("POST", "/api/career/:id/regions"),
    ("POST", "/api/career/:id/say"),
    ("POST", "/api/career/:id/reply"),
    ("POST", "/api/career/:id/query"),
    ("GET", "/api/career/:id/roster"),
    ("GET", "/api/career/:id/stats"),
    // a past season's Locker room, moved out of career.json at the season turn (career/archive.rs)
    ("GET", "/api/career/:id/archive/:season"),
    ("POST", "/api/career/:id/stats/export"),
    ("GET", "/api/career/:id/export"),
    ("GET", "/api/career/:id/export/size"),
    ("POST", "/api/career/:id/export/save"),
    ("POST", "/api/career/:id/export/make"),
    ("POST", "/api/career/import"),
    ("POST", "/api/career/:id/import"),
    ("POST", "/api/career/:id/delete"),
    ("POST", "/api/career/:id/consequences"),
    ("POST", "/api/career/:id/replay"),
    ("POST", "/api/career/:id/transfer"),
    ("GET", "/api/career/:id/transfer-file"),
    ("POST", "/api/career/:id/transfer-file/save"),
    ("POST", "/api/career/:id/transfer-file/downloaded"),
    ("POST", "/api/career/:id/go-on"),
    ("POST", "/api/career/:id/pace"),
    ("POST", "/api/career/:id/length"),
    ("POST", "/api/career/:id/kick"),
    ("POST", "/api/career/:id/more"),
    ("GET", "/api/career/:id/site-file/:name"),
    ("POST", "/api/career/:id/feel"),
    ("GET", "/api/career/:id/report"),
    ("GET", "/api/career/:id/trail"),
    // the live match page (career/live.rs): the feed and the map's picture are reads; watching a
    // hidden-server match slower for a few seconds and keeping a recording are plain changes
    ("GET", "/api/career/:id/live"),
    ("GET", "/api/career/:id/live/map/:map"),
    ("POST", "/api/career/:id/live/watch"),
    ("POST", "/api/career/:id/live/keep"),
    ("GET", "/api/career/:id/scrapbook/:name"),
    ("POST", "/api/career/:id/league"),
    ("POST", "/api/career/:id/role"),
    ("POST", "/api/career/:id/practice"),
    ("POST", "/api/career/:id/finale"),
    ("POST", "/api/career/:id/call"),
    ("POST", "/api/career/:id/why"),
    // the coach (career/halftime.rs): his notes in his own words (AI Conversation), his map
    ("POST", "/api/career/:id/coach-say"),
    ("GET", "/api/career/:id/coach-map/:night"),
    ("POST", "/api/career/:id/friends"),
    // a person's own looks (career/persona.rs): photo, model on each side, voice
    ("GET", "/api/career/:id/looks"),
    ("POST", "/api/career/:id/looks"),
    ("GET", "/api/career/:id/photo/:name"),
    // what the bots remember from the Locker room (career/lockermem.rs): reading is plain, forgetting asks
    ("GET", "/api/career/:id/talked"),
    ("POST", "/api/career/:id/talked/forget"),
    // co-op Career (career/coop/): the host's panel, and the friend's own side
    ("GET", "/api/career/:id/coop"),
    ("POST", "/api/career/:id/coop"),
    ("GET", "/api/coop/joined"),
    ("POST", "/api/coop/joined/accept"),
    ("GET", "/api/coop/joined/:id"),
    ("POST", "/api/coop/joined/:id/act"),
    ("POST", "/api/coop/joined/:id/play"),
    ("POST", "/api/coop/joined/:id/leave"),
    ("GET", "/api/coop/joined/:id/card/:night"),
    ("GET", "/api/botfriends"),
    ("POST", "/api/botfriends/add"),
    ("POST", "/api/botfriends/update"),
    ("POST", "/api/botfriends/remove"),
    ("POST", "/api/botfriends/import"),
    ("GET", "/api/botfriends/:id/export"),
    ("GET", "/api/botmemory"),
    ("POST", "/api/botmemory/clear"),
    ("POST", "/api/botmemory/forget"),
    ("POST", "/api/botmemory/switch"),
    ("GET", "/api/basebuilder/play-bases"),
    ("POST", "/api/basebuilder/play-bases"),
    ("POST", "/api/career/:id/kick-preview"),
    ("POST", "/api/career/:id/lineup"),
    ("POST", "/api/career/:id/clan"),
    ("POST", "/api/career/:id/crest"),
    ("POST", "/api/scrim/action"),
    ("POST", "/api/scrim/settings"),
    ("GET", "/api/botsprays"),
    ("POST", "/api/botsprays/add"),
    ("POST", "/api/botsprays/remove"),
    ("POST", "/api/botsprays/set"),
    ("GET", "/api/servercontent"),
    ("POST", "/api/servercontent/set"),
    ("GET", "/api/servers"),
    ("POST", "/api/servers"),
    ("POST", "/api/servers/:id"),
    ("POST", "/api/servers/:id/:action"),
    ("GET", "/api/servers/:id/console"),
    ("GET", "/api/servers/:id/chatty"),
    ("POST", "/api/servers/:id/chatty"),
    ("GET", "/api/servers/:id/botvoice"),
    ("POST", "/api/servers/:id/botvoice"),
    ("GET", "/api/servers/:id/crashes"),
    ("POST", "/api/servers/:id/crashes/alerts"),
    ("POST", "/api/servers/:id/console/hints"),
    ("POST", "/api/servers/:id/console/send"),
    ("GET", "/api/servers/:id/hltv"),
    ("POST", "/api/servers/:id/hltv"),
    ("POST", "/api/servers/:id/hltv-folder"),
    ("POST", "/api/servers/:id/hltv/:action"),
    ("GET", "/api/servers/:id/hltv/demos/:name"),
    ("GET", "/api/servers/:id/modes"),
    ("GET", "/api/servers/:id/next-steps"),
    ("POST", "/api/servers/:id/rcon-password"),
    ("POST", "/api/servers/:id/rcon-password/show"),
    ("GET", "/api/servers/base"),
    ("POST", "/api/servers/base/get"),
    ("GET", "/api/servers/:id/firewall"),
    ("GET", "/api/servers/:id/security"),
    ("POST", "/api/servers/:id/security/fix"),
    ("GET", "/api/servers/:id/voice"),
    ("POST", "/api/servers/:id/voice"),
    ("GET", "/api/servers/:id/webstatus"),
    ("POST", "/api/servers/:id/webstatus"),
    ("GET", "/api/servers/:id/webstatus/health"),
    ("POST", "/api/servers/:id/webstatus/secret"),
    ("POST", "/api/servers/import"),
    ("POST", "/api/servers/pick-folder"),
    ("POST", "/api/servers/pick-key"),
    ("POST", "/api/servers/remote"),
    ("POST", "/api/servers/remote/probe"),
    ("POST", "/api/servers/remote/scan"),
    ("POST", "/api/servers/remote/adopt"),
    ("POST", "/api/servers/select"),
    ("POST", "/api/setup/install"),
    ("GET", "/api/setup/job"),
    ("GET", "/api/setup/running"),
    ("GET", "/api/setup/scan"),
    ("GET", "/api/setup/unfinished"),
    ("POST", "/api/setup/unfinished/dismiss"),
    ("POST", "/api/setup/uninstall"),
    ("POST", "/api/setup/use-our-brain"),
    ("POST", "/api/setup/use-our-bot-files"),
    ("POST", "/api/setup/owner-rights"),
    ("GET", "/api/share"),
    ("POST", "/api/share"),
    ("GET", "/api/smartchat"),
    ("GET", "/api/botvoice"),
    ("GET", "/api/botvoice/voices"),
    ("GET", "/api/botvoice/fit"),
    ("GET", "/api/botvoice/preview/:id"),
    ("POST", "/api/botvoice/download"),
    ("POST", "/api/botvoice/remove"),
    ("POST", "/api/botvoice/set"),
    // mic spammers' soundboard (botvoice/micspam.rs)
    ("GET", "/api/micspam"),
    ("GET", "/api/micspam/sample/:id"),
    ("POST", "/api/micspam/add"),
    ("POST", "/api/micspam/add-sound"),
    ("POST", "/api/micspam/add-sounds"),
    ("POST", "/api/micspam/pick-folder"),
    ("POST", "/api/micspam/set"),
    ("POST", "/api/micspam/remove"),
    ("POST", "/api/micspam/pick"),
    ("POST", "/api/smartchat/download"),
    // 2.0 onboarding (features.rs): setup's chooser and Settings › Downloads & features, the download icon
    ("GET", "/api/features"),
    ("POST", "/api/features/get"),
    ("POST", "/api/features/prefs"),
    ("GET", "/api/downloads"),
    ("POST", "/api/downloads/pause"),
    ("POST", "/api/downloads/resume"),
    ("POST", "/api/downloads/cancel"),
    ("POST", "/api/smartchat/remove"),
    ("POST", "/api/smartchat/set"),
    ("POST", "/api/smartchat/try"),
    ("POST", "/api/smartchat/try/start"),
    ("POST", "/api/smartchat/try/stop"),
    ("GET", "/api/sounds"),
    ("POST", "/api/sounds/add"),
    ("POST", "/api/sounds/addon"),
    ("POST", "/api/sounds/announcer"),
    ("GET", "/api/sounds/file"),
    ("POST", "/api/sounds/pack"),
    ("GET", "/api/sounds/packs"),
    ("POST", "/api/sounds/track"),
    ("GET", "/api/state"),
    ("POST", "/api/tools/assets/add-file"),
    ("POST", "/api/tools/assets/adopt"),
    ("POST", "/api/tools/assets/export"),
    ("POST", "/api/tools/assets/import"),
    ("POST", "/api/tools/assets/remove"),
    ("GET", "/api/tools/assets/model"),
    ("GET", "/api/tools/assets/model/anim"),
    ("GET", "/api/tools/assets/model/info"),
    ("POST", "/api/tools/assets/model/remove"),
    ("GET", "/api/tools/assets/model/tex"),
    ("GET", "/api/tools/assets/models"),
    ("GET", "/api/tools/assets/project-files"),
    ("POST", "/api/tools/assets/texture/pick"),
    ("POST", "/api/tools/assets/texture/preview"),
    ("POST", "/api/tools/assets/texture/save"),
    ("GET", "/api/tools/assets/usage"),
    ("GET", "/api/tools/assets/wad/:folder/:wad"),
    ("GET", "/api/tools/assets/wad/:folder/:wad/tex/:file"),
    ("GET", "/api/tools/assets/wads"),
    ("GET", "/api/tools/balance/reports"),
    ("POST", "/api/tools/balance/start"),
    ("GET", "/api/tools/callouts/:name"),
    ("POST", "/api/tools/callouts/:name"),
    ("GET", "/api/tools/callouts/:name/suggest"),
    ("GET", "/api/tools/community/browse"),
    ("GET", "/api/tools/community/item/:model/:id"),
    ("GET", "/api/tools/community/library"),
    ("GET", "/api/tools/credits/asset"),
    ("GET", "/api/tools/credits/map/:name"),
    ("POST", "/api/tools/credits/permission"),
    ("POST", "/api/tools/credits/manual"),
    ("GET", "/api/tools/community/origins"),
    ("GET", "/api/tools/community/playtest-shots"),
    ("GET", "/api/tools/community/mine"),
    ("GET", "/api/tools/community/publish/:map"),
    ("POST", "/api/tools/community/publish/:map"),
    ("GET", "/api/tools/community/publish-mode/:id"),
    ("GET", "/api/tools/community/publish-prefab/:id"),
    ("POST", "/api/tools/community/publish-prefab/:id"),
    ("POST", "/api/tools/community/publish-mode/:id"),
    ("GET", "/api/tools/community/publish-creature/:name"),
    ("POST", "/api/tools/community/publish-creature/:name"),
    ("POST", "/api/tools/community/remix-creature"),
    ("GET", "/api/tools/community/remix-updates"),
    ("POST", "/api/tools/community/remix"),
    ("GET", "/api/tools/community/server/:id"),
    ("POST", "/api/tools/community/server/:id"),
    ("POST", "/api/tools/community/uninstall"),
    ("POST", "/api/tools/community/unlist"),
    ("POST", "/api/tools/community/update"),
    ("POST", "/api/tools/community/update-all"),
    ("POST", "/api/tools/community/go-back"),
    ("GET", "/api/tools/community/notes/:model/:id"),
    ("POST", "/api/tools/community/register"),
    ("POST", "/api/tools/community/report"),
    ("POST", "/api/tools/community/reveal"),
    ("POST", "/api/tools/community/try"),
    ("POST", "/api/tools/community/remix-map"), // P5
    ("POST", "/api/tools/compile/cancel"),
    // 2.0 (editor parity): compile profiles; decals, sky box, texture lights, path chains
    ("GET", "/api/tools/compile/profiles"),
    ("GET", "/api/tools/compile/profiles/check"),
    ("POST", "/api/tools/compile/profiles/save"),
    ("POST", "/api/tools/compile/profiles/delete"),
    ("GET", "/api/tools/editor/decals"),
    ("GET", "/api/tools/editor/decal/:file"),
    ("GET", "/api/tools/editor/skies"),
    ("GET", "/api/tools/editor/sky"),
    ("GET", "/api/tools/editor/texlights"),
    ("POST", "/api/tools/editor/parity"),
    // 2.0 (editor extras): background pictures, portals, texture animation, .rmf/.jmf export
    ("POST", "/api/tools/editor/background"),
    ("POST", "/api/tools/editor/background-upload"),
    ("GET", "/api/tools/editor/background/:key"),
    ("GET", "/api/tools/editor/portals"),
    ("POST", "/api/tools/editor/portals/load"),
    ("POST", "/api/tools/editor/portals/clear"),
    ("GET", "/api/tools/editor/view"),
    ("POST", "/api/tools/editor/view"),
    ("GET", "/api/tools/editor/animated"),
    ("POST", "/api/tools/editor/export-other"),
    ("POST", "/api/tools/compile/install"),
    ("GET", "/api/tools/compile/logs"),
    ("POST", "/api/tools/compile/logs/open"),
    ("POST", "/api/tools/compile/playtest-log"),
    ("GET", "/api/tools/compile/progress"),
    ("POST", "/api/tools/compile/setup"),
    ("POST", "/api/tools/compile/start"),
    ("GET", "/api/tools/compile/status"),
    ("GET", "/api/tools/demos"),
    ("GET", "/api/tools/demos/clip"),
    ("POST", "/api/tools/demos/clip"),
    ("POST", "/api/tools/demos/clip/cancel"),
    ("POST", "/api/tools/demos/clip/reveal"),
    ("POST", "/api/tools/demos/delete"),
    ("GET", "/api/tools/demos/detail"),
    ("POST", "/api/tools/demos/play"),
    ("POST", "/api/tools/demos/rename"),
    ("POST", "/api/tools/demos/replay"),
    ("POST", "/api/tools/demos/reveal"),
    ("GET", "/api/tools/doctor/:name"),
    ("GET", "/api/tools/doctor/:name/bots"),
    ("POST", "/api/tools/doctor/:name/copy"),
    ("POST", "/api/tools/doctor/:name/res"),
    ("POST", "/api/tools/editor/autosave"),
    ("GET", "/api/tools/editor/assets"),
    ("POST", "/api/tools/editor/assets/copy"),
    ("POST", "/api/tools/editor/assets/find"),
    ("GET", "/api/tools/editor/budget"),
    // Terrain: read (and the Create panel's estimate), and the edits (each one undo step)
    ("GET", "/api/tools/editor/terrain"),
    ("GET", "/api/tools/editor/terrain/estimate"),
    ("POST", "/api/tools/editor/terrain/create"),
    ("POST", "/api/tools/editor/terrain/sculpt"),
    ("POST", "/api/tools/editor/terrain/paint"),
    ("POST", "/api/tools/editor/terrain/settings"),
    ("POST", "/api/tools/editor/terrain/import"),
    ("GET", "/api/tools/editor/checks"),
    ("POST", "/api/tools/editor/cmd"),
    ("POST", "/api/tools/editor/cmd2"),
    ("GET", "/api/tools/editor/components"),
    ("POST", "/api/tools/editor/components/load-pack"),
    ("GET", "/api/tools/editor/components/pack"),
    ("POST", "/api/tools/editor/components/save-pack"),
    ("POST", "/api/tools/editor/content/copy-to-mine"),
    ("POST", "/api/tools/editor/content/delete"),
    ("POST", "/api/tools/editor/content/export"),
    ("POST", "/api/tools/editor/content/folder"),
    ("GET", "/api/tools/editor/content/folders"),
    ("POST", "/api/tools/editor/content/import"),
    ("GET", "/api/tools/editor/content/list"),
    ("POST", "/api/tools/editor/content/move"),
    ("POST", "/api/tools/editor/content/reveal"),
    ("GET", "/api/tools/editor/content/sound/info"),
    ("GET", "/api/tools/editor/content/sprite.png"),
    ("GET", "/api/tools/editor/content/sprite/info"),
    ("POST", "/api/tools/editor/copy"),
    ("POST", "/api/tools/editor/discard-recovery"),
    ("GET", "/api/tools/editor/doc"),
    ("POST", "/api/tools/editor/export-map"),
    ("GET", "/api/tools/editor/fgd"),
    ("POST", "/api/tools/editor/fgd/clear"),
    ("POST", "/api/tools/editor/fgd/pick"),
    ("GET", "/api/tools/editor/history"),
    ("GET", "/api/tools/editor/io"),
    ("GET", "/api/tools/editor/insights/bots"),
    ("POST", "/api/tools/editor/insights/bots/cancel"),
    ("POST", "/api/tools/editor/insights/bots/start"),
    ("GET", "/api/tools/editor/insights/timings"),
    ("GET", "/api/tools/editor/leak"),
    ("POST", "/api/tools/editor/leak/clear"),
    ("POST", "/api/tools/editor/leak/load"),
    ("POST", "/api/tools/editor/history/jump"),
    ("POST", "/api/tools/editor/import-map"),
    ("POST", "/api/tools/editor/import-other"),
    ("GET", "/api/tools/editor/kits"),
    ("GET", "/api/tools/editor/meshes"),
    ("POST", "/api/tools/editor/new"),
    ("POST", "/api/tools/editor/open"),
    ("POST", "/api/tools/editor/open-recent"),
    ("GET", "/api/tools/editor/prefab/:id/thumb.png"),
    ("GET", "/api/tools/editor/prefabs"),
    ("POST", "/api/tools/editor/prefabs/delete"),
    ("POST", "/api/tools/editor/prefabs/edit"),
    ("POST", "/api/tools/editor/prefabs/export"),
    ("POST", "/api/tools/editor/prefabs/import"),
    ("POST", "/api/tools/editor/prefabs/save"),
    ("POST", "/api/tools/editor/prefabs/update"),
    ("GET", "/api/tools/editor/project"),
    ("POST", "/api/tools/editor/project/action"),
    ("GET", "/api/tools/editor/recent"),
    ("POST", "/api/tools/editor/recover"),
    ("GET", "/api/tools/editor/recovery"),
    ("POST", "/api/tools/editor/redo"),
    // surf ramps (the Ramp tool): the map's ramps, a preview, making or editing one
    ("GET", "/api/tools/editor/ramps"),
    ("GET", "/api/tools/editor/ramp/preview"),
    ("POST", "/api/tools/editor/ramp"),
    ("POST", "/api/tools/editor/save"),
    ("POST", "/api/tools/editor/settings"),
    ("GET", "/api/tools/editor/sound"),
    ("GET", "/api/tools/editor/selection"),
    ("POST", "/api/tools/editor/selection"),
    ("GET", "/api/tools/editor/state"),
    ("GET", "/api/tools/editor/tex/:file"),
    ("GET", "/api/tools/editor/textures"),
    ("POST", "/api/tools/editor/undo"),
    ("GET", "/api/tools/editor/wads"),
    ("POST", "/api/tools/health/cancel"),
    ("GET", "/api/tools/health/options"),
    ("GET", "/api/tools/health/progress"),
    ("GET", "/api/tools/health/report/:id"),
    ("GET", "/api/tools/health/reports"),
    ("POST", "/api/tools/health/start"),
    ("GET", "/api/tools/hints/:name"),
    ("POST", "/api/tools/hints/:name/import"),
    ("POST", "/api/tools/hints/:name/save"),
    ("GET", "/api/practice"),
    ("GET", "/api/practice/lineups/:map"),
    ("POST", "/api/practice/lineups/:map/save"),
    ("POST", "/api/practice/lineups/:map/delete"),
    ("GET", "/api/practice/drills"),
    ("POST", "/api/practice/drills/save"),
    ("GET", "/api/practice/drills/:id"),
    ("POST", "/api/practice/drills/:id/delete"),
    ("GET", "/api/practice/routes/:map"),
    ("POST", "/api/practice/routes/:map"),
    ("GET", "/api/practice/plans/:map"),
    ("POST", "/api/practice/start"),
    ("POST", "/api/practice/do"),
    ("GET", "/api/practice/sessions"),
    ("GET", "/api/practice/sessions/:id"),
    ("POST", "/api/practice/offnight"),
    ("POST", "/api/practice/jumpthrow"),
    ("GET", "/api/practice/placed"),
    ("POST", "/api/practice/placed/clear"),
    // 2.0: Play > Match reviews (playcoach.rs)
    ("GET", "/api/coach"),
    ("POST", "/api/coach/settings"),
    ("GET", "/api/coach/reviews"),
    ("GET", "/api/coach/reviews/:id"),
    ("GET", "/api/coach/reviews/:id/why/:round"),
    ("POST", "/api/coach/reviews/:id/delete"),
    ("GET", "/api/tools/tactics/:name"),
    ("GET", "/api/tools/tactics/:name/marks"),
    ("GET", "/api/tools/tactics/:name/results"),
    ("POST", "/api/tools/tactics/:name/save"),
    ("GET", "/api/tools/tactics/:name/shared"),
    ("POST", "/api/tools/tactics/:name/shared/add"),
    ("GET", "/api/tools/tactics/:name/builtin"),
    ("GET", "/api/tools/map/:name/entities"),
    ("GET", "/api/tools/map/:name/info"),
    ("GET", "/api/tools/map/:name/jumps"),
    ("GET", "/api/tools/map/:name/know"),
    ("GET", "/api/tools/map/:name/lightmap.png"),
    ("GET", "/api/tools/map/:name/look"),
    ("GET", "/api/tools/map/:name/mesh"),
    ("GET", "/api/tools/map/:name/nav"),
    ("GET", "/api/tools/map/:name/probe"),
    ("GET", "/api/tools/map/:name/sky/:side"),
    ("GET", "/api/tools/map/:name/tex/:file"),
    ("GET", "/api/tools/maps"),
    ("GET", "/api/tools/navfix/:name"),
    ("POST", "/api/tools/navfix/:name/edit"),
    ("GET", "/api/tools/navfix/:name/jumpfly"),
    ("POST", "/api/tools/navfix/:name/findjumps"),
    ("POST", "/api/tools/navfix/:name/rebuild"),
    ("POST", "/api/tools/navfix/:name/redo"),
    ("POST", "/api/tools/navfix/:name/reload"),
    ("POST", "/api/tools/navfix/:name/save"),
    ("POST", "/api/tools/navfix/:name/undo"),
    ("GET", "/api/tools/overview/:name"),
    ("GET", "/api/tools/overview/:name/current.png"),
    ("POST", "/api/tools/overview/:name/install"),
    ("GET", "/api/tools/overview/:name/preview.png"),
    ("POST", "/api/tools/overview/:name/restore"),
    // 2.0: auto radar (tools/autoradar.rs): what it's making, and the radars it made this run
    ("GET", "/api/tools/radar-auto"),
    ("GET", "/api/tools/creatures"),
    ("POST", "/api/tools/creatures/check"),
    ("GET", "/api/tools/creatures/live"),
    ("GET", "/api/tools/creatures/model"),
    ("GET", "/api/tools/creatures/models"),
    ("GET", "/api/tools/creatures/names"),
    ("POST", "/api/tools/creatures/send"),
    ("POST", "/api/tools/creatures/send-modes"),
    ("GET", "/api/tools/creatures/servers"),
    ("GET", "/api/tools/creatures/used-by"),
    ("POST", "/api/tools/creatures/waves/reset"),
    ("POST", "/api/tools/creatures/reload"),
    ("POST", "/api/tools/creatures/save"),
    ("GET", "/api/tools/creatures/sounds"),
    ("POST", "/api/tools/creatures/spawn"),
    ("GET", "/api/tools/creatures/waves"),
    ("POST", "/api/tools/creatures/waves/save"),
    ("GET", "/api/tools/weapons"),
    ("POST", "/api/tools/weapons/check"),
    ("POST", "/api/tools/weapons/give"),
    ("GET", "/api/tools/weapons/live"),
    ("GET", "/api/tools/weapons/modes"),
    ("POST", "/api/tools/weapons/modes/save"),
    ("GET", "/api/tools/weapons/names"),
    ("GET", "/api/tools/weapons/models"),
    ("POST", "/api/tools/weapons/save"),
    ("POST", "/api/tools/weapons/one"),
    ("POST", "/api/tools/weapons/viz"),
    ("POST", "/api/tools/weapons/asset-check"),
    ("GET", "/api/tools/weapons/servers"),
    ("POST", "/api/tools/weapons/send"),
    ("GET", "/api/tools/weapons/send-preview"),
    ("GET", "/api/tools/community/publish-weapon/:name"),
    ("POST", "/api/tools/community/publish-weapon/:name"),
    ("POST", "/api/tools/community/remix-weapon"),
    ("GET", "/api/tools/skins/weapons"),
    ("GET", "/api/tools/skins/model"),
    ("GET", "/api/tools/skins/parts"),
    ("POST", "/api/tools/skins/recolor-part"),
    ("GET", "/api/tools/skins/bundle"),
    ("POST", "/api/tools/skins/quantize"),
    ("GET", "/api/tools/skins/list"),
    ("GET", "/api/tools/skins/get"),
    ("POST", "/api/tools/skins/save"),
    ("POST", "/api/tools/skins/decals"),
    ("GET", "/api/tools/skins/spot"),
    ("GET", "/api/tools/skins/servers"),
    ("POST", "/api/tools/skins/send"),
    ("POST", "/api/tools/skins/apply"),
    ("POST", "/api/tools/skins/revert"),
    ("POST", "/api/tools/skins/delete"),
    ("POST", "/api/tools/skins/export"),
    ("POST", "/api/tools/skins/import"),
    ("POST", "/api/tools/skins/export-texture"),
    ("GET", "/api/tools/community/publish-skin/:id"),
    ("POST", "/api/tools/community/publish-skin/:id"),
    ("GET", "/api/tools/community/publish-drill/:id"),
    ("POST", "/api/tools/community/publish-drill/:id"),
    ("GET", "/api/tools/classes"),
    ("POST", "/api/tools/classes/check"),
    ("POST", "/api/tools/classes/save"),
    ("POST", "/api/tools/classes/one"),
    ("POST", "/api/tools/classes/viz"),
    ("POST", "/api/tools/classes/model-check"),
    ("GET", "/api/tools/classes/modes"),
    ("POST", "/api/tools/classes/modes/save"),
    ("GET", "/api/tools/classes/live"),
    ("POST", "/api/tools/classes/try"),
    ("GET", "/api/tools/classes/names"),
    ("GET", "/api/tools/classes/servers"),
    ("POST", "/api/tools/classes/send"),
    // 2.0: Export for any server (tools/standalone.rs)
    ("GET", "/api/tools/export/plan"),
    ("POST", "/api/tools/export/standalone"),
    ("POST", "/api/tools/export/reveal"),
    ("GET", "/api/tools/classes/send-preview"),
    ("GET", "/api/tools/community/publish-class/:name"),
    ("POST", "/api/tools/community/publish-class/:name"),
    ("POST", "/api/tools/community/remix-class"),
    ("GET", "/api/tools/people"),
    ("GET", "/api/tools/people/hobby-words"),
    ("POST", "/api/tools/people/hobby-uses"),
    ("GET", "/api/tools/botchat"),
    ("POST", "/api/tools/botchat/check"),
    ("POST", "/api/tools/botchat/save"),
    ("POST", "/api/tools/botchat/restore"),
    ("POST", "/api/tools/people/check"),
    ("POST", "/api/tools/people/botprofile/preview"),
    ("POST", "/api/tools/people/botprofile/import"),
    ("POST", "/api/tools/people/export"),
    ("POST", "/api/tools/people/import"),
    ("POST", "/api/tools/people/restore"),
    ("POST", "/api/tools/people/save"),
    ("POST", "/api/tools/people/shipped"),
    // (Bot people › Played with: the regulars you've played with, and making one a named bot)
    ("GET", "/api/tools/people/played"),
    ("POST", "/api/tools/people/played/edit"),
    ("POST", "/api/tools/people/played/bulk"),
    ("GET", "/api/tools/playercfg"),
    ("POST", "/api/tools/playercfg/preview"),
    ("POST", "/api/tools/playercfg/remove"),
    ("POST", "/api/tools/playercfg/restore"),
    ("POST", "/api/tools/playercfg/save"),
    // (Video and HUD › Resolution: the game's own resolution, gamevideo.rs)
    ("GET", "/api/tools/playercfg/video"),
    ("POST", "/api/tools/playercfg/video"),
    ("GET", "/api/tools/plugins"),
    ("POST", "/api/tools/plugins/compile"),
    ("POST", "/api/tools/plugins/delete"),
    ("POST", "/api/tools/plugins/export"),
    ("GET", "/api/tools/plugins/file"),
    ("POST", "/api/tools/plugins/file"),
    ("POST", "/api/tools/plugins/import"),
    ("POST", "/api/tools/plugins/import/pick"),
    ("GET", "/api/tools/plugins/log"),
    ("POST", "/api/tools/plugins/rename"),
    ("POST", "/api/tools/plugins/reset"),
    ("POST", "/api/tools/plugins/reveal"),
    ("POST", "/api/tools/plugins/try"),
    ("POST", "/api/tools/plugins/untry"),
    ("GET", "/api/tools/plugins/words"),
    ("GET", "/api/tools/recording/:id"),
    ("GET", "/api/tools/recording/:id/trace"),
    ("GET", "/api/tools/recordings"),
    ("POST", "/api/tools/recordings/open"),
    ("POST", "/api/tools/screenshot"),
    // share cards (share/): pictures to post; posting outward asks
    ("GET", "/api/cards"),
    ("POST", "/api/cards/render"),
    ("POST", "/api/cards/save"),
    ("POST", "/api/cards/copy"),
    ("POST", "/api/cards/os-share"),
    ("POST", "/api/cards/discord/post"),
    ("GET", "/api/tools/spray"),
    ("POST", "/api/tools/spray/install"),
    ("POST", "/api/tools/spray/pick"),
    ("POST", "/api/tools/spray/preview"),
    ("POST", "/api/tools/spray/restore"),
    ("POST", "/api/tools/spray/use"),
    ("GET", "/api/tools/spray/designs"),
    ("GET", "/api/tools/spray/design"),
    ("POST", "/api/tools/spray/design/save"),
    ("POST", "/api/tools/spray/design/delete"),
    ("GET", "/api/tools/spray/fonts"),
    ("GET", "/api/tools/spray/font"),
    ("POST", "/api/tools/sprites/build"),
    ("POST", "/api/tools/studio/compile"),
    ("POST", "/api/tools/studio/check"),
    ("GET", "/api/tools/studio/mode-settings"),
    ("POST", "/api/tools/studio/mode-settings"),
    ("POST", "/api/tools/studio/debug/command"),
    ("GET", "/api/tools/studio/debug/events"),
    ("GET", "/api/tools/studio/testrun"),
    ("POST", "/api/tools/studio/testrun"),
    ("POST", "/api/tools/studio/testrun/cancel"),
    ("POST", "/api/tools/studio/generate"),
    ("GET", "/api/tools/studio/history/:id"),
    ("GET", "/api/tools/studio/history/:id/:n"),
    ("GET", "/api/tools/studio/model-points"),
    ("POST", "/api/tools/studio/source"),
    ("GET", "/api/tools/requirements/:id"),
    ("POST", "/api/tools/requirements/:id"),
    ("GET", "/api/tools/studio/kits"),
    ("GET", "/api/tools/studio/kit/:id"),
    ("GET", "/api/tools/studio/library"),
    ("POST", "/api/tools/studio/library/:id"),
    ("POST", "/api/tools/studio/library/:id/delete"),
    ("GET", "/api/tools/studio/snippets"),
    ("POST", "/api/tools/studio/snippet/:id"),
    ("POST", "/api/tools/studio/snippet/:id/delete"),
    ("POST", "/api/tools/studio/switch"),
    ("GET", "/api/tools/studio/graph/:id"),
    ("POST", "/api/tools/studio/graph/:id"),
    ("POST", "/api/tools/studio/graph/:id/delete"),
    ("GET", "/api/tools/studio/graphs"),
    ("POST", "/api/tools/studio/playtest"),
    ("GET", "/api/tools/studio/status"),
    ("POST", "/api/tools/studio/uninstall/:id"),
    ("POST", "/api/tools/studio/validate"),
    ("GET", "/api/voice/prefs"),
    ("POST", "/api/voice/prefs"),
    ("POST", "/api/voice/:action"),
    ("GET", "/api/welcome"),
    ("POST", "/api/welcome"),
    ("GET", "/thumb/:file"),
];

/// What the person keeps for themselves, in the words agents get back.
pub const USER_ONLY_LIST: &[&str] = &[
    "The AI agents settings themselves (turning agents on, Allow changes, the token, the port).",
    "App updates, uninstalling Loner-Strike, and setting up, repairing or removing the game's setup.",
    "Phone access, shared control (inviting friends, joining theirs, opening ports) and sharing links.",
    "Showing or changing server console passwords and website-status secrets.",
    "A server's extra start options, putting back all of Loner-Strike's default files, and clearing old backups.",
    "Recording that a creator gave permission to use their asset, or typing a credit for a file (Publish credits).",
    "Applying or dropping a waiting update to one of their prefabs.",
    "Which game folder Loner-Strike uses (its own game copy or another one).",
    "Play voice's microphone: turning it on, its push-to-talk key, which mic, and the mic test (switching it off is fine).",
];

/// Routes in the source that agents deliberately can't use (mcp_route_coverage allows them):
/// (method, path, why).
pub const LEFT_OUT: &[(&str, &str, &str)] = &[
    ("GET", "/career-report/:token", "the match report page the game's MOTD window opens by a night's token; the same page is GET /api/career/:id/report"),
    ("POST", "/api/coop/redeem", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("GET", "/api/coop/friend/view", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/player", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/ready", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/say", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/join", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/leave", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/available", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/crashed", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/vote", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/suggest", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/offnight", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/card", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/officer", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/forget", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/coop/friend/steam", "co-op Career: only on the sharing listener, for a friend's Loner-Strike with its own key (career/coop/link.rs guard); never the app window's"),
    ("POST", "/api/servers/:id/firewall", "adds a Windows firewall rule through Windows' administrator prompt, which only the person at the computer answers"),
    ("POST", "/api/servers/:id/crashes/discord", "sets a server's Discord webhook address, a secret; posting crashes there is /crashes/alerts (asks)"),
    ("POST", "/api/cards/discord/hook", "sets the person's Discord webhook for share cards, a secret; posting a card there is /api/cards/discord/post (asks)"),
    ("GET", "/api/servers/machines", "SSH hosts, users and key paths on this computer; the app window's own"),
    ("POST", "/api/app/quit-answer", "the person's own answer to whether to quit with unsaved work"),
    ("GET", "/api/tools/drafts/:tool", "the person's unsaved work, kept for recovery by the tool's own page"),
    ("POST", "/api/tools/drafts/:tool", "would overwrite the person's unsaved work kept for recovery"),
    ("POST", "/api/tools/drafts/:tool/discard", "would throw away the person's unsaved work kept for recovery"),
    ("GET", "/api/orders", "the order model's line in the AI & voice tab: the app's own, it needs no one"),
    ("POST", "/api/orders/get", "the person's own answer to whether to download the order model"),
    ("POST", "/api/orders/size", "which order model the person has, a download of up to 1.3 GB"),
    ("POST", "/api/orders/remove", "deletes the order model the person downloaded"),
    ("POST", "/api/app/notifications/system-settings", "opens the system's own notification settings on the person's screen: their button, beside the permission hint"),
    ("POST", "/api/app/deck/keyboard", "opens Steam's on-screen keyboard on the person's screen when they tap a text box: the app page's own"),
    ("POST", "/api/career/import-file", "a career file's raw bytes from the page's file picker, up to 24 GB; agents import a career with POST /api/career/import {text}"),
    ("GET", "/api/career/:id/export/part/:n", "16 MB pieces of the career file for the phone page to join into one download (POST /export/make makes it; agents see its size at /export/size)"),
    ("GET", "/api/career/:id/transfer-file/part/:n", "16 MB pieces of a moved career's transfer file for the phone page's download; the file's career part is GET /transfer-file"),
];

/// The parts of a path, matched against a pattern's (":x" matches any one part, but never an
/// empty one, "." or "..").
pub fn matches(pattern: &str, path: &str) -> bool {
    let (p, q): (Vec<&str>, Vec<&str>) = (pattern.split('/').collect(), path.split('/').collect());
    p.len() == q.len() && p.iter().zip(&q).all(|(a, b)| a.starts_with(':') && !b.is_empty() && *b != "." && *b != ".." || a == b)
}

/// A path exactly as it's checked and sent: "/" and plain ASCII parts, nothing a router or
/// the game might read differently from how it's classified here. Refused: anything not
/// starting with "/", empty parts ("//", a trailing "/"), "." or ".." parts, any "%"
/// (so no %2e, %2f, %5c in any case), backslashes, "?" and "#" (a query goes separately,
/// only where the route takes one), spaces, control and non-ASCII characters.
pub fn canonical(path: &str) -> Result<&str, String> {
    let bad = || Err("path is a route's plain path, e.g. /api/servers/<id>/start (no query, %, \\, . or .. parts).".to_string());
    if !path.starts_with('/') || path.len() > 512 || !path.chars().all(|c| c.is_ascii_graphic()) || path.contains(['%', '\\', '?', '#']) {
        return bad();
    }
    if path[1..].split('/').any(|s| s.is_empty() || s == "." || s == "..") {
        return bad();
    }
    Ok(path)
}

/// Whether a query string may go with this request: GETs, and the one POST that takes one.
pub fn query_allowed(method: &str, route: &str) -> bool {
    method == "GET" || route == "/api/tools/screenshot"
}

/// What a raw console line may do, for an agent: the same rules as console_send
/// (mcp::debug::console_policy), the one classifier for every route that hands the game a
/// command, a setting's name, or a start option.
pub fn console_line(line: &str) -> Policy {
    use super::debug::{console_policy, Console};
    // (with changes on, so a refusal means never, not "turn changes on")
    match console_policy(line, true) {
        Err(why) => user_only(&why),
        Ok(Console::Ask(what)) => Policy::Ask(format!("{what} (console: {})", line.trim())),
        Ok(Console::Change) => Policy::Change,
        Ok(Console::Read) => Policy::Read,
    }
}

/// The listed route a request is for.
pub fn route_for(method: &str, path: &str) -> Option<&'static str> {
    // (a literal pattern beats one with a :part, e.g. /api/servers/import over /api/servers/:id)
    let mut hits: Vec<&'static str> = ROUTES.iter().filter(|(m, p)| *m == method && matches(p, path)).map(|(_, p)| *p).collect();
    hits.sort_by_key(|p| p.matches(':').count());
    hits.first().copied()
}

fn user_only(why: &str) -> Policy {
    Policy::UserOnly(format!("{why} That's the person's call: ask them to do it in Loner-Strike."))
}

use super::prompt::{self, quoted};

/// What a question shows of a request's body: for every route that asks and takes one, the fields
/// that say what it's done to, exactly as its handler reads them (a field it doesn't read could be
/// anything an agent likes). "a.b": inside it. None: the question's own words say it all, or the
/// path does. The test every_question_shows_what_its_route_acts_on checks this against the
/// handlers' own structs: a new route that asks needs a line here, and a new field a place here or
/// in NOT_SHOWN.
pub const SHOWN: &[(&str, &[&str])] = &[
    ("/api/cards/discord/post", &["card.template", "card.caption", "message"]),
    ("/api/cards/os-share", &["card.template", "card.caption"]),
    ("/api/cards/copy", &["template", "caption"]),
    ("/api/safety/restore", &["id", "seq"]),
    ("/api/safety/undo", &["from", "to"]),
    ("/api/roles/server/:id/settings", &["applications", "discord_mods_decide", "honor_supporters", "settings"]),
    ("/api/admins/supporters", &["honor", "tag", "scoreboard", "reserve", "joinmsg", "slots"]),
    ("/api/admins/settings", &["donate", "perks", "abilities"]),
    ("/api/admins/person", &["expires", "note"]),
    ("/api/admins/remove", &[]),
    ("/api/admins/kick", &["reason"]),
    ("/api/admins/ban", &[]),
    ("/api/admins/unban", &[]),
    ("/api/app/direct", &["on"]),
    ("/api/app/game", &["hl", "game"]),
    ("/api/app/launch", &["map", "mode", "bots", "menu", "restart", "settings", "lang"]),
    ("/api/career/:id/play", &["night", "how", "resume", "lang"]),
    ("/api/career/:id/skip", &["night", "resume"]),
    ("/api/career/:id/get-map", &["night"]),
    ("/api/career/:id/map-instead", &["night"]),
    ("/api/career/:id/recordings", &["keep", "cap_mb", "dry"]),
    ("/api/career/:id/consequences", &["level"]),
    ("/api/career/:id/length", &["length"]),
    ("/api/career/:id/replay", &["night"]),
    ("/api/career/:id/kick", &["player", "told"]),
    ("/api/career/:id/delete", &["lose_transfer"]),
    ("/api/career/:id/transfer-file/downloaded", &["checked"]),
    ("/api/career/:id/live/keep", &["night", "fixture", "keep"]),
    ("/api/career/:id/coop", &["do", "on", "friend", "keep", "night", "binding", "game_address", "port", "addresses", "invite", "vote", "pick", "suggestion", "take", "why", "about", "options", "kind", "wait", "pings", "balance", "spectators", "restart"]),
    ("/api/coop/joined/accept", &["peek", "name", "invite"]),
    ("/api/coop/joined/:id/act", &["do", "do2", "night", "answer", "text", "vote", "pick", "kind", "name", "a", "b", "minutes", "numbers", "country", "age", "pos", "gun", "bio", "gender", "stats", "id"]),
    ("/api/coop/joined/:id/play", &["restart"]),
    ("/api/career/:id/finale", &["what"]),
    ("/api/career/:id/feel", &["do", "night", "round", "set", "mute", "quakeLeague"]),
    ("/api/career/:id/more", &["do", "night", "what", "who", "freq", "off", "preset", "features", "custom", "index", "clan", "cup", "player", "quiet", "kind", "name", "on", "habit"]),
    ("/api/career/:id/pace", &["what", "night", "on", "at", "from", "to"]),
    ("/api/botfriends/remove", &["id"]),
    ("/api/botmemory/clear", &["bot", "server"]),
    ("/api/botmemory/forget", &["bot", "kind", "first"]),
    ("/api/tools/people/played/edit", &["name", "reset", "arch", "style", "skill", "aim", "reflexes", "aggression", "teamwork", "sex", "micspam", "voice"]),
    ("/api/tools/people/played/bulk", &["names", "action"]),
    ("/api/career/:id/talked/forget", &["id", "who"]),
    ("/api/app/mode-settings", &["mode", "cvar", "value"]),
    ("/api/app/mode-tables", &["mode", "table", "rows", "name", "items"]),
    ("/api/app/open-url", &["url"]),
    ("/api/app/saved-settings/reset", &["what", "mode"]),
    ("/api/app/servers-folder", &["dir"]),
    ("/api/app/storage/clear", &["what"]),
    ("/api/backup/app-prefs", &["file"]),
    ("/api/backup/restore", &["file", "index", "target", "machine", "server", "name", "parts", "password", "skip_secrets", "plugin_code", "update_mods"]),
    ("/api/browser/connect", &["address", "game", "password", "restart"]),
    ("/api/browser/favorite", &["address", "on"]),
    ("/api/cmd", &[]),
    ("/api/gb/add-file", &["section"]),
    ("/api/gb/install", &["mod", "file", "section"]),
    ("/api/gb/uninstall", &["mod", "section"]),
    ("/api/lists", &[]),
    ("/api/mapcopy", &["maps", "update"]),
    ("/api/mods/plugins/remove", &["name", "pack"]),
    ("/api/navs/learn", &["maps", "relearn"]),
    ("/api/navs/send", &["map"]),
    ("/api/servers", &["name", "game", "template", "components", "visibility", "password"]),
    ("/api/servers/:id", &["name", "visibility", "map", "maxplayers", "port", "password", "listen_ip", "public_address", "ls_listed", "own_copies", "tick_rate", "bots_when_empty", "keep_running", "notify_joins", "notify_helpers", "auto_update", "extra_folders", "dismiss_suggested", "dismiss_blocked"]),
    ("/api/servers/:id/:action", &["mode", "force", "restart"]),
    ("/api/servers/:id/hltv/:action", &["name"]),
    ("/api/servers/:id/chatty", &["enabled", "model"]),
    ("/api/servers/:id/botvoice", &["pack", "live", "device"]),
    ("/api/servers/:id/crashes/alerts", &["discord"]),
    ("/api/servers/:id/console/send", &[]),
    ("/api/servers/:id/webstatus", &["enabled", "domain", "origins", "counter", "mode", "token", "discord_live", "discord_busy", "fastdl"]),
    ("/api/servers/import", &[]),
    ("/api/servers/remote", &["name", "game", "host", "user", "key", "ssh_port", "port", "template", "components", "visibility", "password"]),
    ("/api/servers/remote/probe", &["host", "user", "key", "ssh_port"]),
    ("/api/servers/remote/scan", &["host", "user", "key", "ssh_port"]),
    ("/api/servers/remote/adopt", &["host", "user", "key", "ssh_port", "ids"]),
    ("/api/setup/install", &["components", "games", "hl", "repair"]),
    ("/api/setup/uninstall", &["components", "games", "hl"]),
    ("/api/setup/use-our-brain", &["hl", "game"]),
    ("/api/setup/use-our-bot-files", &["hl", "game"]),
    ("/api/setup/owner-rights", &["hl", "game"]),
    ("/api/botvoice/download", &["what"]),
    ("/api/botvoice/set", &["on", "live", "device"]),
    ("/api/smartchat/download", &["id", "turn_on", "choose"]),
    ("/api/features/get", &["ai", "speech", "voices", "live"]),
    ("/api/smartchat/remove", &["id"]),
    ("/api/downloads/cancel", &["id"]),
    ("/api/smartchat/set", &["enabled", "model"]),
    ("/api/sounds/add", &["pool"]),
    ("/api/micspam/pick", &["kind"]),
    ("/api/sounds/addon", &["id", "on"]),
    ("/api/sounds/pack", &["id", "action"]),
    ("/api/tools/assets/add-file", &["kind"]),
    ("/api/tools/assets/adopt", &["kind", "project", "path", "rename", "replace"]),
    ("/api/tools/assets/import", &["kind", "name", "files", "pick", "rename", "sound", "replace"]),
    ("/api/tools/assets/remove", &["kind", "path"]),
    ("/api/tools/assets/model/remove", &["folder", "path"]),
    ("/api/tools/assets/texture/save", &["name", "size", "wad"]),
    ("/api/tools/balance/start", &["map", "mode", "minutes", "bots", "server", "runs", "skills", "weapon", "against", "plan_t", "plan_ct", "rounds"]),
    ("/api/tools/callouts/:name", &["changes"]),
    ("/api/tools/classes/one", &["name", "from", "remove"]),
    ("/api/tools/classes/save", &["classes"]),
    ("/api/tools/classes/send", &["classes", "remove", "modes"]),
    ("/api/tools/community/go-back", &["key"]),
    ("/api/tools/community/publish/:map", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-class/:name", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-creature/:name", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-mode/:id", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-prefab/:id", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-weapon/:name", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-skin/:id", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics"]),
    ("/api/tools/community/publish-drill/:id", &["title", "author", "summary", "modes", "maps", "bots", "member", "project", "source", "tactics", "changelog"]),
    ("/api/tools/skins/save", &["id", "name", "weapon"]),
    ("/api/tools/skins/recolor-part", &["id", "name", "weapon", "slot", "part", "mode", "color", "hue", "amount"]),
    ("/api/tools/skins/send", &["id", "server", "remove"]),
    ("/api/tools/skins/apply", &["id"]),
    ("/api/tools/skins/revert", &["id", "weapon"]),
    ("/api/tools/skins/delete", &["id"]),
    ("/api/botsprays/remove", &["file"]),
    ("/api/micspam/remove", &["id"]),
    ("/api/career/:id/crest", &["clan"]),
    ("/api/tools/community/register", &["url", "file"]),
    ("/api/tools/community/remix-map", &["model", "id"]),
    ("/api/tools/community/report", &["model", "id", "reason", "note"]),
    ("/api/tools/community/reveal", &["file"]),
    ("/api/tools/export/reveal", &["file"]),
    ("/api/tools/community/server/:id", &["maps", "modes"]),
    ("/api/tools/community/try", &["model", "id", "file", "confirmed"]),
    ("/api/tools/community/uninstall", &["key"]),
    ("/api/tools/community/unlist", &["key", "action"]),
    ("/api/tools/community/update", &["key"]),
    ("/api/tools/compile/logs/open", &["map", "which"]),
    ("/api/tools/compile/start", &["name", "preset", "profile", "install", "install_if_can", "cordon", "cordons", "cordon_options", "all_cores"]),
    ("/api/tools/compile/profiles/delete", &["name"]),
    ("/api/tools/compile/profiles/save", &["name", "replace", "note", "stages", "switches"]),
    ("/api/tools/creatures/send", &["types", "remove"]),
    ("/api/tools/creatures/send-modes", &["modes", "types"]),
    ("/api/tools/creatures/waves/reset", &["mode"]),
    ("/api/tools/demos/clip", &["at", "name", "from", "to", "format"]),
    ("/api/tools/demos/delete", &["at", "name"]),
    ("/api/tools/demos/play", &["at", "name"]),
    ("/api/tools/demos/rename", &["at", "name", "to"]),
    ("/api/tools/demos/reveal", &["at", "name"]),
    ("/api/tools/doctor/:name/copy", &["files"]),
    ("/api/tools/editor/assets/copy", &["to"]),
    ("/api/tools/editor/components/save-pack", &["map", "mode"]),
    ("/api/tools/editor/content/delete", &["path", "confirm"]),
    ("/api/tools/editor/content/reveal", &["folder", "path"]),
    ("/api/tools/editor/open-recent", &["index"]),
    ("/api/tools/editor/prefabs/delete", &["id"]),
    ("/api/tools/editor/prefabs/save", &["name", "replace", "tags", "author", "description"]),
    ("/api/tools/editor/project/action", &["action", "path", "name"]),
    ("/api/tools/editor/save", &["as"]),
    ("/api/tools/editor/insights/bots/start", &["minutes", "bots", "mode"]),
    ("/api/tools/health/start", &["map", "mode", "minutes", "bots", "server", "runs", "skills", "weapon", "against", "plan_t", "plan_ct", "rounds"]),
    ("/api/tools/hints/:name/import", &["name"]),
    ("/api/tools/hints/:name/save", &[]),
    ("/api/tools/tactics/:name/save", &["delete_throws", "replace"]),
    ("/api/practice/start", &["drill", "map", "lineup", "plan", "side", "style", "dryrun", "site"]),
    ("/api/practice/offnight", &["session", "joined"]),
    ("/api/practice/jumpthrow", &["key"]),
    ("/api/practice/lineups/:map/delete", &["id"]),
    ("/api/practice/drills/:id/delete", &[]),
    ("/api/practice/drills/save", &["id", "name", "kind", "map"]),
    ("/api/practice/routes/:map", &["id", "name"]),
    ("/api/coach/settings", &["on", "keep", "cap_mb"]),
    ("/api/coach/reviews/:id/delete", &[]),
    ("/api/tools/overview/:name/install", &["format", "res", "style", "roofs", "cut", "orient", "outline", "marks", "background"]),
    ("/api/tools/playercfg/remove", &["game"]),
    ("/api/tools/playercfg/restore", &["game"]),
    ("/api/tools/botchat/restore", &["lang"]),
    ("/api/tools/playercfg/save", &["game", "choice"]),
    ("/api/tools/plugins/delete", &["folder", "name"]),
    ("/api/tools/plugins/file", &["folder", "name", "create"]),
    ("/api/tools/plugins/import", &["id", "renames"]),
    ("/api/tools/plugins/rename", &["folder", "name", "to"]),
    ("/api/tools/plugins/reset", &["folder", "name"]),
    ("/api/tools/plugins/reveal", &["folder", "name"]),
    ("/api/tools/plugins/try", &["folder", "name"]),
    ("/api/tools/plugins/untry", &["name", "restart"]),
    ("/api/tools/spray/design/delete", &["id"]),
    ("/api/tools/spray/design/save", &["id", "name"]),
    ("/api/tools/spray/install", &["games", "lock", "choice"]),
    ("/api/tools/spray/restore", &["game"]),
    ("/api/tools/spray/use", &["name"]),
    ("/api/tools/studio/compile", &["graph.mode.id", "graph.mode.name", "debug"]),
    ("/api/tools/studio/graph/:id", &["graph.mode.id", "graph.mode.name"]),
    ("/api/tools/studio/library/:id", &["item.name"]),
    ("/api/tools/studio/mode-settings", &["mode", "values", "reset", "reset_all"]),
    ("/api/tools/studio/playtest", &["graph.mode.id", "graph.mode.name", "breakpoints"]),
    ("/api/tools/studio/snippet/:id", &["snippet.name"]),
    ("/api/tools/studio/source", &["graph.mode.id", "graph.mode.name", "debug"]),
    ("/api/tools/studio/switch", &["mode", "map"]),
    ("/api/tools/studio/testrun", &["graph.mode.id", "graph.mode.name", "debug"]),
    ("/api/tools/weapons/one", &["name", "from", "remove"]),
    ("/api/tools/weapons/save", &["weapons"]),
    ("/api/tools/weapons/send", &["weapons", "remove", "modes"]),
    ("/api/voice/:action", &["turn_on"]),
    ("/api/voice/prefs", &["lang", "size"]),
];

/// The rest of what those routes' handlers read, and why a question doesn't show it: everything a
/// handler reads is here or in SHOWN (the same test).
#[cfg(test)]
pub const NOT_SHOWN: &[(&str, &[&str], &str)] = &[
    ("/api/career/:id/pace", &["url"], "a Discord webhook address: a secret, never shown"),
    ("/api/career/:id/transfer-file/downloaded", &["transfer"], "the transfer file's own id, checked against the career's: the question says what it does"),
    ("/api/career/:id/more", &["data", "made"], "a picked file's bytes, or the sticker pictures the page drew for earned looks: the question says it's music, a banner picture or the earned looks"),
    ("/api/cards/os-share", &["x", "y"], "where the sheet opens in the window"),
    ("/api/cards/copy", &["data", "size", "show_name", "images"], "the card's words are in the question's own words (card_question); its size and the name switch add none; a picture is refused"),
    ("/api/admins/ban", &["id", "minutes"], "in the question's own words"),
    ("/api/admins/unban", &["kind", "value"], "in the question's own words"),
    ("/api/admins/kick", &["uid"], "in the question's own words, with the player's name"),
    ("/api/admins/person", &["id", "name", "role", "was"], "in the question's own words"),
    ("/api/admins/remove", &["id"], "in the question's own words"),
    ("/api/cmd", &["cmd", "args"], "in the question's own words"),
    ("/api/lists", &["list", "members", "from"], "in the question's own words, the servers by name"),
    ("/api/servers/:id/console/send", &["command"], "in the question's own words"),
    ("/api/servers/import", &["dir"], "in the question's own words"),
    ("/api/mapcopy", &["servers"], "named by what people call them (servers_in)"),
    ("/api/tools/classes/send", &["servers", "plans"], "the servers are named by what people call them (servers_in), and the app fills in the plans from this question (send_plan)"),
    ("/api/tools/creatures/send", &["servers"], "named by what people call them (servers_in)"),
    ("/api/tools/creatures/send-modes", &["servers"], "named by what people call them (servers_in)"),
    ("/api/tools/weapons/send", &["servers", "plans"], "the servers are named by what people call them (servers_in), and the app fills in the plans from this question (send_plan)"),
    ("/api/servers/:id", &["extra_args"], "refused: never from an agent"),
    ("/api/servers/remote", &["host_key"], "refused: the person confirms the fingerprint in the app"),
    ("/api/servers/remote/scan", &["host_key", "ids"], "the fingerprint is refused (the person confirms it in the app); ids: only adding reads them"),
    ("/api/servers/remote/adopt", &["host_key"], "refused: the person confirms the fingerprint in the app"),
    ("/api/servers/remote/probe", &["name", "game", "port", "template", "components", "visibility", "host_key", "password"], "only connecting: it takes no notice of these"),
    ("/api/voice/prefs", &["app_lang"], "refused: never from an agent"),
    ("/api/tools/community/try", &["risks", "withWeapons"], "in the question's own words"),
    ("/api/tools/community/server/:id", &["stale"], "takes no notice of it"),
    ("/api/tools/demos/delete", &["to"], "only renaming reads it"),
    ("/api/tools/demos/play", &["to"], "only renaming reads it"),
    ("/api/tools/demos/reveal", &["to"], "only renaming reads it"),
    ("/api/tools/playercfg/remove", &["choice"], "only saving reads it"),
    ("/api/tools/playercfg/restore", &["choice"], "only saving reads it"),
    ("/api/tools/assets/import", &["data", "token"], "the file's bytes; or the app's id for files picked a moment ago: the question names the files the app holds under it and where they go, never anything the body says"),
    ("/api/practice/drills/save", &["schema", "version", "description", "author", "builtin", "source", "uid", "tools", "loadout", "rules", "bots", "spawns", "plants", "site", "plan", "lineups"], "the drill's contents: only saving over one of the person's own drills is asked, named by its id and name"),
    ("/api/practice/routes/:map", &["schema", "version", "description", "kind", "map", "author", "builtin", "source", "uid", "tools", "loadout", "rules", "bots", "spawns", "plants", "site", "plan", "lineups"], "the route's contents (its kind and map come from the path): only saving over one of the person's own drills is asked, named by its id and name"),
    ("/api/tools/hints/:name/import", &["data"], "the file's bytes"),
    ("/api/tools/hints/:name/save", &["hints"], "the hints themselves (the path says the map)"),
    ("/api/tools/tactics/:name/save", &["plans", "books", "rename_throws"], "the plans themselves (the path says the map)"),
    ("/api/tools/callouts/:name", &["stamp"], "which version of the nav was open"),
    ("/api/tools/community/publish/:map", &["screenshots"], "pictures"),
    ("/api/tools/community/publish-class/:name", &["screenshots", "preview"], "pictures"),
    ("/api/tools/community/publish-creature/:name", &["screenshots", "preview"], "pictures"),
    ("/api/tools/community/publish-mode/:id", &["screenshots"], "pictures"),
    ("/api/tools/community/publish-prefab/:id", &["screenshots"], "pictures"),
    ("/api/tools/community/publish-weapon/:name", &["screenshots", "preview"], "pictures"),
    ("/api/tools/community/publish-skin/:id", &["screenshots", "preview"], "pictures"),
    ("/api/tools/community/publish-drill/:id", &["screenshots"], "pictures"),
    ("/api/tools/skins/save", &["models", "dither", "created", "game", "earned"], "the skin's textures and stickers (pictures) and its settings: the question names the skin and what it's for"),
    ("/api/tools/skins/apply", &["weapon"], "applying reads only the skin's id"),
    ("/api/tools/skins/delete", &["weapon"], "deleting reads only the skin's id"),
    ("/api/botsprays/remove", &["on"], "removing reads only the spray's file"),
    ("/api/career/:id/crest", &["png"], "the crest picture's bytes (a 512 x 512 PNG the Clan tab draws)"),
    ("/api/tools/editor/prefabs/save", &["brushes", "entities", "thumb"], "what's in the prefab, and its picture"),
    ("/api/tools/weapons/one", &["weapon"], "the weapon's settings (it asks only to remove one)"),
    ("/api/tools/classes/one", &["class"], "the class's settings (it asks only to remove one)"),
    ("/api/tools/plugins/file", &["text", "encoding"], "the source itself"),
    ("/api/tools/spray/use", &["png"], "a picture"),
    ("/api/tools/spray/design/save", &["doc", "thumb"], "the drawing itself"),
];

/// What a request is for, from those fields: " (key "mod-5", restart true)", "" for none.
fn named(route: &str, body: &Value) -> String {
    let all = SHOWN.iter().find(|(p, _)| *p == route).map(|(_, f)| *f).unwrap_or_default();
    // (a pack when one's given, else the plugin: plugins.rs)
    let pack = pack_of(body).is_some();
    let fields = all.iter().filter(|f| route != "/api/mods/plugins/remove" || (**f == "pack") == pack);
    let mut said: Vec<String> = fields
        .filter_map(|f| {
            let k = f.rsplit('.').next().unwrap_or(f);
            let v = f.split('.').fold(body, |v, k| &v[k]);
            // (yes or no isn't a secret: skip_secrets)
            if secret_key(k) && !v.is_boolean() {
                return (!v.is_null()).then(|| format!("{k} (hidden)"));
            }
            let v = value_shown(v)?;
            Some(format!("{k} {v}"))
        })
        .collect();
    // (what it acts on when it isn't said)
    if ["/api/gb/install", "/api/gb/uninstall"].contains(&route) && body.get("section").is_none() {
        said.push(format!("section {}", quoted("maps")));
    }
    if said.is_empty() { String::new() } else { format!(" ({})", said.join(", ")) }
}

/// One value of a body as a question shows it; None for nothing.
fn value_shown(v: &Value) -> Option<String> {
    const MAX: usize = 200;
    match v {
        Value::Null => None,
        Value::Bool(b) => Some(b.to_string()),
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => (!s.trim().is_empty()).then(|| format!("\"{}\"", prompt::shown(s, MAX))),
        Value::Array(a) if a.is_empty() => None,
        Value::Array(a) => {
            // (names, or things that have one)
            let names: Vec<&str> = a.iter().filter_map(|x| x.as_str().or_else(|| x["name"].as_str())).collect();
            Some(if names.len() == a.len() { prompt::listed(names) } else { prompt::shown(&v.to_string(), MAX) })
        }
        Value::Object(o) => (!o.is_empty()).then(|| prompt::shown(&v.to_string(), MAX)),
    }
}

/// The plugin pack a removal is for, as its route reads it.
fn pack_of(body: &Value) -> Option<&str> {
    body["pack"].as_str().map(str::trim).filter(|p| !p.is_empty())
}

/// Whether a request acts on the person's own game whatever server it's aimed at: downloads other
/// than maps (panel_api.rs gb_install, gb_uninstall).
pub fn own_game_only(path: &str, body: &Value) -> bool {
    ["/api/gb/install", "/api/gb/uninstall"].contains(&path) && body.get("section").is_some_and(|s| s.as_str() != Some("maps"))
}

/// Where what people call a request's thing can be looked up.
pub fn lookup(path: &str, body: &Value) -> Option<&'static str> {
    match path {
        "/api/gb/uninstall" => Some("/api/gb/installed"),
        "/api/mods/plugins/remove" if pack_of(body).is_some() => Some("/api/mods/plugins"),
        "/api/tools/community/uninstall" | "/api/tools/community/update" | "/api/tools/community/go-back" => Some("/api/tools/community/library"),
        "/api/admins/kick" => Some("/api/state"),
        _ => None,
    }
}

/// What it's called, from that answer: matched on everything its route acts on, and only when
/// exactly one thing there matches (else its id and the rest, which the question has, must do).
pub fn looked_up(path: &str, body: &Value, answer: &Value) -> Option<String> {
    type Same<'a> = Box<dyn Fn(&Value) -> bool + 'a>;
    let (list, same): (&Value, Same) = match path {
        "/api/gb/uninstall" => {
            let id = body["mod"].as_i64()?;
            let section = match body.get("section") {
                None => "maps",
                Some(s) => s.as_str()?,
            };
            (answer, Box::new(move |x: &Value| x["mod"].as_i64() == Some(id) && x["section"].as_str() == Some(section)))
        }
        "/api/mods/plugins/remove" => {
            let id = pack_of(body)?;
            (&answer["packs"], Box::new(move |x: &Value| x["id"].as_str() == Some(id)))
        }
        "/api/admins/kick" => {
            let uid = body["uid"].as_u64()?;
            (&answer["players"], Box::new(move |x: &Value| x["uid"].as_u64() == Some(uid)))
        }
        _ => {
            let key = body["key"].as_str()?;
            (&answer["items"], Box::new(move |x: &Value| x["key"].as_str() == Some(key)))
        }
    };
    let mut hits = list.as_array()?.iter().filter(|x| same(x));
    let one = hits.next()?;
    if hits.next().is_some() {
        return None;
    }
    one["name"].as_str().filter(|n| !n.trim().is_empty()).map(String::from)
}

/// The server a request's path names.
pub fn server_in(path: &str) -> Option<&str> {
    let rest = ["/api/servers/", "/api/roles/server/", "/api/control/server/", "/api/tools/community/server/", "/api/fastdl/"].iter().find_map(|p| path.strip_prefix(p))?;
    let id = rest.split('/').next().unwrap_or("");
    (!id.is_empty() && !["select", "import", "remote", "pick-folder", "pick-key", "machines"].contains(&id)).then_some(id)
}

/// The lists of servers in a request's body, only the ones its route reads.
pub fn servers_in(path: &str) -> &'static [&'static str] {
    match path {
        "/api/lists" => &["members"],
        "/api/tools/weapons/send" | "/api/tools/classes/send" | "/api/tools/creatures/send" | "/api/tools/creatures/send-modes" | "/api/mapcopy" => &["servers"],
        _ => &[],
    }
}

/// Routes about the game being played, or the server a request is aimed at.
pub fn about_the_game(path: &str) -> bool {
    ["/api/admins", "/api/cmd", "/api/extras", "/api/community", "/api/modevote", "/api/chatwords", "/api/scrim", "/api/servercontent", "/api/botsprays", "/api/welcome", "/api/mapflag", "/api/sounds", "/api/mods", "/api/gb", "/api/app/mode-settings", "/api/app/mode-tables"].iter().any(|p| path == *p || path.strip_prefix(p).is_some_and(|r| r.starts_with('/')))
}

/// One question that names everything a request would do (None: nothing to ask about).
fn ask_all(asks: &[&str]) -> Option<Policy> {
    (!asks.is_empty()).then(|| Policy::Ask(asks.join("; and ")))
}

/// What an agent may do with one request. A question says what it's done to (SHOWN).
/// The question for sending a share card outward (see decide).
fn card_question(route: &str, card: &Value) -> Policy {
    const MAX: usize = 1200;
    if card_has_pictures(card) {
        return user_only("A share card with a picture in it is shared from the app's own page, where the person sees it first; agents can send cards made of text only.");
    }
    fn texts(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::String(s) if !s.trim().is_empty() => out.push(s.trim().to_string()),
            Value::Number(n) => out.push(n.to_string()),
            Value::Array(a) => a.iter().for_each(|x| texts(x, out)),
            Value::Object(o) => o.values().for_each(|x| texts(x, out)),
            _ => {}
        }
    }
    let mut words = Vec::new();
    texts(&card["data"], &mut words);
    let all = words.join(" · ");
    if all.chars().count() > MAX {
        return user_only("That share card has more text than a question can show; the person can share it from the app's own page.");
    }
    let template = card["template"].as_str().unwrap_or("");
    let what = match route {
        "/api/cards/discord/post" => "post a share card (a picture made from this text) to your Discord channel",
        "/api/cards/copy" => "put a share card (a picture made from this text) on your clipboard",
        _ => "open the system's share sheet with a share card (a picture made from this text)",
    };
    let on_it = if all.is_empty() { String::from("nothing but the template") } else { format!("\"{}\"", prompt::shown(&all, MAX)) };
    Policy::Ask(format!("{what}: a {} card with {on_it}", prompt::shown(template, 40)))
}

/// Whether a card carries pictures (anything in `images` but nothing: a wrong-typed value counts).
fn card_has_pictures(card: &Value) -> bool {
    match card.get("images") {
        None | Some(Value::Null) => false,
        Some(Value::Object(m)) => !m.is_empty(),
        Some(_) => true,
    }
}

pub fn policy(method: &str, path: &str, body: &Value) -> Policy {
    match decide(method, path, body) {
        Policy::Ask(what) => Policy::Ask(format!("{what}{}", named(route_for(method, path).unwrap_or(""), body))),
        p => p,
    }
}

fn decide(method: &str, path: &str, body: &Value) -> Policy {
    let Ok(path) = canonical(path) else {
        return Policy::UserOnly("That path isn't a plain route path (no query, %, \\, . or .. parts).".into());
    };
    let Some(route) = route_for(method, path) else {
        return Policy::UserOnly("That isn't one of the app's routes agents can use (app_routes lists them).".into());
    };
    let parts: Vec<&str> = path.split('/').collect();
    // (a list as the body would fill a route's fields by position, past every check by name below)
    if !body.is_object() && !body.is_null() {
        return Policy::UserOnly("A request's body is an object of named fields.".into());
    }
    let b = |k: &str| body.get(k);
    // a field that's there at all (null is the same as leaving it out), and a switch that isn't
    // plainly off: a wrong-typed value counts as set, so it's asked about, not waved through
    let given = |k: &str| b(k).is_some_and(|v| !v.is_null());
    let on = |k: &str| given(k) && b(k) != Some(&Value::Bool(false));
    // the person's alone, whatever the method
    if route.starts_with("/api/mcp") {
        return user_only("The AI agents settings are off limits to agents.");
    }
    if route.starts_with("/api/app/update") || route.starts_with("/api/app/remove-everything") || route == "/api/app/restart" {
        return user_only("Updating, restarting or removing Loner-Strike is off limits to agents.");
    }
    // R-053: switching the app's own updates off stops security fixes too (on again is plain)
    if route == "/api/app/prefs" && method == "POST" && given("auto_update") && b("auto_update") != Some(&Value::Bool(true)) {
        return user_only("Switching off Loner-Strike's automatic updates is off limits to agents.");
    }
    // P5: a Discord owner code makes whoever types it the server's owner on Discord
    if route == "/api/roles/server/:id/owner-code" {
        return user_only("A server's Discord owner code is the owner's alone (it makes whoever types it the owner).");
    }
    // P5: the website's link waiting for the app's page (taking it would lose it)
    if route == "/api/app/deep-link" {
        return user_only("The app's waiting website link is for its own page, not for agents.");
    }
    // the game copy Loner-Strike runs (its own folder or another): the person's to pick
    if route.starts_with("/api/app/game-folder") {
        return user_only("Which game folder Loner-Strike uses (or forgetting one) is the person's choice.");
    }
    // the server name of the game or server it's aimed at (Play's and the Friends tab's field), on
    // its own: a plain setting. The join password and every sharing action stay the person's.
    if route == "/api/share" && method == "POST" && b("action").and_then(Value::as_str) == Some("server") && !given("password") && body.as_object().is_some_and(|o| o.keys().all(|k| ["action", "name", "password"].contains(&k.as_str()))) {
        return Policy::Change;
    }
    if route.starts_with("/api/app/phone") || route.starts_with("/api/control/") && method == "POST" || route == "/api/share" && method == "POST" {
        return user_only("Phone access, shared control and sharing links are off limits to agents.");
    }
    if route == "/api/cards/discord/hook" {
        return user_only("The Discord webhook for share cards is the person's own (a secret).");
    }
    if route.ends_with("/rcon-password") || route.ends_with("/rcon-password/show") || route.ends_with("/webstatus/secret") {
        return user_only("Console passwords and website-status secrets are off limits to agents.");
    }
    // a whole plugin download: the person picks it and reads its summary in the app's own window
    if ["/api/mods/plugins/pick", "/api/mods/plugins/install", "/api/mods/plugins/cancel"].contains(&route) {
        return user_only("Adding a plugin pack is off limits to agents.");
    }
    // the safety net: putting every default back or throwing old versions away undoes many
    // changes at once (one file, or the last save, is asked about below)
    if route == "/api/safety/defaults" || route == "/api/safety/clear" {
        return user_only("Putting back all of Loner-Strike's defaults or clearing old backups is off limits to agents.");
    }
    if route == "/api/setup/install" {
        let comps = b("components").and_then(Value::as_array).map(Vec::len).unwrap_or(0);
        if b("repair").and_then(Value::as_bool) == Some(true) || comps == 0 {
            return user_only("Setting up or repairing the game's whole setup is off limits to agents (installing named add-ons is fine).");
        }
        return Policy::Ask(format!("install {comps} add-on(s) into the game"));
    }
    if route == "/api/setup/use-our-brain" {
        return Policy::Ask("replace the game's ReGameDLL with Loner-Strike's bot brain (the old one is backed up)".into());
    }
    if route == "/api/setup/owner-rights" {
        return Policy::Ask("give the host owner rights in their own game again: add AMX Mod X's \"loopback\" owner line to users.ini and admin.amxx to plugins.ini, each only when missing (backed up first)".into());
    }
    if route == "/api/setup/use-our-bot-files" {
        return Policy::Ask("replace a bot pack's BotProfile.db and BotChatter.db in CS 1.6 with Loner-Strike's (the pack's are backed up)".into());
    }
    if route == "/api/setup/uninstall" {
        let comps = b("components").and_then(Value::as_array).map(Vec::len).unwrap_or(0);
        if comps == 0 {
            return user_only("Removing Loner-Strike from the game is off limits to agents (removing named add-ons is fine).");
        }
        return Policy::Ask(format!("remove {comps} add-on(s) from the game"));
    }
    if method == "GET" {
        return Policy::Read;
    }
    // Play voice listens to the host's microphone: turning it on, picking a mic or testing one
    // is the person's own; switching it off (and nothing else) is a plain change
    if route == "/api/playvoice" {
        let only_off = b("mode").and_then(Value::as_str) == Some("off") && b("key").is_none() && b("mic").is_none();
        return if only_off { Policy::Change } else { user_only("Play voice uses the person's microphone: turning it on, its key and which mic are theirs to set.") };
    }
    if route == "/api/playvoice/meter" {
        return if b("stop").and_then(Value::as_bool) == Some(true) { Policy::Change } else { user_only("Testing the microphone is the person's own.") };
    }
    if route == "/api/voice/prefs" {
        if b("app_lang").is_some() {
            return user_only("Only the app's own page says which language the app shows.");
        }
        return Policy::Ask("change voice commands' language or speech model (can download a model, and voice restarts on running servers)".into());
    }
    if route == "/api/voice/:action" {
        return Policy::Ask(match parts.last().copied().unwrap_or("") {
            "install" => "install the voice chat add-on (downloads it)".to_string(),
            "uninstall" => "remove the voice chat add-on".to_string(),
            other => format!("{other} the voice chat add-on"),
        });
    }
    // bot voices: live lines need the voice model, a big download first (botvoice/live.rs api_set);
    // downloading the pack or the model, and removing the model, are asked
    if route == "/api/botvoice/set" && on("live") && !crate::botvoice::live::model_here() {
        return Policy::Ask(format!("download the live lines voice model ({:.1} GB) and turn live bot voice lines on", crate::botvoice::live::model_bytes() as f64 / 1e9));
    }
    // (off while the model downloads cancels the download: what it had is deleted)
    if route == "/api/botvoice/set" && b("live").and_then(Value::as_bool) == Some(false) && crate::botvoice::live::model_downloading() {
        return Policy::Ask("turn live bot voice lines off and cancel the live lines voice model's download (what it has so far is deleted)".into());
    }
    // the downloads panel's Cancel: a feature's download stops and what it had is deleted
    if route == "/api/downloads/cancel" {
        return Policy::Ask(match b("id").and_then(Value::as_str) {
            Some("live") => "cancel the live lines voice model's download (what it has so far is deleted, and live bot voice lines turn off)".to_string(),
            Some(other) => format!("cancel the download {other} (what it has so far is deleted)"),
            None => "cancel a download".to_string(),
        });
    }
    if route == "/api/botvoice/download" {
        return Policy::Ask(match b("what").and_then(Value::as_str) {
            Some("pack") => "download the bot voice pack (the bots' made-ahead lines)".to_string(),
            _ => format!("download the live lines voice model ({:.1} GB) for live bot voice lines", crate::botvoice::live::model_bytes() as f64 / 1e9),
        });
    }
    // bot voices on a Linux server: the pack and switching off are plain; live lines on is the voice
    // model (GBs) downloaded onto the person's server and a test there first (botvoice/linux.rs)
    if route == "/api/servers/:id/botvoice" && on("live") {
        return Policy::Ask(format!(
            "download the live lines voice model ({:.1} GB) onto this server and test live bot voice lines there (they only turn on if the server makes a line in {:.0} s or less without slowing the game)",
            (crate::botvoice::live::TALKER.bytes + crate::botvoice::live::CODEC.bytes) as f64 / 1e9,
            crate::botvoice::live::USABLE_MS as f64 / 1000.0
        ));
    }
    if route == "/api/botvoice/remove" {
        return Policy::Ask("remove the live lines voice model (live bot voice lines go off; the voice pack stays)".into());
    }
    // the AI features picked in one go (features.rs): what it downloads, with its size, is asked
    if route == "/api/features/get" {
        let req = crate::features::GetReq {
            ai: b("ai").and_then(Value::as_str).map(str::to_string),
            speech: b("speech").and_then(Value::as_str).map(str::to_string),
            voices: b("voices").and_then(Value::as_bool),
            live: b("live").and_then(Value::as_bool),
        };
        let list = crate::features::plan(&req).unwrap_or_default();
        let total: u64 = list.iter().map(|(_, n)| n).sum();
        return Policy::Ask(if list.is_empty() {
            "switch on the AI features picked (nothing new to download)".to_string()
        } else {
            format!("download {} of AI models ({}) and switch them on", crate::downloads::gb(total), list.iter().map(|(w, n)| format!("{w} {}", crate::downloads::gb(*n))).collect::<Vec<_>>().join(", "))
        });
    }
    // a model that isn't here yet is a big download first (smartchat/mod.rs api_set)
    if route == "/api/smartchat/set" {
        if let Some(id) = b("model").and_then(Value::as_str) {
            // (an older model of the tier on this computer runs at once: Full v6 until v8 is downloaded)
            if !crate::smartchat::pick_model(id).map(|m| crate::smartchat::runnable(m).is_some()).unwrap_or(true) {
                return Policy::Ask("download a chat model (large) and switch AI Conversation to it".into());
            }
        }
    }
    // sending to servers and taking off them can be one request: both are named
    let send = match route {
        "/api/tools/creatures/send" => Some(("types", "send your creature types to your servers (writes their creatures.ini; servers on other machines get an upload)", "take creature types off your servers (servers on other machines get an upload)")),
        "/api/tools/weapons/send" => Some(("weapons", "send custom weapons to servers (copies their files there and changes the servers' weapons.ini)", "take custom weapons off your servers")),
        "/api/tools/classes/send" => Some(("classes", "send player classes to servers (copies their files and the custom weapons they carry there and changes the servers' classes.ini)", "take player classes off your servers")),
        _ => None,
    };
    if let Some((list, sends, takes)) = send {
        // (there and not an empty list)
        let any = |k: &str| given(k) && b(k).and_then(Value::as_array).is_none_or(|a| !a.is_empty());
        let mut asks = vec![];
        if any(list) || !any("remove") {
            asks.push(sends);
        }
        // (wrong-typed counts as on)
        if any(list) && on("modes") && list != "types" {
            asks.push("turn them on there in the modes they're on in on your computer (changes those modes' lists)");
        }
        if any("remove") {
            asks.push(takes);
        }
        if let Some(p) = ask_all(&asks) {
            return p;
        }
    }
    // Weapon Studio: removing a weapon asks; the whole-list save (what the window uses) asks, since
    // a weapon left out of the list is removed (agents use /one, which keeps the others)
    if route == "/api/tools/weapons/one" && on("remove") {
        return Policy::Ask(format!("remove the custom weapon {}", prompt::shown(b("name").and_then(Value::as_str).unwrap_or("?"), 60)));
    }
    if route == "/api/tools/weapons/save" {
        return Policy::Ask("save the whole list of custom weapons (any weapon left out of it is removed)".into());
    }
    // Skin Studio: what goes into the game or onto a server asks; a new saved skin is a change,
    // saving over one asks (it's put back into the game when it's on there)
    if route == "/api/tools/skins/save" && given("id") {
        return Policy::Ask(format!("save over the skin {} (if it's on in your game, the game's model files change too)", prompt::shown(b("name").and_then(Value::as_str).unwrap_or("?"), 60)));
    }
    if route == "/api/tools/skins/recolor-part" && given("id") {
        return Policy::Ask(format!("recolor a part in the saved skin {} (if it's on in your game, the game's model files change too)", prompt::shown(b("id").and_then(Value::as_str).unwrap_or("?"), 60)));
    }
    if route == "/api/tools/skins/send" {
        return Policy::Ask(if on("remove") { "take a skin off one of your servers".into() } else { "send a skin to one of your servers (players download it when they join)".into() });
    }
    if route == "/api/tools/skins/apply" {
        return Policy::Ask("apply a skin to your game (its model files are changed; the originals are kept)".into());
    }
    if route == "/api/tools/skins/revert" {
        return Policy::Ask("put a weapon's or model's own look back in your game (takes a skin off)".into());
    }
    // Class Studio: the same (sending classes to servers asks, like weapons: the reviewed list below)
    if route == "/api/tools/classes/one" && on("remove") {
        return Policy::Ask(format!("remove the class {}", prompt::shown(b("name").and_then(Value::as_str).unwrap_or("?"), 60)));
    }
    if route == "/api/tools/classes/save" {
        return Policy::Ask("save the whole list of player classes (any class left out of it is removed)".into());
    }
    // a raw console line, a setting written into a config the game runs, start options:
    // through the console's own rules (never weaker than console_send)
    if route == "/api/servers/:id/console/send" {
        return console_line(b("command").and_then(Value::as_str).unwrap_or(""));
    }
    if route == "/api/app/mode-settings" {
        let cvar = b("cvar").and_then(Value::as_str).unwrap_or("");
        let value = b("value").and_then(Value::as_str).unwrap_or("");
        if cvar.is_empty() || cvar.contains(char::is_whitespace) {
            return Policy::UserOnly("That isn't a setting's name.".into());
        }
        // (one of the game's own settings set to one of its choices, as the Rules page does: a plain change,
        // as saved-settings is. Base Builder's gm_botbuild_per_base, gm_jb_ratio...)
        let table = crate::saved::defs().iter().find(|d| d.cat != crate::saved::CAT_HIDDEN && d.cvar.eq_ignore_ascii_case(cvar));
        if table.is_some_and(|d| crate::saved::table_choices(d).0.split_whitespace().any(|v| v == value)) {
            return Policy::Change;
        }
        // (the mode's config is run as console lines, so "cvar value" is one)
        return match console_line(&format!("{cvar} {value}")) {
            Policy::Read => Policy::Change,
            p => p,
        };
    }
    if route == "/api/tools/editor/prefabs/update" {
        return user_only("Applying or dropping a waiting prefab update is the person's decision.");
    }
    if route == "/api/tools/credits/permission" || route == "/api/tools/credits/manual" {
        return user_only("Saying a creator gave permission (or who made a file) is a statement only the person can make.");
    }
    // which machine it really is: the person compares its fingerprint in the app (app_call fills in
    // the one they confirmed before, and only then: servers::confirmed_key)
    if ["/api/servers/remote/scan", "/api/servers/remote/adopt"].contains(&route) && given("host_key") {
        return user_only("Confirming a machine's fingerprint is off limits to agents (leave host_key out: a machine the person already confirmed is used as it is).");
    }
    // servers already running on a machine, taken over here: which ones, by id, in the question
    if route == "/api/servers/remote/adopt" {
        let ids: Vec<&str> = b("ids").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        if ids.is_empty() || ids.iter().any(|i| i.is_empty() || i.len() > 64 || !i.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')) {
            return Policy::UserOnly("ids is a list of the servers' ids, as the scan names them.".into());
        }
        return Policy::Ask(format!("add the servers {} that already run on another machine to your servers (their files are copied to this computer; nothing is restarted; for servers from an older Loner-Strike, their service files and its helpers on the machine are brought up to this version and their updates are offered after)", ids.join(", ")));
    }
    if route == "/api/servers/remote" && given("host_key") {
        return user_only("Confirming a machine's fingerprint is off limits to agents (leave host_key out: a machine the person already confirmed is used as it is).");
    }
    if ["/api/servers/:id", "/api/servers", "/api/servers/remote"].contains(&route) {
        // start options can run anything on the machine (the phone can't set them either)
        if given("extra_args") {
            return user_only("A server's extra start options are off limits to agents.");
        }
        // every sensitive field of the request is named in the one question
        let mut asks = vec![];
        if route == "/api/servers/remote" {
            asks.push("add a server on another machine (SSH)");
        }
        if given("password") && route == "/api/servers/:id" {
            asks.push("change the server's join password");
        }
        if given("own_copies") {
            asks.push("change whether players with their own copy of the game can join the server (installs or turns off Reunion)");
        }
        if given("extra_folders") {
            asks.push("change which other folders on its machine the server's game may read (a hacked game could read what's in them)");
        }
        // (R-053: a server's Loner-Strike updates off stops its security fixes too)
        if given("auto_update") && b("auto_update") != Some(&Value::Bool(true)) && route == "/api/servers/:id" {
            asks.push("switch off automatic Loner-Strike updates for this server (security fixes stop reaching it too)");
        }
        if given("dismiss_suggested") {
            asks.push("put aside the folders found linked from the server's folder (offered to you to allow)");
        }
        let private = matches!(b("visibility").and_then(Value::as_str), Some("lan" | "unlisted"));
        if given("visibility") && !private || on("ls_listed") {
            asks.push("make the server public / list it");
        }
        if let Some(p) = ask_all(&asks) {
            return p;
        }
    }
    // a share card going out (Discord, the share sheet): the question shows every word on it; a
    // card with a picture (a page capture, a 3D view) can't be shown in a question, so those are
    // shared from the app's own page only
    if route == "/api/cards/discord/post" || route == "/api/cards/os-share" {
        return card_question(route, &body["card"]);
    }
    // the clipboard: a picture there gets pasted as the person's own, so the question shows
    // every word too (the body is the card itself)
    if route == "/api/cards/copy" {
        return card_question(route, body);
    }
    // a preview made from pictures is the app's own page's (what the person sees before sharing)
    if route == "/api/cards/render" && card_has_pictures(body) {
        return user_only("A share card with a picture in it is made on the app's own page; agents can make cards of text only.");
    }
    // outward or public: asked every time
    let outward = [
        ("/api/app/direct", "change how friends connect to your game (direct connect / port forwarding)"),
        ("/api/app/open-url", "open a web page on your computer"),
        ("/api/app/open-folder", "open a folder on your computer"),
        ("/api/servers/:id/webstatus", "change the server's public website status / Discord posting"),
        ("/api/servers/:id/crashes/alerts", "post (or stop posting) this server's crashes to its Discord channel"),
        ("/api/tools/community/register", "register a creation on the community list (public)"),
        ("/api/roles/server/:id/claim", "claim this server on Loner-Strike's list for community roles (public)"),
        ("/api/roles/server/:id/settings", "change who can apply to moderate this server, who decides, and whether supporters get VIP"),
        ("/api/roles/server/:id/unclaim", "unclaim this server (open moderator applications close)"),
        ("/api/roles/server/:id/applications/:aid/invite", "make a Moderator invite for an approved applicant (gives them access to this server)"),
        ("/api/roles/server/:id/applications/:aid/revoke", "take a Moderator's access away (app, game and Discord role)"),
        ("/api/admins/supporters", "change the Loner-Strike supporters' VIP on this server (honoring it asks Loner-Strike about the players on it)"),
        ("/api/tools/community/report", "report a community creation to the Loner-Strike moderators"),
        ("/api/tools/community/unlist", "unlist one of your creations from the public community list (or list it again)"),
        ("/api/tools/community/publish/:map", "build a package of this map for publishing"),
        ("/api/tools/community/try", "download and install something from GameBanana"),
        ("/api/tools/community/remix-map", "download a community map's editable source and open it in the map editor as your remix"),
        ("/api/tools/community/update", "download and install a newer version of a community creation"),
        ("/api/tools/community/update-all", "download and install every newer community version"),
        ("/api/tools/community/go-back", "put back the earlier version of a community creation"),
        ("/api/tools/community/uninstall", "remove a community creation from your game"),
        ("/api/tools/community/server/:id", "change which community maps and modes a server carries (copies or removes files there)"),
        ("/api/tools/community/publish-mode/:id", "build a package of this game mode for publishing"),
        ("/api/tools/community/publish-prefab/:id", "build a package of this prefab for publishing"),
        ("/api/tools/community/publish-weapon/:name", "build a package of this custom weapon (with its logic and files) for publishing"),
        ("/api/tools/community/publish-skin/:id", "build a package of this skin for publishing"),
        ("/api/tools/community/publish-drill/:id", "build a package of this practice drill for publishing"),
        ("/api/tools/community/publish-class/:name", "build a package of this player class (with its custom weapons and files) for publishing"),
        ("/api/gb/install", "download and install something from GameBanana"),
        ("/api/smartchat/download", "download a chat model (large)"),
        ("/api/browser/connect", "start the game and join a server on the internet"),
        ("/api/browser/favorite", "change your server favorites"),
        ("/api/servers/remote/probe", "connect to another machine over SSH"),
        ("/api/servers/remote/scan", "connect to another machine over SSH and look for Loner-Strike servers on it (reads only)"),
        ("/api/navs/send", "send a nav to your servers"),
        ("/api/backup/restore", "put a backup back over your current settings"),
        ("/api/backup/app-prefs", "put back the app's preferences from a backup"),
        ("/api/tools/demos/play", "start the game to watch a demo"),
        ("/api/tools/demos/reveal", "open a folder on your computer"),
        ("/api/tools/demos/clip", "make a clip from a demo: the game opens to play it and records it (downloads ffmpeg the first time)"),
        ("/api/tools/demos/clip/reveal", "open a folder on your computer"),
        ("/api/tools/plugins/reveal", "open a folder on your computer"),
        ("/api/tools/editor/content/reveal", "open a folder on your computer"),
        ("/api/tools/compile/logs/open", "open a compile log on your computer"),
        ("/api/tools/community/publish-creature/:name", "build a package of this creature for publishing"),
        ("/api/tools/creatures/send-modes", "add your creature types to modes' creature lists on your servers (servers on other machines get an upload)"),
        ("/api/servers/:id/chatty", "turn AI Conversation on or off, or change its model, for this server's bots (can download a chat model; a Linux server's machine gets it set up)"),
        ("/api/tools/studio/playtest", "build a Studio mode with the debugger into your game"),
        ("/api/safety/restore", "put an earlier version of a game file back"),
        ("/api/safety/undo", "undo the last change to game files"),
    ];
    // (the route reads these loosely, "42" as 42: only what's asked about word for word)
    if route == "/api/gb/install" || route == "/api/gb/uninstall" {
        if ["mod", "file"].iter().any(|k| given(k) && b(k).and_then(Value::as_i64).is_none()) || b("section").is_some_and(|s| !s.is_string()) {
            return Policy::UserOnly("mod and file are numbers, and section is a section's name (maps when it's left out).".into());
        }
    }
    // a mode's risky nodes the agent says yes to are named in the question, so the person
    // approves exactly what installs (community.rs installs only what's among them)
    if route == "/api/tools/community/try" {
        let codes: Vec<String> = b("risks").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(String::from).collect()).unwrap_or_default();
        let words = crate::tools::community::risk_words(&codes);
        let mut what = if words.is_empty() {
            "download and install something from GameBanana".to_string()
        } else {
            format!("download and install a game mode from GameBanana that {}", words.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>().join(", "))
        };
        let types: Vec<&str> = codes.iter().filter_map(|c| c.strip_prefix("creature:")).collect();
        if !types.is_empty() {
            what.push_str(&format!("; and the creature types {}", prompt::listed(types)));
        }
        if on("withWeapons") {
            what.push_str("; and download the shared custom weapons and classes it uses");
        }
        return Policy::Ask(what);
    }
    // R-021: a game open outside Steam can't be told to join, so joining closes it first
    if route == "/api/browser/connect" && on("restart") {
        return Policy::Ask("close your open game (it wasn't started by Steam, so it can't switch servers: anything unsaved in it is lost, and anyone in a game you're hosting is dropped), then start it again and join a server on the internet".into());
    }
    if let Some((_, what)) = outward.iter().find(|(p, _)| *p == route) {
        return Policy::Ask(what.to_string());
    }
    // the asset pickers: files picked a moment ago, sent again by their token (the question names
    // what the app holds under it, never what the body says), writing over a file you added before
    // (same name), or removing one
    if route == "/api/tools/assets/import" && given("token") {
        if ["name", "files", "data", "pick"].iter().any(|k| given(k)) {
            return Policy::UserOnly("An import by its token takes no file of its own (name, files, data or pick).".into());
        }
        let kind = b("kind").and_then(Value::as_str).unwrap_or("");
        let what = match b("token").and_then(Value::as_str).map(|t| crate::tools::assetimport::held_question(t, kind, b("rename"))) {
            Some(Ok(w)) => w,
            Some(Err(why)) => return Policy::UserOnly(why),
            None => return Policy::UserOnly("An import token is text.".into()),
        };
        if !(on("replace") && b("rename") != Some(&Value::Bool(true))) {
            return Policy::Ask(format!("add {what} to your game's custom folders"));
        }
    }
    // (a replace names every file it writes over or takes away, worked out as the import does it,
    // and the weapons naming them; one that can't be worked out isn't asked about)
    if (route == "/api/tools/assets/import" || route == "/api/tools/assets/adopt") && on("replace") && b("rename") != Some(&Value::Bool(true)) {
        return match crate::tools::assetimport::replace_question(route, body) {
            Ok(q) => Policy::Ask(q),
            Err(why) => Policy::UserOnly(why),
        };
    }
    if route == "/api/tools/assets/remove" {
        return Policy::Ask("remove a model, sprite or sound you added from your game, a model with its textures file (custom weapons naming it go back to their base's own model; it's backed up)".into());
    }
    // what the typed tools ask about (overwriting, replacing unsaved work, the game): asked
    // here too, so app_call is never the way round (test typed_tools_are_never_stronger_than_app_call)
    let overwrites = [
        ("/api/tools/studio/snippet/:id", "save a Game Mode Studio snippet (overwrites one with that name)"),
        ("/api/tools/studio/library/:id", "save a piece to the Game Mode Studio's My library (overwrites one with that id)"),
        ("/api/tools/studio/compile", "compile a Studio mode and install it into your game"),
        ("/api/tools/studio/switch", "switch the running game to a Studio mode (changes the map for everyone on it)"),
        ("/api/tools/editor/new", "start a new map in the editor (unsaved changes are lost)"),
        ("/api/tools/studio/testrun", "test-run a Studio mode on a hidden server of its own"),
        ("/api/tools/studio/mode-settings", "change a Studio mode's settings on this computer or one of its servers"),
        ("/api/tools/editor/open", "open another map in the editor (unsaved changes are lost)"),
        ("/api/tools/editor/import-map", "import a map into the editor (unsaved changes are lost)"),
        ("/api/tools/editor/import-other", "import into the editor (unsaved changes are lost)"),
        ("/api/tools/editor/save", "save the editor's map (overwrites its file)"),
        ("/api/tools/compile/setup", "download and set up the map compilers"),
        ("/api/tools/navfix/:name/save", "save the map's nav (overwrites the bots' nav)"),
        ("/api/tools/health/start", "run a map simulation: bots play the map on a hidden server for about 6 minutes (heavy on the CPU)"),
        ("/api/tools/editor/insights/bots/start", "try the open map with bots: compile it into your game (the map there is backed up), teach bots its layout when it changed, and play quick bot rounds on a hidden server for a few minutes (heavy on the CPU, often 10 minutes or more in all)"),
        ("/api/tools/balance/start", "run the mode balance tester (or a weapon balance test): bots play the map on a hidden server several times at each skill (heavy on the CPU, often 20 minutes or more)"),
        ("/api/tools/hints/:name/save", "save the map's hints for the bots (replaces maps/<map>.lsh; no hints removes it)"),
        ("/api/tools/tactics/:name/save", "save the map's plans and playbooks for the bots (replaces those in maps/<map>.lsp; saved throws are kept unless delete_throws names them)"),
        ("/api/tools/tactics/:name/shared/add", "add the plans that came with the map to the person's own (bots start using them)"),
        ("/api/tools/hints/:name/import", "read a waypoint file (SyPB, YaPB, E-Bot, PODBot) into hints for the map (nothing is saved until the hints are)"),
        ("/api/tools/creatures/waves/reset", "put a mode's creature waves back to the mode's own"),
        ("/api/tools/assets/import", "add a model, sprite or sound to your game's custom folders"),
        ("/api/tools/assets/adopt", "copy a model, sprite or sound from one of your map projects into your game's custom folders"),
        ("/api/tools/plugins/import", "copy the plugin files the person picked into My plugins"),
        ("/api/tools/editor/content/delete", "delete a file from the editor project (it goes to the editor's deleted files)"),
        ("/api/tools/compile/install", "install the last compiled map into your game (the old one is backed up)"),
        ("/api/app/game", "switch the game Loner-Strike runs (Counter-Strike or Condition Zero)"),
        ("/api/app/servers-folder", "move or change your servers' folder"),
        ("/api/backup/open", "open a backup file from your computer"),
        ("/api/gb/add-file", "add a file to your game"),
        ("/api/mapcopy", "copy maps between your game and your servers"),
        ("/api/mods/plugins/add", "install a plugin into your game"),
        ("/api/navs/learn", "run a hidden server to teach bots a map (writes its nav and bot knowledge into the game)"),
        ("/api/sounds/add", "add sounds to your game"),
        ("/api/micspam/pick", "open the file picker on your screen to add songs or sounds to the bots' soundboard"),
        ("/api/micspam/pick-folder", "open the folder picker on your screen to add a folder of sounds to the bots' soundboard"),
        ("/api/sounds/addon", "install a sound add-on into your game"),
        ("/api/tools/assets/add-file", "add a file to your game"),
        ("/api/tools/assets/texture/save", "save a texture into a texture file (WAD)"),
        ("/api/tools/community/reveal", "open a folder on your computer"),
        ("/api/tools/export/reveal", "open a folder on your computer"),
        ("/api/tools/demos/rename", "rename a demo file"),
        ("/api/tools/doctor/:name/copy", "copy the map's missing files into your game"),
        ("/api/tools/doctor/:name/res", "write the map's .res file (the files players download)"),
        ("/api/tools/editor/discard-recovery", "throw away the editor's recovered work"),
        ("/api/tools/editor/open-recent", "open another map in the editor (unsaved changes are lost)"),
        ("/api/tools/editor/project/action", "open, show, rename or delete a file of the editor project"),
        ("/api/tools/editor/recover", "open the recovered map in the editor (unsaved changes are lost)"),
        ("/api/tools/navfix/:name/reload", "reload the nav from disk (unsaved nav edits are lost)"),
        ("/api/tools/overview/:name/install", "install a radar picture into your game"),
        ("/api/tools/people/shipped", "put back the shipped bot people"),
        ("/api/tools/playercfg/save", "save your game config (crosshair and settings)"),
        ("/api/tools/plugins/rename", "rename a plugin source file"),
        ("/api/tools/spray/install", "install your spray into the game"),
        ("/api/tools/studio/source", "write a Studio mode's plugin source into your game (Open as code)"),
        ("/api/tools/callouts/:name", "save place names into the map's nav (overwrites the bots' nav)"),
        ("/api/tools/studio/graph/:id", "save a Game Mode Studio graph (overwrites it)"),
        ("/api/tools/studio/uninstall/:id", "take a Studio mode out of the game"),
        ("/api/tools/plugins/file", "save a plugin's source file (overwrites it)"),
        ("/api/tools/plugins/try", "put a plugin into your game to try"),
        ("/api/tools/editor/components/save-pack", "save a map's components (overwrites them)"),
        ("/api/tools/spray/design/save", "save a spray design (overwrites it)"),
        ("/api/tools/spray/use", "set the picture your spray is made from (Install then puts it in the game)"),
    ];
    if let Some((_, what)) = overwrites.iter().find(|(p, _)| *p == route) {
        return Policy::Ask(what.to_string());
    }
    // (install_if_can - or its alias installIfCan - UX audit C's plain Compile: it puts the map in the game too when it can, so it asks the same)
    if route == "/api/tools/compile/start" && (on("install") || on("install_if_can") || on("installIfCan")) {
        return Policy::Ask("compile a map and install it into the game".into());
    }
    // a new prefab only adds to the library; replacing one of yours overwrites it
    if route == "/api/tools/editor/prefabs/save" && b("replace").is_some_and(|v| !v.is_null()) {
        return Policy::Ask("save a prefab over one of yours in the library".into());
    }
    // the map's missing models, sprites and sounds: into the game asks, beside the project doesn't
    if route == "/api/tools/editor/assets/find" {
        return Policy::Ask("look for the map's missing files in a folder and copy them into the game's download folder".into());
    }
    if route == "/api/tools/editor/assets/copy" && b("to").and_then(Value::as_str) != Some("project") {
        return Policy::Ask("copy the map's files into the game's download folder".into());
    }
    if route == "/api/career/:id/play" {
        return Policy::Ask("start the game for the career's next night".into());
    }
    if route == "/api/career/:id/skip" {
        return Policy::Ask("play the career's next night with bots on a hidden server".into());
    }
    // a bot friend's card and your history together go (export it first to keep the card)
    if route == "/api/botfriends/remove" {
        return Policy::Ask("remove a bot friend from your list (the history together goes too)".into());
    }
    // what bots remember about you goes for good (one bot's, or with no bot everything; with a
    // server, there: every player's)
    if route == "/api/botmemory/clear" {
        let one = b("bot").and_then(Value::as_str).is_some_and(|s| !s.trim().is_empty());
        let server = given("server") && b("server").and_then(Value::as_str).is_none_or(|s| !s.trim().is_empty());
        return Policy::Ask(match (one, server) {
            (true, false) => "clear what this bot remembers about you (moments, nickname and how it feels about you, for good)".into(),
            (false, false) => "clear everything every bot remembers about you (moments, nicknames and feelings, for good)".into(),
            (true, true) => "clear what this bot remembers about the players of a hosted server (for good)".into(),
            (false, true) => "clear everything the bots on a hosted server remember about its players (for good)".into(),
        });
    }
    // who a bot regular is in every game changes (people.ini, backed up first)
    if route == "/api/tools/people/played/edit" {
        let name = b("name").and_then(Value::as_str).map(|n| format!(" {}", quoted(n))).unwrap_or_default();
        return Policy::Ask(format!("make the bot{name} a named bot in Bot people (the same person in every game), or change who that named bot is"));
    }
    // several bot regulars at once: named bots as played, put back as played, or not named any more
    if route == "/api/tools/people/played/bulk" {
        let names: Vec<String> = b("names").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(quoted).collect()).unwrap_or_default();
        let who = match names.len() {
            0 => "bot regulars".to_string(),
            n if n <= 8 => names.join(", "),
            n => format!("{} and {} more", names[..8].join(", "), n - 8),
        };
        let what = match b("action").and_then(Value::as_str).map(|a| a.trim().to_ascii_lowercase()).as_deref() {
            Some("keep") => format!("make {who} named bots in Bot people, exactly as you last played them (the same people in every game)"),
            Some("reset") => format!("put the named bots {who} back as you last played them in Bot people"),
            Some("unname") => format!("take {who} out of Bot people's named bots (the game works them out from their names again)"),
            _ => format!("change {who} in Bot people's named bots"),
        };
        return Policy::Ask(what);
    }
    // one moment a bot remembers about you goes for good
    if route == "/api/botmemory/forget" {
        return Policy::Ask("make a bot forget one moment it remembers about you (for good)".into());
    }
    // what the career's bots remember from the Locker room goes for good: one moment, one bot's, or all
    if route == "/api/career/:id/talked/forget" {
        let who = b("who").and_then(Value::as_str).filter(|s| !s.trim().is_empty());
        return Policy::Ask(if b("id").is_some_and(|v| !v.is_null()) {
            "forget one thing a career's bot remembers from the Locker room (for good)".into()
        } else if let Some(w) = who {
            format!("forget everything {w} remembers from the career's Locker room (for good)")
        } else {
            "forget everything every bot remembers from the career's Locker room (promises, plans, arguments, for good)".into()
        });
    }
    if route == "/api/career/:id/map-instead" {
        return Policy::Ask("play a career night on another map, because its own map isn't on this computer".into());
    }
    if route == "/api/career/:id/delete" {
        // S-014: a moved career's only transfer file goes too only when the body says so
        return Policy::Ask(if on("lose_transfer") {
            "delete a career and everything saved in it, including its transfer file if that's the only copy (a moved career then can't be moved anywhere again)".into()
        } else {
            "delete a career and everything saved in it".into()
        });
    }
    // co-op Career: friend management goes outward (to other people's apps): asked; settings are changes
    if route == "/api/career/:id/coop" {
        return match b("do").and_then(Value::as_str) {
            Some("on") if on("on") => Policy::Ask("turn co-op on for this career (friends can join it with invites from this computer)".into()),
            Some("on") => Policy::Ask("turn co-op off for this career (every friend loses access; their players stay as bots)".into()),
            Some("invite") => Policy::Ask("make a co-op invite to this career for a friend (whoever gets it can join the clan once, within a day)".into()),
            Some("cancel-invite") => Policy::Ask("cancel an unused co-op invite".into()),
            Some("remove") => Policy::Ask("remove a friend from this co-op career (their access ends at once)".into()),
            Some("reach" | "open-ports") => Policy::Ask("change where friends reach this computer for co-op (and open ports on the router)".into()),
            Some("ready-start") => Policy::Ask("start the ready check for the career's next night (friends get a notification)".into()),
            Some("start-night") => Policy::Ask("start the career's co-op night on the hidden server and join it with the game".into()),
            Some("rejoin") if on("restart") => Policy::Ask("close the game and start it again to join the career's co-op night that's on now".into()),
            Some("rejoin") => Policy::Ask("start the game (or tell it) to join the career's co-op night that's on now".into()),
            Some("start-up") => Policy::Ask("move the co-op career one division up before its first league match".into()),
            Some("vote-open") => Policy::Ask("open a vote for the co-op clan's friends".into()),
            Some("answer-suggestion") => Policy::Ask("answer a friend's suggestion (they see the answer)".into()),
            Some("settings") if on("binding") => Policy::Ask("make the co-op clan's plan-pick votes binding".into()),
            // (where friends' games go, with the night's password, and who may act for the captain)
            Some("settings") if given("game_address") || given("port") => Policy::Ask("change where friends' games join co-op nights (address or port)".into()),
            Some("officer") => Policy::Ask("make a friend an officer of the co-op clan (or not): they may start the ready check and set the five".into()),
            Some("settings" | "ready-wait" | "ready-cancel" | "vote-close" | "check") => Policy::Change,
            _ => Policy::Ask("use the career's Co-op panel".into()),
        };
    }
    if route == "/api/coop/joined/accept" {
        return if on("peek") { Policy::Change } else { Policy::Ask("join a friend's co-op Career clan with their invite (your name and SteamID go to their app)".into()) };
    }
    if route == "/api/coop/joined/:id/act" {
        return Policy::Ask(match b("do").and_then(Value::as_str) {
            Some("ready") => "answer a co-op ready check for you (the host and your clan see it)",
            Some("say") => "send a chat line in your co-op clan's #clan for you",
            Some("player") => "make or change your player in a friend's co-op career",
            Some("vote") => "vote in your co-op clan for you",
            Some("suggest") => "send a suggestion to your co-op clan's captain for you",
            Some("available") => "tell your co-op clan whether you can make a night",
            Some("offnight") => "send an off-night summary to your co-op clan",
            Some("crashed") => "tell your co-op clan your game crashed",
            Some("officer") => "act as an officer in your co-op clan for you (start the ready check or swap two of the clan)",
            Some("forget") => "forget what the bots in your co-op clan remember from what you said (one moment, or all of yours, for good)",
            Some("steam") => "send your SteamID (from this computer's Steam) to your co-op clan's host, so your player is you on co-op nights",
            _ => "act in a friend's co-op career for you",
        }
        .into());
    }
    if route == "/api/coop/joined/:id/play" {
        return Policy::Ask("start the game and join tonight's co-op night".into());
    }
    if route == "/api/coop/joined/:id/leave" {
        return Policy::Ask("leave a friend's co-op Career clan (your player stays with them as a bot)".into());
    }
    if route == "/api/career/:id/recordings" {
        return Policy::Ask("change how many of a career's recordings are kept (older ones past it are deleted)".into());
    }
    if route == "/api/career/:id/length" {
        return Policy::Ask("turn a career's short seasons into normal ones from the next season (it can't go back)".into());
    }
    if route == "/api/career/:id/consequences" {
        return Policy::Ask("change a career's Consequences (easing Hardcore loses its badge for good)".into());
    }
    if route == "/api/career/:id/replay" {
        return Policy::Ask("take back the career's last night and play it again".into());
    }
    if route == "/api/career/:id/transfer" {
        return Policy::Ask("make a Hardcore career's transfer file (the career stops on this computer)".into());
    }
    // T-018: a moved career's transfer file on a phone or tablet. Saying it's there whole makes
    // it count as a copy (a delete then no longer asks about losing the only one): the person says
    // so; a download only noted changes nothing about the file
    // the live match page's "Replay later": keeping a recording is a plain change; letting a kept one
    // go means it can be trimmed (deleted) with the older ones, so that asks, naming the match
    if route == "/api/career/:id/live/keep" {
        return if b("keep") == Some(&Value::Bool(true)) {
            Policy::Change
        } else {
            Policy::Ask("let go of a career recording kept for Replay, so it can then be deleted with the older ones".into())
        };
    }
    if route == "/api/career/:id/transfer-file/downloaded" {
        return if on("checked") {
            Policy::Ask("count a moved career's transfer file as safely saved on another device (deleting the career then no longer warns that its only transfer file goes with it)".into())
        } else {
            Policy::Change
        };
    }
    if route == "/api/career/:id/pace" {
        return match b("what").and_then(Value::as_str) {
            // (turning it off only gives the night back to the person)
            Some("auto") if !on("on") => Policy::Change,
            Some("auto") => Policy::Ask("have the bots play the career's next night on a hidden server at its time".into()),
            Some("reschedule") => Policy::Ask("ask the other clan to move a career night (it spends one of the season's three asks)".into()),
            Some("vacation") => Policy::Ask("take a vacation in a Real time career (it spends vacation days and moves the nights in it)".into()),
            Some("own") => Policy::Ask("switch a Real time career to your own pace (the badge goes for good)".into()),
            _ => Policy::Ask("set where a career's reminders are posted on Discord".into()),
        };
    }
    if route == "/api/career/:id/feel" {
        // (game feel: the settings are plain; a Hall of Fame entry and deleting pictures ask)
        return match b("do").and_then(Value::as_str) {
            None => Policy::Change,
            Some("hof") => Policy::Ask("put a round of the career in the Hall of Fame (every career on this computer shows it)".into()),
            Some("scrapDelete") => Policy::Ask("delete a night's scrapbook pictures from the career".into()),
            Some(_) => Policy::Ask("use the career's game feel settings".into()),
        };
    }
    if route == "/api/career/:id/more" {
        // (the Career additions: what spends the fund, deletes or acts on other clans asks)
        return match b("do").and_then(Value::as_str) {
            Some("buy") => Policy::Ask("buy gear or looks for the career's clan from its fund".into()),
            Some("siteDelete") => Policy::Ask("delete a post or shout from the career's clan site".into()),
            Some("cupJoin") => Policy::Ask("enter the career's clan in a weekend cup (the entry fee comes from the fund)".into()),
            Some("poach") => Policy::Ask("approach another clan's player for the career's clan (an offer costs from the fund; the clan may find out)".into()),
            Some("siteFile") => Policy::Ask("put a file into the career's clan site (music or a banner picture)".into()),
            Some("siteFileRemove") => Policy::Ask("remove the music or banner picture from the career's clan site".into()),
            Some("claimThem") => Policy::Ask("claim another clan in the career cheats (it backfires if nothing is found)".into()),
            Some("skins") => Policy::Ask("make the career's earned looks into Skin Studio skins (and delete the skins of looks that are gone)".into()),
            Some("rest" | "restInstead" | "events" | "world" | "site" | "siteMute" | "cupSkip" | "pickupInvite" | "mic") => Policy::Change,
            _ => Policy::Ask("use the career's extras".into()),
        };
    }
    if route == "/api/career/:id/kick" {
        return Policy::Ask("kick a player out of the career's clan (he may never come back, or come back against you)".into());
    }
    if route == "/api/career/:id/finale" {
        return Policy::Ask("end a career's era: write its legacy, then go on or start a new career".into());
    }
    if route == "/api/career/:id/go-on" {
        return Policy::Ask("go on after a Hardcore clan died, as Standard (the badge goes for good)".into());
    }
    // Play > Practice: starting a drill starts (or switches) the game; an off-night changes a
    // Career; a jump throw key goes into the game's own config; deleting a drill or a lineup can't
    // be undone
    // a match review and its recording go for good (the question names the game)
    if route == "/api/coach/reviews/:id/delete" {
        return Policy::Ask(crate::playcoach::delete_question(parts.get(4).copied().unwrap_or("")));
    }
    if route == "/api/practice/start" {
        return Policy::Ask("start the game in a practice drill (or switch the running game to it)".into());
    }
    // R-039: saving a drill under the id of one of the person's own replaces it
    if route == "/api/practice/drills/save" || route == "/api/practice/routes/:map" {
        if let Some(name) = b("id").and_then(Value::as_str).and_then(crate::practice::drill::yours_named) {
            return Policy::Ask(format!("save over your practice drill {} (the drill you have with that id is replaced)", quoted(&name)));
        }
    }
    // S-015: saving a compile profile with replace over one of the person's own replaces it
    if route == "/api/tools/compile/profiles/save" && on("replace") {
        if let Some(name) = b("name").and_then(Value::as_str).and_then(crate::tools::compileprofiles::yours_named) {
            return Policy::Ask(format!("save over your compile profile {} (its stages, switches and note are replaced)", quoted(&name)));
        }
    }
    // every spot placed in game for the practice builder goes, on every map
    if route == "/api/practice/placed/clear" {
        return Policy::Ask("delete every bot spot, spawn and bomb spot you placed in game for the practice builder (on every map, for good)".into());
    }
    // R-038: keeping fewer Play review recordings deletes the ones past it
    if route == "/api/coach/settings" && crate::playcoach::lowers_kept(b("keep"), b("cap_mb")) {
        return Policy::Ask(crate::playcoach::lower_question(b("keep"), b("cap_mb")));
    }
    if route == "/api/practice/offnight" {
        return Policy::Ask("count a practice session as a Career off-night: +0.05 form, or a point of utility for grenade practice (two a week)".into());
    }
    if route == "/api/practice/jumpthrow" {
        return Policy::Ask("add a jump throw key to the game's own config (userconfig.cfg; an empty key takes it out)".into());
    }
    if route == "/api/practice/lineups/:map/delete" {
        return Policy::Ask("delete one of your saved grenade lineups on this map (plans that throw it lose that throw)".into());
    }
    if route == "/api/practice/drills/:id/delete" {
        // (the drill named from the library or the drill itself, never from what the agent sent; an
        // id naming another kind of Community creation is refused)
        return match crate::tools::drillkind::delete_question(parts.get(4).copied().unwrap_or("")) {
            Ok(q) => Policy::Ask(q),
            Err(e) => Policy::UserOnly(e),
        };
    }
    if route == "/api/app/launch" {
        return if on("restart") { Policy::Ask("start the game (closing it first if it's open)".into()) } else { Policy::Ask("start the game".into()) };
    }
    if route == "/api/servers" {
        return Policy::Change; // a new server
    }
    if route == "/api/servers/:id/:action" {
        let action = parts.last().copied().unwrap_or("");
        return match action {
            "start" | "join" if !on("restart") => Policy::Change,
            // (LEFT_OUT: Windows' administrator prompt, answered by the person at the computer)
            "firewall" => Policy::UserOnly("Adding a Windows firewall rule goes through Windows' administrator prompt, which only the person at the computer answers.".into()),
            "delete" => Policy::Ask("delete this server and its files".into()),
            "forget" => Policy::Ask("remove this server from this computer only (it keeps running on its machine as it is; this computer's copy of it is deleted)".into()),
            "rebuild" | "retry" => Policy::Ask(format!("{action} this server from scratch")),
            "put-back" => Policy::Ask("put this server back to its last good version (its files sent to its machine again; it stays stopped until that's done)".into()),
            "reinstall" => Policy::Ask("reinstall this server's files (Valve's server checked, Loner-Strike's foundation and every file sent to its machine again; it's stopped meanwhile)".into()),
            "stop" | "restart" | "update" | "apply-updates" | "join" => Policy::Ask(format!("{action} this server (people playing on it would be dropped)")),
            other => Policy::Ask(format!("{other} this server")),
        };
    }
    if route.starts_with("/api/servers/:id/hltv/") {
        let action = parts.last().copied().unwrap_or("");
        if action.contains("delete") {
            return Policy::Ask("delete a recorded demo".into());
        }
    }
    if route == "/api/gb/uninstall" || route == "/api/mods/plugins/remove" || route == "/api/smartchat/remove" {
        return Policy::Ask(
            match route {
                "/api/gb/uninstall" => "remove a download from GameBanana",
                "/api/mods/plugins/remove" => "remove a plugin or plugin pack of yours",
                _ => "remove a chat model",
            }
            .into(),
        );
    }
    if route == "/api/botsprays/remove" {
        return Policy::Ask("remove one of your bot sprays".into());
    }
    if route == "/api/micspam/remove" {
        return Policy::Ask("remove a clip from the bots' soundboard".into());
    }
    if route == "/api/sounds/pack" && b("action").and_then(Value::as_str) == Some("remove") {
        return Policy::Ask("remove a sound pack".into());
    }
    // who has which role: named, so the person sees who gets what (app_call adds the server)
    // (a SteamID or role the route wouldn't take as it's shown here is refused, not asked about)
    let no_id = || Policy::UserOnly("That isn't a SteamID (it looks like STEAM_0:1:12345).".into());
    if route == "/api/admins/person" {
        // as the route reads it (admins.rs api_person)
        let steam = |k: &str| b(k).and_then(Value::as_str).map(|v| v.trim().to_uppercase()).filter(|v| crate::admins::valid_steamid(v));
        let Some(id) = steam("id") else { return no_id() };
        let was = match given("was") {
            true => match steam("was") {
                Some(w) if w != id => format!(" in place of {w}"),
                Some(_) => String::new(),
                None => return no_id(),
            },
            false => String::new(),
        };
        let Some(role) = b("role").and_then(Value::as_str).filter(|r| ["owner", "admin", "moderator", "vip"].contains(r)) else {
            return Policy::UserOnly("role is owner, admin, moderator or vip.".into());
        };
        let name = b("name").and_then(Value::as_str).map(quoted).filter(|n| n != "\"\"").map(|n| format!("{n}, ")).unwrap_or_default();
        return Policy::Ask(format!("give the role {} to {name}{id}{was}", if role == "vip" { "VIP" } else { role }));
    }
    if route == "/api/admins/remove" {
        // (the route takes the ID just as it's given)
        let Some(id) = b("id").and_then(Value::as_str).filter(|v| crate::admins::valid_steamid(v)) else { return no_id() };
        return Policy::Ask(format!("take away the role of {id}"));
    }
    if route == "/api/admins/settings" && given("abilities") {
        return Policy::Ask("change what Admins and Moderators may do".into());
    }
    if route == "/api/lists" {
        let Some((id, name)) = crate::lists::LISTS.iter().find(|(id, _)| b("list").and_then(Value::as_str) == Some(*id)) else {
            return Policy::UserOnly("That isn't one of the shared lists.".into());
        };
        let members = b("members").and_then(Value::as_array);
        let (Some(members), Some(from)) = (members.filter(|m| m.iter().all(Value::is_string)), b("from").and_then(Value::as_str)) else {
            return Policy::UserOnly("members is a list of server ids, and from is one of them.".into());
        };
        // (copies of one server are one: lists.rs)
        if prompt::once(members.iter().filter_map(Value::as_str)).0.len() < 2 {
            return Policy::Ask(format!("stop sharing the list {name} between servers"));
        }
        let roles = if *id == "admins" { ", so everyone on it gets their role on each of them" } else { "" };
        return Policy::Ask(format!("share the list {name} between servers, copying the one of {} to the others{roles}", quoted(from)));
    }
    if route == "/api/servers/import" {
        // (app_call finds where the folder really is first, and sends exactly that)
        return match prompt::folder(b("dir").and_then(Value::as_str).unwrap_or("")) {
            Ok(dir) => Policy::Ask(format!("add the server in the folder \"{dir}\" to your servers")),
            Err(why) => Policy::UserOnly(why),
        };
    }
    if route == "/api/admins/kick" {
        let Some(uid) = b("uid").and_then(Value::as_u64).filter(|u| *u > 0 && *u <= u32::MAX as u64) else {
            return Policy::UserOnly("uid is the player's number in the game.".into());
        };
        return Policy::Ask(format!("kick a player (number {uid})"));
    }
    if route == "/api/admins/ban" {
        // as the route reads it (admins.rs api_ban)
        let Some(id) = b("id").and_then(Value::as_str).map(|v| v.trim().to_uppercase()).filter(|v| crate::admins::valid_playerid(v)) else { return no_id() };
        let mins = match b("minutes") {
            None => 0,
            Some(m) => match m.as_u64().filter(|m| *m <= u32::MAX as u64) {
                Some(m) => m.min(525_600),
                None => return Policy::UserOnly("minutes is a whole number (0: for good).".into()),
            },
        };
        return Policy::Ask(format!("ban a player: {id} {}", if mins == 0 { "for good".to_string() } else { format!("for {mins} minutes") }));
    }
    if route == "/api/admins/unban" {
        // as the route reads it (admins.rs api_unban): lets someone back in, so the person says yes
        let value = b("value").and_then(Value::as_str).map(str::trim).unwrap_or("");
        return match b("kind").and_then(Value::as_str) {
            Some("id") if crate::admins::valid_playerid(value) => Policy::Ask(format!("lift a ban (for good or for a set time): SteamID {value}")),
            Some("ip") if value.parse::<std::net::Ipv4Addr>().is_ok() => Policy::Ask(format!("lift a ban: IP address {value}")),
            _ => Policy::UserOnly("kind is \"id\" (value: the SteamID) or \"ip\" (value: the IP address), as GET /api/admins lists the bans.".into()),
        };
    }
    if route == "/api/cmd" {
        let cmd = b("cmd").and_then(Value::as_str).unwrap_or("");
        let args: Vec<&str> = b("args").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        let done: Vec<&str> = ["kick", "ban", "slay"].into_iter().filter(|w| args.contains(w)).collect();
        if cmd == "gm_player" && !done.is_empty() {
            return Policy::Ask(format!("{} a player ({})", done.join(" and "), prompt::shown(&args.join(" "), 200)));
        }
        if ["gm_map", "gm_mode", "gm_restartmap", "gm_votemode"].contains(&cmd) {
            let to = prompt::shown(&args.join(" "), 100);
            return Policy::Ask(match cmd {
                "gm_restartmap" => "restart the map (people playing would be moved)".to_string(),
                "gm_mode" => format!("change the mode to {to} (people playing would be moved)"),
                "gm_votemode" => format!("start a vote for the mode {to} (people playing would be moved)"),
                _ => format!("change the map to {to} (people playing would be moved)"),
            });
        }
        if cmd == "gm_presetdel" {
            return Policy::Ask(format!("delete the preset {}", quoted(&args.join(" "))));
        }
        return Policy::Change;
    }
    let last = parts.last().copied().unwrap_or("");
    let risky = ["delete", "remove", "uninstall", "clear", "reset", "restore", "rebuild", "untry", "unban"];
    if risky.iter().any(|w| last.contains(w)) && last != "unban" {
        return Policy::Ask(format!("{} ({route})", last.replace('-', " ")));
    }
    if route.contains("/delete") || route.contains("/remove") {
        return Policy::Ask(format!("delete or remove something ({route})"));
    }
    if CHANGES.contains(&route) {
        return Policy::Change;
    }
    // not reviewed yet: asked, never let through quietly (test every_route_has_an_explicit_policy)
    Policy::Ask(format!("use {route} (not reviewed for agents yet)"))
}

/// POST routes reviewed as plain changes: they edit the open editor document or a nav fixer
/// session (undoable), make something new, or change a setting that's easy to change back;
/// none overwrites a file the person keeps, installs into the game or goes outward without
/// the rules above catching it first. Any POST route not caught above and not here is asked.
pub const CHANGES: &[&str] = &[
    // (the Rules page's tables: numbers in a mode's own class, item, hero and loot files, each checked
    // against its column's range; the mod reads them from the next map)
    "/api/app/mode-tables",
    // (Practice: your own drills and lineups, and actions in a running practice game)
    "/api/practice/lineups/:map/save",
    "/api/practice/drills/save",
    "/api/practice/routes/:map",
    "/api/practice/do",
    // (keep and cap_mb lower than now ask, above)
    "/api/coach/settings",
    // (a standalone export: a new zip in the app's own exports folder, from what's saved)
    "/api/tools/export/standalone",
    // 2.0 onboarding: "turn features on when they finish", and pausing or resuming the downloads going now
    "/api/features/prefs",
    "/api/downloads/pause",
    "/api/downloads/resume",
    "/api/app/overlay",
    "/api/app/overlay/settings",
    // (the game's resolution: the player's own setting, easy to change back; never while the game
    // is open, which gets it at its next start)
    "/api/tools/playercfg/video",
    // (notification settings: easy to change back; asking macOS shows the system's own question)
    "/api/app/notifications",
    "/api/app/notifications/permission",
    "/api/app/notifications/test",
    // (the Steam Deck's keyboard-on-tap switch)
    "/api/app/deck",
    "/api/career/new",
    // (a league file checked and made fair: nothing saved; a Custom world's league changed between
    // seasons, kept in the career's own copies like any edit)
    "/api/career/league-check",
    "/api/career/:id/league-file",
    "/api/career/:id/answer",
    "/api/career/:id/get-map",
    // (the stats written where the person picks in a file dialog, like backup export)
    "/api/career/:id/stats/export",
    // (a moved Hardcore career's transfer file, kept in its folder, saved again where the
    // person picks in a file dialog: nothing in the career changes)
    "/api/career/:id/transfer-file/save",
    // (the career file with everything, K-27: saved where the person picks through the computer's
    // file dialog, or made in the career's own folder for a phone to download)
    "/api/career/:id/export/save",
    "/api/career/:id/export/make",
    "/api/career/:id/stop",
    "/api/career/:id/level",
    "/api/career/:id/decline",
    "/api/career/:id/tryout",
    "/api/career/:id/next-season",
    "/api/career/:id/money",
    "/api/career/:id/recordings",
    "/api/career/:id/worlds",
    // (the world's games still waiting settled from the report now: the career's own sim, like /level's)
    "/api/career/:id/regions",
    "/api/career/:id/say",
    "/api/career/:id/reply",
    "/api/career/:id/query",
    "/api/career/:id/league",
    "/api/career/:id/role",
    "/api/career/:id/practice",
    "/api/career/:id/call",
    "/api/career/:id/why",
    // (the coach's notes said by the local model: kept with the night, the written ones stay)
    "/api/career/:id/coach-say",
    "/api/career/:id/import",
    "/api/career/import",
    "/api/career/:id/friends",
    // (a person's own photo, model or voice in a career: each changes back with Use the default or Automatic)
    "/api/career/:id/looks",
    "/api/botfriends/add",
    // (bots remembering you, on or off: your game's, or a hosted server's; easy to change back)
    "/api/botmemory/switch",
    // (a hosted server bringing the Base Builder bases saved in Play, or not: a copy in its own
    // bases_play folder, the server's own saved bases never touched; easy to change back)
    "/api/basebuilder/play-bases",
    "/api/botfriends/update",
    "/api/botfriends/import",
    "/api/career/:id/kick-preview",
    "/api/career/:id/lineup",
    "/api/career/:id/clan",
    "/api/career/:id/crest",
    // (the live match page: a hidden-server match slower while watched, back to 3x by itself and
    // nothing lost; keeping a recording for Replay is here too, letting one go asks: decide)
    "/api/career/:id/live/watch",
    "/api/tools/skins/quantize",
    "/api/tools/skins/save",
    // (a part recolored into a new saved skin: nothing in the game changes until it's applied)
    "/api/tools/skins/recolor-part",
    "/api/tools/skins/decals",
    "/api/tools/skins/export",
    "/api/tools/skins/import",
    "/api/tools/skins/export-texture",
    // share cards: a picture made (and filtered for privacy; no count of what was hidden for an
    // agent) or saved where the person picks; nothing leaves the computer (copying asks, above)
    "/api/cards/render",
    "/api/cards/save",
    "/api/admins/settings",
    // (where a mode is listed on this computer: Put back undoes it)
    "/api/app/mode-groups",
    "/api/app/prefs",
    "/api/app/saved-settings",
    "/api/app/saved-settings/addon",
    "/api/app/saved-settings/bots",
    "/api/backup/estimate",
    "/api/backup/export",
    "/api/botchat/reply",
    "/api/chatwords",
    "/api/community/gag",
    "/api/community/reports",
    "/api/community/settings",
    "/api/community/ungag",
    "/api/extras/export",
    "/api/extras/rotation",
    "/api/extras/schedule",
    "/api/extras/settings",
    "/api/fastdl/:id/check",
    "/api/fastdl/:id/prepare",
    "/api/mapcopy/stop",
    "/api/mapflag",
    "/api/modevote",
    "/api/navs/learn/stop",
    "/api/scrim/action",
    "/api/scrim/settings",
    "/api/botsprays/add",
    "/api/botsprays/set",
    "/api/micspam/add",
    "/api/micspam/add-sound",
    "/api/micspam/add-sounds",
    "/api/micspam/set",
    "/api/servercontent/set",
    "/api/servers/:id",
    "/api/servers/:id/console/hints",
    "/api/servers/:id/hltv",
    "/api/servers/:id/hltv-folder",
    "/api/servers/:id/hltv/:action",
    "/api/servers/:id/security/fix",
    "/api/servers/:id/voice",
    // (Valve's dedicated server into the app's servers folder, ahead of the first bots match)
    "/api/servers/base/get",
    // (forgets the note of a setup that didn't finish; Mods' Repair is still there)
    "/api/setup/unfinished/dismiss",
    "/api/servers/pick-folder",
    "/api/servers/pick-key",
    "/api/servers/select",
    "/api/botvoice/set",
    // (a Linux server's voice pack on or off, live lines off, the card or the processor: live lines on asks)
    "/api/servers/:id/botvoice",
    "/api/smartchat/set",
    "/api/smartchat/try",
    "/api/smartchat/try/start",
    "/api/smartchat/try/stop",
    "/api/sounds/announcer",
    "/api/sounds/pack",
    "/api/sounds/track",
    "/api/tools/assets/export",
    "/api/tools/editor/assets/copy",
    "/api/tools/assets/texture/pick",
    "/api/tools/assets/texture/preview",
    "/api/tools/community/remix",
    "/api/tools/community/remix-creature",
    "/api/tools/compile/cancel",
    "/api/tools/compile/playtest-log",
    "/api/tools/compile/start",
    "/api/tools/compile/profiles/save", // 2.0 (editor parity): the person's own compile profiles (saving over one asks, above)
    "/api/tools/editor/parity", // 2.0 (editor parity): decal, path chain and texture light edits (undoable)
    // 2.0 (editor extras): a background picture's settings (undoable), what the views show, the
    // portals shown, and an export the person saves where they pick (like export-map); clearing
    // the portals asks, like the leak line's clear
    "/api/tools/editor/background",
    "/api/tools/editor/background-upload", // (U-003: the picture file itself; editor_background sends it)
    "/api/tools/editor/view",
    "/api/tools/editor/portals/load",
    "/api/tools/editor/export-other",
    "/api/tools/demos/clip/cancel",
    "/api/tools/demos/replay",
    "/api/tools/editor/autosave",
    "/api/tools/editor/cmd",
    "/api/tools/editor/cmd2",
    // (Terrain: edits to the open map's terrains, undoable like /cmd)
    "/api/tools/editor/terrain/create",
    "/api/tools/editor/terrain/sculpt",
    "/api/tools/editor/terrain/paint",
    "/api/tools/editor/terrain/settings",
    "/api/tools/editor/terrain/import",
    "/api/tools/editor/components/load-pack",
    "/api/tools/editor/content/copy-to-mine",
    "/api/tools/editor/content/export",
    "/api/tools/editor/content/folder",
    "/api/tools/editor/content/import",
    "/api/tools/editor/content/move",
    "/api/tools/editor/copy",
    "/api/tools/editor/export-map",
    "/api/tools/editor/fgd/pick",
    "/api/tools/editor/leak/load",
    "/api/tools/editor/history/jump",
    "/api/tools/editor/prefabs/edit",
    "/api/tools/editor/prefabs/export",
    "/api/tools/editor/prefabs/import",
    "/api/tools/editor/prefabs/save",
    "/api/tools/editor/redo",
    // (a surf ramp made or made again from its settings, or kept as plain brushes: undoable)
    "/api/tools/editor/ramp",
    "/api/tools/editor/selection",
    "/api/tools/editor/settings",
    "/api/tools/editor/undo",
    "/api/tools/health/cancel",
    "/api/tools/editor/insights/bots/cancel",
    "/api/tools/navfix/:name/edit",
    // (finds jump links into the unsaved edits: one Undo takes them out; nothing is written until a save)
    "/api/tools/navfix/:name/findjumps",
    "/api/tools/navfix/:name/redo",
    "/api/tools/navfix/:name/undo",
    "/api/tools/creatures/check",
    "/api/tools/creatures/reload",
    "/api/tools/creatures/save",
    "/api/tools/creatures/spawn",
    "/api/tools/creatures/waves/save",
    "/api/tools/weapons/check",
    "/api/tools/weapons/give",
    "/api/tools/weapons/modes/save",
    "/api/tools/weapons/one",
    "/api/tools/weapons/viz",
    "/api/tools/weapons/asset-check",
    "/api/tools/community/remix-weapon",
    "/api/tools/classes/check",
    "/api/tools/classes/one",
    "/api/tools/classes/viz",
    "/api/tools/classes/model-check",
    "/api/tools/classes/modes/save",
    "/api/tools/classes/try",
    "/api/tools/community/remix-class",
    "/api/tools/people/check",
    // (what uses a hobby, and a line's checks and preview: nothing changes)
    "/api/tools/people/hobby-uses",
    "/api/tools/botchat/check",
    // (their own lines, botchat-user.ini: backed up first, like Bot people's save)
    "/api/tools/botchat/save",
    "/api/tools/people/botprofile/preview",
    "/api/tools/people/botprofile/import",
    "/api/tools/people/export",
    "/api/tools/people/import",
    "/api/tools/people/save",
    "/api/tools/playercfg/preview",
    "/api/tools/plugins/compile",
    "/api/tools/plugins/export",
    "/api/tools/plugins/import/pick",
    "/api/tools/recordings/open",
    "/api/tools/screenshot",
    "/api/tools/spray/pick",
    "/api/tools/spray/preview",
    "/api/tools/sprites/build",
    "/api/tools/studio/check",
    "/api/tools/studio/debug/command",
    "/api/tools/studio/generate",
    "/api/tools/studio/validate",
    "/api/tools/requirements/:id",
    "/api/tools/studio/testrun/cancel",
    "/api/welcome",
];

/// Keys whose values are never shown to agents.
fn secret_key(k: &str) -> bool {
    let k = k.to_ascii_lowercase();
    crate::control::rules::SECRET_WORDS
        .iter()
        .chain(&["api_key", "cookie", "privatekey", "private_key", "invite", "steamid", "steam_id", "qr", "owner_code"])
        .any(|w| k.contains(w))
        && !k.starts_with("has")
        && !k.ends_with("set")
}

/// Secrets out of an answer: values under secret-sounding keys (strings and numbers; flags
/// like hasPassword stay), and passwords in console text.
pub fn redact(v: &mut Value) {
    match v {
        Value::Object(o) => {
            for (k, x) in o.iter_mut() {
                if secret_key(k) && (x.is_string() || x.is_number()) && x.as_str() != Some("") {
                    *x = Value::String("(hidden)".into());
                } else {
                    redact(x);
                }
            }
        }
        Value::Array(a) => a.iter_mut().for_each(redact),
        Value::String(s) => {
            let hidden = crate::control::common::hide_lines(s);
            if hidden != *s {
                *s = hidden;
            }
        }
        _ => {}
    }
}

/// `redact` for a plugin's file: its source (`text`) is what an agent changes and saves back, so in
/// it only what's plainly a password goes (and saving that is refused: has_mask).
pub fn redact_source(v: &mut Value) {
    let text = v.as_object_mut().and_then(|o| o.remove("text"));
    redact(v);
    if let (Some(o), Some(text)) = (v.as_object_mut(), text) {
        let text = match text {
            Value::String(s) => Value::String(crate::control::common::hide_in_text(&s)),
            mut other => {
                redact(&mut other);
                other
            }
        };
        o.insert("text".into(), text);
    }
}

/// Whether a tool's answer is a plugin's file.
pub fn is_source(tool: &str, args: &Value) -> bool {
    let said = |k: &str| args[k].as_str().unwrap_or("");
    tool == "plugin_read" || (tool == "app_call" && said("path") == "/api/tools/plugins/file" && (said("method").is_empty() || said("method").eq_ignore_ascii_case("GET")))
}

/// What was hidden from an agent, sent back in a change: saving it would put the mask in place of
/// the real thing.
pub fn has_mask(v: &Value) -> bool {
    match v {
        Value::Object(o) => o.iter().any(|(k, x)| has_mask(x) || (secret_key(k) && x.as_str() == Some("(hidden)"))),
        Value::Array(a) => a.iter().any(has_mask),
        Value::String(s) => s.contains(crate::control::common::HIDDEN),
        _ => false,
    }
}

/// What each part of the app is, for app_routes.
pub const AREAS: &[(&str, &str)] = &[
    ("/api/botvoice/fit", "the bot voice pack's voices that fit someone in a normal game (Named bots, a bot friend's card): GET ?name=<as the game shows it>&sex=m|f&age=<kid|teen|adult|old, or years; none: any age> answers {installed, lang (the language that name chats in with the Bots page's settings now), langName, voices: [ids]}: their sex, the native cast of that language when the pack has one (else the main cast), their age group (gm_botvoice's own age table)"),
    // (career/deck.rs, halftime.rs: the Locker room's questions and the coach, described on their own)
    ("/api/career/:id/answer", "The Locker room's questions (career/deck.rs, deck.json: about 150 events from the clan, the scene and the league, picked after a night by what's true in the career: form, morale, the bench, the fund, the table, rivalries, the year). POST /api/career/:id/answer {event: the index in career.events, choice: 0-based} answers one: the reply, and what the choice does (feelings and morale, a memory, money from the fund, the lineup for the next match, the whole clan's morale, a rivalry's heat, the reputation, a promise or plan the bots recall in the game). The career's view has locker {pending: [{i: the event's index, id, key: where its words are, ctx: its context line's key, choices, fx: per choice what it does [{k: feelUp|feelDown|moraleUp|moraleDown|otherUp|otherDown|teamUp|teamDown|fundOut|fundIn|start|sitOut|heatUp|heatDown|repUp|repDown|remembersGood|remembersBad|hint, n, who}], default: the answer taken when the next night starts unanswered (null: it must be answered first)}]}."),
    ("/api/career/:id/coach-", "The coach (career/coach.rs, halftime.rs). His notes come from what happened in the night (the money, deaths and where, trades, their sites, your plans and how they went, clutches, rounds lost from ahead): three after a night (the result's coach) and three at half-time (the night's half {round, score, notes}, once the first half is in, for the overlay and the phone page). POST /api/career/:id/coach-say {night, half: true for the half-time notes} has AI Conversation's local model say each note in a line, from the note's facts only, kept with the night (said per note; null where the model is off, slow or filtered: the written note stays); answers {said, talk}. GET /api/career/:id/coach-map/:night the coach's map for a night's result: {map, w, h, picture: the map from above (the Radar maker's preview, style=game&orient=north, the bomb sites and rescue zones marked, on black like the live map), dots: every kill [{round, t, fell, at: [x, y] in the picture's pixels, ours: one of yours died, of, by}], pins: [{n: the note's index, kind, at}]}; an error when the map isn't in your game."),
    ("/api/state", "the game being played or the server named by target: map, mode, players, settings"),
    ("/api/cmd", "the web panel's controls: {cmd, args} with gm_mode, gm_map, gm_bots, gm_set, gm_addon, gm_match, gm_player, gm_preset, gm_restartmap, gm_announce, gm_votemode...; gm_set {args: [cvar, value]} sets one of the game's settings live (e.g. gm_trail, the plan trail; settings_list and settings_set are the typed way); changing or restarting the map, changing the mode or starting a mode vote, kicking, banning or slaying, and deleting a preset ask"),
    ("/api/maps", "the game's maps"),
    ("/api/features", "the optional AI features for this computer (setup's chooser, Settings › Downloads & features): GET (?hl=<Half-Life folder> adds its free space) says this computer (cores, memory, graphics card), the free space, each feature's sizes and whether each is recommended or slow here (ai, orders, speech, voices with live.fit), what's wanted and the downloads; /get {ai: light|full, speech: base|small, voices, live} downloads what's picked after a space check, each switched on when it's here unless /prefs {auto_on: false} (asks, with the size); a model runs only while a game or a server here needs it. Its specs: for each AI feature (orders_small, orders_big when offered, ai_light, ai_full, voices_pack, voices_live, speech_base, speech_small) the model, its disk size, min and rec {threads, ramGb, vramGb, gpu: no|optional|needed, estimated}, weaker (what happens on a weaker computer), measured (the measurements behind it) and here {verdict: rec|ok|slow|no, why} for this computer; coach says the Career coach uses no AI"),
    ("/api/downloads", "the model downloads going now (the download icon's panel): GET [{id, label, got, total, percent, wait: paused | space {need, free, place} | retrying, key, cancel}] (a feature's files show as one download: its key as the id, its whole size); /pause and /resume {id?} (no id: all); /cancel {id} cancels one whose cancel is true (what it has so far is deleted; for the live lines voice model, id live, live lines turn off too). Unfinished ones carry on by themselves while the app is open"),
    ("/api/cards", "share cards: pictures of a match, a play, a Career moment or a creation (render answers an agent only that it worked, the template and the size, never the picture; save, copying, posting to Discord or the share sheet show the person the card or ask; pictures in a card are the app page's only). GET lists the templates; a card is {template, size, caption, data, show_name}: /render, /save (a save dialog), /copy (asks), /os-share {card} (asks), /discord/post {card, message} (asks)"),
    ("/api/modes", "maps for a mode"),
    ("/api/mapflag", "favorite / hidden maps"),
    ("/api/health", "Loner-Strike's setup check in the game: {ok, checks: [{name, ok, detail, warning?}], fixed: [what it put back]}. In the player's own game it also checks the host's owner rights (AMX Mod X's \"loopback\" line in users.ini and admin.amxx in plugins.ini): only said here, never changed; POST /api/setup/owner-rights {hl, game} adds what's missing (asks), and a line the player switched off or changed is a warning, left alone. It warns too (warning: true, nothing changed) when the server code isn't Loner-Strike's bot brain (POST /api/setup/use-our-brain {hl, game} puts it back, asks) or CS 1.6 has a bot pack's BotProfile.db / BotChatter.db (POST /api/setup/use-our-bot-files {hl, game}, asks)"),
    ("/api/app/launch", "start the game: {map, mode, bots, restart, menu}"),
    ("/api/app/mode-settings", "a mode's saved settings"),
    ("/api/app/mode-tables", "a mode's tables, the list-like settings in its mod's own files (the Rules page's mode part): GET ?mode= {tables: [{id, cols: [{key, kind: int|float, min, max}], rows: [{id, label, values: {col: value}, defaults}]}], loot (Battle Royale: [{name, items: [{item, weight, tier}], changed, shipped}])}; tables are zp5_zombies, zp5_humans, zp5_items (zp5; ZE: zp5_items), zp4_zombies, zp4_items (zombie), sh_heroes (shero: level, health, armor, speed, gravity, cooldown). POST {mode, table, rows: [{id, values: {col: \"value\"}}]} saves numbers (each within its column's min and max: anything else is refused, saying the range), or for Battle Royale {mode, table: \"loot\", name, items: [{item, weight 1-1000, tier 1-5}] | null (back to the shipped table)}. From the next map; changes are kept and put back after an update"),
    ("/api/app/saved-settings", "saved settings for the next start: GET (?mode=) reads them; POST {cvar, value, mode?} saves one (e.g. gm_hostage_ai, gm_trail; settings_list and settings_set are the typed way), /bots, /addon; resetting asks"),
    ("/api/app/overlay", "the overlay, Loner-Strike's own window over the game: POST {on?} opens or closes it (no on: the other way round), POST {pin} pins it over the game while you play (clicks and keys go to the game, its bar alone stays clickable) or unpins it, POST {close: true} hides it whatever the pin ({fit, bar} are the overlay page's own: its height to what it shows), GET says {open, pinned}; /settings GET or POST {borderless, menu, key_on, key, told_fullscreen}: Play starts the game borderless, /overlay in the game opens the in-game menu instead, and the overlay key (key_on, on by default; key one of keys, F9 unless changed) that the app binds in the game's userconfig.cfg without taking a key the player uses (GET says conflict: the player's command on it) and that opens the overlay with the mouse free and closes it back to the game; GET also says fullscreen (the game looks to be in true fullscreen, where the overlay can't show) and told_fullscreen (that note shown once); /game GET says which of your servers the game is in when it isn't hosting its own game (from the game's console: joined from its server list, its console, Steam or Join): {server: id, name} (the overlay's Game tab shows and changes that server), or {server: null, game_open, elsewhere: in someone else's server}"),
    ("/api/app/deck", "the Steam Deck and Steam's Game Mode (deck.rs): GET {deck (a Steam Deck), game_mode (running in Game Mode, gamescope), keyboard (a tapped text box opens Steam's on-screen keyboard; in Game Mode a click with the trackpad does too)}; POST {keyboard} switches that (on by default)"),
    ("/api/app/notifications", "Career's desktop notifications on this computer. GET reads them: settings {on (the master switch), kinds (switched by hand), quietOn, quietFrom, quietTo (minutes after local midnight), backgroundOnly (only with Loner-Strike in the background), batch (several at once as one), idleNudge (own pace: a nudge after days without playing), tray (keep running in the tray / menu bar while a Real time career is on; never a login item)}, kinds [{id, on, preset, set}] as they stand for the last played career's Living world preset (night, sim, message, scrim, transfer, results, taunt, cup, worlds, milestone), permission (granted, denied, notAsked, unknown), recent moments, the next nights. POST {on?, kinds?: {kind: true|false|null (null: follow the preset)}, resetKinds?, quietOn?, quietFrom?, quietTo?, backgroundOnly?, batch?, idleNudge?, tray?} changes them; /permission asks macOS for permission; /test shows a sample notification"),
    ("/api/app/mode-groups", "where each game mode is listed (the mode cards, Rules' Settings for, a server's Start in, the overlay's Switch, the Game Mode Menu in the game): GET (your game, or the X-Target server) {groups: the group ids in their order (classic, dm, weapon, zombies, survival, movement, party, rpg, then more: More modes), modes: {mode id: its group} (its modes.ini line's sixth field; a line without one: the built-in mode's group by id, else more), rank: {mode id: its place in its group} (built-in modes only: the others come after them, by name), moved: {mode id: group} (this computer's Move to…, over its own group)}; POST {mode, group} lists a mode in another group on this computer (null puts it back in its own). A Game Mode Studio mode's group is its category (the graph's mode.category, saved and shared with it)"),
    ("/api/app/prefs", "the app's preferences: GET {auto_update, keep_servers, game_folders, notify_joins, notify_helpers, auto_backups, auto_radar, color_vision}; POST any of {keep_servers, notify_joins, notify_helpers, auto_backups, auto_radar, color_vision} changes them. auto_radar (Settings › Game, on by default): maps with no overview get one made in the background (never replacing one that's there; GET /api/tools/radar-auto says what it's making and what it made). color_vision (Settings › Accessibility) is normal, deuteranopia, protanopia or tritanopia: colors that stay apart for that kind of color blindness, plus shapes and words wherever color alone said something (won/lost, good/bad, status dots, team colors, charts), on this computer and the phone"),
    ("/api/app", "the app: version, game, preferences, storage, LAN addresses"),
    ("/api/admins", "admins, VIPs, kicks and bans"),
    ("/api/lists", "lists shared between servers (bans, admins, maps)"),
    ("/api/servers", "dedicated servers: list, make, settings, start/stop, console, HLTV, voice, security, crashes, modes, a new server's next steps (mode, maps, who can join, an admin: each done or not, with its tab); a Linux server with send_back_owed (an update that didn't go in, not put back yet: it stays stopped) has POST /api/servers/<id>/put-back (try the last good version again) and /reinstall (every file again, as this version has them), each asks"),
    ("/api/crashes", "crash counts of the player's servers (for badges)"),
    ("/api/extras", "server extras: map rotation, daily restart schedule, settings"),
    ("/api/modevote", "the mode vote"),
    ("/api/chatwords", "the host's own words for chat commands: POST {words: {weapons: [\"guns\"]}}, every command's at once, or {reset: true}"),
    ("/api/scrim", "match mode (scrims)"),
    ("/api/botfriends", "bot friends: bots kept as friends, invited to Play games (at most 8 of 32), with who was in your last game; add, invite, team, import or export a .lsplayer (removing asks); each friend's micHabit (how much he talks on the voice chat: loves, sometimes, rarely, never) is in the list, and POST /update {id, mic: loves|sometimes|rarely|auto} sets it; POST /update {id, gender: m|f|\"\"} sets whether the friend is a man or a woman (\"\": automatic, by the name and the Men and women slider; Career: the career's slider): voice, chat and AI Conversation follow it"),
    ("/api/basebuilder", "Base Builder bases saved in Play on your hosted servers (Bring my saved bases, on by default): GET /play-bases?server=<id> says whether that server brings them, the bases you saved in Play (count, maps with base names) and how many it has now (onServer); POST /play-bases {server, on} turns it on (copies them now and keeps them in step: before each start, with each sync to a machine) or off (takes the copies out). The server's own saved bases and its accounts stay as they are"),
    ("/api/botmemory", "what bots remember about you in Play (the Bots page's Memory tab; a hosted server's switch and clear are in its AI & voice tab): per bot its moments (clutch, trade, knife, kept = a drop you promised it and gave, tk, knifed, rude, broke = a promised drop you never gave; bad ones fade faster), the nickname it gave you and its numbers (feeling -50..50, days together, kills each way). GET lists it, faded moments left out, with on (your game's switch) and servers [{id, name, remote, on}]; POST /forget {bot, kind, first} forgets one moment (asks); POST /clear {bot?, server?} forgets one bot's memories of you, or everything without bot; with server, on that hosted server, every player's (asks); POST /switch {on, server?} turns memory on or off for your game or one hosted server (live when it runs, else for its next start). The switch is the game setting gm_memory (Bots remember you, on by default, public servers too)"),
    ("/api/career", "Career mode. GET /api/career lists careers, /world the new-career choices (?region=na|sa|eu|ee|as|me|oc: the clans to take over in that region's Open; regions lists each region's league and home countries), /hall the Hall of Fame, /:id the whole view (holds: the Locker room questions, as indexes in career.events, that hold the next night until answered; the others take their default when it starts; each night's stoplog: every time its game stopped, judged crash | quit | unknown with the reason, whether it counted as leaving toward the Hardcore forfeit (a crash never does; unknown is let go once a night), the round it goes on from, the plain words and the evidence: exit code, the game's last word, dumps, log lines, restarts), /:id/roster and /:id/export the clan and career files (export: the career and its journal as JSON; the page's Export saves the whole career file, a zip with career.json and its recordings, scrapbook pictures and clan site files: GET /:id/export/size {total, career, recordings, pictures, site, files, max, fits} in bytes before it's made, POST /:id/export/save through the computer's file dialog, POST /:id/export/make for a phone's download), /:id/stats every stats table as JSON (players: totals and your clan's cards, matches, player_matches: each night's scoreboard, rounds, seasons, league_table, cups; columns gives each column's header and what it is; note says what the save keeps), POST /:id/stats/export {format: csv|json} saves them where the person picks through a file dialog (csv: a new folder of spreadsheet files with About these files.txt; json: one file), /:id/archive/:season a past season's Locker room (its messages and the questions answered in it, moved out of career.json at the season turn: :season is the year and season, as the view's archive list names them), /:id/talked what the bots remember from the Locker room (promises like \"hold B\", plans for a map, asks, arguments, praise, jokes, nicknames: what the game judged and how it went; per person: \"you\" or a co-op friend's player; bad ones fade faster) with POST /:id/talked/forget {id?, who?} one moment, one bot's or everything (asks), /:id/coop the host's co-op panel (GET: friends, invites, the ready check, votes, suggestions and settings; POST {do: on|invite|cancel-invite|remove|reach|open-ports|ready-start|ready-wait|ready-cancel|start-night|rejoin|start-up|vote-open|vote-close|answer-suggestion|officer|settings|check, ...}: turning co-op on or off, invites (an invite turns co-op on when it is off), removing a friend, where friends reach this computer, starting the night and opening votes ask; rejoin {restart} joins the host's game to the co-op night that's on now (after a crash, or a first start too slow for it to join by itself; need_restart_game: the game is open outside Steam, then restart: true closes and starts it again) and asks), /:id/report {night} a night's match report (HTML, the page the game's MOTD window shows); /:id/trail {night} the plan trail tonight (ok with your clan's plans for each side, t and ct; else why there's none: nav, sites, map, brain, tryout, game); /:id/live {night | match, since} the live match page while a night (yours: in your game or on the hidden server) or another clan's match on the hidden server (match: the running match id, the league's running [entry, match id]: a league fixture, a regional cup's or a World Cyber Gathering game) is played: score, round, half, phase, each clan's side; players (clan 0 is yours or the fixture's a; id, name, side T/CT, alive, hp, x y z yaw in game units, k and d: kills and deaths so far), the kill feed after kill number since (by, of, their clans and sides, hs, weapon, at), fallen (where this round's dead fell), bomb (where it was planted); picture: the map's picture ready (frame: zoom, origin, rotated, as the radar maker draws it), making or none; speed {own, now} for a hidden-server match; why when it's off (noton, norecorder, nothere); /:id/live/map/:map that picture (PNG); POST /:id/live/watch {night | match, speed: 1 to 3} plays that hidden-server match at the speed for 12 seconds (the page says it again while it's open, then the match goes back to 3x by itself); POST /:id/live/keep {night | fixture (its queue entry: a league fixture's index, or a regional cup's or World Cyber Gathering game's q from the world view), keep} keeps (keep: true) or lets go (keep: false: asks, since it can then be deleted with the older ones) that match's recording for Replay past the career's \"keep the last N\" (the Week page's Replay later); /new {kind: own|roster|takeover, name, tag, style, region (your own clan's home country: it places you in that country's region and league), colors, roster, clan, takeover_region (kind takeover: the region whose Open clan you take over, empty North America), women, rivals, seed, consequences, pace, nights, minute, custom_world, world: focused|standard|full (the Living world preset, shown as Focused / Lively / Full; lively is taken as standard), level: quick|light|balanced|full (Match simulation, default balanced; full is shown as Every match), role, pos, caller, start_year: 2003-2007 (default 2004; a later start comes with the league's past, older veterans and that year's MR12/MR15 rules and maps), length: normal|short (normal: 8 clans, 8 league weeks; short: 6 clans, 6 league weeks, weekly money and events scaled so a season adds up the same)} (see /world: its length block has the choices and the estimate's numbers; a career's view has length {startYear, length, weeks, lockWeek, estimate, toNormal} and past {seasons: the league's champions}), /import {text}. A league of your own (a Custom world only; career/custom.rs, the .lsleague file {format: lsleague, version: 1, name, length: normal|short, maps: [de_/cs_ map names, none: the era's], tiers: [{name, clans: [clan keys]}] bottom first (1-4; 2-40 clans each, you make one more), clans: [{key, name, tag, region, colors, logo, style, strength 30-92, players: [.lsplayer fields plus real and key, 0-12; fewer than five are made up to five]}], sparring: a practice partner clan, start: the tier index your own clan starts in}): /league-template?kind=dialtone|small (invented clans to start from, the limits and the takeover choices), /league-check {league: the file's text or object, fill, strength: [clan key, 30-92]} (checks and makes it fair, nothing saved: names filtered, no paths, sizes; refused with why), /new {league, custom_world: true, kind: own|roster|takeover (clan: the league clan's key)}; on a career /:id/league-file GET (its league as a file) and POST {league} (changed between seasons: clans and players matched by key keep their history; your own clan isn't changed there). On a career: /answer {event, choice} (Locker room), /say {chan, text, event?, to?} (your line in the Locker room's IRC: chan is a channel (\"#clan\", \"#find-a-scrim\"...) or a person's id for a private message (a query: only they read and answer it); who it's said to is in the line itself, as in IRC: \"@Nick ...\" anywhere, \"Nick: ...\" or \"Nick, ...\" at the start (\"Vex, Mara: ...\" for two), or a name anywhere in the sentence (any case, without the clan tag, a short form, leetspeak, a close typo); to (optional, a person's id) is written into the line as \"Name: ...\" when the line doesn't name them; commands: /me action, /msg nick text and /query nick [text] (open that person's query and say it there), /close (closes the query that is chan); others are refused as an unknown command. Answers: replies [ids] who answer, in order (the ones named, else whoever fits the line; at most 3): ask /reply {chan, to: each, text} in turn; chan where the line went; unknown [@nicks nobody goes by] and absent [ids not in that channel] get no answer; reply: true when anyone answers; your line keeps args to [ids] and at [[first char, chars, id]] for the highlight, and their reply to a line that named them has args to [\"you\"]), /reply {chan, to, text, event?} (their answer: AI Conversation's words, waited for while the model starts, else a written line; how: ai|written|none), /query {do: open|close, who} (a private message window with that person; the view's career.queries {open: [ids], closed: {id: message n}} keeps them: a query shows when opened or it has lines, unless closed since its last line; every channel's and query's lines are the view's career.messages, chan a channel or the person's id), /play {night, how: play|watch, resume} and /skip {night, resume} (bots on a hidden server) ask, /stop, /decline {night}, /get-map {night} (download the night's map again when it isn't on this computer: an era map from GameBanana, progress at /api/gb/jobs), /tryout {player, what}, /kick-preview {player}, /kick {player, told} (asks), /lineup {a, b} swaps two of your clan (player ids, or \"you\" for your own position): a starter and a bench player trade places, two starters trade positions; two on the bench are refused, and so is bringing in a player banned by a cheating claim's guilty verdict (his card's banned {season, year}: out of every night till the season's turn), and the same call again undoes it, /role {kind, pos, caller}, /call {how, plan} (while a night you play or watch is on: the Coach calls from the side), /practice {what, style, drill}, /why {night, round}, /level {level}, /money {what, on}, /worlds {what: go|stay|strike, map} (the World Cyber Gathering: go pays the trip from the fund; stay sends the next clan of your region in your place and the LAN is played without you; strike is your map veto), /league {paused, rivals, women (0-100, Men to women: the share of women among the players made from now on, candidates, other clans and anyone new; nobody already in the career changes; works without a season too), settle: true (the league match the hidden server couldn't start, the view's league.simProblem {fixture, error, tries, max}, settled now by the league report; it settles by itself after max tries)}, GET /:id/regions the world (career/regions.rs: home, your region; regions [{id, league, cup, countries, home, clans: the clans of it you know with strength and star}]; this season's cups [{region, name, clans, how each got in: table|wildcard|paper|top, games [{q: its queue entry, stage: semi|final|third, a, b, map, score, how, queued, running, mine}], places: champion, runner-up, third, fourth}]; weeks {cut, semi, final}; path: top (your top division's champion and the cup's winner go), wildcard (the division below's leader at the cut plays the cup), watch; field: the World Cyber Gathering' eight with how each qualified: champion|cup|cupRunnerUp|runnerUp|instead; lanGames: the World Cyber Gathering' games; waiting: world games left; away: the LAN is played without you; history: past World Cyber Gathering and cup winners), POST /:id/regions {do: settle} (every regional cup and World Cyber Gathering game still waiting, not yours, played by the quick model now so the field is set: \"Don't wait\"), /next-season (the season over: into the next one; the entry fee is paid at the turn, and a fund that can't pay it, the prize counted, starts in the highest division it can pay, never under $0: the view's ladder {next: where you start, wanted: where the ladder put you, entry, wantedEntry, fundAtTurn, stayEntry} says so before), /clan {logo, name, tag, tagStyle, logoOnPlayers: the clan's player models}, /crest {clan, png}, /import {as: candidates|rival, text}, /friends {what: recruit|ringer|unring, friend, sitout} (your bot friends as first recruits or a one-night ringer); /feel {set: {feature: off|light|on|null}, mute, quakeLeague} (game feel in matches: features matchinfo, report, highlights, milestones, trophy, ritual, leave, clutch, contracts, hltv, share, lan, quake, salty; the Living world preset sets every row, a switch wins; asking: /feel {do: hof, night, round} a Hall of Fame round, /feel {do: scrapDelete, night: the scrapbook entry's night, a past season's too}); asking: /map-instead {night} (play the night on the closest stock map when its own can't be had), /pace (Real time), /recordings {keep, cap_mb, dry} (dry: true only counts what those settings would delete now, {mine, league}, nothing changed), /consequences {level}, /length {length: normal} (short seasons to normal between two seasons, never back), /replay {night}, /finale {what}, /go-on, /transfer (a Hardcore career's one-way transfer file, the career file with everything: written into the career's folder first, then the career stops here; answers {file: its career part, name, path}), /delete {lose_transfer} (a moved career whose transfer file was never saved anywhere else is refused with code transferOnlyHere: lose_transfer: true deletes that only copy too, and the career can't be moved anywhere again); a moved Hardcore career's transfer file again: GET /:id/transfer-file (the file's career part as JSON) and POST /:id/transfer-file/save (saved where the person picks through a file dialog; {cancelled: true} when they close it); POST /:id/transfer-file/downloaded {transfer: the file's own transfer id, checked} the phone panel's download of it: checked true (asks) when it's known to be there whole (the share sheet saved it, or the downloaded file was picked and read back whole) counts as a copy, so a delete no longer needs lose_transfer; checked false only notes a download nothing said finished (the summary's transferDownloaded)"),    ("/api/coop/joined", "co-op Career, the friend's side: the clans this person plays in on a friend's Loner-Strike. GET /api/coop/joined lists them, /:id the clan's view from the host's app (or the cache with host offline: the next night and your own player); /:id/card/:night a co-op night's scrapbook card the host's app sent (PNG, the person's own numbers; listed in the view's scrapbook); /accept {invite, name, peek} joins with an invite (peek only reads it; joining asks), /:id/act {do: ready|say|player|vote|suggest|available|offnight|crashed|officer|forget|steam, ...} acts in the clan for the person (asks; steam sends their SteamID from this computer's Steam when the view's me.steam is false: without it their player is a bot on co-op nights), /:id/play {restart} joins tonight's co-op night with the game (asks), /:id/leave leaves the clan (asks)"),
    ("/api/career/:id/more", "Career extras, one route: {do, ...} answers the whole view plus did. Plain: rest, restInstead {night}, events {freq, off}, world {preset: focused|standard|lively|full, features: {site (clan site and forums, on at every preset), news (fragwire.net and forum drama), hltv, cups, burnout, claims, life, gear, transfers, pickup: true|false}}, site {custom}, siteMute {on}, cupSkip {cup}, pickupInvite {player}, mic {player, habit: loves|sometimes|rarely|auto} (a player of your clan's mic habit on Career nights: how much he talks on the voice chat around the Talk vs type level; auto works it out from who he is; each player's micHabit and micSet are in the view). Asking: buy {what, who} (from the fund), cupJoin {cup}, poach {player, quiet}, claimThem {clan}, siteDelete {what, index}, siteFile {kind, name, data: base64} (music or a banner picture), siteFileRemove {kind}, skins {made: [{unlock, target, png}]} (earned looks as Skin Studio skins; without made it only deletes the skins of looks that are gone)"),
    ("/api/career/:id/site-file", "a file of the career's clan site (its music or banner picture), by name"),
    ("/api/career/:id/scrapbook", "a picture of the career's scrapbook (the final scoreboard card or the person's own F5 screenshot of a night, PNG), by name from the view's feel.scrapbook"),
    ("/api/career/:id/looks", "a person's own looks in a career (career/persona.rs; who: a player's id, or \"you\"): GET ?who= says their photo (its stamp, \"\" for the default picture: their model's), models {ct, t} (each a pick: \"\" Automatic, a stock model name, custom:<folder> or skin:<Skin Studio skin id>), missing {ct, t} (a pick that isn't installed any more: Automatic on the night), options {ct, t} [{value, label, kind: stock|custom|skin, model}], voice and voices {installed, lang, langName, sex, age, voices: the ids that fit them: their sex, the cast of the language they chat in, their age group}. POST {who, photo: a PNG, JPG or WebP as base64 or a data URL (kept as a square PNG of 256 at most)} | {who, clearPhoto: true} | {who, side: ct|t, model: a pick or auto} | {who, voice: an id or auto} | {who, micspam: never|music|sound or auto (by personality)} (voice and mic spam not for you: your voice is your mic) answers the career's view with looks for them. On Career nights each person wears their pick on that side (precached, so everyone who joins downloads it), you too (on a co-op night, the host)"),
    ("/api/career/:id/photo", "a person's own photo in a career (PNG), by its stamp from the view's players[].photo or career.you.photo: /api/career/:id/photo/<stamp>.png"),
    ("/api/community", "chat filter, gags, player reports, stats"),
    ("/api/servercontent", "what a server sends players (downloads): GET {items, slots, limit, ours}; slots is what the last map loaded as gm_content counted it {map, models, sounds, generic, left_out: [{for (e.g. \"weapon Plasma Rifle (plasma_rifle)\", \"class Tank (tank)\"), kind (model or sound), file, why (broken: a damaged file, import it again; full: no room under the 512 a kind, this map has map_models of its own), map_models}]}, the files the game left out and used the stock ones for (the app shows them on Your game, the server's Skins & models, Weapon Studio and Class Studio); its weapon skins and player models and the precache count. POST /set {mod, section, who: all|ct|t|admin, on, class} (class: a player model for one class only, urban gsg9 sas gign terror leet arctic guerilla, plus spetsnaz militia on Condition Zero; who clears it)"),
    ("/api/botsprays", "the pictures bots spray on walls (on the game or the server named by target; at most 12 on; from the next map): GET lists them; POST /add {name, image: data URL} (asks when aimed at one of your servers with target: players download it), /set {file, on}, /remove {file} (asks)"),
    ("/api/welcome", "the welcome message"),
    ("/api/sounds", "sounds, round music, announcer"),
    ("/api/voice", "voice chat add-on"),
    ("/api/voice/prefs", "voice commands: the language and speech model. GET answers lang (\"auto\": the app's language), effective (what Whisper is told), size (base|small), sizes (with which is recommended for this computer) and langs: the languages voice understands (en de es fr it ja ko lv pl pt ru tr uk zh; an app language outside them hears English). POST {lang: one of them or auto} | {size: base|small}"),
    ("/api/playvoice", "Play voice: voice commands to the bots from your microphone in a game hosted from Play (turning it on is the person's own)"),
    ("/api/smartchat", "AI Conversation: the bots' own chat model on this computer (Light or Full). A bot answers in the language the person wrote in (the app's language when the line doesn't tell: gg, ok, a name), when its model writes that language (GET /api/smartchat models[].langs: Light en; Full en zh-CN de es pt-BR uk pl ru); otherwise a written line. POST /api/smartchat/try {message, map} answers in the message's language the same way"),
    ("/api/botvoice", "bot voices: bots say chat lines on the game's voice chat in invented voices of their own, for games hosted on this computer. The voice pack (made-ahead lines) downloads by itself while bot voices are on; live lines (opt in) make lines the pack doesn't have with the voice model on this computer, on the graphics card or the processor, only where they're quick enough. GET the status (spoken: the languages bots speak aloud, ISO codes; bots that chat in any other language type their lines); GET /voices lists the voices to pick from (id, sex, age, language; a Career player's or friend's card carries one as its voice) and /preview/:id is one voice's short sample (audio/ogg); POST /set {on, live, device: auto|cpu} (turning live on downloads the model first: asks); /download {what: pack|model} and /remove (the model) ask. How much bots talk on the mic instead of typing is the game setting gm_botvoice_talk (Talk vs type, percent; 60 by default; per game and per server, through the game settings routes); each bot's own mic habit shifts it (a Career player's: career more {do: mic}; a bot friend's: botfriends update {mic})"),
    ("/api/micspam", "mic spammers' soundboard: the songs and sound clips bots who are mic spammers play over the voice chat (like HLDJ / HLSS on 1.6 pubs), one soundboard for every game hosted here and your Linux servers. GET lists clips {id, name, kind: music|sound, secs, on, source: yours|sounds|made} and sounds (Sounds page tracks that can be added: {path, name, group}); /sample/:id is a clip as players hear it (audio/wav). POST /add {name: the file's name with its extension, data: the file in base64 (MP3, WAV, Ogg or FLAC up to 48 MB, or a sound pack: zip, rar or 7z up to 160 MB, each clip in it added, music or sound by length), kind?: music|sound}, /add-sound {path}, /add-sounds (every Sounds page track at once), /set {id, name?, kind?, on?}, /remove {id} (asks), /pick {kind?} and /pick-folder (the file or folder picker on the person's screen: asks). The game settings: gm_micspam (0 off, the default; 1 on), gm_micspam_bots (how many bots: 1 rare, 2 some, 3 lots), gm_micspam_rate (how often they play: 1 now and then, 2 often, 3 constantly), gm_micspam_music, gm_micspam_sounds. A named bot's own Mic spam is Bot people's micspam (never, music, sound; empty: by personality)"),
    ("/api/botchat", "bot chat replies"),
    ("/api/gb", "GameBanana: browse, details, install jobs, installed, uninstall"),
    ("/api/mods/plugins", "the person's own AMX Mod X plugins in the game"),
    ("/api/navs", "teaching bots maps (nav learning) and sending navs to servers"),
    ("/api/mapcopy", "copying maps between the game and servers"),
    ("/api/browser", "the server browser. POST /api/browser/connect {address, password?, game?} joins a server; when the open game wasn't started by Steam it answers need_restart_game and nothing closes: send it again with restart true (asked: the game is closed first)"),
    ("/api/backup", "backups (export uses a save dialog; restore asks)"),
    ("/api/setup", "setup: scan, job progress; installing or removing named add-ons asks"),
    ("/api/share", "playing with friends, for the game or server the request is aimed at (reading only, except its name). GET: the sharing status, with name (its saved server name: \"\" when none) and, for the person's own game, default_name (what a game hosted from Play is called while no name is saved: \"<in-game name>'s game\", or Loner-Strike with no name; the engine's own default would be Half-Life). POST {action: \"server\", name} sets that server name, shown in the scoreboard and to friends in the server list (63 bytes of UTF-8 at most; quotes, ; and \\ are taken out; \"\" goes back to the default): saved in the game's friends.cfg, applied now when the game is open and on every map after. The same field as Play's Server name and Friends > Your server. The join password and every other action are the person's own"),
    ("/api/control", "shared control (reading only)"),
    ("/api/roles", "Loner-Strike community roles: server claim, moderator applications, invites (each change asks)"),
    ("/api/tools/playercfg/video", "The game's resolution (Library > Crosshair & config > Video & HUD > Resolution): one setting for Counter-Strike and Condition Zero, the same one as the game's Options > Video (Windows: the Half-Life registry key; Linux: hl.conf; a Mac: read only, changed in the game). GET {store (registry | conf | bottle | app: Loner-Strike passes the size itself), can_set, current {w, h, windowed} | null (no size picked yet), pending (picked while the game was open: saved before its next start), screen [w, h], sizes [[w, h]] (the ones to offer: none bigger than the screen, plus the current one), running, borderless (Settings > Overlay's switch), borderless_used (Play would start it borderless now: only when the game is set to the screen's size, or no size yet; at another size it starts the way it's set), steam [{game, switches}] (Steam launch options that set the window: they win, and the person removes them in Steam)}. POST {w, h, windowed} saves it (while the game is open: for its next start). Play and Join never change it"),
    ("/api/tools/people/played", "Bot people's Played with (Library > Bot people > Played with): the bot regulars you've played with in Play, from what the game writes (people_played.txt: every bot regular you've been in a game with, outside Career and plain bots, exactly as the game last played them: kind, every trait, hobbies, aim, reflexes, aggression, teamwork, man or woman, the date and maps together; memories.txt: days together, kills each way, last day together, how they feel about you, their nickname for you, while Bots remember you is on; last_game.ini: who was in your last game; bot friends: games together). GET {game, memoryOn, lastGame: {map, mode, when} | null, room (named bots there's still room for), bots: [{name, arch (kind of person), traits {warmth, ego, temper, talk, humor, age, skill, role, region, style}, hobbies, aim, reflexes, aggression, teamwork, sure: played (exactly as you last played them, at playedAt, unix s) | name (worked out from the name with people.ini now: a name the game met before keeps the kind it first got, and the lobby and bot style lean who they are, so this can differ; playing a game with them makes it exact), playedAt, from: named (their named bot: aim, reflexes, aggression and teamwork are its own) | played (people_played.txt) | game (your last game, from before people_played.txt) | name, lastSeen (unix s), days, games (games together: a bot friend's, else maps together), killedYou, youKilled, feeling (-50..50), nickname, lastGame {kills, deaths} | null, named, friend (a bot friend's id: their card is who they are, changed with POST /api/botfriends/update, never here), career (Career players with that name: a career keeps its own people, its nights still play them as the career has them), asPlayed (the named bot they'd be exactly as played, or as worked out: what reset puts back), fixed (the named bot they become: theirs when named, else asPlayed)}], newest first. POST /edit {name, reset? ([fields] put back as asPlayed first: arch, style, skill, aim, reflexes, aggression, teamwork, sex, or [\"all\"]: Reset to as played; a field not given or reset keeps what it is), arch? (a kind's name or \"-\"), style? (a play style or \"\"), skill? (newbie|average|good|pro or \"\": known by the aim), aim?, reflexes?, aggression?, teamwork? (0-100), sex? (man|woman|\"\"), micspam? (never|music|sound|\"\"), voice? (a bot voice id or \"\")} makes that bot a named bot from fixed plus the changes given (any name works: one you haven't played with starts from who the name works out to), or changes their named bot. POST /bulk {names: [..] (at most 500), action: keep (each a named bot exactly as asPlayed; one named already is skipped) | reset (a named bot's arch, style, skill, numbers and sex back as asPlayed; its voice and mic spam stay) | unname (their named bot taken out: the game works them out from the name again)} in one save: {done: [names], skipped: [{name, why}] (a bot friend, not someone you've played with, not a named bot, no room)}. Both saved like /api/tools/people/save (people.ini backed up first, so the reply can be undone like a save; a running game reads it again from the next map; Career keeps its own people). Each asks"),

    ("/api/tools/people", "Bot people (Library > Bot people): who the bots are. GET the kinds of people (people.ini archetypes), how common each trait is, what never goes together, the named bots ([people]: fixed {name, arch, traits, aim, reflexes, aggression, teamwork, sex: man|woman|\"\" (\"\": automatic)}, the same person in every game, at most 440), people.sexes [{name, sex: man|woman}] (people.ini [sex]: a man or a woman chosen for any bot with that name, Bot people > Names; a name not listed is automatic: [names], then the Men and women slider; a named bot's own sex comes first; voice, chat and AI Conversation follow it), the regulars' names and who has which; POST /check {people, names} (problems and who each name is), /save {people, names: {renamed, removed, added}, forget, takeNew? (people are /shipped's, taken over the people.ini.new an update put beside theirs, GET newBeside: written in that file's layout and the .new goes)} (backups first), /restore, /shipped, /import and /export (people.ini through a file dialog). A Counter-Strike / Condition Zero BotProfile.db: POST /botprofile/preview {text} reads it and changes nothing: every bot with the game's own values (Default, then its templates, then its lines), the named bot it becomes (Skill -> aim = 60 + (Skill - 60) / 1.6; ReactionTime -> reflexes, 0.3 s = 50, 25 per 0.1 s; Aggression and Teamwork when the file gives them; a sniper / shotgun / knife first gun -> awper / weirdgun / knifer), its status (new | named: already a named bot, with was | friend: a bot friend's name, never touched | bad: a name the game can't use, with why), the notes about the file (strict: the game itself would stop reading there) and unused: the fields that don't carry over and why (Difficulty, Cost, AttackDelay, the rest of the guns, VoicePitch, Skin, Team, VoiceBank, templates); /botprofile/import {text, only: [names] (empty: every new one), replace: [names already named bots to replace; never without], names: add (default: their names join the regulars' names) | only (the regulars get only these names; needs replaceNames: true) | none, replaceNames} saves like /save. Hobbies (what bots can be into, two each from their names): GET's people.hobbies is people.ini's [hobbies] list [{id, weight (how common, 0-100, 10 usual; 0: only a kind or named bot naming it)}; hobbies are anyone's (they never decide who is a woman: gm_women and [names] do), and an older file's man / woman field is read past] or null (no section: the game uses Loner-Strike's 16, catalog.builtinHobbies); catalog.hobbies is the list as the game reads it; catalog.shippedHobbies every hobby Loner-Strike ships (its chat lines name them, so a rename keeps the id). Bots keep the hobbies their names gave them; a new or more common hobby goes to some of them. /save also takes words [{lang, hobby, word}] (what bots call a hobby in chat, {hobby}, per bot language: the person's botchat-user.ini [_hobby]; '' takes theirs out), renamedHobbies [[from, to]] (their chat lines' hobby= and words follow; move kinds, pairs and named bots in people yourself) and removedHobbies [ids] (their words go). GET /hobby-words?lang= (Loner-Strike's words and theirs for one language, and langs); POST /hobby-uses {id, people?} what names a hobby: kinds, never-together pairs, named bots, chat lines (Loner-Strike's counted per language, the person's own listed), their words, career (Career's people written into it, 'Vex (Ascension)') and friends (bot friends' names), builtin (one of Loner-Strike's own 16: the game keeps knowing it, never rolled, when it's taken out, so those people keep it; one of the host's own is gone for them too: set its weight to 0 instead): check it before taking one out. A /save is all or nothing: every word is checked before any file is written (at most 40 bytes, English plain ASCII letters, no | { } > or control characters). /restore puts back the people.ini from before the last save together with what that save changed in the chat files (a language's file changed since gets only its hobby ids renamed back)"),
    ("/api/tools/botchat", "Bot chat (Library > Bot chat): the lines bots say and the person's own. GET ?lang= (a bot language: en, de, pt-BR, ...; default en) every section {name, group (the list the page puts it under: an id such as comingGoing, answers, reqDo, jb; an English file heading when it has none), note (what it's for), lines (Loner-Strike's: cond, text, file, n), english (a language without the section says this many English lines)}, mine {lines [{section, cond, text}], off [{section, line ('cond|text' of a shipped line, or '' for all its shipped lines)}], words [{hobby, word}]} (botchat-user.ini of that language: read after Loner-Strike's files, which updates replace; updates never touch it), problems, hobbies, kinds, letters, modes [{id, name (its menu name)}], facts (every condition key: group who | moment | other, type, values), placeholders, limits. Conditions are space separated and all must hold: * anyone; personality letters (ts: either) and mood marks (- tilted, + on a streak, ^ just joined, = knows the person); key=value with = != >= <= > < (traits by order: temper>=normal); options !odds=40 (percent), !cd=60 (seconds), !once=map|session, !set=name/seconds. Text: placeholders {name} {other} {hobby} ..., choices {a|b}, @ team chat, >tag asks [r_tag] for a reply. POST /check {lang, mine?, line?: {section, cond, text}} problems (errors stop a save) and, for a line, its tokens and preview: which of 60 sample regulars would say it (fit), what it waits on (waits: the moment, the other one, options) and examples (the line filled in for a few of them); nothing changes. /save {lang, mine} writes that language's botchat-user.ini whole (backup first; a running game re-reads it): shipped lines are turned off with off, never edited; to change one, turn it off and add your own. /restore {lang} puts the previous file back (asks)"),
    ("/api/tools", "Tools: maps, viewer data, editor, nav fixer, doctor, map simulator, replay, studios, compile, radar, demos, community, people, config"),
    ("/api/tools/classes", "Class Studio: player classes (classes.ini): one class at a time (one), which modes offer them (modes), the visualizer as data (viz), the checks and the player-model check, try one in the running game, send them to servers (asks)"),
    ("/api/tools/skins", "Skin Studio: skins for weapons, player models (player:<name>) and the hands. GET weapons (what can be skinned), model?path= (its textures), parts?path=&weapon= (the model's parts in plain words: grip, barrel, slide, stock..., each with its textures), bundle, list, get?id=, spot?path=&spot= (a ready sticker place), servers?id=. POST recolor-part {part (id or name from parts), mode: tint|hue|color (tint: the color's hue on the part's own shading; hue: turn its colors by hue degrees, gray stays gray; color: the color itself, the texture's detail kept), color #rrggbb, hue, amount 0-100, slot (v, p, w or m; else every model of it with that part), and weapon + name for a new skin, or id to change a saved one (asks)}. POST save {name, weapon, dither, models: [{slot, path, textures, layers}]} (stickers are layers: each a PNG with its place; a new skin is a change, saving over one (with id) asks), decals and quantize (previews), export, import and export-texture (the person's save or open dialog). Asking: apply {id} (into your game), revert {id or weapon}, send {id, server, remove} (to one of your servers), delete {id}. Publishing: /api/tools/community/publish-skin/:id"),
    ("/api/tools/community/browse", "Community's list of creations: GET kind (map, mode, prefab, spray, texture, creature, weapon, class, skin, drill; empty for all), q (names, authors, modes, and the weapon a skin is for: AK-47, awp, gign), sort (new, liked, name), weapon (weapon skins for one weapon: a stock id like ak47 or awp, player:<model> like player:gign, hands, or custom for any Weapon Studio weapon; the answer's skinWeapons lists the weapons the skins found are for, with counts), refresh=1 (ask GameBanana and the list again)"),
    ("/api/tools/community/publish-skin", "Skin Studio publishing: GET whether a skin is ready to publish; POST builds its package {title, author, summary, member, preview} (asks)"),
    ("/api/tools/community/publish-drill", "Practice drill publishing (one of the person's own drills, by id: /api/practice/drills): GET whether it's ready (blockers, the custom map it needs, and update: the GameBanana page it went to before); POST builds its package {title, author, summary, screenshots, changelog: [{text, type}] for an update's Bulk Add} (asks). The form says what to paste on GameBanana (Resources > Other/Misc); then /api/tools/community/register"),
    ("/api/tools/weapons", "Weapon Studio: custom weapons, items and power-ups (weapons.ini): one weapon at a time (one), which ones each mode offers, the visualizer as data (viz), file checks (asset-check), the model picker's list (models: every model in the game's folders with slot v|p|w by its name, kind game|hl|custom, yours (added by the person: /api/tools/assets/import with replace: true writes over it under its name, /api/tools/assets/remove {kind: model, path} removes it, both ask) and usedBy, the weapons naming it), give one in the running game, send to servers (asks)"),
    ("/thumb", "map pictures"),
    ("/api/mcp", "the AI agents settings (the person's alone)"),
    ("/api/safety", "the safety net: every game file the app changed, its earlier versions, compare, put back, undo"),
    ("/api/servers/:id/chatty", "AI Conversation on one of your servers: on or off, Light or Full (changes ask)"),
    ("/api/servers/:id/botvoice", "bot voices on one of your Linux servers: the voice pack (the server downloads it) and live lines, made on the server by the voice model. Live lines are tested before they turn on (a line must take 3 s or less without slowing the game; most servers without a graphics card are too slow and they stay off, with the measured reason in live.test). Once on they never turn off by themselves: live.state \"paused\" (live.pausedMs: the frame time) while the server is busy, \"paused-update\" when an app update's re-test failed. Turning live lines on asks (a large download onto the server)"),
    ("/api/fastdl", "fast downloads from Loner-Strike's own mirror: a server's files players may need, prepared and checked (the mirror's owner only)"),
    ("/api/tools/editor/ramp", "surf ramps in the map editor: GET /api/tools/editor/ramps (every ramp: group, settings, state same|moved|changed, brushes, cost, real angles, joints and any seams), GET /api/tools/editor/ramp/preview?spec=<settings JSON>&group= (what a ramp would be, nothing changes: faces, cost, the map's budget with it, tips); POST /api/tools/editor/ramp {op: add|edit|keep_brushes, spec, name, group, replace_hand_edits} (a change, one undo step). editor_ramp_* are the typed tools"),
    ("/api/tools/hints", "map hints for the bot brain (maps/<map>.lsh): read, save, import waypoint files (SyPB, YaPB, E-Bot, PODBot)"),
    ("/api/tools/tactics", "Tactics: plans people make for the bots on a map (maps/<map>.lsp). GET :map (plans, playbooks, saved throws, limits, templates), :map/marks (bomb sites and spawns), :map/results (how each plan did in games), :map/shared (plans that came with the map), :map/builtin (the built-in era or mode playbook, read-only: ?version=pro|main, which version the bot style plays now, ownSides, replace and plays {t, ct}: own, builtin or none - one's own plans replace it a side at a time, or on both sides with replace both). POST :map/save {plans, books, delete_throws, rename_throws, replace: sides|both} and :map/shared/add (both ask)"),
    ("/api/coach", "Play > Match reviews, the coach for Play games: on/off (off by default; when on, a Classic Quick play game in the person's own game is recorded for its review), how many recordings are kept and the disk cap, the list of reviews, one review (round by round: who died where and how, trades, grenades, each side's buy, the coach's notes, the biggest swing rounds, tips for the person), the coach's answer to why a round was won or lost, deleting a review"),
    ("/api/practice", "Play > Practice: drills (grenades, aim, targets, deathmatch, prefire, retakes, executes, your own, and ones from Community: id cm-<key>, author and community {key, url} on each; deleting one removes it like Community's uninstall; an id naming any other Community creation is refused), the grenade lineup library, prefire routes, starting a drill, actions in a running drill, session results with the mistakes list, Career off-nights"),
    ("/api/tools/editor/insights", "the map editor's insights. GET /timings[?at=x,y,z]: run times from the spawns, worked out from the open map's walkable floors (no compile, no bot nav; right after every edit): rows per bomb site, hostage spot, rescue/VIP/escape zone, mid (where the teams first meet) and, with at, the point picked; each row has t and ct (or start for other modes) {knife, rifle (AK-47 221 / M4A1 230; knife 250), slowest (the slowest spawn), length, spawn}, diff (T minus CT, knife: how many seconds sooner CTs get there), meet {at, t, ct} (where CTs can first meet the Terrorists on their way), routes {t, ct: points}, note when it can't be reached; why when nothing can be timed (no spawns, no floors). Zombie Escape (spawns to the escape), Deathrun (runners' start to the end), Base Builder (zombies to the builders' area) and climb maps (start to end button) time their own route. GET /bots: Try it with bots, the run (steps compile, teach, play, read; state, detail, fraction) and the open map's kept result (rounds, tWins, ctWins, deaths [{at, team 1 T | 2 CT, cause}], fights [{from, to, team}], traffic and fightCells {cell, cells [[x, y, z, T, CT]]}, stuck, hotspots [{kind, at, text}], findings) with stale (the map was edited since). POST /bots/start {minutes 2-10, bots 4-20, mode} compiles the open map into the game, teaches bots its layout when it changed and plays quick rounds on a hidden server (asks); /bots/cancel stops it"),
    ("/api/tools/balance", "the mode balance tester: bots play a mode several times at each skill; reports say which side wins too often"),
    ("/api/tools/demos/clip", "demo to clip: a stretch of a demo as an MP4 or GIF small enough for Discord"),
];

/// What a plain change becomes when an agent aims it at one of the person's servers (app_call's
/// target): what players download from that server asks. Aimed at the game played from Play, it
/// stays a plain change.
pub fn on_a_server(route: &str, body: &Value) -> Option<Policy> {
    match route {
        "/api/botsprays/add" => {
            let name = body["name"].as_str().map(|n| format!(" {}", quoted(n))).unwrap_or_default();
            Some(Policy::Ask(format!("add the bot spray{name} to one of your servers (everyone who joins it downloads the picture)")))
        }
        _ => None,
    }
}

pub fn area_of(path: &str) -> &'static str {
    area_key(path).and_then(|k| AREAS.iter().find(|(p, _)| *p == k)).map(|(_, d)| *d).unwrap_or("")
}

/// The AREAS prefix a route is in (the longest that fits).
pub fn area_key(path: &str) -> Option<&'static str> {
    AREAS.iter().filter(|(p, _)| path.starts_with(p)).max_by_key(|(p, _)| p.len()).map(|(p, _)| *p)
}

#[cfg(test)]
mod roles_policy_tests {
    use super::*;
    use serde_json::json;

    /// (2.0.1 security review) An import sent again by its token: the question names the files the
    /// app holds under it and where they go (worked out as the import does), never what the body
    /// says; an unknown token, a refused name, or a token beside a file of the body's own is
    /// refused. A replace names every file it writes over or takes away and the weapons naming
    /// them, and one that can't be worked out is refused. Removing a file asks.
    #[test]
    fn asset_import_questions_name_what_really_changes() {
        use crate::tools::assetimport as ai;
        let hl = std::env::temp_dir().join(format!("ls-routes-assets-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&hl);
        for d in ["cstrike/models", "valve/models/custom"] {
            std::fs::create_dir_all(hl.join(d)).unwrap();
        }
        crate::safety::store().allow_root(&hl);
        ai::note_game(&hl, "cstrike");
        let mdl = |textures: i32| {
            let mut b = vec![0u8; 244];
            b[0..4].copy_from_slice(b"IDST");
            b[4..8].copy_from_slice(&10i32.to_le_bytes());
            b[172..176].copy_from_slice(&1i32.to_le_bytes());
            b[180..184].copy_from_slice(&textures.to_le_bytes());
            b
        };
        ai::import_to_game(&hl, "cstrike", "model", vec![("v_real.mdl".into(), mdl(0)), ("v_realT.mdl".into(), b"IDST tex".to_vec())], None).unwrap();
        let ini = hl.join("cstrike").join(crate::tools::weapons::FILE_REL);
        std::fs::create_dir_all(ini.parent().unwrap()).unwrap();
        std::fs::write(&ini, "[railgun]\nname = Rail\nbase = ak47\nmodel_v = models/custom/v_real.mdl\n").unwrap();
        std::fs::write(hl.join("valve/models/custom/p_theirs.mdl"), b"IDST").unwrap();
        let ask = |body: serde_json::Value| match policy("POST", "/api/tools/assets/import", &body) {
            Policy::Ask(q) => q,
            p => panic!("{body}: {p:?}"),
        };
        let refused = |body: serde_json::Value| assert!(matches!(policy("POST", "/api/tools/assets/import", &body), Policy::UserOnly(_)), "{body}");
        let t = ai::hold("model", vec![("v_new.mdl".into(), mdl(1)), ("v_newT.mdl".into(), b"IDST".to_vec())], None);
        let q = ask(json!({"kind": "model", "token": t}));
        assert!(q.contains("\"v_new.mdl\"") && q.contains("\"models/custom/v_new.mdl\""), "{q}");
        // the rename as the import reads it: its last part, the extension added
        let q = ask(json!({"kind": "model", "token": t, "rename": "../../evil/v_other"}));
        assert!(q.contains("as \"models/custom/v_other.mdl\", \"models/custom/v_otherT.mdl\" to your game"), "{q}");
        refused(json!({"kind": "model", "token": t, "rename": "a b"}));
        for body in [json!({"kind": "model", "token": "nope"}), json!({"kind": "sound", "token": t}), json!({"kind": "model", "token": t, "name": "harmless.mdl"}), json!({"kind": "model", "token": t, "pick": true}), json!({"kind": "model", "token": t, "data": "AA=="}), json!({"kind": "model", "token": t, "files": []})] {
            refused(body);
        }
        // a replace: what it writes over, what goes (the old textures file) and the weapon using it
        let t2 = ai::hold("model", vec![("v_real.mdl".into(), mdl(1))], None);
        let q = ask(json!({"kind": "model", "token": t2, "replace": true}));
        assert!(q.contains("write over \"models/custom/v_real.mdl\"") && q.contains("remove \"models/custom/v_realT.mdl\"") && q.contains("\"railgun\""), "{q}");
        let q = ask(json!({"kind": "model", "name": "v_real.mdl", "data": "AA==", "replace": true}));
        assert!(q.contains("models/custom/v_real.mdl") && q.contains("models/custom/v_realT.mdl"), "{q}");
        // someone else's file in the way, or a name the import refuses: refused
        refused(json!({"kind": "model", "name": "p_theirs.mdl", "data": "AA==", "replace": true}));
        refused(json!({"kind": "model", "name": "con.mdl", "data": "AA==", "replace": true}));
        // the dialog's file isn't known yet: a replace with pick is refused, whatever the body names
        refused(json!({"kind": "model", "pick": true, "name": "v_real.mdl", "replace": true}));
        refused(json!({"kind": "model", "pick": true, "replace": true}));
        let Policy::Ask(q) = policy("POST", "/api/tools/assets/remove", &json!({"kind": "model", "path": "models/custom/v_real.mdl"})) else { panic!("asks") };
        assert!(q.contains("models/custom/v_real.mdl"), "{q}");
        assert_eq!(policy("GET", "/api/tools/weapons/models", &json!({})), Policy::Read);
        let _ = std::fs::remove_dir_all(&hl);
    }

    #[test]
    fn career_routes_that_delete_or_start_ask() {
        let none = json!({});
        // Real time: the bots playing a night, a move, a vacation and leaving Real time ask; only
        // giving a night back to the person doesn't
        for body in [json!({"what": "auto", "on": true}), json!({"what": "reschedule"}), json!({"what": "vacation"}), json!({"what": "own"}), json!({"what": "discord"})] {
            assert!(matches!(policy("POST", "/api/career/c-1/pace", &body), Policy::Ask(_)), "{body} asks");
        }
        assert_eq!(policy("POST", "/api/career/c-1/pace", &json!({"what": "auto", "on": false})), Policy::Change);
        for p in ["/api/career/c-1/recordings", "/api/career/c-1/delete", "/api/career/c-1/play", "/api/career/c-1/skip", "/api/career/c-1/consequences", "/api/career/c-1/replay", "/api/career/c-1/transfer", "/api/career/c-1/go-on", "/api/career/c-1/pace", "/api/career/c-1/kick"] {
            assert!(matches!(policy("POST", p, &none), Policy::Ask(_)), "{p} asks");
        }
    }

    /// P5: community roles: reading is reading; anything that grants or takes access, or is
    /// public, asks; the Discord owner code (a credential) is the person's alone and hidden.
    #[test]
    fn roles_routes_ask_before_access() {
        let none = json!({});
        assert_eq!(policy("GET", "/api/roles/server/abc", &none), Policy::Read);
        assert_eq!(policy("GET", "/api/roles/server/abc/applications", &none), Policy::Read);
        assert_eq!(policy("GET", "/api/admins/supporters", &none), Policy::Read);
        for p in [
            "/api/roles/server/abc/claim",
            "/api/roles/server/abc/settings",
            "/api/roles/server/abc/unclaim",
            "/api/roles/server/abc/applications/a1/invite",
            "/api/roles/server/abc/applications/a1/revoke",
            "/api/admins/supporters",
        ] {
            assert!(matches!(policy("POST", p, &none), Policy::Ask(_)), "{p} asks");
        }
        assert!(matches!(policy("POST", "/api/roles/server/abc/owner-code", &none), Policy::UserOnly(_)));
        let mut v = json!({"claimed": true, "owner_code": "ABCD2345", "applications": [{"steamid": "STEAM_0:1:5", "invite": "LS1.x"}]});
        redact(&mut v);
        let t = v.to_string();
        assert!(!t.contains("ABCD2345") && !t.contains("STEAM_0:1:5") && !t.contains("LS1.x"), "{t}");
    }
}

#[cfg(test)]
mod played_policy_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_played_with_list_reads_and_naming_one_asks_with_its_name() {
        assert_eq!(policy("GET", "/api/tools/people/played", &json!({})), Policy::Read);
        let Policy::Ask(why) = policy("POST", "/api/tools/people/played/edit", &json!({"name": "Sable", "aim": 80})) else { panic!("asks") };
        assert!(why.contains("Sable") && why.contains("named bot"), "{why}");
        assert!(area_of("/api/tools/people/played/edit").contains("Played with"));
        // field by field: what's put back is in the area's words, and shown in the question
        assert!(area_of("/api/tools/people/played/edit").contains("reset"));
        assert!(SHOWN.iter().any(|(p, f)| *p == "/api/tools/people/played/edit" && f.contains(&"reset")));
    }

    #[test]
    fn several_regulars_at_once_ask_naming_who_and_what() {
        assert!(ROUTES.contains(&("POST", "/api/tools/people/played/bulk")));
        let ask = |b: serde_json::Value| match policy("POST", "/api/tools/people/played/bulk", &b) {
            Policy::Ask(why) => why,
            other => panic!("{b} -> {other:?}"),
        };
        let keep = ask(json!({"names": ["Vex", "Sable"], "action": "keep"}));
        assert!(keep.contains("Vex") && keep.contains("Sable") && keep.contains("named bots") && keep.contains("as you last played them"), "{keep}");
        assert!(ask(json!({"names": ["Vex"], "action": "unname"})).contains("take \"Vex\" out"));
        assert!(ask(json!({"names": ["Vex"], "action": "reset"})).contains("back as you last played them"));
        let many: Vec<String> = (0..12).map(|i| format!("Bot{i}")).collect();
        assert!(ask(json!({"names": many, "action": "keep"})).contains("and 4 more"));
        // whatever the body, it asks
        for b in [json!({}), json!({"action": "explode"}), json!({"names": "Vex"})] {
            ask(b);
        }
        assert!(area_of("/api/tools/people/played/bulk").contains("unname"));
    }
}
