// Customize your site (mockup v6 03-site-customizer): everything site.rs set_custom keeps (theme,
// colors from the logo or your own, who poses in the banner or your own picture, title, slogan,
// the sidebar blocks and their order, your welcome post, logo avatars, the hit counter) and the
// Clan radio: your own MP3 (uploaded into the career's folder), autoplay (off by default), the
// volume and the "Lo-fi (2004 web radio)" effect (on by default), with a live preview.
import { useEffect, useMemo, useRef, useState, type ChangeEvent } from "react";
import { useT } from "../../../i18n";
import { BusyButton, useToast } from "../../../ui";
import type { TabProps } from "../tabProps";
import { siteFileUrl, useMoreAct } from "./api";
import { bannerImage, membersOf, NextMatchBlock, posesOf, ShoutBlock, SiteFoot, SiteNav, siteSlogan, siteTitle, type T } from "./ClanSite";
import { useGameBusy } from "./FragAmp";
import { openMore } from "./pages";
import { useSitePlayer } from "./sitePlayer";
import { Banner, Bolts, COUNTERS, Figure, logoColors, normCustom, THEME_COLORS, THEMES, themeStyle } from "./siteKit";
import type { SiteCustom } from "./types-site";
import "./site.css";

const MAX_IMAGE = 2 << 20;
const THEME_CARD: Record<string, string> = {
  camo: "radial-gradient(circle at 70% 30%,#fff3 0 3px,transparent 14px),linear-gradient(#3b4a2a,#050605)",
  chrome: "radial-gradient(circle at 70% 30%,#fff3 0 3px,transparent 14px),linear-gradient(#1e3350,#050605)",
  inferno: "radial-gradient(circle at 70% 30%,#fff3 0 3px,transparent 14px),linear-gradient(#4a1414,#050605)",
  plasma: "radial-gradient(circle at 70% 30%,#fff3 0 3px,transparent 14px),linear-gradient(#3a2a52,#050605)",
  desert: "radial-gradient(circle at 70% 30%,#fff3 0 3px,transparent 14px),linear-gradient(#4a3a1a,#050605)",
  carbon: "repeating-linear-gradient(45deg,#222 0 4px,#333 4px 8px)",
};

/** a picked file as base64 (what the siteFile action takes) */
function base64Of(f: File): Promise<string> {
  return new Promise((done, fail) => {
    const r = new FileReader();
    r.onload = () => done(String(r.result).replace(/^data:[^,]*,/, ""));
    r.onerror = () => fail(r.error);
    r.readAsDataURL(f);
  });
}

export default function SiteCustomizer({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const { act, busy } = useMoreAct(view, setView);
  const site = view.more?.site;
  const saved = useMemo(() => normCustom(site?.custom), [site?.custom]);
  const [d, setD] = useState<SiteCustom>(saved);
  // (an upload changes the saved file names: the draft takes them, the rest stays as edited)
  useEffect(() => setD((p) => ({ ...p, image: saved.image, music: { ...p.music, file: saved.music.file, title: saved.music.title } })), [saved.image, saved.music.file, saved.music.title]);
  const img = useRef<HTMLInputElement>(null);
  const mp3 = useRef<HTMLInputElement>(null);
  const busyGame = useGameBusy(view);
  const muted = site?.music.muted ?? false;
  const tryUrl = d.music.file && !muted && !busyGame ? siteFileUrl(view.career.id, d.music.file) : null;
  const tryIt = useSitePlayer(tryUrl, d.music.volume, d.music.lofi ?? true, d.music.mono ?? true);
  const tryStop = tryIt.stop;
  useEffect(() => {
    if (busyGame) tryStop();
  }, [busyGame, tryStop]);
  if (!site) return <section className="panel more-page" data-more="SiteCustomizer" />;
  const c = view.career;
  const dirty = JSON.stringify(d) !== JSON.stringify(saved);
  const set = (p: Partial<SiteCustom>) => setD((x) => ({ ...x, ...p }));
  const setMusic = (p: Partial<SiteCustom["music"]>) => setD((x) => ({ ...x, music: { ...x.music, ...p } }));
  const save = () => act({ do: "site", custom: d }, "more:site", t("moreSite.custom.saving"), () => toast(t("moreSite.custom.saved")));
  const maxMb = site.music.maxMb || 15;

  const upload = async (kind: "image" | "music", e: ChangeEvent<HTMLInputElement>) => {
    const f = e.target.files?.[0];
    e.target.value = "";
    if (!f) return;
    if (kind === "image" && f.size > MAX_IMAGE) return toast(t("moreSite.custom.imageTooBig"));
    if (kind === "music" && f.size > maxMb << 20) return toast(t("moreSite.custom.mp3TooBig", { mb: maxMb }));
    const data = await base64Of(f).catch(() => null);
    if (data === null) return toast(t("moreSite.custom.readFailed"));
    act({ do: "siteFile", kind, name: f.name, data }, `more:siteFile:${kind}`, t("moreSite.custom.uploading"));
  };
  const remove = (kind: "image" | "music") => act({ do: "siteFileRemove", kind }, `more:siteFileRemove:${kind}`, t("moreSite.custom.removing"));

  // colors: the logo's, then each theme's glow
  const logo = logoColors(c.clan);
  const swatches = [...new Set([...logo, ...Object.values(THEME_COLORS).map((x) => x[1])])];
  const pickColor = (col: string) => {
    const cur = d.fromLogo ? [] : d.colors;
    const next = cur.includes(col) ? cur.filter((x) => x !== col) : cur.length < 3 ? [...cur, col] : cur;
    set({ fromLogo: false, colors: next });
  };
  // poses: the site's current ones stay pressed until changed
  const shownPoses = posesOf(c, d).map((p) => p.id);
  const togglePose = (id: string) => {
    const cur = shownPoses;
    set({ poses: cur.includes(id) ? cur.filter((x) => x !== id) : cur.length < 5 ? [...cur, id] : cur });
  };
  const people = [...membersOf(c).map((p) => ({ id: p.id, name: p.name, gun: p.gun })), { id: "you", name: t("lineup.you"), gun: "ak47" }];
  // blocks (the radio has its own switch below: it stays in the order, out of the list)
  const listed = d.blocks.filter((b) => b.id !== "music");
  const move = (id: string, by: number) => {
    const i = listed.findIndex((b) => b.id === id);
    const j = i + by;
    if (i < 0 || j < 0 || j >= listed.length) return;
    const l = [...listed];
    [l[i], l[j]] = [l[j], l[i]];
    const music = d.blocks.find((b) => b.id === "music")!;
    const at = d.blocks.findIndex((b) => b.id === "music");
    l.splice(Math.min(at, l.length), 0, music);
    set({ blocks: l });
  };
  const setBlock = (id: string, on: boolean) => set({ blocks: d.blocks.map((b) => (b.id === id ? { ...b, on } : b)) });
  const setRadio = (on: boolean) => setD((x) => ({ ...x, music: { ...x.music, on }, blocks: x.blocks.map((b) => (b.id === "music" ? { ...b, on } : b)) }));
  const radio = d.music.on;

  return (
    <section className="ms more-page" data-more="SiteCustomizer">
      <header className="ms-hdr">
        <div>
          <h1>{t("moreSite.custom.title")}</h1>
          <p>{t("moreSite.custom.lead")}</p>
        </div>
        <div className="ms-row">
          <button type="button" className="btn" onClick={() => openMore(openTab as never, "m-site")}>{t("moreSite.custom.back")}</button>
          <button type="button" className="btn" disabled={!dirty} onClick={() => setD(saved)}>{t("moreSite.custom.undo")}</button>
          <BusyButton className="btn ms-go" busy={busy("more:site")} disabled={!dirty} label={t("moreSite.custom.save")} busyLabel={t("moreSite.custom.saving")} onClick={save} />
        </div>
      </header>
      <div className="ms-cz">
        <div className="ms-box">
          <h3>{t("moreSite.custom.theme")}</h3>
          <div className="ms-thm ms-mt8">
            {THEMES.map((th) => (
              <button key={th} type="button" className="btn" aria-pressed={d.theme === th} data-theme-pick={th} onClick={() => set({ theme: th })}>
                <i style={{ background: THEME_CARD[th], boxShadow: `inset 0 -3px 0 ${THEME_COLORS[th][1]}` }} />
                <span>{t(`moreSite.themes.${th}`)}</span>
              </button>
            ))}
          </div>

          <h3 className="mt">{t("moreSite.custom.colors")}</h3>
          <div className="ms-seg ms-mt8">
            <button type="button" className="btn" aria-pressed={d.fromLogo} onClick={() => set({ fromLogo: true })}>{t("moreSite.custom.fromLogo")}</button>
            <button type="button" className="btn" aria-pressed={!d.fromLogo} onClick={() => set({ fromLogo: false })}>{t("moreSite.custom.customColors")}</button>
          </div>
          <div className="ms-sw ms-mt8">
            {swatches.map((col) => {
              const i = d.fromLogo ? (logo.includes(col) ? -2 : -1) : d.colors.indexOf(col);
              return (
                <button key={col} type="button" className="btn" style={{ background: col }} aria-pressed={i !== -1} aria-label={col} title={col} onClick={() => pickColor(col)}>
                  {i >= 0 && <em>{i + 1}</em>}
                </button>
              );
            })}
          </div>
          <p className="ms-hint">{t(d.fromLogo ? "moreSite.custom.fromLogoHint" : "moreSite.custom.colorsHint")}</p>

          <h3 className="mt">{t("moreSite.custom.art")}</h3>
          <p className="ms-sm ms-dim">{t("moreSite.custom.artSub")}</p>
          <div className="ms-poses ms-mt8">
            {people.map((p) => (
              <button key={p.id} type="button" className="btn" aria-pressed={!d.image && shownPoses.includes(p.id)} disabled={!!d.image} data-pose={p.id} title={p.name} onClick={() => togglePose(p.id)}>
                <Figure id={p.id} game={c.game} gun={p.gun} w={110} h={150} />
                <small>{p.name}</small>
              </button>
            ))}
            <button type="button" className="btn up" aria-pressed={!!d.image} disabled={busy("more:siteFile:image")} onClick={() => img.current?.click()}>
              {busy("more:siteFile:image") ? (
                <span><span className="spinner" aria-hidden="true" />{t("moreSite.custom.uploading")}</span>
              ) : d.image ? (
                <img src={bannerImage(view, d)} alt={t("moreSite.custom.yourImage")} />
              ) : (
                <span>{t("moreSite.custom.upload")}</span>
              )}
            </button>
          </div>
          <input ref={img} type="file" accept="image/png,image/jpeg,image/gif" hidden data-upload="image" onChange={(e) => void upload("image", e)} />
          {d.image && (
            <div className="ms-mt8">
              <BusyButton className="btn" busy={busy("more:siteFileRemove:image")} label={t("moreSite.custom.removeImage")} busyLabel={t("moreSite.custom.removing")} onClick={() => remove("image")} />
            </div>
          )}

          <div className="ms-f2" style={{ marginTop: 18 }}>
            <label className="ms-fld">
              <span>{t("moreSite.custom.siteTitle")}</span>
              <input type="text" maxLength={32} value={d.title} placeholder={c.clan.name.toUpperCase()} onChange={(e) => set({ title: e.target.value })} />
            </label>
            <label className="ms-fld">
              <span>{t("moreSite.custom.slogan")}</span>
              <input type="text" maxLength={48} value={d.slogan} placeholder={siteSlogan(view, { ...d, slogan: "" }, t)} onChange={(e) => set({ slogan: e.target.value })} />
            </label>
          </div>

          <h3 className="mt">{t("moreSite.custom.blocks")}</h3>
          <ol className="ms-order ms-mt8">
            {listed.map((b, i) => (
              <li key={b.id} className={b.on ? "" : "off"} data-block-row={b.id}>
                <span className="h" aria-hidden="true">⋮⋮</span>
                {t(`moreSite.block.${b.id}`)}
                <span className="mv">
                  <button type="button" className="btn" disabled={i === 0} aria-label={t("moreSite.custom.up", { name: t(`moreSite.block.${b.id}`) })} onClick={() => move(b.id, -1)}>▲</button>
                  <button type="button" className="btn" disabled={i === listed.length - 1} aria-label={t("moreSite.custom.down", { name: t(`moreSite.block.${b.id}`) })} onClick={() => move(b.id, 1)}>▼</button>
                </span>
                <input type="checkbox" checked={b.on} aria-label={t(`moreSite.block.${b.id}`)} onChange={(e) => setBlock(b.id, e.target.checked)} />
              </li>
            ))}
          </ol>

          <h3 className="mt">{t("moreSite.custom.welcome")}</h3>
          <textarea className="ms-ta ms-mt8" maxLength={600} value={d.welcome} placeholder={t("moreSite.custom.welcomePh", { tag: c.clan.tag })} onChange={(e) => set({ welcome: e.target.value })} />

          <div className="ms-tgl" style={{ marginTop: 18 }}>
            <label data-opt="radio">
              <input type="checkbox" checked={radio} onChange={(e) => setRadio(e.target.checked)} />
              <b>{t("moreSite.custom.radio")}</b>
              <small>{t("moreSite.custom.radioSub")}</small>
            </label>
            <div className="ms-file">
              <BusyButton className="btn" busy={busy("more:siteFile:music")} label={t("moreSite.custom.pick")} busyLabel={t("moreSite.custom.uploading")} onClick={() => mp3.current?.click()} />
              <span className="name" data-mp3>{d.music.file ? (d.music.title || d.music.file) : t("moreSite.custom.noFile", { mb: maxMb })}</span>
              {d.music.file && (
                <>
                  <button type="button" className="btn" data-try data-state={tryIt.state} data-graph={tryIt.graph || undefined} disabled={!tryUrl} onClick={() => (tryIt.state === "playing" ? tryIt.stop() : tryIt.play(false))}>{tryIt.state === "playing" ? t("moreSite.custom.stopTry") : t("moreSite.custom.tryIt")}</button>
                  <BusyButton className="btn" busy={busy("more:siteFileRemove:music")} label={t("moreSite.custom.remove")} busyLabel={t("moreSite.custom.removing")} onClick={() => remove("music")} />
                </>
              )}
              {d.music.file && tryIt.state === "error" && <small className="ms-cant" role="status">{t("moreSite.custom.cantPlay")}</small>}
            </div>
            <input ref={mp3} type="file" accept="audio/mpeg,.mp3" hidden data-upload="music" onChange={(e) => void upload("music", e)} />
            <label className={`in${radio ? "" : " off"}`} data-opt="autoplay">
              <input type="checkbox" checked={d.music.autoplay} disabled={!radio} onChange={(e) => setMusic({ autoplay: e.target.checked })} />
              <b>{t("moreSite.custom.autoplay")}</b>
              <small>{t("moreSite.custom.autoplaySub")}</small>
            </label>
            <label className={`in${radio ? "" : " off"}`} data-opt="lofi">
              <input type="checkbox" checked={d.music.lofi ?? true} disabled={!radio} onChange={(e) => setMusic({ lofi: e.target.checked })} />
              <b>{t("moreSite.custom.lofi")}</b>
              <small>{t("moreSite.custom.lofiSub")}</small>
            </label>
            <label className={`in sub${radio && (d.music.lofi ?? true) ? "" : " off"}`} data-opt="mono">
              <input type="checkbox" checked={d.music.mono ?? true} disabled={!radio || !(d.music.lofi ?? true)} onChange={(e) => setMusic({ mono: e.target.checked })} />
              <b>{t("moreSite.custom.mono")}</b>
              <small>{t("moreSite.custom.monoSub")}</small>
            </label>
            <div className="ms-volrow">
              <span>{t("moreSite.custom.volume")}</span>
              <input type="range" min={0} max={100} value={d.music.volume} disabled={!radio} aria-label={t("moreSite.custom.volume")} onChange={(e) => setMusic({ volume: Number(e.target.value) })} />
              <span>{d.music.volume}</span>
            </div>
            {muted && <p className="ms-hint" style={{ paddingLeft: 12 }}>{t("moreSite.custom.mutedNote")}</p>}
            <label data-opt="avatars">
              <input type="checkbox" checked={d.logoAvatars} onChange={(e) => set({ logoAvatars: e.target.checked })} />
              <b>{t("moreSite.custom.avatars")}</b>
              <small>{t("moreSite.custom.avatarsSub")}</small>
            </label>
          </div>

          <h3 className="mt">{t("moreSite.custom.counter")}</h3>
          <div className="ms-seg ms-mt8">
            {COUNTERS.map((k) => (
              <button key={k} type="button" className="btn" aria-pressed={d.counter === k} data-counter-pick={k} onClick={() => set({ counter: k })}>{t(`moreSite.counters.${k}`)}</button>
            ))}
          </div>
        </div>

        <div className="ms-preview">
          <div className="ms-preview-lbl">{t("moreSite.custom.preview")}</div>
          <Preview view={view} setView={setView} openTab={openTab} d={d} t={t} />
          <p className="ms-hint">{t("moreSite.custom.logoNote")}</p>
        </div>
      </div>
    </section>
  );
}

function Preview({ view, setView, openTab, d, t }: TabProps & { d: SiteCustom; t: T }) {
  const c = view.career;
  return (
    <div className="ms-web" data-theme={d.theme} style={themeStyle(d, c.clan)} aria-label={t("moreSite.custom.preview")} data-preview>
      <div className="ms-wrap">
        <Bolts />
        <Banner clan={c.clan} game={c.game} title={siteTitle(c, d)} slogan={siteSlogan(view, d, t)} poses={posesOf(c, d)} image={bannerImage(view, d)} cable={false} />
        <div className="ms-noact" aria-hidden="true">
          <SiteNav page="home" go={() => undefined} t={t} items={["home", "forums", "roster", "matches", "demos"]} />
        </div>
        <div className="ms-cols two">
          <div className="ccol">
            <article className="ms-post">
              <h4>{t("moreSite.post.welcomeTitle", { tag: c.clan.tag })}</h4>
              <div className="meta">{t("moreSite.post.postedBy")} <a>{t("lineup.you")}</a></div>
              <div className="bd"><p>{d.welcome || t("moreSite.custom.welcomePh", { tag: c.clan.tag })}</p></div>
            </article>
          </div>
          <div className="rcol ms-noact" aria-hidden="true">
            {d.blocks.find((b) => b.id === "nextMatch")?.on && <NextMatchBlock view={view} openTab={openTab} t={t} short />}
            {d.blocks.find((b) => b.id === "shoutbox")?.on && <ShoutBlock view={view} setView={setView} t={t} preview />}
          </div>
        </div>
        <SiteFoot view={view} cu={d} t={t} short />
      </div>
    </div>
  );
}

