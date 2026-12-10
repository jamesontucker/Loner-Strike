// People's looks in Career: each person wears one of the game's own player models (picked from
// their id, so it never changes), drawn from the player's game files at run time. Portrait is a
// head-and-shoulders picture of that model; the Team tab's lineup draws the five in 3D.
// (Owned by the Team/models work: the API below is what the other tabs use.)
import { hash } from "./art";

/** the stock player models: CS 1.6, and Condition Zero's two more */
export const T_MODELS = ["terror", "leet", "arctic", "guerilla"];
export const CT_MODELS = ["urban", "gsg9", "sas", "gign"];
const CZ_T = ["militia"];
const CZ_CT = ["spetsnaz"];

/** the model a person wears (their id and the career's game: "cs" or "cz") */
export function modelOf(id: string, game: string) {
  const cz = game === "cz" || game === "czero";
  const all = [...T_MODELS, ...CT_MODELS, ...(cz ? [...CZ_T, ...CZ_CT] : [])];
  return all[hash(`model:${id}`) % all.length];
}

/** where the model's file is ({folder, path} as the asset routes take it) */
export function modelFile(model: string, game: string) {
  const cz = game === "cz" || game === "czero";
  return { folder: cz ? "czero" : "cstrike", path: `models/player/${model}/${model}.mdl` };
}

/** A person's portrait (square): their model's head and shoulders; a plain silhouette until
 *  it's drawn, or where 3D or the game's files aren't there. */
export function Portrait({ id, name, game, size = 48, className = "" }: { id: string; name: string; game: string; size?: number; className?: string }) {
  return (
    <span className={`career-portrait ${className}`} style={{ width: size, height: size }} role="img" aria-label={name} data-model={modelOf(id, game)}>
      <svg viewBox="0 0 48 48" width={size} height={size} aria-hidden="true">
        <rect width="48" height="48" fill="#2b3124" />
        <circle cx="24" cy="19" r="9" fill="#4b5542" />
        <path d="M6 48c2-11 9-16 18-16s16 5 18 16Z" fill="#4b5542" />
      </svg>
    </span>
  );
}
