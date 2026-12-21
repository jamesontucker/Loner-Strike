// The Clan tab (mockup v5 17-clan): your crest on the basement wall (a spray, a banner, a
// jersey) with the scoreboard as your names show in the game; the editor beside it: name, tag,
// how you wear the tag, symbol, shape, pattern, three colors, Surprise me, the logo on your
// players. Every change saves (career/clan.rs) and writes your crest picture (crestFiles.ts).
import { useEffect, useId, useRef, useState } from "react";
import { postJson } from "../../api";
import { tr, useT } from "../../i18n";
import { Switch, useToast } from "../../ui";
import { clanLogo, COLORS, crestSvg, escMarkup, safeId, safeLogo, surprise, type Logo } from "./art";
import { PATN, SHP, SYM, SYM_ORDER } from "./crestArt";
import { syncCrests, writeCrest } from "./crestFiles";
import { failed, type Fail, type View } from "./types";
import type { TabProps } from "./tabProps";
import wall from "./stage-wall.webp";
import { LOGO_ON_PLAYERS } from "./features";
import { crossGo } from "../../hubs";
import "./clan.css";
import MoreLinks from "./more/Links";
import { openMore } from "./more/pages";

/** the ways to wear a tag the tab offers (tryouts.rs TAG_STYLES: the mockup's six) */
export const WEAR = ["[tag]", "tag|", "-=tag=-", "tag.", "{tag}", "~tag~"];
export const worn = (style: string, tag: string) => (style || "[tag]").replace("tag", tag);
const esc = escMarkup;
// (every crest string is built from a checked logo: crestSvg runs safeLogo, and the wall's own
// banner, patch, vest and pattern tiles take safeLogo's colors; text is escaped, ids are plain)
const svg = (L: Logo, tag: string, size: number, clip: string) => `<svg viewBox="0 0 100 100" width="${Math.round(Number(size)) || 0}" height="${Math.round(Number(size)) || 0}">${crestSvg(L, tag, clip)}</svg>`;

type Body = { logo?: Logo; tagStyle?: string; logoOnPlayers?: boolean; name?: string; tag?: string };

export default function ClanTab({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const c = view.career;
  const [logo, setLogo] = useState<Logo>(() => clanLogo(c.clan));
  const [name, setName] = useState(c.clan.name);
  const [tag, setTag] = useState(c.clan.tag);
  const [style, setStyle] = useState(c.clan.tagStyle || "[tag]");
  const [onPlayers, setOnPlayers] = useState(!!c.clan.logoOnPlayers);
  // (the patch goes on only with jerseys: bought in the Trophy cabinet, or free in a Custom world)
  const looks = view.more?.looks;
  const jerseys = !!looks && (looks.jerseysFree || looks.unlocks.some((l) => l.id === "jerseys" && !l.gone));
  const [state, setState] = useState<"" | "saving" | "saved">("");
  const id = useId().replace(/[^a-zA-Z0-9]/g, "");

  // (saves in turn: a change made while one is on the way goes with the next)
  const queue = useRef<Body>({});
  const running = useRef(false);
  const timer = useRef<number>();
  const latest = useRef({ logo, tag });
  latest.current = { logo, tag };
  const flush = async () => {
    if (running.current) return;
    running.current = true;
    setState("saving");
    let okAll = true;
    while (Object.keys(queue.current).length) {
      const body = queue.current;
      queue.current = {};
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/clan`, body).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) {
        okAll = false;
        toast(v.error, true);
        if (body.name !== undefined || body.tag !== undefined) (setName(c.clan.name), setTag(c.clan.tag));
        continue;
      }
      // (your crest picture, as the game gets it)
      if (body.logo || body.tag !== undefined) await writeCrest(c.id, c.clan.id, latest.current.logo, v.career.clan.tag).catch(() => undefined);
      setView(v);
    }
    running.current = false;
    setState(okAll ? "saved" : "");
  };
  const save = (b: Body, wait = 0) => {
    queue.current = { ...queue.current, ...b };
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => void flush(), wait);
  };
  // (leaving the tab with a change still waiting out its half second: it's saved now, never
  // dropped, R-045; one made while a save is on its way goes with that save's loop)
  const flushNow = useRef(flush);
  flushNow.current = flush;
  useEffect(
    () => () => {
      window.clearTimeout(timer.current);
      if (Object.keys(queue.current).length && !running.current) void flushNow.current();
    },
    [],
  );
  // the crest pictures not written yet (yours and the other clans')
  useEffect(() => {
    void syncCrests(view);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [c.id]);

  const edit = (patch: Partial<Logo>) => {
    const L = { ...logo, ...patch };
    setLogo(L);
    save({ logo: L }, 500);
  };
  const saveIds = () => {
    const n = name.trim(), g = tag.trim();
    if (n === c.clan.name && g === c.clan.tag) return;
    save({ name: n, tag: g });
  };
  const shown = tag || "?";
  const five = c.players.filter((p) => p.clan === c.clan.id && !p.bench && !p.left).slice(0, 4);
  const sample = five[0]?.name ?? "Vex";
  const styles = WEAR.includes(style) ? WEAR : [...WEAR, style];

  const grid = (k: "sym" | "sh" | "pat", n: number, label: (i: number) => string, art: (i: number) => string, order?: number[]) => (
    <div className={`clan2-grid clan2-${k}`} role="group" aria-label={t(`clan2.${k}`)}>
      {(order ?? Array.from({ length: n }, (_, i) => i)).map((i) => (
        <button key={i} type="button" aria-pressed={logo[k] === i} aria-label={label(i)} onClick={() => edit({ [k]: i } as Partial<Logo>)} dangerouslySetInnerHTML={{ __html: art(i) }} />
      ))}
    </div>
  );
  const swatches = (k: "c1" | "c2" | "c3") => (
    <div>
      <span className="clan2-lab">{t(`clan2.${k}`)}</span>
      <div className="clan2-sw" role="group" aria-label={t(`clan2.${k}`)}>
        {COLORS.map((col) => (
          <button key={col} type="button" style={{ ["--x" as string]: col }} aria-pressed={logo[k] === col} aria-label={col} onClick={() => edit({ [k]: col } as Partial<Logo>)} />
        ))}
      </div>
    </div>
  );
  // (a symbol's button: the symbol alone on a plain square, as the mockup draws it)
  const symArt = (i: number) =>
    svg({ sh: 5, pat: 0, sym: i, c1: "#353c2f", c2: "#353c2f", c3: "#e0e5db" }, shown, 40, `${id}y${i}`)
      .replace(/<path d="[^"]*" fill="none" stroke="#15180f"[^>]*>/, "")
      .replace(/<g transform="translate\(50 49\)[^]*?<\/g>/, "");

  return (
    <section className="clan2" aria-label={t("clan2.title")}>
      <MoreLinks view={view} openTab={openTab} tab="clan" />
      <div className="clan2-in">
      <Wall logo={logo} tag={shown} name={name} style={style} you={t("clan2.you")} five={five.map((p) => p.name)} board={t("clan2.board")} score={t("clan2.score")} id={id} />
      <div className="clan2-mk">
        <div className="clan2-a">
        <div className="clan2-slot">
          <div className="clan2-now">
            <span dangerouslySetInnerHTML={{ __html: svg(logo, shown, 72, `${id}n`) }} />
            <span className="clan2-sm"><b>{name || c.clan.name}</b><br />{t("clan2.crestNote")}</span>
          </div>
        </div>
        <div className="clan2-idn">
          <label>
            <span className="clan2-lab">{t("clan2.name")}</span>
            <input type="text" value={name} maxLength={24} onChange={(e) => setName(e.target.value)} onBlur={saveIds} onKeyDown={(e) => e.key === "Enter" && saveIds()} />
          </label>
          <label>
            <span className="clan2-lab">{t("clan2.tag")}</span>
            <input type="text" value={tag} maxLength={5} onChange={(e) => setTag(e.target.value.replace(/\s/g, ""))} onBlur={saveIds} onKeyDown={(e) => e.key === "Enter" && saveIds()} />
          </label>
        </div>
        <div>
          <span className="clan2-lab">{t("clan2.wear")}</span>
          <div className="clan2-tags" role="group" aria-label={t("clan2.wear")}>
            {styles.map((s) => (
              <button key={s} type="button" aria-pressed={style === s} onClick={() => (setStyle(s), save({ tagStyle: s }))}>
                {worn(s, shown)}
                {sample}
              </button>
            ))}
          </div>
        </div>
        </div>
        <div className="clan2-b">
        <div>
          <span className="clan2-lab">{t("clan2.sym")}</span>
          {grid("sym", SYM.length, (i) => SYM[i][0], symArt, SYM_ORDER)}
        </div>
        <div>
          <span className="clan2-lab">{t("clan2.sh")}</span>
          {grid("sh", SHP.length, (i) => t("clan2.shape", { n: i + 1 }), (i) => `<svg viewBox="0 0 100 100"><path d="${SHP[i]}" fill="#e0e5db"/></svg>`)}
        </div>
        <div>
          <span className="clan2-lab">{t("clan2.pat")}</span>
          {grid("pat", PATN.length, (i) => t("clan2.pattern", { n: i + 1 }), (i) => `<svg viewBox="0 0 100 100"><rect width="100" height="100" fill="${safeLogo(logo).c1}"/><g fill="${safeLogo(logo).c2}">${PATN[i] ?? ""}</g></svg>`)}
        </div>
        {swatches("c1")}
        {swatches("c2")}
        {swatches("c3")}
        </div>
        <div className="clan2-c">
        {LOGO_ON_PLAYERS && (
        <div className="clan2-wearlogo">
          <span className="clan2-vest" dangerouslySetInnerHTML={{ __html: vest(logo, shown, onPlayers, id) }} />
          <span>
            <b>{t("clan2.onPlayers")}</b>
            <span className="clan2-sm">{t(onPlayers ? "clan2.onPlayersOn" : "clan2.onPlayersOff")}</span>
            {onPlayers && !jerseys && (
              <span className="clan2-sm clan2-needs" data-needs="jerseys">
                {t("clan2.needsJerseys")}{" "}
                {view.more && (
                  <button type="button" className="btn small" data-more-link="m-cabinet" onClick={() => openMore(openTab as never, "m-cabinet")}>
                    {t("clan2.openCabinet")}
                  </button>
                )}
              </span>
            )}
          </span>
          <Switch on={onPlayers} label={t("clan2.onPlayers")} onChange={(v) => (setOnPlayers(v), save({ logoOnPlayers: v }))} />
        </div>
        )}
        <div className="clan2-skins" data-skin-studio-link="">
          <span>
            <b>{t("clan2.skinStudio")}</b>
            <span className="clan2-sm">{t("clan2.skinStudioText")}</span>
          </span>
          <button type="button" className="btn small" onClick={() => void crossGo("tools:skins", null, { key: "career", label: `${tr("nav:hub.career")} · ${c.clan.name}` })}>
            {t("clan2.openSkinStudio")}
          </button>
        </div>
        <button type="button" className="clan2-rnd" onClick={() => edit(surprise())}>
          {t("clan2.surprise")}
        </button>
        <p className="clan2-state" role="status" aria-live="polite">
          {state === "saving" ? (
            <>
              <span className="spinner" aria-hidden="true" />
              {t("night.saving")}
            </>
          ) : state === "saved" ? (
            t("clan2.saved")
          ) : null}
        </p>
        </div>
      </div>
      </div>
    </section>
  );
}

/** The basement wall: the crest sprayed on it, the banner, the jersey, the scoreboard */
function Wall({ logo: raw, tag, name, style, you, five, board, score, id: rawId }: { logo: Logo; tag: string; name: string; style: string; you: string; five: string[]; board: string; score: string; id: string }) {
  const L = safeLogo(raw);
  const id = safeId(rawId);
  const T = esc(tag);
  const banner = `<svg viewBox="0 0 200 420"><defs><linearGradient id="${id}fold"><stop offset="0" stop-color="#000" stop-opacity=".42"/><stop offset=".16" stop-color="#fff" stop-opacity=".13"/><stop offset=".34" stop-color="#000" stop-opacity=".24"/><stop offset=".54" stop-color="#fff" stop-opacity=".13"/><stop offset=".74" stop-color="#000" stop-opacity=".26"/><stop offset=".88" stop-color="#fff" stop-opacity=".08"/><stop offset="1" stop-color="#000" stop-opacity=".45"/></linearGradient><clipPath id="${id}bc"><path d="M8 14h184v340l-92 52L8 354Z"/></clipPath></defs><rect x="0" y="6" width="200" height="10" rx="4" fill="#8a7a4e"/><g clip-path="url(#${id}bc)"><rect width="200" height="420" fill="${L.c1}"/><g transform="scale(2 4.2)" fill="${L.c2}">${PATN[L.pat] ?? ""}</g><path d="M8 14h184v340l-92 52L8 354Z" fill="none" stroke="${L.c3}" stroke-width="14"/></g><g transform="translate(32 74)">${svg(L, tag, 136, `${id}b`)}</g><text x="100" y="290" text-anchor="middle" font-family="Big Shoulders Stencil Display,Impact,sans-serif" font-weight="800" font-size="64" fill="${L.c3}">${T}</text><path d="M8 14h184v340l-92 52L8 354Z" fill="url(#${id}fold)"/></svg>`;
  const shirt = "M62 18 18 48 4 120l40 12 6-30v124h140V102l6 30 40-12-14-72-44-30c-8 16-24 24-58 24s-50-8-58-24Z";
  const patch = `<svg viewBox="0 0 240 240"><defs><linearGradient id="${id}shd"><stop offset=".02" stop-color="#000" stop-opacity=".5"/><stop offset=".22" stop-color="#fff" stop-opacity=".1"/><stop offset=".3" stop-color="#000" stop-opacity=".22"/><stop offset=".5" stop-color="#fff" stop-opacity=".09"/><stop offset=".72" stop-color="#000" stop-opacity=".25"/><stop offset=".98" stop-color="#000" stop-opacity=".55"/></linearGradient><pattern id="${id}cloth" width="6" height="6" patternUnits="userSpaceOnUse"><rect width="6" height="6" fill="#39402f"/><path d="M0 0h3v3H0zM3 3h3v3H3z" fill="#424a37"/></pattern></defs><path d="${shirt}" fill="url(#${id}cloth)" stroke="#1d2118" stroke-width="3" transform="translate(120 120) scale(.97) translate(-120 -120)"/><path d="${shirt}" transform="translate(120 120) scale(.97) translate(-120 -120)" fill="url(#${id}shd)"/><path d="M64 20c10 22 30 30 56 30s46-8 56-30" fill="none" stroke="${L.c3}" stroke-width="6"/><g transform="translate(76 78)">${svg(L, tag, 88, `${id}p`)}</g><text x="120" y="200" text-anchor="middle" font-family="Big Shoulders Stencil Display,Impact,sans-serif" font-weight="800" font-size="30" fill="${L.c3}">${esc(name.length > 12 ? tag : name)}</text></svg>`;
  const rows = [you, ...five];
  return (
    <div className="clan2-wall" style={{ backgroundImage: `url(${wall})` }}>
      <svg width="0" height="0" className="clan2-defs" aria-hidden="true">
        <filter id={`${id}rough`} x="-5%" y="-5%" width="110%" height="110%">
          <feTurbulence type="fractalNoise" baseFrequency=".035" numOctaves={3} seed={4} result="n" />
          <feDisplacementMap in="SourceGraphic" in2="n" scale={5} result="d" />
          <feTurbulence type="fractalNoise" baseFrequency="1.1" numOctaves={2} seed={8} />
          <feColorMatrix values="0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 -7 5" result="m" />
          <feComposite in="d" in2="m" operator="in" />
        </filter>
      </svg>
      <div className="clan2-spray" style={{ filter: `url(#${id}rough) drop-shadow(0 0 5px rgba(0,0,0,.35))` }} dangerouslySetInnerHTML={{ __html: svg(L, tag, 330, `${id}s`) }} />
      <div className="clan2-banner" dangerouslySetInnerHTML={{ __html: banner }} />
      <div className="clan2-patch" dangerouslySetInnerHTML={{ __html: patch }} />
      <div className="clan2-board" aria-label={board}>
        <div className="clan2-h">
          <span>{board}</span>
          <span>{score}</span>
        </div>
        {rows.map((n, i) => (
          <div key={i}>
            <span>
              {worn(style, tag)}
              {n}
            </span>
            <span>0</span>
          </div>
        ))}
      </div>
    </div>
  );
}

/** The logo on your players: a CT vest with the crest on its chest (or bare when off) */
function vest(raw: Logo, tag: string, on: boolean, rawId: string) {
  const L = safeLogo(raw);
  const id = safeId(rawId);
  const body = "M30 8h14c2 6 6 9 12 9s10-3 12-9h14l14 14-6 18-8-2v54H24V38l-8 2-6-18Z";
  return `<svg viewBox="0 0 112 104" width="64" height="60"><path d="${body}" fill="#4a5340" stroke="#1d2118" stroke-width="2.5"/><path d="M40 20h32v70H40z" fill="#3d4535"/><path d="M24 52h64M24 66h64" stroke="#2e3428" stroke-width="2"/>${on ? `<g transform="translate(43 26)">${svg(L, tag, 26, `${id}v`)}</g>` : ""}</svg>`;
}
