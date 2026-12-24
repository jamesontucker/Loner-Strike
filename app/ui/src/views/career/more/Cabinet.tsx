// Trophy cabinet (mockup v6 16, inside Clan): a lit glass cabinet with what the clan earned
// (looks.rs: LAN trophies, cups and rivalry plaques, earned looks), the Former members shelf
// (personal awards that left with their players), the unlocks list with progress (an engraving at
// 500 kills), jerseys and the server pack from the fund (do "buy"), and what rivals show.
// Art: original CSS/SVG. Earned looks become Skin Studio skins (FLAGS.skinStudio: "Make the
// skins", earnedSkins.ts), and the cabinet has a share card (FLAGS.share: trophy_cabinet).
import { useState, type ReactNode } from "react";
import { serverText, tr, useT } from "../../../i18n";
import { ShareButton } from "../../../share/ShareButton";
import { card } from "../../../share/cards";
import { crossGo } from "../../../hubs";
import { cabinetTrophies, clanRef, crestImages } from "../shareCards";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { Crest } from "../art";
import type { TabProps } from "../tabProps";
import { useMoreAct } from "./api";
import { localName } from "../Fund";
import { drawEarned, toDelete, toMake, type SkinPlan } from "./earnedSkins";
import { FLAGS } from "./flags";
import { Hdr, P, playerName } from "./peopleKit";

type Look = { id: string; kind: string; who?: string; args?: Record<string, unknown>; year?: number; season?: string; week?: number; gone?: boolean; nowAt?: string; nowAtName?: string };
type RivalLooks = { champion?: boolean; jersey?: boolean; sponsor?: string | null; personal?: Look[] };

const GUNS: Record<string, string> = { ak47: "AK", m4a1: "M4", awp: "AWP", mp5: "MP5", galil: "Galil", famas: "FAMAS", deagle: "Deagle", scout: "Scout", p90: "P90", sg552: "SG", aug: "AUG" };
const gunName = (g: unknown) => GUNS[String(g)] ?? String(g ?? "").toUpperCase();

/** The cabinet's art (one set per page): gradients, the trophies, a medal, a plaque, a rifle */
function Defs() {
  return (
    <svg width="0" height="0" style={{ position: "absolute" }} aria-hidden="true">
      <defs>
        <linearGradient id="mpcGold" x1="0" x2="1"><stop offset="0" stopColor="#7a5a18" /><stop offset=".22" stopColor="#f7e39a" /><stop offset=".42" stopColor="#d9a93a" /><stop offset=".7" stopColor="#8a6420" /><stop offset=".86" stopColor="#f0cf6a" /><stop offset="1" stopColor="#6a4a12" /></linearGradient>
        <linearGradient id="mpcSilver" x1="0" x2="1"><stop offset="0" stopColor="#5a5f66" /><stop offset=".22" stopColor="#f4f6f8" /><stop offset=".45" stopColor="#b8bec6" /><stop offset=".72" stopColor="#6a7078" /><stop offset=".88" stopColor="#dfe3e8" /><stop offset="1" stopColor="#4a4f56" /></linearGradient>
        <linearGradient id="mpcWood" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#5a3418" /><stop offset=".5" stopColor="#3a200e" /><stop offset="1" stopColor="#1e1006" /></linearGradient>
        <linearGradient id="mpcMarble" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#3a3d42" /><stop offset=".5" stopColor="#1a1c1f" /><stop offset="1" stopColor="#0a0b0c" /></linearGradient>
      </defs>
    </svg>
  );
}

/** A cup on a marble base (gold, or silver for a final) */
function Cup({ w, metal = "Gold" }: { w: number; metal?: "Gold" | "Silver" }) {
  const f = `url(#mpc${metal})`;
  return (
    <svg width={w} height={w * 1.5} viewBox="0 0 100 150" aria-hidden="true">
      <path d="M22 14c-16 0-18 30 6 36M78 14c16 0 18 30-6 36" fill="none" stroke={f} strokeWidth="6" />
      <path d="M20 8h60v18c0 26-14 40-30 42-16-2-30-16-30-42Z" fill={f} />
      <ellipse cx="50" cy="9" rx="30" ry="4" fill="#fff4c0" opacity=".7" />
      <path d="M30 16c0 22 6 34 12 38" stroke="#fffbe0" strokeWidth="3" fill="none" opacity=".55" />
      <path d="M44 68h12l4 22H40Z" fill={f} />
      <path d="M34 90h32v8H34Z" fill={f} />
      <path d="M24 98h52l4 34H20Z" fill="url(#mpcMarble)" />
      <path d="M24 98h52" stroke="#6a6f76" strokeWidth="1.5" />
      <rect x="34" y="108" width="32" height="12" rx="1" fill={f} />
      <rect x="18" y="132" width="64" height="8" fill="#0a0b0c" />
    </svg>
  );
}

/** The big LAN trophy: a star on top, a two-step wooden base with its plate */
function LanTrophy({ w, metal = "Gold", label }: { w: number; metal?: "Gold" | "Silver"; label: string }) {
  const f = `url(#mpc${metal})`;
  return (
    <svg width={w} height={(w * 210) / 130} viewBox="0 0 130 210" aria-hidden="true">
      <path d="M30 34c-24 0-26 44 8 52M100 34c24 0 26 44-8 52" fill="none" stroke={f} strokeWidth="8" />
      <path d="M26 24h78v28c0 38-20 58-39 60-19-2-39-22-39-60Z" fill={f} />
      <path d="M30 18h70l-4 8H34Z" fill={f} />
      <path d="M56 4l9-2 9 2-2 14H58Z" fill={f} />
      <path d="M65 0l3 7 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1Z" fill="#fff6c8" />
      <ellipse cx="65" cy="25" rx="38" ry="4" fill="#fff4c0" opacity=".7" />
      <path d="M38 34c0 32 8 52 18 58" stroke="#fffbe0" strokeWidth="4" fill="none" opacity=".55" />
      <path d="M58 112h14l6 30H52Z" fill={f} />
      <path d="M44 142h42v10H44Z" fill={f} />
      <path d="M32 152h66l6 22H26Z" fill="url(#mpcWood)" />
      <path d="M20 174h90l6 26H14Z" fill="url(#mpcWood)" />
      <path d="M32 152h66M20 174h90" stroke="#8a5a30" strokeWidth="1.5" />
      <rect x="42" y="180" width="46" height="14" rx="1" fill={f} />
      <text x="65" y="190" textAnchor="middle" fontFamily="Verdana" fontSize="4.6" fontWeight="bold" fill="#3a2a08">{label}</text>
    </svg>
  );
}

function Medal({ w }: { w: number }) {
  return (
    <svg width={w} height={(w * 120) / 70} viewBox="0 0 70 120" aria-hidden="true">
      <path d="M14 0h18l10 46H24Z" fill="#1d3466" />
      <path d="M38 0h18L46 46H28Z" fill="#8b2a22" />
      <path d="M20 0h4l10 46h-4ZM44 0h4L40 46h-4Z" fill="#d9cf8d" />
      <circle cx="35" cy="78" r="28" fill="url(#mpcGold)" />
      <circle cx="35" cy="78" r="21" fill="none" stroke="#7a5a18" strokeWidth="2" />
      <path d="M35 62l5 10 11 1-8 7 3 11-11-6-11 6 3-11-8-7 11-1Z" fill="#fff0b0" />
      <ellipse cx="26" cy="66" rx="9" ry="5" fill="#fff" opacity=".35" transform="rotate(-30 26 66)" />
    </svg>
  );
}

/** A wooden plaque with a silver plate (rivalry milestones) */
function Plaque({ top, name }: { top: string; name: string }) {
  return (
    <svg width="104" height="94" viewBox="0 0 110 100" aria-hidden="true">
      <path d="M8 6h94v64L55 96 8 70Z" fill="url(#mpcWood)" stroke="#8a5a30" strokeWidth="2" />
      <path d="M18 16h74v46L55 84 18 62Z" fill="none" stroke="#2a1608" strokeWidth="2" />
      <rect x="24" y="26" width="62" height="24" rx="2" fill="url(#mpcSilver)" />
      <circle cx="16" cy="12" r="2.5" fill="url(#mpcGold)" />
      <circle cx="94" cy="12" r="2.5" fill="url(#mpcGold)" />
      <text x="55" y="35" textAnchor="middle" fontFamily="Verdana" fontSize="5.5" fontWeight="bold" fill="#222">{top}</text>
      <text x="55" y="44" textAnchor="middle" fontFamily="Verdana" fontSize={name.length > 14 ? 5 : 6.5} fontWeight="bold" fill="#222">{name.toUpperCase().slice(0, 22)}</text>
    </svg>
  );
}

/** A rifle on its stand; engraved: the owner's name in gold along the side */
function Rifle({ w, text, dim }: { w: number; text?: string; dim?: boolean }) {
  return (
    <svg width={w} height={(w * 60) / 220} viewBox="0 0 220 60" aria-hidden="true" style={dim ? { opacity: 0.8 } : { filter: "drop-shadow(0 0 6px rgba(255,220,140,.35))" }}>
      <path d="M4 26h96l8-6h50l4 6h30l8 4v8H160l-6 4h-20l-6 18h-14l4-18H96l-10 10H54l2-10H4Z" fill="#3a3a36" />
      <path d="M110 30l-6 26h12l6-26Z" fill="#6b4a2a" />
      <path d="M4 26h40v10H4Z" fill="#6b4a2a" />
      <path d="M156 34h12l-2 22h-12Z" fill="#2b2b28" />
      {text && <text x="62" y="41" fontFamily="Georgia" fontSize="9" fill="#f0cf6a" fontStyle="italic">{text}</text>}
    </svg>
  );
}

/** A sticker-style decal or patch */
function Patch({ text, color = "#e9b872", round }: { text: string; color?: string; round?: boolean }) {
  return (
    <svg width="64" height="64" viewBox="0 0 64 64" aria-hidden="true">
      {round ? <circle cx="32" cy="32" r="28" fill="#1c2017" stroke={color} strokeWidth="4" /> : <path d="M32 4 60 32 32 60 4 32Z" fill="#1c2017" stroke={color} strokeWidth="4" />}
      <text x="32" y="37" textAnchor="middle" fontFamily="Verdana" fontSize={text.length > 4 ? 9 : 13} fontWeight="bold" fill={color}>{text}</text>
    </svg>
  );
}

function ServerBox() {
  return (
    <svg width="60" height="64" viewBox="0 0 60 64" aria-hidden="true">
      <rect x="10" y="4" width="40" height="56" fill="#2b2b28" stroke="#6b6b62" strokeWidth="2" />
      <path d="M16 14h28M16 22h28M16 30h28" stroke="#6b6b62" strokeWidth="3" />
      <circle cx="20" cy="48" r="3" fill="#c3d49b" />
      <circle cx="30" cy="48" r="3" fill="#e9b872" />
    </svg>
  );
}

function Fig({ art, title, sub, lock }: { art: ReactNode; title: string; sub?: string; lock?: boolean }) {
  return (
    <figure className={lock ? "lock" : ""} data-trophy>
      {art}
      <figcaption>{title}{sub && <small>{sub}</small>}</figcaption>
    </figure>
  );
}

export default function Cabinet({ view, setView }: TabProps) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { act, busy } = useMoreAct(view, setView);
  const [drawing, setDrawing] = useState(false);
  const c = view.career;
  const m = view.more;
  if (!m) return <section className="mp mp-box mp-off" data-more="Cabinet">{t(P("notHere"))}</section>;
  const lk = m.looks;
  const all = lk.unlocks as Look[];
  const live = all.filter((l) => !l.gone);
  const of = (kind: string) => live.filter((l) => l.kind === kind);
  const when = (l: Look) => (l.season && l.year ? `${t(`seasons.${l.season.toLowerCase()}`)} ${l.year}` : "");
  const name = (id?: string) => (id ? playerName(c, id) : "");
  const sponsorName = (w: unknown) => localName(P("cab.sponsors"), String(w));
  // (any script: a regional name may be Korean, Russian ... rep.rs local_names)
  const initials = (w: unknown) => Array.from(sponsorName(w).split(/\s+/).map((x) => Array.from(x.replace(/[^\p{L}\p{N}]/gu, ""))[0] ?? "").join("").toLocaleUpperCase()).slice(0, 4).join("");
  const has = (id: string) => live.some((l) => l.id === id);
  const jerseys = has("jerseys") || lk.jerseysFree;
  const pack = has("serverPack");
  // (a trophy's name on the share card)
  const trophyName = (l: Look) => {
    switch (l.kind) {
      case "lan_gold":
      case "lan_silver":
        return String(l.args?.name ?? t(P("cab.lanName")));
      case "mvp_trim":
        return t(P("cab.mvp"), { name: name(l.who) });
      case "gun_engrave":
        return t(P("cab.engraved"), { name: String(l.args?.name ?? name(l.who)), gun: gunName(l.args?.gun) });
      case "clutch_decal":
        return t(P("cab.clutch"), { name: name(l.who) });
      default:
        return l.args?.kind === "cup" || l.args?.kind === "cupFinal" ? String(l.args?.name ?? "") : `${t(P("cab.milestone"))}: ${String(l.args?.vsName ?? "")}`;
    }
  };
  // the earned looks still to make into Skin Studio skins (or to delete: gone)
  const plan = (lk.skins ?? []) as SkinPlan[];
  const pendingSkins = toMake(plan).length + toDelete(plan).length;
  const makeSkins = async () => {
    setDrawing(true);
    let made: Awaited<ReturnType<typeof drawEarned>>;
    try {
      made = await drawEarned(plan, c.clan);
    } catch {
      setDrawing(false);
      return toast(t(P("cab.skinsFailed")), true);
    }
    setDrawing(false);
    act({ do: "skins", made }, "more:skins", t(P("cab.making")), (r) => {
      const d = (r.did ?? {}) as { made?: number; deleted?: number; failed?: { error?: string }[] };
      if (d.failed?.length) toast(t(P("cab.skinsSome"), { n: d.failed.length, why: serverText(d.failed[0]) }), true);
      else toast(t(P("cab.skinsDone"), { n: d.made ?? 0 }));
    });
  };
  const buy = async (what: "jerseys" | "serverPack", cost: number) => {
    if (!(await ask(t(P(`cab.confirm.${what}`), { cost }), { ok: t(P("gear.buyOk"), { cost }) }))) return;
    act({ do: "buy", what }, `more:buy:${what}`, t(P("buying")));
  };

  // the shelves
  const lans = [...of("lan_gold"), ...of("lan_silver")];
  const trophies = of("trophy");
  const cups = trophies.filter((l) => l.args?.kind === "cup" || l.args?.kind === "cupFinal");
  const plaques = trophies.filter((l) => l.args?.kind !== "cup" && l.args?.kind !== "cupFinal");
  const cupNow = m.cups.cup && m.cups.cup.state === "on" ? m.cups.cup : null;
  const engr = of("gun_engrave");
  const clutch = of("clutch_decal");
  const mvps = of("mvp_trim");
  const sponsors = of("sponsor_patch");
  const former = lk.former as Look[];
  // (a gun already engraved isn't "0 / 500" again)
  const progress = [...lk.progress].filter((p) => !engr.some((l) => l.who === p.who && (l.args?.gun ?? p.gun) === p.gun)).sort((a, b) => b.kills - a.kills).slice(0, 2);
  const rivals = [...m.rivalry.rivals].sort((a, b) => b.heat - a.heat).slice(0, 2);
  const rivalLine = (clan: string) => {
    const r = (lk.rivals.find((x) => x.clan === clan)?.looks ?? {}) as RivalLooks;
    const parts: string[] = [];
    if (r.champion) parts.push(t(P("cab.rival.champion")));
    if (r.sponsor) parts.push(t(P("cab.rival.sponsor"), { who: sponsorName(r.sponsor) }));
    if (r.jersey) parts.push(t(P("cab.rival.jersey")));
    for (const p of r.personal ?? []) parts.push(t(P(`cab.rival.personal.${p.kind}`), { name: String(p.args?.name ?? name(p.who)), gun: gunName(p.args?.gun) }));
    const text = parts.length ? parts.join(", ") + "." : "";
    return r.champion || (r.personal ?? []).length ? text : `${text}${text ? " " : ""}${t(P("cab.rival.empty"))}`;
  };

  return (
    <div className="mp mp-cabinet" data-more="Cabinet">
      <Defs />
      <Hdr title={t(P("cab.title"))} sub={t(P(FLAGS.skinStudio ? "cab.subSkins" : "cab.sub"))}>
        {FLAGS.share && <ShareButton card={async () => card("trophy_cabinet", { clan: clanRef(c.clan), trophies: cabinetTrophies(live, (l) => trophyName(l as Look)), stats: [[t(P("cab.u.earnedCount")), live.length]] }, { images: await crestImages(c.clan) })} />}
      </Hdr>
      <div className="mp-g2">
        <div className="mp-cab">
          <div className="inner">
            <span className="lamp" style={{ left: "18%" }} />
            <span className="lamp" style={{ left: "50%" }} />
            <span className="lamp" style={{ left: "82%" }} />
            <h3>{t(P("cab.lan"))}</h3>
            <div className="mp-glass" data-shelf="lan">
              {lans.map((l) => (
                <Fig key={l.id} art={<LanTrophy w={130} metal={l.kind === "lan_gold" ? "Gold" : "Silver"} label={t(P(l.kind === "lan_gold" ? "cab.lanPlate" : "cab.lanPlate2"))} />} title={String(l.args?.name ?? t(P("cab.lanName")))} sub={`${t(P(l.kind === "lan_gold" ? "cab.champions" : "cab.finalists"))}, ${when(l)}`} />
              ))}
              {!lans.length && <Fig lock art={<LanTrophy w={110} label={t(P("cab.lanPlate"))} />} title={t(P("cab.lanGoal"))} sub={t(P("cab.lanGoalSub"))} />}
            </div>
            <h3>{t(P("cab.cups"))}</h3>
            <div className="mp-glass" data-shelf="cups">
              {cups.map((l) => (
                <Fig key={l.id} art={<Cup w={80} metal={l.args?.kind === "cup" ? "Gold" : "Silver"} />} title={String(l.args?.name ?? "")} sub={`${t(P(l.args?.kind === "cup" ? "cab.champions" : "cab.runnerUp"))}, ${when(l)}`} />
              ))}
              {plaques.map((l) => (
                <Fig key={l.id} art={<Plaque top={t(P(`cab.plaques.${String(l.args?.kind)}`))} name={String(l.args?.vsName ?? "")} />} title={t(P("cab.milestone"))} sub={l.week ? `${when(l)}, ${t(P("cab.weekN"), { week: l.week })}` : when(l)} />
              ))}
              {cupNow && <Fig lock art={<Cup w={80} />} title={cupNow.name} sub={t(P("cab.inCup"))} />}
              {!cups.length && !plaques.length && !cupNow && <Fig lock art={<Cup w={80} />} title={t(P("cab.cupGoal"))} sub={t(P("cab.cupGoalSub"))} />}
            </div>
            <h3>{t(P("cab.looks"))}</h3>
            <div className="mp-glass" data-shelf="looks">
              {engr.map((l) => (
                <Fig key={l.id} art={<Rifle w={170} text={`${String(l.args?.name ?? name(l.who))} · ${String(l.args?.kills ?? 500)}`} />} title={t(P("cab.engraved"), { name: String(l.args?.name ?? name(l.who)), gun: gunName(l.args?.gun) })} sub={t(P("cab.engravedSub"), { n: Number(l.args?.kills ?? 500) })} />
              ))}
              {jerseys && <Fig art={<Crest clan={c.clan} size={60} />} title={t(P("cab.jersey"))} sub={has("jerseys") ? t(P("cab.jerseyBought"), { cost: lk.jerseys }) : t(P("cab.jerseyFree"))} />}
              {sponsors.map((l) => <Fig key={l.id} art={<Patch round text={initials(l.args?.who)} />} title={t(P("cab.sponsorPatch"), { who: sponsorName(l.args?.who) })} sub={t(P(`cab.sizes.${String(l.args?.size ?? "small")}`))} />)}
              {clutch.map((l) => <Fig key={l.id} art={<Patch text={`1v${Number(l.args?.vs ?? 3)}`} />} title={t(P("cab.clutch"), { name: name(l.who) })} sub={t(P("cab.clutchSub"), { gun: gunName(l.args?.gun) })} />)}
              {mvps.map((l) => <Fig key={l.id} art={<Medal w={70} />} title={t(P("cab.mvp"), { name: name(l.who) })} sub={when(l)} />)}
              {pack && <Fig art={<ServerBox />} title={t(P("cab.pack"))} sub={t(P("cab.packSub"))} />}
              {!mvps.length && <Fig lock art={<Medal w={70} />} title={t(P("cab.mvpGoal"))} sub={t(P("cab.mvpGoalSub"))} />}
            </div>
            <h3 className="small">{t(P("cab.former"))}</h3>
            <div className="mp-glass slim" data-shelf="former">
              {former.map((l) => (
                <Fig
                  key={l.id}
                  art={l.kind === "gun_engrave" ? <Rifle w={120} dim /> : l.kind === "mvp_trim" ? <Medal w={40} /> : <Patch text={`1v${Number(l.args?.vs ?? 3)}`} />}
                  title={t(P(`cab.formerItem.${l.kind}`), { name: String(l.args?.name ?? name(l.who)), gun: gunName(l.args?.gun) })}
                  sub={l.nowAtName ? t(P("cab.tookIt"), { clan: l.nowAtName, when: when(l) }) : t(P("cab.leftCareer"))}
                />
              ))}
              {!former.length && <p className="empty">{t(P("cab.noFormer"))}</p>}
            </div>
            <div style={{ height: 16 }} />
          </div>
        </div>
        <div>
          <section className="mp-box">
            <h2>{t(P("cab.unlocks"))}</h2>
            <ul className="mp-unl">
              <li className={jerseys ? "" : "lk"} data-unlock="jerseys">
                <span className="ic"><Crest clan={c.clan} size={30} /></span>
                <span><b>{t(P("cab.u.jerseys"))}</b><small>{lk.jerseysFree && !has("jerseys") ? t(P("cab.u.jerseysFree")) : t(P("cab.u.jerseysText"))}</small></span>
                {jerseys ? <span className="mp-tag ok">{t(P("cab.worn"))}</span> : <BusyButton className="btn" busy={busy("more:buy:jerseys")} label={t(P("cab.buyFor"), { cost: lk.jerseys })} busyLabel={t(P("buying"))} disabled={c.fund < lk.jerseys} title={c.fund < lk.jerseys ? t(P("fundShort")) : undefined} onClick={() => buy("jerseys", lk.jerseys)} />}
              </li>
              {(all.filter((l) => l.kind === "sponsor_patch")).map((l) => (
                <li key={l.id} className={l.gone ? "lk" : ""}>
                  <span className="ic" style={{ font: "700 10px var(--mono)", color: "#e9b872" }}>{initials(l.args?.who)}</span>
                  <span><b>{t(P("cab.sponsorPatch"), { who: sponsorName(l.args?.who) })}</b><small>{t(P("cab.u.sponsorText"))}</small></span>
                  <span className={`mp-tag ${l.gone ? "bad" : "ok"}`}>{t(P(l.gone ? "cab.gone" : "cab.worn"))}</span>
                </li>
              ))}
              {engr.map((l) => (
                <li key={l.id}>
                  <span className="ic">✎</span>
                  <span><b>{t(P("cab.u.engraved"), { name: String(l.args?.name ?? name(l.who)), gun: gunName(l.args?.gun) })}</b><small>{t(P("cab.u.engravedText"), { n: Number(l.args?.kills ?? 500) })}</small></span>
                  <span className="mp-tag ok">{t(P("cab.earned"))}</span>
                </li>
              ))}
              {progress.map((p) => (
                <li key={`${p.who}-${p.gun}`} className="lk" data-progress={p.who}>
                  <span className="ic">✎</span>
                  <span><b>{t(P("cab.u.engraved"), { name: name(p.who), gun: gunName(p.gun) })}</b><small>{t(P("cab.u.engravedText"), { n: p.need })}</small></span>
                  <span className="pg">{p.kills} / {p.need}</span>
                </li>
              ))}
              {clutch.map((l) => (
                <li key={l.id}>
                  <span className="ic">◆</span>
                  <span><b>{t(P("cab.clutch"), { name: name(l.who) })}</b><small>{t(P("cab.u.clutchText"), { vs: Number(l.args?.vs ?? 3), gun: gunName(l.args?.gun) })}</small></span>
                  <span className="mp-tag ok">{t(P("cab.earned"))}</span>
                </li>
              ))}
              {mvps.map((l) => (
                <li key={l.id}>
                  <span className="ic">★</span>
                  <span><b>{t(P("cab.mvp"), { name: name(l.who) })}</b><small>{t(P("cab.mvpGoalSub"))}</small></span>
                  <span className="mp-tag ok">{t(P("cab.earned"))}</span>
                </li>
              ))}
              <li className="lk">
                <span className="ic">ⓘ</span>
                <span><b>{t(P("cab.u.personal"))}</b><small>{t(P("cab.u.personalText"))}</small></span>
              </li>
              <li className={pack ? "" : "lk"} data-unlock="serverPack">
                <span className="ic">▣</span>
                <span><b>{t(P("cab.u.pack"))}</b><small>{t(P("cab.u.packText"), { cost: lk.serverPack })}</small></span>
                {pack ? <span className="mp-tag ok">{t(P("cab.onServer"))}</span> : <BusyButton className="btn" busy={busy("more:buy:serverPack")} label={t(P("cab.buyFor"), { cost: lk.serverPack })} busyLabel={t(P("buying"))} disabled={c.fund < lk.serverPack} title={c.fund < lk.serverPack ? t(P("fundShort")) : undefined} onClick={() => buy("serverPack", lk.serverPack)} />}
              </li>
              {!FLAGS.skinStudio && (
                <li className="lk" data-skin-studio="later">
                  <span className="ic">◌</span>
                  <span><b>{t(P("cab.u.skins"))}</b><small>{t(P("cab.u.skinsText"))}</small></span>
                </li>
              )}
              {FLAGS.skinStudio && (
                <li data-skin-studio="on">
                  <span className="ic">◌</span>
                  <span><b>{t(P("cab.u.skins"))}</b><small>{pendingSkins ? t(P("cab.u.skinsToMake"), { n: pendingSkins }) : t(P("cab.u.skinsMade"))}</small></span>
                  <span className="mp-row-btns">
                    {pendingSkins > 0 && <BusyButton className="btn" busy={drawing || busy("more:skins")} label={t(P("cab.makeSkins"))} busyLabel={t(P("cab.making"))} onClick={() => void makeSkins()} />}
                    <button type="button" className="btn" onClick={() => void crossGo("tools:skins", null, { key: "career", label: `${tr("nav:hub.career")} · ${c.clan.name}` })}>{t(P("cab.openSkins"))}</button>
                  </span>
                </li>
              )}
            </ul>
          </section>
          <section className="mp-box mp-mt">
            <h2>{t(P("cab.rivals"))}</h2>
            {rivals.length ? (
              <div className="mp-rivl">
                {rivals.map((r) => {
                  const o = c.others.find((x) => x.id === r.clan);
                  return (
                    <div key={r.clan} className="mp-offer" data-rival={r.clan}>
                      <b>{o && <Crest clan={o} size={20} />} {r.name}</b>
                      <span className="mp-sm">{rivalLine(r.clan)}</span>
                    </div>
                  );
                })}
              </div>
            ) : (
              <p className="mp-dim">{t(P("cab.noRivals"))}</p>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}

/** One earned look's picture for the after-the-match page (feel/AfterMatch.tsx): the engraved
 *  rifle, the clutch decal, the MVP medal, a LAN trophy or a cup */
export function LookPreview({ kind, args, name }: { kind: string; args?: Record<string, unknown>; name: string }) {
  const art =
    kind === "gun_engrave" ? <Rifle w={160} text={name} /> : kind === "mvp_trim" ? <Medal w={44} /> : kind === "clutch_decal" ? <Patch text={`1v${Number(args?.vs ?? 3)}`} /> : kind === "lan_gold" || kind === "lan_silver" ? <LanTrophy w={44} metal={kind === "lan_gold" ? "Gold" : "Silver"} label="" /> : kind === "trophy" ? <Cup w={40} /> : <Patch text="NEW" round />;
  return (
    <span className="feel-look" aria-hidden="true">
      <Defs />
      {art}
    </span>
  );
}
