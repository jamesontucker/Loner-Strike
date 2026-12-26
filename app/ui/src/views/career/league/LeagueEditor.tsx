// The league editor (career/custom.rs; mockup season-mockup/league-editor): a Custom world's own
// league. Left: the league (name, season length, the map pool from the maps you have) and its
// tiers, top first, with their clans. Right: the picked clan (name, tag, crest, region, how it
// plays, strength) and its players (nickname, real name, role, gun, age, country, man or woman,
// kind and personality, skills). Every change stays in the page until the parent uses it; the
// server checks the file (/api/career/league-check) when asked and when it's used.
import { useMemo, useState } from "react";
import { postJson } from "../../../api";
import { tr, useT } from "../../../i18n";
import { BusyButton, Info, SexPick, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { useMaps } from "../../../queries";
import { archLabel, word } from "../../tools/people/words";
import { Crest, surprise } from "../art";
import { FilePick, saveFile } from "../parts";
import { failed, type Fail } from "../types";
import { freeKey, KINDS, newPlayer, skillOf, traitOf, withTrait, type LeagueCheck, type LeagueChoices, type LeagueClan, type LeagueFile, type LeaguePlayer } from "./types";
import "./league-editor.css";
import { NumInput } from "../../../numInput";
import { ageBand, useVoices, voiceFits } from "../more/VoicePick";

const SKILLS = ["aim", "reflexes", "nerve", "teamwork", "utility", "aggression"] as const;
const PERSONALITY = ["talk", "humor", "warmth", "ego", "style"] as const;

/** The server's check of a league (custom.rs check): the file made fair, notes, takeover choices */
export async function checkLeague(league: LeagueFile | string, extra: { fill?: boolean; strength?: [string, number] } = {}): Promise<LeagueCheck | Fail> {
  return postJson<LeagueCheck | Fail>("/api/career/league-check", { league, ...extra }).catch((): Fail => ({ ok: false, error: "" }));
}

export function fileName(f: LeagueFile) {
  return `${f.name.replace(/[^A-Za-z0-9_-]+/g, "_").replace(/^_+|_+$/g, "") || "league"}.lsleague`;
}

export default function LeagueEditor({ value, onChange, choices, lockedKey, showStart = true }: { value: LeagueFile; onChange: (f: LeagueFile) => void; choices: LeagueChoices; /** your own clan's key in a career's league: shown, not edited here */ lockedKey?: string; showStart?: boolean }) {
  const { t } = useT("career");
  const toast = useToast();
  const f = value;
  const [sel, setSel] = useState<string>(() => f.tiers[0]?.clans.find((k) => k !== lockedKey) ?? f.clans[0]?.key ?? "");
  const [selP, setSelP] = useState(0);
  const [working, setWorking] = useState("");
  const [notes, setNotes] = useState<string[]>([]);
  const maps = useMaps();
  const playable = useMemo(() => (maps.data ?? []).filter((m) => /^(de|cs)_/.test(m.name)).sort((a, b) => a.name.localeCompare(b.name)), [maps.data]);
  const clan = f.clans.find((c) => c.key === sel) ?? (f.sparring?.key === sel ? f.sparring : undefined);
  const isSparring = !!f.sparring && sel === f.sparring.key && clan === f.sparring;
  const locked = !!lockedKey && sel === lockedKey;
  const player = clan?.players[selP];
  const tierOf = (key: string) => f.tiers.findIndex((tr) => tr.clans.includes(key));
  const placed = new Set(f.tiers.flatMap((tr) => tr.clans));
  const loose = f.clans.filter((c) => !placed.has(c.key));

  const set = (patch: Partial<LeagueFile>) => onChange({ ...f, ...patch });
  const setClan = (patch: Partial<LeagueClan>) => {
    if (!clan) return;
    if (isSparring) return set({ sparring: { ...clan, ...patch } });
    set({ clans: f.clans.map((c) => (c.key === clan.key ? { ...c, ...patch } : c)) });
  };
  const setPlayer = (patch: Partial<LeaguePlayer>) => clan && player && setClan({ players: clan.players.map((p, i) => (i === selP ? { ...p, ...patch } : p)) });
  const setStat = (k: (typeof SKILLS)[number], v: number) => player && setPlayer({ stats: { ...player.stats, [k]: v } });
  // (a player's voice from the file is a man's or a woman's, of an age: a change it doesn't fit sets it back
  // to Automatic, and says so)
  const voices = useVoices().data;
  const setAgeOrSex = (patch: { age?: number; gender?: string }) => {
    if (!player) return;
    const next = { ...player, ...patch };
    const back = !!player.voice && (next.gender !== player.gender || !voiceFits(voices, player.voice, next.gender, ageBand(next.traits, next.age)));
    setPlayer(back ? { ...patch, voice: "" } : patch);
    if (back) toast(tr(patch.gender !== undefined ? "looks:named.voiceReset" : "looks:named.voiceResetAge"));
  };

  // the server's help: fill clans to five, set a clan's players to its strength, check an import
  const server = async (what: string, league: LeagueFile | string, extra: { fill?: boolean; strength?: [string, number] } = {}) => {
    setWorking(what);
    const r = await checkLeague(league, extra);
    setWorking("");
    if (failed(r)) {
      toast(r.error || t("errors.unreachable"), true);
      return null;
    }
    setNotes(r.notes);
    onChange(r.league);
    return r;
  };

  const addTier = () => {
    if (f.tiers.length >= choices.maxTiers) return;
    set({ tiers: [...f.tiers, { name: t("leagueEditor.newTier", { n: f.tiers.length + 1 }), clans: [] }] });
  };
  const removeTier = (i: number) => {
    if (f.tiers.length <= 1) return;
    set({ tiers: f.tiers.filter((_, j) => j !== i), start: Math.min(f.start, f.tiers.length - 2) });
  };
  const addClan = (tier: number) => {
    if (f.clans.length >= choices.maxClans) return;
    const name = t("leagueEditor.newClan", { n: f.clans.length + 1 });
    const key = freeKey(f, name);
    const c: LeagueClan = { key, name, tag: `C${f.clans.length + 1}`, region: "us", colors: [], logo: surprise(), style: "plain", strength: choices.defaultStrength, players: [] };
    onChange({ ...f, clans: [...f.clans, c], tiers: f.tiers.map((tr, i) => (i === tier ? { ...tr, clans: [...tr.clans, key] } : tr)) });
    setSel(key);
    setSelP(0);
  };
  const removeClan = () => {
    if (!clan || isSparring || locked) return;
    onChange({ ...f, clans: f.clans.filter((c) => c.key !== clan.key), tiers: f.tiers.map((tr) => ({ ...tr, clans: tr.clans.filter((k) => k !== clan.key) })) });
    setSel(f.clans.find((c) => c.key !== clan.key)?.key ?? "");
  };
  const moveClan = (to: number) => {
    if (!clan) return;
    set({ tiers: f.tiers.map((tr, i) => ({ ...tr, clans: i === to ? [...tr.clans.filter((k) => k !== clan.key), clan.key] : tr.clans.filter((k) => k !== clan.key) })) });
  };
  const addPlayer = () => {
    if (!clan || clan.players.length >= choices.maxPlayers) return;
    const have = clan.players.map((p) => p.pos);
    const pos = choices.positions.find((p) => !have.includes(p)) ?? "entry";
    setClan({ players: [...clan.players, newPlayer(t("leagueEditor.newPlayer", { n: clan.players.length + 1 }), pos, clan.strength, clan.region)] });
    setSelP(clan.players.length);
  };
  const removePlayer = (i: number) => {
    if (!clan) return;
    setClan({ players: clan.players.filter((_, j) => j !== i) });
    setSelP(Math.max(0, Math.min(selP, clan.players.length - 2)));
  };
  const toggleMap = (m: string) => {
    const on = f.maps.includes(m);
    if (!on && f.maps.length >= choices.maxMaps) return toast(t("leagueEditor.mapsFull", { n: choices.maxMaps }), true);
    set({ maps: on ? f.maps.filter((x) => x !== m) : [...f.maps, m] });
  };

  const clanRow = (key: string) => {
    const c = f.clans.find((x) => x.key === key);
    if (!c) return null;
    const mine = key === lockedKey;
    return (
      <li key={key}>
        <button type="button" className={`lge-cl${mine ? " you" : ""}`} aria-current={sel === key || undefined} onClick={() => pickClan(key)}>
          <Crest clan={{ name: c.name, tag: c.tag, colors: c.colors, logo: c.logo }} size={26} />
          <b>{c.name}{mine && <em> {t("leagueEditor.you")}</em>}</b>
          <span className="lge-s">{c.tag} · {mine ? t("leagueEditor.yours") : c.players.length ? Math.round(c.players.slice(0, 5).reduce((n, p) => n + skillOf(p), 0) / Math.min(5, c.players.length)) : c.strength}</span>
        </button>
      </li>
    );
  };

  /** a clan picked: on one column (a phone), its editor brought into view under the tiers */
  function pickClan(key: string) {
    setSel(key);
    setSelP(0);
    if (window.matchMedia("(max-width: 980px)").matches) requestAnimationFrame(() => document.querySelector(".lge-r")?.scrollIntoView({ block: "start", behavior: "smooth" }));
  }

  const totalPlayers = f.clans.reduce((n, c) => n + c.players.length, 0);
  const fewer = f.clans.filter((c) => c.key !== lockedKey && c.players.length < choices.five).length;

  return (
    <div className="lge" data-league-editor>
      <div className="lge-l">
        <section className="rooms-box lge-box">
          <h2>{t("leagueEditor.league")}</h2>
          <label className="lge-f">
            <span className="rooms-lab">{t("leagueEditor.name")}</span>
            <input value={f.name} maxLength={40} onChange={(e) => set({ name: e.target.value })} data-league-name />
          </label>
          <span className="rooms-lab">{t("leagueEditor.length")}</span>
          <div className="rooms-seg" role="radiogroup" aria-label={t("leagueEditor.length")}>
            {choices.lengths.map((l) => (
              <button key={l} type="button" role="radio" aria-checked={f.length === l} onClick={() => set({ length: l })}>
                {t(`rooms.newc.lengths.${l}.name`)}
                <small>{t("leagueEditor.weeksMost", { weeks: choices.weeks[l] })}</small>
              </button>
            ))}
          </div>
          <p className="rooms-small rooms-dim">{t("leagueEditor.lengthNote")}</p>
          <span className="rooms-lab">
            {t("leagueEditor.maps")} <span className="rooms-dim">{f.maps.length ? t("leagueEditor.mapsCount", { n: f.maps.length, of: playable.length }) : t("leagueEditor.mapsEra")}</span>
            <Info text={t("leagueEditor.mapsInfo")} />
          </span>
          <div className="lge-chips" role="group" aria-label={t("leagueEditor.maps")} data-map-pool>
            <button type="button" className="lge-chip" aria-pressed={!f.maps.length} onClick={() => set({ maps: [] })}>{t("leagueEditor.eraMaps")}</button>
            {f.maps.filter((m) => !playable.some((p) => p.name === m)).map((m) => (
              <button key={m} type="button" className="lge-chip missing" aria-pressed onClick={() => toggleMap(m)} title={t("leagueEditor.mapMissing")}>{m} ⚠</button>
            ))}
            {playable.map((m) => (
              <button key={m.name} type="button" className={`lge-chip${m.nav ? "" : " nonav"}`} aria-pressed={f.maps.includes(m.name)} onClick={() => toggleMap(m.name)} title={m.nav ? undefined : t("leagueEditor.noNav")}>
                {m.name}
              </button>
            ))}
            {!playable.length && <span className="rooms-small rooms-dim">{maps.isLoading ? t("leagueEditor.mapsLoading") : t("leagueEditor.mapsNone")}</span>}
          </div>
        </section>

        <section className="rooms-box lge-box">
          <h2>{t("leagueEditor.tiers")}</h2>
          <p className="rooms-small rooms-dim">{t("leagueEditor.tiersNote")}</p>
          {f.tiers.map((tr, i) => ({ tr, i })).reverse().map(({ tr, i }) => (
            <div key={i} className="lge-tier" data-tier={i}>
              <header>
                <input value={tr.name} maxLength={24} aria-label={t("leagueEditor.tierName")} onChange={(e) => set({ tiers: f.tiers.map((x, j) => (j === i ? { ...x, name: e.target.value } : x)) })} />
                <span className="lge-n">{t("leagueEditor.clansCount", { count: tr.clans.length })}</span>
                {f.tiers.length > 1 && <button type="button" className="link inline" onClick={() => removeTier(i)}>{t("leagueEditor.removeTier")}</button>}
              </header>
              {(tr.clans.length < choices.minTier || tr.clans.length > choices.maxTier) && <p className="career-warn rooms-small">{t("leagueEditor.tierSize", { min: choices.minTier, max: choices.maxTier })}</p>}
              <ul className="lge-list">{tr.clans.map(clanRow)}</ul>
              <button type="button" className="link inline lge-add" onClick={() => addClan(i)} data-add-clan={i}>+ {t("leagueEditor.addClan")}</button>
            </div>
          ))}
          {f.tiers.length < choices.maxTiers && <button type="button" className="link inline lge-add" onClick={addTier}>+ {t("leagueEditor.addTier", { max: choices.maxTiers })}</button>}
          {loose.length > 0 && (
            <div className="lge-tier loose">
              <header><b>{t("leagueEditor.noTier")}</b><span className="lge-n">{t("leagueEditor.noTierNote")}</span></header>
              <ul className="lge-list">{loose.map((c) => clanRow(c.key))}</ul>
            </div>
          )}
          <div className="lge-tier loose">
            <header><b>{t("leagueEditor.sparring")}</b><Info text={t("leagueEditor.sparringInfo")} /></header>
            {f.sparring ? (
              <ul className="lge-list">
                <li>
                  <button type="button" className="lge-cl" aria-current={isSparring || undefined} onClick={() => (setSel(f.sparring!.key), setSelP(0))}>
                    <Crest clan={{ name: f.sparring.name, tag: f.sparring.tag, colors: f.sparring.colors, logo: f.sparring.logo }} size={26} />
                    <b>{f.sparring.name}</b>
                  </button>
                </li>
              </ul>
            ) : (
              <button type="button" className="link inline lge-add" onClick={() => (set({ sparring: { key: "sparring", name: t("leagueEditor.sparringName"), tag: "SP", region: "us", colors: [], logo: surprise(), style: "slow", strength: 55, players: [] } }), setSel("sparring"))}>+ {t("leagueEditor.sparringAdd")}</button>
            )}
          </div>
          {showStart && (
            <label className="lge-f lge-start">
              <span className="rooms-lab">{t("leagueEditor.start")}</span>
              <select value={f.start} onChange={(e) => set({ start: Number(e.target.value) })} data-league-start>
                {f.tiers.map((tr, i) => <option key={i} value={i}>{tr.name}</option>)}
              </select>
            </label>
          )}
        </section>
      </div>

      <div className="lge-r">
        {clan ? (
          <section className="rooms-box lge-box" data-clan-editor={clan.key}>
            <div className="lge-head">
              <div className="lge-crest">
                <Crest clan={{ name: clan.name, tag: clan.tag, colors: clan.colors, logo: clan.logo }} size={84} />
                {!locked && <button type="button" className="link inline" onClick={() => setClan({ logo: surprise() })}>{t("clan2.surprise")}</button>}
              </div>
              <div>
                <h2>{clan.name || "?"}</h2>
                {locked ? (
                  <p className="rooms-small rooms-dim">{t("leagueEditor.yoursNote")}</p>
                ) : (
                  <>
                    <div className="lge-row2">
                      <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.clanName")}</span><input value={clan.name} maxLength={24} onChange={(e) => setClan({ name: e.target.value })} data-clan-name /></label>
                      <label className="lge-f"><span className="rooms-lab">{t("first.tag")}</span><input value={clan.tag} maxLength={5} onChange={(e) => setClan({ tag: e.target.value.replace(/\s/g, "") })} /></label>
                    </div>
                    <div className="lge-row3">
                      <label className="lge-f"><span className="rooms-lab">{t("first.region")}</span>
                        <select value={clan.region} onChange={(e) => setClan({ region: e.target.value })}>{choices.regions.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}</select>
                      </label>
                      <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.plays")}</span>
                        <select value={clan.style} onChange={(e) => setClan({ style: e.target.value })}>{choices.styles.map((s) => <option key={s} value={s}>{t(`takeover.styles.${s}`)}</option>)}</select>
                      </label>
                      {!isSparring && (
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.tier")}</span>
                          <select value={tierOf(clan.key)} onChange={(e) => moveClan(Number(e.target.value))}>
                            {tierOf(clan.key) < 0 && <option value={-1}>{t("leagueEditor.noTier")}</option>}
                            {f.tiers.map((tr, i) => <option key={i} value={i}>{tr.name}</option>)}
                          </select>
                        </label>
                      )}
                    </div>
                    <div className="lge-str">
                      <span className="rooms-lab">{t("leagueEditor.strength")}<Info text={t("leagueEditor.strengthInfo")} /></span>
                      <input type="range" min={choices.strength[0]} max={choices.strength[1]} value={clan.strength} aria-label={t("leagueEditor.strength")} onChange={(e) => setClan({ strength: Number(e.target.value) })} />
                      <b><NumBox value={clan.strength} min={choices.strength[0]} max={choices.strength[1]} label={t("leagueEditor.strength")} onChange={(strength) => setClan({ strength })} /></b>
                      <BusyButton className="btn" busy={working === "strength"} busyLabel={t("leagueEditor.working")} label={t("leagueEditor.setStrength")} disabled={!clan.players.length || !!working} onClick={() => void server("strength", f, { strength: [clan.key, clan.strength] })} />
                    </div>
                    {!isSparring && <button type="button" className="link inline lge-remove" onClick={removeClan}>{t("leagueEditor.removeClan")}</button>}
                  </>
                )}
              </div>
            </div>

            {!locked && (
              <>
                <h3>{t("leagueEditor.players")} <span className="rooms-dim rooms-small">{t("leagueEditor.playersCount", { n: clan.players.length, max: choices.maxPlayers })}</span></h3>
                <table className="lge-tbl">
                  <thead><tr><th>{t("leagueEditor.nick")}</th><th>{t("leagueEditor.real")}</th><th>{t("leagueEditor.role")}</th><th>{t("leagueEditor.age")}</th><th>{t("leagueEditor.from")}</th><th>{t("leagueEditor.skill")}</th><th /></tr></thead>
                  <tbody>
                    {clan.players.map((p, i) => (
                      <tr key={i} aria-current={i === selP || undefined} className={i >= choices.five ? "bench" : ""} onClick={() => setSelP(i)}>
                        <td><button type="button" className="link inline" onClick={() => setSelP(i)}><b>{p.name || "?"}</b></button>{i >= choices.five && <span className="rooms-dim rooms-small"> {t("leagueEditor.bench")}</span>}</td>
                        <td className="rooms-dim">{p.real || "-"}</td>
                        <td>{t(`lineup.pos.${p.pos}`)}</td>
                        <td>{p.age}</td>
                        <td>{choices.regions.includes(p.country) ? t(`regions.${p.country}`) : p.country.toUpperCase()}</td>
                        <td><span className="lge-bar"><i style={{ width: `${skillOf(p)}%` }} /></span> {skillOf(p)}</td>
                        <td><button type="button" className="link inline" aria-label={t("leagueEditor.removePlayer", { name: p.name })} onClick={(e) => (e.stopPropagation(), removePlayer(i))}>✕</button></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
                <div className="lge-acts">
                  <button type="button" className="link inline" onClick={addPlayer} disabled={clan.players.length >= choices.maxPlayers} data-add-player>+ {t("leagueEditor.addPlayer")}</button>
                  {clan.players.length < choices.five && <BusyButton className="link inline" busy={working === "fill"} busyLabel={t("leagueEditor.working")} label={t("leagueEditor.fill")} disabled={!!working} onClick={() => void server("fill", f, { fill: true })} />}
                  <span className="rooms-small rooms-dim">{clan.players.length < choices.five ? t("leagueEditor.fillNote", { n: choices.five }) : t("leagueEditor.benchNote")}</span>
                </div>
                {player && (
                  <div className="lge-pl" data-player-editor>
                    <div>
                      <div className="lge-row2">
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.nick")}</span><input value={player.name} maxLength={24} onChange={(e) => setPlayer({ name: e.target.value })} data-player-name /></label>
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.real")}</span><input value={player.real ?? ""} maxLength={32} onChange={(e) => setPlayer({ real: e.target.value })} placeholder={t("leagueEditor.realPlaceholder")} /></label>
                      </div>
                      <div className="lge-row3">
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.role")}</span><select value={player.pos} onChange={(e) => setPlayer({ pos: e.target.value })}>{choices.positions.map((p) => <option key={p} value={p}>{t(`lineup.pos.${p}`)}</option>)}</select></label>
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.gun")}</span><select value={player.gun} onChange={(e) => setPlayer({ gun: e.target.value })}>{choices.guns.map((g) => <option key={g} value={g}>{g.toUpperCase()}</option>)}</select></label>
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.age")}</span><NumInput min={13} max={60} whole value={player.age} onChange={(age) => setAgeOrSex({ age })} /></label>
                      </div>
                      <div className="lge-row3">
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.from")}</span><select value={player.country} onChange={(e) => setPlayer({ country: e.target.value })}>{choices.regions.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}</select></label>
                        <label className="lge-f" data-player="sex"><span className="rooms-lab">{tr("common:sexPick.label")} <Info text={tr("common:sexPick.helpCareer")} /></span>
                          <SexPick value={player.gender} onChange={(gender) => setAgeOrSex({ gender })} />
                        </label>
                        <label className="lge-f"><span className="rooms-lab">{t("leagueEditor.kind")}</span>
                          <select value={player.arch ?? ""} onChange={(e) => setPlayer({ arch: e.target.value })}>
                            {(KINDS.includes(player.arch ?? "") ? KINDS : [...KINDS, player.arch ?? ""]).map((k) => <option key={k} value={k}>{k ? archLabel(k) : t("leagueEditor.kindAny")}</option>)}
                          </select>
                        </label>
                      </div>
                      <div className="lge-row3 lge-pers">
                        {PERSONALITY.map((k) => {
                          const vals = choices.traits.find((x) => x.key === k)?.values ?? [];
                          return (
                            <label key={k} className="lge-f"><span className="rooms-lab">{t(`leagueEditor.trait.${k}`)}</span>
                              <select value={traitOf(player.traits, k)} onChange={(e) => setPlayer({ traits: withTrait(player.traits, k, e.target.value) })}>
                                <option value="">{t("leagueEditor.kindAny")}</option>
                                {vals.map((v) => <option key={v} value={v}>{word(v, k)}</option>)}
                              </select>
                            </label>
                          );
                        })}
                      </div>
                    </div>
                    <div>
                      {SKILLS.map((k) => (
                        <label key={k} className="lge-sk">
                          <span>{t(`leagueEditor.stat.${k}`)}</span>
                          <input type="range" min={k === "aggression" ? 0 : choices.stat[0]} max={k === "aggression" ? 100 : choices.stat[1]} value={player.stats[k]} onChange={(e) => setStat(k, Number(e.target.value))} aria-label={t(`leagueEditor.stat.${k}`)} />
                          <b><NumBox value={player.stats[k]} min={k === "aggression" ? 0 : choices.stat[0]} max={k === "aggression" ? 100 : choices.stat[1]} label={t(`leagueEditor.stat.${k}`)} onChange={(n) => setStat(k, n)} /></b>
                        </label>
                      ))}
                      <p className="rooms-small rooms-dim">{t("leagueEditor.skillsNote")}</p>
                    </div>
                  </div>
                )}
              </>
            )}
          </section>
        ) : (
          <section className="rooms-box lge-box"><p className="rooms-dim">{t("leagueEditor.pickClan")}</p></section>
        )}
        <div className="lge-foot" role="status" aria-live="polite">
          <span className="rooms-small">{t("leagueEditor.summary", { tiers: f.tiers.length, clans: f.clans.length, players: totalPlayers, maps: f.maps.length || t("leagueEditor.eraShort") })}{fewer > 0 && ` ${t("leagueEditor.fewer", { count: fewer, n: choices.five })}`}</span>
          {notes.map((n, i) => <p key={i} className="rooms-small rooms-dim">{n}</p>)}
          <div className="lge-io">
            <FilePick label={t("leagueEditor.import")} accept=".lsleague,.json" disabled={!!working} onText={(text) => void server("import", text).then((r) => r && (setSel(r.league.tiers[0]?.clans[0] ?? r.league.clans[0]?.key ?? ""), setSelP(0), toast(t("leagueEditor.imported"))))} />
            <button type="button" className="btn" onClick={() => saveFile(fileName(f), f)} data-league-export>{t("leagueEditor.export")}</button>
            <BusyButton className="btn" busy={working === "check"} busyLabel={t("leagueEditor.working")} label={t("leagueEditor.check")} disabled={!!working} onClick={() => void server("check", f).then((r) => r && toast(t("leagueEditor.checked")))} />
          </div>
        </div>
      </div>
    </div>
  );
}
