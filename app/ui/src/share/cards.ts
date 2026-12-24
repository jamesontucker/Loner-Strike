// Share cards (src-tauri/src/share): the card types other pages fill in, the app's routes, the
// post links for X, Reddit and Bluesky, and pictures of a page or a 3D view for a card.
//
// A page that wants a share button builds a Card and hands it to <ShareButton> (ShareButton.tsx);
// the dialog previews it (the app renders and privacy-filters it every time) and the player
// picks what happens: nothing is ever posted by itself.
import { toPng } from "html-to-image";
import { getJson, postJson } from "../api";
import { englishText, hasOwnText, tr, useLang } from "../i18n";

export type CardSize = "wide" | "square" | "discord" | "story" | "tall";
export type Pair = [string, string | number];
export type ClanRef = { name: string; tag?: string; colors?: string[] };

/** Every template's data (the Rust side reads these names; anything missing is left off). */
export type CardData = {
  match: { map: string; mode?: string; date?: string; kicker?: string; teams: { name: string; score: number | string; players?: string[] }[]; winner?: 0 | 1 | 2; mvp?: { name: string; line?: string }; you?: You };
  highlight: { kind?: "ace" | "clutch" | "best_round" | "multikill" | string; title?: string; map?: string; round?: string; detail?: string; big?: string; big_label?: string; stats?: Pair[]; kills?: string[] };
  stats: { title?: string; sub?: string; you?: You; stats?: Pair[]; rows?: { label: string; value: string | number; hi?: boolean }[]; rows_title?: string };
  season: { season?: string; clan: ClanRef; place: string; division?: string; record?: string; stats?: Pair[]; highlights?: string[] };
  promotion: { clan: ClanRef; from: string; to: string; note?: string };
  lan_trophy: { event: string; clan?: ClanRef; place?: string; event_place?: string; prize?: string; roster?: string[] };
  rivalry: { title?: string; clan: ClanRef; rival: ClanRef; head_to_head?: string; label?: string; result?: { score_a: number | string; score_b: number | string }; map?: string; stats?: Pair[] };
  hall_of_fame: { name: string; years?: string; achievements?: string[]; quote?: string };
  trophy_cabinet: { clan: ClanRef; trophies: { name: string; year?: string; kind?: "cup" | "medal" | "plaque" | "star" }[]; stats?: Pair[] };
  roster: { clan: ClanRef; sub?: string; players: ({ name: string; role?: string; you?: boolean } | string)[]; motto?: string };
  clan_site: { url: string; clan?: ClanRef; title?: string; mode?: "full" | "header" };
  forum: { site?: string; board?: string; thread_title: string; replies?: number | string; views?: number | string; posts: { author: string; rank?: string; time?: string; text: string }[] };
  news: { site?: string; tagline?: string; date?: string; lead?: string; lead_sub?: string; headlines: { title: string; time?: string; tag?: string }[] };
  verdict: { board?: string; case?: string; accused: string; accuser?: string; charge?: string; evidence?: string; verdict?: "cleared" | "banned" | "guilty" | "pending" | "notProven" | string; note?: string };
  transfer: { kind?: "poached" | "signed" | "left" | string; player: string; from: ClanRef; to: ClanRef; fee?: string; quote?: string; stats?: Pair[] };
  cup_bracket: { cup: string; sub?: string; champion?: string; rounds: { a: string; b: string; sa?: number | string; sb?: number | string }[][] };
  story: { season?: string; clan: ClanRef; sub?: string; panels: { title: string; text: string; stat?: string }[] };
  irc: { channel?: string; network?: string; topic?: string; users?: string[]; lines: { time?: string; nick: string; text: string; kind?: "msg" | "action" | "join" | "part" | "kick" | "quit" | "mode" | "topic" }[] };
  looks: { title?: string; clan?: ClanRef; items?: string[]; facts?: Pair[] };
  skin: Creation;
  weapon: Creation;
  creature: Creation;
  map: Creation;
  drill: Creation;
  squad: { title?: string; sub?: string; members: ({ name: string; status?: string; you?: boolean } | string)[]; stats?: Pair[] };
  screenshot: { title?: string; kicker?: string };
};
export type You = { kills?: number; deaths?: number; assists?: number; kd?: string | number; hs_pct?: number; adr?: number; mvps?: number; rating?: string | number; extra?: Pair[] };
export type Creation = { name: string; kind?: string; author?: string; facts?: Pair[]; about?: string };
export type Template = keyof CardData;

/** A card: a template, its data and pictures (base64 PNG/JPEG: "main", "crest", "crest_b"). */
export type Card<T extends Template = Template> = {
  template: T;
  data: CardData[T] & { kicker?: string };
  images?: Record<string, string>;
  size?: CardSize;
  caption?: string;
  show_name?: boolean;
  /** the main picture is a capture of the page (SharePageButton): the dialog says it isn't filtered */
  captured?: boolean;
};
export const card = <T extends Template>(template: T, data: CardData[T] & { kicker?: string }, extra: Omit<Partial<Card<T>>, "template" | "data"> = {}): Card<T> => ({ template, data, ...extra });

export type CardsInfo = { templates: { id: string; what: string }[]; name: string | null; discord: boolean; share_sheet: boolean };
export type Rendered = { png: string; width: number; height: number; hidden: number; file: string };
type Reply = { ok?: boolean; error?: string; message?: string; cancelled?: boolean; discord?: boolean };

export const cardsInfo = () => getJson<CardsInfo>("/api/cards");
/** The cards' fixed words (card.rs lab: "Player of the match", "Kills"...) in the app's language,
 *  by their English, as data.labels (any script: the card draws Latin, Cyrillic and Greek with its
 *  own fonts, the rest with the computer's), and the language as data.lang (Chinese characters in
 *  the Japanese, Korean or Chinese style). Only words the language has its own text for. */
const LABEL_KEYS = [
  "team1", "team2", "playerOfTheMatch", "onTheServer", "matchResult", "match", "ace", "clutch", "bestRound", "multiKill", "highlight",
  "myStats", "stats", "seasonFinal", "season", "division2", "division1", "promotion", "promoted", "roster", "lanTrophy", "lan", "vs",
  "headToHead", "grudgeMatch", "rivalry", "hallOfFame", "legend", "trophyCabinet", "clan", "address", "noPictureOfThePage", "ourClanSite",
  "generalDiscussion", "hotTopic", "thread", "leagueAdminDesk", "player", "reName", "clearedByAdmins", "banned", "guilty", "underReview",
  "notProven", "poached", "leftTheClan", "signed", "fee", "transferShock", "transferNews", "transfer", "weekendCup", "cup", "seasonStory",
  "ourSeason", "earned", "newLook", "noPictureYet", "byName", "untitled", "noPicture", "friends", "mySquad", "kills", "deaths", "assists",
  "kD", "headshots", "adr", "mvps", "rating", "accusedBy", "charge", "evidence", "skinStudio", "weaponStudio", "creatureStudio",
  "practiceDrill", "map",
];
function cardLabels(): Record<string, string> {
  const out: Record<string, string> = {};
  for (const k of LABEL_KEYS) {
    const en = englishText(`share:cardLabels.${k}`);
    if (en && hasOwnText(`share:cardLabels.${k}`)) {
      const t = tr(`share:cardLabels.${k}`, Object.fromEntries([...en.matchAll(/\{\{(\w+)\}\}/g)].map((m) => [m[1], `{{${m[1]}}}`])));
      if (t !== en) out[en] = t;
    }
  }
  return out;
}
const withLabels = (c: Card): Card => ({ ...c, data: { ...c.data, labels: cardLabels(), lang: useLang.getState().lang } as unknown as Card["data"] });

export const renderCard = (c: Card) => postJson<Rendered & { error?: string }>("/api/cards/render", withLabels(c));
export const saveCard = (c: Card) => postJson<Reply>("/api/cards/save", withLabels(c));
export const copyCard = (c: Card) => postJson<Reply>("/api/cards/copy", withLabels(c));
export const shareSheet = (c: Card, x: number, y: number) => postJson<Reply>("/api/cards/os-share", { card: withLabels(c), x, y });
export const postToDiscord = (c: Card, message: string) => postJson<Reply>("/api/cards/discord/post", { card: withLabels(c), message });
export const setDiscordHook = (url: string) => postJson<Reply>("/api/cards/discord/hook", { url });

export type Site = "x" | "reddit" | "bluesky";
export const HASHTAGS = ["LonerStrike", "CounterStrike"];

/** A post link with the text filled in (these links can't carry a picture: it's copied first). */
export function postLink(site: Site, text: string, tags: string[] = HASHTAGS): string {
  const t = text.trim();
  const hash = tags.map((x) => `#${x.replace(/[^A-Za-z0-9_]/g, "")}`).filter((x) => x.length > 1).join(" ");
  const e = encodeURIComponent;
  switch (site) {
    case "x":
      return `https://x.com/intent/tweet?text=${e(t)}&hashtags=${e(tags.join(","))}`;
    case "reddit":
      return `https://www.reddit.com/submit?type=IMAGE&title=${e([t, hash].filter(Boolean).join(" "))}`;
    case "bluesky":
      return `https://bsky.app/intent/compose?text=${e([t, hash].filter(Boolean).join(" "))}`;
  }
}

/** Opens a web page in the person's browser (the app's own route; the browser dev server opens a tab). */
export async function openLink(url: string) {
  try {
    const r = await postJson<Reply>("/api/app/open-url", { url });
    if (r?.ok !== false && !r?.error) return;
  } catch {
    /* the dev server: a tab */
  }
  window.open(url, "_blank", "noopener");
}

/** base64 (no data: prefix) of a PNG data URL. */
export const b64 = (dataUrl: string) => dataUrl.slice(dataUrl.indexOf(",") + 1);

/**
 * A picture of a part of the page (a panel, the clan website), for a "screenshot" or
 * "clan_site" card. `full` takes all of it, scrolled parts too (a tall page); otherwise what
 * shows. Things marked data-share-hide (the share button itself) are left out.
 */
export async function capture(el: HTMLElement, opts: { full?: boolean; maxHeight?: number; width?: number } = {}): Promise<string> {
  const width = opts.width ?? el.clientWidth;
  const height = opts.full ? Math.min(el.scrollHeight, opts.maxHeight ?? 6000) : el.clientHeight;
  const bg = getComputedStyle(el).backgroundColor;
  const url = await toPng(el, {
    width,
    height,
    pixelRatio: Math.min(2, Math.max(1, 1600 / Math.max(width, 1))),
    backgroundColor: bg && bg !== "rgba(0, 0, 0, 0)" ? bg : getComputedStyle(document.body).backgroundColor,
    style: opts.full ? { height: `${height}px`, maxHeight: "none", overflow: "visible" } : undefined,
    filter: (n) => !(n instanceof HTMLElement && n.dataset.shareHide !== undefined),
    cacheBust: false,
  });
  return b64(url);
}

/** A picture of a 3D view (a three.js canvas made with preserveDrawingBuffer, or right after a frame). */
export function canvasPicture(c: HTMLCanvasElement | null | undefined): string | undefined {
  if (!c) return undefined;
  try {
    const url = c.toDataURL("image/png");
    return url.length > 200 ? b64(url) : undefined;
  } catch {
    return undefined;
  }
}

/** The first 3D view (canvas) inside an element. */
export const canvasIn = (el: Element | null | undefined) => canvasPicture(el?.querySelector("canvas"));
