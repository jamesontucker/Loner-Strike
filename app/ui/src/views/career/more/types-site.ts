// view.more.site (career/site.rs view)
import type { When } from "./types";

export type SiteLine = { key: string; args: Record<string, unknown>; by?: string; when?: When };
export type SiteMusic = { file: string | null; title: string | null; on: boolean; autoplay: boolean; lofi?: boolean; volume: number };
export type SiteCustom = { theme: string; fromLogo: boolean; colors: string[]; poses: string[]; image?: string; title: string; slogan: string; blocks: { id: string; on: boolean }[]; welcome: string; music: SiteMusic; logoAvatars: boolean; counter: string };
export type RivalSite = { clan: string; name: string; theme: string; counter: string; label: string; rivalry: number; looks: unknown };
export type SiteView = {
  posts: SiteLine[] | null;
  shouts: (SiteLine & { vandal?: boolean })[] | null;
  /** null until the customizer is first saved: the defaults apply (music off, lo-fi on) */
  custom: SiteCustom | null;
  music: { autoplay: boolean; muted: boolean; maxMb: number };
  visits: number;
  themes: string[];
  blocks: string[];
  counters: string[];
  forum: { id: string; posts: SiteLine[] }[];
  news: SiteLine[];
  rivalSites: RivalSite[];
};
