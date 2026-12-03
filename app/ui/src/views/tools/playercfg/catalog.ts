import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "playercfg");
// What the builder offers: presets, what keys can do and the game's key names.
// The server (tools/playercfg.rs) checks every value and action again.

export const COLOURS: [string, string][] = [
  ["green", "50 250 50"],
  ["red", "250 50 50"],
  ["blue", "50 50 250"],
  ["yellow", "250 250 50"],
  ["cyan", "50 250 250"],
];

export type Preset = { id: string; label: string; note: string; values: Record<string, string> };

/** Presets set the crosshair, rates and a few habits; they leave binds, sensitivity and sound alone. */
export const PRESETS = (): Preset[] => ([
  {
    id: "default",
    label: tx("gamesOwn"),
    note: tx("gameComesGreenCrosshair"),
    values: { crosshair: "1", cl_crosshair_color: "50 250 50", cl_crosshair_size: "auto", cl_crosshair_translucent: "1", cl_dynamiccrosshair: "1", rate: "25000", cl_updaterate: "60", cl_cmdrate: "60", ex_interp: "0.1", fps_max: "100", hud_fastswitch: "0", m_rawinput: "1", zoom_sensitivity_ratio: "1.2", m_filter: "0" },
  },
  {
    id: "pro",
    label: tx("pro"),
    note: tx("competitivePlayersUsedSmall"),
    values: { crosshair: "1", cl_crosshair_color: "50 250 250", cl_crosshair_size: "small", cl_crosshair_translucent: "0", cl_dynamiccrosshair: "0", rate: "100000", cl_updaterate: "101", cl_cmdrate: "101", ex_interp: "0.01", fps_max: "101", hud_fastswitch: "1", m_rawinput: "1", zoom_sensitivity_ratio: "1", m_filter: "0" },
  },
  {
    id: "classic",
    label: tx("classic"),
    note: tx("likePub2004Medium"),
    values: { crosshair: "1", cl_crosshair_color: "50 250 50", cl_crosshair_size: "medium", cl_crosshair_translucent: "1", cl_dynamiccrosshair: "1", rate: "25000", cl_updaterate: "30", cl_cmdrate: "30", ex_interp: "0.1", fps_max: "100", hud_fastswitch: "0", zoom_sensitivity_ratio: "1.2" },
  },
]);

export type NetPreset = { id: string; label: string; values: Record<string, string> };
export const NET = (): NetPreset[] => ([
  { id: "fast", label: tx("fastConnection"), values: { rate: "100000", cl_updaterate: "101", cl_cmdrate: "101", ex_interp: "0.01" } },
  { id: "normal", label: tx("normal"), values: { rate: "25000", cl_updaterate: "60", cl_cmdrate: "60", ex_interp: "0.1" } },
  { id: "slow", label: tx("slowFarAway"), values: { rate: "10000", cl_updaterate: "30", cl_cmdrate: "30", ex_interp: "0.1" } },
]);

export type Action = { id: string; label: string; note: string };
export type ActionGroup = { title: string; actions: Action[] };

export const ACTIONS = (): ActionGroup[] => ([
  {
    title: tx("moving"),
    actions: [
      { id: "jumpduck", label: tx("jumpDuckOnce"), note: tx("getsOntoHigherBoxes") },
      { id: "jump", label: tx("jump"), note: tx("secondJumpKeyOften") },
      { id: "duck", label: tx("duck"), note: tx("secondDuckKey") },
    ],
  },
  {
    title: tx("weapons"),
    actions: [
      { id: "lastinv", label: tx("lastWeapon"), note: tx("swapsWeaponBeforeQuick") },
      { id: "qswitch", label: tx("awpQuickSwitch"), note: tx("knifeStraightBackSkip") },
      { id: "drop", label: tx("dropWeapon"), note: "" },
      { id: "use", label: tx("use"), note: tx("doorsHostagesDefusing") },
    ],
  },
  {
    title: tx("talking"),
    actions: [
      { id: "voice", label: tx("pushTalk"), note: tx("holdTalkMicrophone") },
      { id: "chat", label: tx("chatEveryone"), note: "" },
      { id: "teamchat", label: tx("chatTeam"), note: "" },
    ],
  },
  {
    title: tx("buying"),
    actions: [
      { id: "buymenu", label: tx("buyMenu"), note: "" },
      { id: "buy_rifle", label: tx("buyTeamsRifle"), note: tx("akTerroristMCounter") },
      { id: "buy_awp", label: tx("buyAwp"), note: "" },
      { id: "buy_deagle", label: tx("buyDesertEagle"), note: "" },
      { id: "buy_armor", label: tx("buyArmorHelmet"), note: "" },
      { id: "buy_defuser", label: tx("buyDefuseKit"), note: tx("counterTerrorists") },
      { id: "buy_nades", label: tx("buyGrenades"), note: tx("oneHeTwoFlashbangs") },
      { id: "buy_ammo", label: tx("buyFullAmmo"), note: tx("bothGuns") },
    ],
  },
  {
    title: tx("other"),
    actions: [{ id: "netgraph", label: tx("showNetGraph"), note: tx("pressShowPingFrame") }],
  },
]);

export const ALL_ACTIONS = () => (ACTIONS().flatMap((g) => g.actions));

/** The app's own menus, which the builder leaves alone. */
/** Keys the game modes use themselves (F3 the Game Mode Menu, F4 the quick menu): playercfg:reserved.<key> */
export const RESERVED = ["f3", "f4"];

const CODES: Record<string, string> = {
  Space: "space", Tab: "tab", Enter: "enter", ShiftLeft: "shift", ShiftRight: "shift", ControlLeft: "ctrl", ControlRight: "ctrl", AltLeft: "alt", AltRight: "alt",
  Backspace: "backspace", CapsLock: "capslock", Insert: "ins", Delete: "del", Home: "home", End: "end", PageUp: "pgup", PageDown: "pgdn", Pause: "pause",
  ArrowUp: "uparrow", ArrowDown: "downarrow", ArrowLeft: "leftarrow", ArrowRight: "rightarrow",
  Semicolon: ";", Quote: "'", Comma: ",", Period: ".", Slash: "/", BracketLeft: "[", BracketRight: "]", Minus: "-", Equal: "=", Backslash: "\\",
  Numpad7: "kp_home", Numpad8: "kp_uparrow", Numpad9: "kp_pgup", Numpad4: "kp_leftarrow", Numpad5: "kp_5", Numpad6: "kp_rightarrow", Numpad1: "kp_end", Numpad2: "kp_downarrow",
  Numpad3: "kp_pgdn", Numpad0: "kp_ins", NumpadDecimal: "kp_del", NumpadEnter: "kp_enter", NumpadDivide: "kp_slash", NumpadSubtract: "kp_minus", NumpadAdd: "kp_plus",
};

/** The game's name for a pressed key (KeyboardEvent.code), or null for one it can't bind here. */
export function keyFromCode(code: string): string | null {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3).toLowerCase();
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-2])$/.test(code)) return code.toLowerCase();
  return CODES[code] ?? null;
}

/** MouseEvent.button to the game's name. */
export const MOUSE = ["mouse1", "mouse3", "mouse2", "mouse4", "mouse5"];

// the game's key names -> common:keyNames.* (as the player's keyboard says them: i18n/keys.ts)
const SHOW: Record<string, string> = {
  space: "space", tab: "tab", enter: "enter", shift: "shift", ctrl: "ctrl", alt: "alt", backspace: "backspace", capslock: "capsLock", ins: "insert", del: "delete", home: "home", end: "end",
  pgup: "pageUp", pgdn: "pageDown", pause: "pause", uparrow: "up", downarrow: "down", leftarrow: "left", rightarrow: "right", mouse1: "mouse1", mouse2: "mouse2", mouse3: "mouse3",
  mouse4: "mouse4", mouse5: "mouse5", mwheelup: "wheelUp", mwheeldown: "wheelDown", kp_enter: "keypadEnter",
};

/** A key's name as people say it (in the app's language). */
export function keyLabel(k: string): string {
  if (SHOW[k]) return tr(`common:keyNames.${SHOW[k]}`);
  if (k.startsWith("kp_")) {
    const rest = k.slice(3);
    return tr("common:keyNames.keypad", { key: SHOW[rest] ? tr(`common:keyNames.${SHOW[rest]}`) : rest.toUpperCase() });
  }
  return k.toUpperCase();
}

/** Plain words for a command already on a key (from config.cfg), for "replaces …". */
const COMMAND_WORDS = (): Record<string, string> => ({
  "+forward": tx("walkForward"), "+back": tx("walkBack"), "+moveleft": tx("stepLeft"), "+moveright": tx("stepRight"), "+jump": "jump", "+duck": "duck", "+attack": "shoot", "+attack2": tx("secondFire"),
  "+reload": "reload", "+use": "use", "+speed": tx("walkQuietly"), "+showscores": "scores", "+voicerecord": tx("pushTalkAlt"), "drop": tx("dropWeaponAlt"), "lastinv": tx("lastWeaponAlt"), "buy": tx("buyMenuAlt"),
  "buyequip": tx("equipmentMenu"), "buyammo1": tx("buyAmmo"), "buyammo2": tx("buyPistolAmmo"), "chooseteam": tx("chooseTeam"), "messagemode": "chat", "messagemode2": tx("teamChat"), "impulse 100": "flashlight",
  "impulse 201": "spray", "radio1": "radio", "radio2": "radio", "radio3": "radio", "nightvision": tx("nightVision"), "autobuy": tx("autoBuy"), "rebuy": "rebuy", "invprev": tx("previousWeapon"),
  "invnext": tx("nextWeapon"), "slot1": tx("weapon"), "slot2": tx("weaponAlt"), "slot3": "knife", "slot4": "grenades", "slot5": "bomb", "toggleconsole": tx("console"), "snapshot": "screenshot",
});
export const commandWords = (c: string) => COMMAND_WORDS()[c.toLowerCase()] ?? c;
