// The example modes: small, commented graphs that teach the Studio and ship as the
// community's seed modes. Made by app/src-tauri/src/tools/studio/make_examples.py.

import infectionRaw from "./templates/infection.graph.json?raw";
import gunGameRaw from "./templates/gun-game-lite.graph.json?raw";
import hillRaw from "./templates/king-of-the-hill.graph.json?raw";
import chamberRaw from "./templates/one-in-the-chamber.graph.json?raw";
import juggernautRaw from "./templates/juggernaut.graph.json?raw";
import questRaw from "./templates/quest-giver.graph.json?raw";

import { tr } from "../../../i18n";

/** label: the English name (ids and saved names are made from it); name and blurb: shown, in the app's language */
export type Example = { id: string; label: string; name: string; blurb: string; raw: string };
const ex = (id: string, label: string, raw: string): Example => ({
  id,
  label,
  get name() { return tr(`studio:examples.${id}.name`); },
  get blurb() { return tr(`studio:examples.${id}.blurb`); },
  raw,
});

export const EXAMPLES: Example[] = [
  ex("infection", "Infection", infectionRaw),
  ex("gungame", "Gun Game Lite", gunGameRaw),
  ex("hill", "King of the Hill", hillRaw),
  ex("chamber", "One in the Chamber", chamberRaw),
  ex("juggernaut", "Juggernaut", juggernautRaw),
  ex("quest", "The Quest Giver", questRaw),
];
