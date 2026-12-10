// view.more.site (career/site.rs view)
import type { When } from "./types";

/** a post on your site (site.rs post): `key` is a career.json key, rendered with `args` */
export type SiteLine = { key: string; args: Record<string, unknown>; by?: string; when?: When };
/** a shoutbox line (site.rs shout): `who` is a player id (a rival's, for a vandal) */
export type SiteShout = { key: string; args: Record<string, unknown>; who?: string; vandal?: boolean; when?: When };
export type SiteMusic = { file: string | null; title: string | null; on: boolean; autoplay: boolean; lofi?: boolean; mono?: boolean; volume: number };
export type SiteBlock = { id: string; on: boolean };
export type SiteCustom = { theme: string; fromLogo: boolean; colors: string[]; poses: string[]; image?: string; title: string; slogan: string; blocks: SiteBlock[]; welcome: string; music: SiteMusic; logoAvatars: boolean; counter: string };
export type RivalLooks = { jersey?: boolean; sponsor?: string | null; champion?: boolean; personal?: unknown[] };
export type RivalSite = { clan: string; name: string; theme: string; counter: string; label: string; rivalry: number; looks: RivalLooks | null };
/** a forum thread (site.rs forum) */
export type ForumThread = { id: string; title?: string; args?: Record<string, unknown>; posts: (SiteLine & { who?: string })[] };
export type SiteView = {
  posts: SiteLine[] | null;
  shouts: SiteShout[] | null;
  /** null until the customizer is first saved (the defaults apply: music off, lo-fi on); a file
   *  upload before that leaves only its own field in it */
  custom: Partial<SiteCustom> | null;
  /** autoplay: the option on, a file there and the app not muted (the page adds: never during a
   *  night or while the game runs) */
  music: { autoplay: boolean; muted: boolean; maxMb: number };
  visits: number;
  themes: string[];
  blocks: string[];
  counters: string[];
  forum: ForumThread[];
  news: SiteLine[];
  rivalSites: RivalSite[];
};
