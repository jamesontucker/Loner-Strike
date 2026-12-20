// The tools. 2.0's sidebar (hubs.ts) lists Studios, Test & fix and Map extras under Create (and as
// cards on Create's overview), Customize under Library ("Yours") and Share as the Community hub. Each tool adds one entry here; keep entries one per line.
// A tool is a page with a default export taking ToolProps, loaded the first time it's opened
// (its own chunk). id is its address: go("tools", "editor") opens it, go("tools", "doctor:de_dust2")
// opens it with "de_dust2" (a tool reads that with useToolArg). The map viewer also takes
// "map:<name>@x,y,z" (looks at that spot) and Replay "replay:<id>".

import type { ComponentType } from "react";
import type { MapInfo } from "../../types";
import { tr } from "../../i18n";

export type ToolProps = { maps: MapInfo[] };
export type ToolGroup = "Studios" | "Test & fix" | "Map extras" | "Customize" | "Share";
export const TOOL_GROUPS: ToolGroup[] = ["Studios", "Test & fix", "Map extras", "Customize", "Share"];
/** the groups in the Create hub (and on its overview) */
export const CREATE_GROUPS: ToolGroup[] = ["Studios", "Test & fix", "Map extras"];
/** one line under each group's heading on the overview */
export const TOOL_GROUP_BLURBS: Record<ToolGroup, string> = {
  "Studios": "Make your own maps, game modes, weapons, classes, creatures and plugins.",
  "Test & fix": "Let bots try out a map or mode, and fix what's missing or where they get stuck.",
  "Map extras": "Name a map's places, make plans for its bots, make its radar, look around it, and browse textures and models.",
  "Customize": "Make the game yours: your crosshair and keys, who the bots are, your spray.",
  "Share": "Find what others made with Loner-Strike and share your own.",
};
/** blurb: one line on the overview card and under the tool's title; icon: an icons.tsx name for the sidebar */
export type ToolEntry = { id: string; label: string; group: ToolGroup; blurb: string; icon?: string; load: () => Promise<{ default: ComponentType<ToolProps> }> };

export const TOOLS: ToolEntry[] = [
  { id: "editor", label: "Map editor", group: "Studios", icon: "tool-editor", blurb: "Build your own maps with brushes, like Hammer, in one 3D view.", load: () => import("./editor/MapEditor") },
  { id: "studio", label: "Game Mode Studio", group: "Studios", icon: "tool-studio", blurb: "Make a game mode from nodes and wires, then playtest it with bots and watch it run.", load: () => import("./studio/StudioPage") },
  { id: "weapons", label: "Weapon Studio", group: "Studios", icon: "tool-weapons", blurb: "Make weapons, items and power-ups, and try them on a 3D range.", load: () => import("./weapons/Weapons") },
  { id: "classes", label: "Class Studio", group: "Studios", icon: "tool-classes", blurb: "Make your own kinds of player, like a Scout or a Tank, for any game mode.", load: () => import("./classes/Classes") },
  { id: "creatures", label: "Creature Studio", group: "Studios", icon: "tool-creatures", blurb: "Make the creatures that modes throw at you: zombies, aliens, turrets and bosses, with their waves.", load: () => import("./creatures/Creatures") },
  { id: "plugins", label: "Plugin Studio", group: "Studios", icon: "tool-plugins", blurb: "Write AMX Mod X plugins with suggestions and docs, then try them in your game in a click.", load: () => import("./plugins/PluginStudio") },
  { id: "skins", label: "Skin Studio", group: "Studios", icon: "tool-skins", blurb: "Your own look for weapons, player models and hands: pictures, colors and stickers, seen live in 3D.", load: () => import("./skins/SkinStudio") },
  { id: "health", label: "Map simulator", group: "Test & fix", icon: "tool-health", blurb: "Bots play a full match out of sight, and a report shows where they fight, fall, get stuck or never go. Playtest is you playing it.", load: () => import("./health/HealthCheck") },
  { id: "balance", label: "Mode balance", group: "Test & fix", icon: "tool-balance", blurb: "Bots play a mode a few times at each skill; see which side wins more, and by how much.", load: () => import("./health/Balance") },
  { id: "doctor", label: "Map doctor", group: "Test & fix", icon: "tool-doctor", blurb: "Find a map's missing textures, models, sounds, download list or nav without playing it, and fix them.", load: () => import("./doctor/Doctor") },
  { id: "navfix", label: "Nav fixer", group: "Test & fix", icon: "tool-navfix", blurb: "Fix where bots can walk: add the beams and ledges they missed, link areas, mark drops.", load: () => import("./navfix/NavFixer") },
  { id: "callouts", label: "Callouts", group: "Map extras", icon: "tool-callouts", blurb: "Name places on a map, so bots say where they are and understand where you mean.", load: () => import("./callouts/Callouts") },
  { id: "tactics", label: "Tactics", group: "Map extras", icon: "tool-tactics", blurb: "Make plans for a map: who goes where, when they wait, what they throw. Bots carry them out.", load: () => import("./tactics/Tactics") },
  { id: "radar", label: "Radar maker", group: "Map extras", icon: "tool-radar", blurb: "Make a map's radar (its overview): the top-down picture spectators and HLTV viewers see, drawn from the map.", load: () => import("./overview/Overview") },
  { id: "map", label: "Map viewer", group: "Map extras", icon: "tool-map", blurb: "Walk around a map: spawns, doors, triggers, the bots' nav and what they learned.", load: () => import("./MapViewer") },
  { id: "assets", label: "Textures & models", group: "Map extras", icon: "tool-assets", blurb: "Browse every texture and model in your game, add your own or get more.", load: () => import("./assets/AssetBrowser") },
  { id: "replay", label: "Replay", group: "Test & fix", icon: "tool-replay", blurb: "Watch a recorded bot match: where every bot went, why, and where it fell.", load: () => import("./Replay") },
  { id: "demos", label: "Demos", group: "Customize", icon: "tool-demos", blurb: "Your recorded demos and your servers' HLTV ones: what's in them, rename, delete, watch.", load: () => import("./demos/Demos") },
  { id: "playercfg", label: "Crosshair & config", group: "Customize", icon: "tool-playercfg", blurb: "Make your crosshair, keys, mouse and connection settings, with the crosshair drawn live.", load: () => import("./playercfg/PlayerConfig") },
  { id: "people", label: "Bot people", group: "Customize", icon: "tool-people", blurb: "Decide who the bots are: kinds of people, how they play and talk, and the regulars' names.", load: () => import("./people/People") },
  { id: "botchat", label: "Bot chat", group: "Customize", icon: "tool-botchat", blurb: "What bots say: browse every line, turn lines off and write your own, with who says them and when.", load: () => import("./botchat/BotChat") },
  { id: "spray", label: "Spray maker", group: "Customize", icon: "tool-spray", blurb: "Make your in-game spray from pictures, words and stickers, and see it as the game draws it.", load: () => import("./spray/SprayMaker") },
  { id: "community", label: "Community", group: "Share", icon: "tool-community", blurb: "Find maps, modes and more made with Loner-Strike and try them in a click; publish your own.", load: () => import("./community/Community") },
];

// The names and blurbs above are the English; what the app shows is looked up in the
// language picked (locales/<lang>/tools.json, registry.<id>), each time it's read.
// (a renamed group gets a new key, so no language shows an old name over other tools)
const GROUP_KEYS: Record<ToolGroup, string> = { "Studios": "studios", "Test & fix": "testFix", "Map extras": "mapExtras", "Customize": "customize", "Share": "share" };
/** a group's name in the language picked (the group values themselves stay English ids) */
export const toolGroupLabel = (g: ToolGroup) => tr(`tools:groups.${GROUP_KEYS[g]}.label`);
for (const g of TOOL_GROUPS) Object.defineProperty(TOOL_GROUP_BLURBS, g, { get: () => tr(`tools:groups.${GROUP_KEYS[g]}.blurb`), enumerable: true });
for (const t of TOOLS) {
  Object.defineProperty(t, "label", { get: () => tr(`tools:registry.${t.id}.label`), enumerable: true });
  Object.defineProperty(t, "blurb", { get: () => tr(`tools:registry.${t.id}.blurb`), enumerable: true });
}
