// The overlay page (mockup v5 18-21): how the overlay looks over a normal game and over a Career
// match, as a window on top, the in-game menu and the phone; and the overlay's settings, which are
// the whole app's. The panel drawn over the picture is the overlay window's own (OverlayPanel),
// with made-up numbers; the picture is a drawing (no game screenshots in the app).
import { useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { getJsonAt, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { queryClient } from "../../queries";
import { useT, Trans } from "../../i18n";
import { useToast } from "../../ui";
import { BOT_STYLES } from "../../games";
import { modeNameOf } from "../../gameText";
import type { PhoneInfo } from "../../types";
import { GameMenu, OverlayPanel, PhoneView, type OvCareer, type OvModel } from "../overlay/OverlayPanel";
import { feelModel } from "../overlay/LiveOverlay";
import type { T } from "../../i18n";
import type { View } from "./types";

/** The preview's game feel: tonight's real numbers when a night is on, else a sample of what the
 *  career's settings show (HLTV viewers, a coach's goal) */
function feelPreview(view: View, t: T): Pick<OvCareer, "hltv" | "goals"> {
  if (view.feel?.tonight?.plan) return feelModel(view, []);
  const row = (id: string) => view.feel?.rows.find((r) => r.id === id)?.value ?? "off";
  return {
    hltv: row("hltv") !== "off" ? { count: 912, up: true, samples: [420, 610, 580, 760, 912] } : null,
    goals: row("contracts") !== "off" ? [{ text: t("gameFeel.overlay.sampleGoal"), why: t("gameFeel.overlay.sampleWhy"), count: 1, target: 3, done: false }] : [],
  };
}
import type { TabProps } from "./tabProps";
import "./overlaytab.css";

type Ctx = "play" | "career";
type How = "win" | "menu" | "phone";
type OvSettings = { borderless: boolean; menu: boolean };
const OVS = ["overlaySettings"];
const PHONE = ["appPhone"];

/** The game, drawn: a wall, a crate, two players, the HUD (original art, no game files) */
function GameArt() {
  return (
    <svg className="ovart" viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <defs>
        <pattern id="ovbrick" width="120" height="60" patternUnits="userSpaceOnUse">
          <rect width="120" height="60" fill="#8d8a62" />
          <path d="M0 0h120M0 30h120M0 60h120M60 0v30M0 30v30M120 30v30" stroke="#5f5d3f" strokeWidth="4" />
          <rect x="6" y="5" width="48" height="20" fill="#9a976d" opacity=".5" />
          <rect x="66" y="35" width="48" height="20" fill="#7f7c56" opacity=".55" />
        </pattern>
        <linearGradient id="ovfloor" x1="0" y1="0" x2="0" y2="1">
          <stop offset="0" stopColor="#6e6446" />
          <stop offset="1" stopColor="#3f3826" />
        </linearGradient>
        <radialGradient id="ovlamp" cx=".5" cy=".38" r=".6">
          <stop offset="0" stopColor="#fff6c8" stopOpacity=".35" />
          <stop offset="1" stopColor="#000" stopOpacity="0" />
        </radialGradient>
      </defs>
      <rect width="1600" height="900" fill="url(#ovbrick)" />
      <rect width="1600" height="110" fill="#2b2b1d" />
      <rect y="100" width="1600" height="24" fill="#1d1d14" />
      <rect y="700" width="1600" height="200" fill="url(#ovfloor)" />
      <rect y="694" width="1600" height="10" fill="#3a3524" />
      {/* a crate */}
      <g transform="translate(70 520)">
        <rect width="300" height="260" fill="#6b4a2b" />
        <rect width="300" height="260" fill="none" stroke="#4a3119" strokeWidth="16" />
        <path d="M0 0L300 260M300 0L0 260" stroke="#4a3119" strokeWidth="14" />
      </g>
      {/* two players: a T (tan) and a CT (blue), plain shapes */}
      <g transform="translate(560 360)">
        <ellipse cx="90" cy="560" rx="150" ry="18" fill="#000" opacity=".3" />
        <path d="M30 230q60-40 120 0l30 220-30 110H40L0 450Z" fill="#6d5a3c" />
        <rect x="45" y="430" width="44" height="140" fill="#4b3d29" />
        <rect x="100" y="430" width="44" height="140" fill="#4b3d29" />
        <circle cx="90" cy="170" r="52" fill="#a07b5a" />
        <path d="M36 150q54-70 108 0v-16q-54-50-108 0Z" fill="#2d2a22" />
        <rect x="-120" y="300" width="300" height="22" rx="6" fill="#3d4a2c" transform="rotate(-14 30 311)" />
      </g>
      <g transform="translate(900 340)">
        <ellipse cx="90" cy="580" rx="150" ry="18" fill="#000" opacity=".3" />
        <path d="M25 240q65-44 130 0l32 230-32 110H35L-5 470Z" fill="#2f4157" />
        <rect x="45" y="450" width="44" height="140" fill="#24303f" />
        <rect x="100" y="450" width="44" height="140" fill="#24303f" />
        <circle cx="90" cy="178" r="54" fill="#3b4250" />
        <path d="M34 168q56-80 112 0v-26q-56-58-112 0Z" fill="#717a6a" />
        <rect x="40" y="168" width="100" height="22" fill="#1b1f26" />
        <rect x="20" y="330" width="230" height="22" rx="6" fill="#232323" transform="rotate(12 135 341)" />
      </g>
      <rect width="1600" height="900" fill="url(#ovlamp)" />
    </svg>
  );
}

export default function OverlayTab({ view }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const [ctx, setCtx] = useState<Ctx>("play");
  const [how, setHow] = useState<How>("win");
  // the preview's own numbers (its buttons change them here only)
  const [diff, setDiff] = useState(2);
  const [bots, setBots] = useState(9);
  const [style, setStyle] = useState("1");
  const c = view.career;
  const next = c.nights.find((n) => n.kind === "match" && n.state !== "done") ?? c.nights.find((n) => n.kind === "match");
  const foe = c.others.find((o) => o.id === next?.vs) ?? c.others[0];
  const mine = c.players.filter((p) => p.clan === c.clan.id);
  const caller = view.role?.caller && view.role.caller !== "you" ? c.players.find((p) => p.id === view.role!.caller)?.name ?? "" : "";
  const callerName = caller || mine.find((p) => p.id !== "you")?.name || "";
  const away = c.others.filter((o) => o.id !== foe?.id);
  const k = (s: string) => `overlay2.${s}`;

  const m: OvModel = {
    online: true,
    mode: modeNameOf("classic"),
    modes: [{ id: "classic", name: modeNameOf("classic") }],
    map: "de_dust2",
    maps: ["de_dust2", "de_inferno", "de_nuke"],
    nextmap: "de_inferno",
    difficulty: diff,
    bots,
    maxBots: 31,
    style,
    styles: BOT_STYLES.length ? BOT_STYLES : [["0", "Pub server"]],
    botList: [
      { uid: 1, name: "Fudge", kills: 12 },
      { uid: 2, name: "Kevin", kills: 3 },
      { uid: 3, name: "xX_sn1per_Xx", kills: 9 },
      { uid: 4, name: "grandpa_joe", kills: 7 },
    ],
    career:
      ctx === "career"
        ? {
            us: c.clan,
            them: foe ?? { name: "?", tag: "?" },
            score: [9, 7],
            round: 17,
            half: 2,
            side: "T",
            caller,
            plan: "Fake A, go B",
            pos: view.role?.pos ? t(`lineup.pos.${view.role.pos}`) : t("lineup.pos.anchor"),
            pauses: 1,
            elsewhere: away.length >= 2 ? [{ a: away[0].name, b: away[1].name, score: [11, 9], bots: true }] : [],
            waiting: view.waiting || 2,
            map: next?.map ?? "de_dust2",
            ...feelPreview(view, t),
          }
        : null,
  };
  if (ctx === "career") m.botList = mine.filter((p) => p.id !== "you").slice(0, 4).map((p, i) => ({ uid: i + 1, name: p.name, kills: [14, 11, 6, 9][i] }));
  const preview = (what: string) => toast(t(k("preview"), { what }));
  const panel = (
    <OverlayPanel
      key={ctx}
      m={m}
      a={{
        busy: () => false,
        mode: () => preview(t(k("panel.switch")).replace("…", "")),
        map: () => preview(t(k("panel.changeMap"))),
        difficulty: setDiff,
        bots: (n) => setBots(n),
        style: setStyle,
        kick: (_, name) => preview(t(k("panel.kick")) + " " + name),
        order: (o) => preview(t(k(`panel.orders.${o}`))),
        vote: () => preview(t(k("panel.vote"))),
        timeout: () => preview(t(k("panel.timeoutPlain"))),
      }}
      callBox={() => <p className="ovnote">{t(k("panel.suggest"))}</p>}
    />
  );

  // the overlay's settings, the whole app's
  const ovs = useQuery({ queryKey: OVS, queryFn: ({ signal }) => getJsonAt<OvSettings>("/api/app/overlay/settings", null, signal), enabled: ON_THIS_COMPUTER });
  const phone = useQuery({ queryKey: PHONE, queryFn: ({ signal }) => getJsonAt<PhoneInfo>("/api/app/phone", null, signal), staleTime: 300000, enabled: ON_THIS_COMPUTER });
  const setOv = (what: keyof OvSettings, on: boolean) =>
    run(`overlay:set:${what}`, async () => {
      const r = await postJson<OvSettings & { error?: string }>("/api/app/overlay/settings", { [what]: on }).catch(() => ({ error: t("errors.unreachable") }) as { error: string });
      if ("error" in r && r.error) return toast(r.error, true);
      queryClient.setQueryData(OVS, r);
    }, t(k("saving")));
  const setPhone = (on: boolean) =>
    run("overlay:set:phone", async () => {
      const r = await postJson<PhoneInfo>("/api/app/phone", { enabled: on }).catch(() => null);
      if (!r) return toast(t("errors.unreachable"), true);
      queryClient.setQueryData(PHONE, r);
      if (r.error) toast(r.error, true);
    }, t(k("saving")));
  const openKey = "overlay:open";
  const openOverlay = () =>
    run(openKey, async () => {
      const r = await postJson<{ ok: boolean; open?: boolean; error?: string }>("/api/app/overlay", { on: true }).catch(() => ({ ok: false, error: t("errors.unreachable") }));
      if (!r.ok) toast(r.error || t("errors.unreachable"), true);
    }, t(k("opening")));

  const tog = (id: string, on: boolean | undefined, label: string, sub: string, set: (v: boolean) => void, disabled = false) => {
    const saving = busy(`overlay:set:${id}`);
    return (
      <button type="button" className="ck" aria-pressed={!!on} aria-busy={saving || undefined} disabled={disabled || saving || on === undefined} onClick={() => set(!on)}>
        <span className="bx" aria-hidden="true">{saving && <span className="spinner" />}</span>
        <span>
          {label}
          <small>{saving ? t(k("saving")) : sub}</small>
        </span>
      </button>
    );
  };
  const seg = <T extends string>(value: T, set: (v: T) => void, opts: [T, string, string][], label: string) => (
    <div className="ovseg2" role="group" aria-label={label}>
      {opts.map(([v, l, s]) => (
        <button key={v} type="button" aria-pressed={value === v} onClick={() => set(v)}>
          {l}
          <small>{s}</small>
        </button>
      ))}
    </div>
  );
  const chat = ctx === "career" ? t(k("chatCareer"), { name: callerName }) : t(k("chatPlay"));

  return (
    <section className="ovpage" aria-label={t(k("title"))}>
      <header className="ovhdr">
        <h2>{t(k("title"))}</h2>
        <p className="dim">{t(k("intro"))}</p>
      </header>
      <div className="ovctl">
        <div className="ovrl">
          <span className="ovlab">{t(k("playing"))}</span>
          {seg(ctx, setCtx, [["play", t(k("normal")), t(k("normalSub"), { mode: modeNameOf("classic"), map: "de_dust2", count: 9 })], ["career", t(k("career")), t(k("careerSub"), { clan: foe?.name ?? "" })]], t(k("playing")))}
        </div>
        <div className="ovrl">
          <span className="ovlab">{t(k("shows"))}</span>
          {seg(how, setHow, [["win", t(k("win")), t(k("winSub"))], ["menu", t(k("menu")), t(k("menuSub"))], ["phone", t(k("phone")), t(k("phoneSub"))]], t(k("shows")))}
        </div>
      </div>
      <div className="ovg">
        <div className="ovleft">
          <div className={`ovgame ${how}`} role="img" aria-label={t(k("art"))}>
            <GameArt />
            <div className="ovradar" />
            <div className="ovxh" />
            <div className="ovhmsg">{chat}</div>
            <div className="ovhtime">1:32</div>
            <div className="ovhud">
              <span>✚ 100</span>
              <span><svg className="ovshield" viewBox="0 0 12 14" aria-hidden="true"><path d="M6 1 11 3v4c0 3-2.2 5-5 6-2.8-1-5-3-5-6V3Z" fill="none" stroke="currentColor" strokeWidth="1.6" /><path d="M6 4v6M3.5 6.5h5" stroke="currentColor" strokeWidth="1.4" /></svg> 100</span>
              <span className="ovmoney">$ 4750</span>
              <span className="ovammo">30 | 90</span>
            </div>
            {how === "win" && <div className="ovover">{panel}</div>}
            {how === "menu" && <GameMenu m={m} />}
            {how === "phone" && <div className="ovphone-in"><PhoneView m={m} /></div>}
          </div>
          {how === "win" && <div className="ovpm">{panel}</div>}
          {how === "phone" && <div className="phm"><PhoneView m={m} /></div>}
        </div>
        <aside className="ovs">
          <h2>{t(k(how))}</h2>
          <p className="ovlead">{t(k(`${how}Text`))}</p>
          <h3>{t(k("does"))}</h3>
          <ul className="ovdots">
            <li><Trans t={t} k={k("doesEvery")} components={{ b: <b /> }} /></li>
            <li><Trans t={t} k={k("doesCareer")} components={{ b: <b /> }} /></li>
          </ul>
          <h3>{t(k("where"))}</h3>
          <table className="ovplat">
            <tbody>
              <tr><td>{t(k("windows"))}</td><td><span className="bdg ok2">{t(k("windowsOk"))}</span> {t(k("windowsText"))}</td></tr>
              <tr><td>{t(k("mac"))}</td><td><span className="bdg tst">{t(k("macTest"))}</span> {t(k("macText"))}</td></tr>
              <tr><td>{t(k("linux"))}</td><td><span className="bdg ok2">{t(k("linuxOk"))}</span> {t(k("linuxText"))} <span className="bdg tst">{t(k("linuxTest"))}</span> {t(k("linuxText2"))}</td></tr>
              <tr><td>{t(k("everywhere"))}</td><td><span className="bdg ok2">{t(k("everywhereOk"))}</span></td></tr>
            </tbody>
          </table>
          <p className="ovvac dim">{t(k("vac"))}</p>
          <h3 className="ovseth">{t(k("settings"))} <span className="dim">{t(k("settingsFor"))}</span></h3>
          {tog("borderless", ovs.data?.borderless, t(k("borderless")), t(k("borderlessSub")), (v) => setOv("borderless", v), !ON_THIS_COMPUTER)}
          {tog("menu", ovs.data?.menu, t(k("menuKey")), t(k("menuKeySub")), (v) => setOv("menu", v), !ON_THIS_COMPUTER)}
          {tog("phone", phone.data?.enabled, t(k("phonePage")), t(k("phonePageSub")), setPhone, !ON_THIS_COMPUTER)}
          {ON_THIS_COMPUTER && (
            <button type="button" className="btn ovopen" disabled={busy(openKey)} aria-busy={busy(openKey) || undefined} onClick={openOverlay}>
              {busy(openKey) ? <><span className="spinner" aria-hidden="true" /> {t(k("opening"))}</> : t(k("open"))}
            </button>
          )}
        </aside>
      </div>
    </section>
  );
}
