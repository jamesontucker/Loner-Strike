// Make a player (mockup v6 17, inside Team): the budget cap from the career (budget.rs: the
// division cap, the full budget; a Custom world has none), the ceiling you set vs where he starts
// (startShare), over the cap like MakePlayer in ../parts.tsx (shared form: useMakePlayer), the
// .lsplayer file with its `voice` field, picked in the Voice box (with each voice's sample) when the
// voice pack is on this computer (FLAGS.voicePreview; /api/botvoice/voices).
import { ageBand, useVoices, VoicePick, voiceFits } from "./VoicePick";
import { postJson, useActions } from "../../../api";
import { tr, useT } from "../../../i18n";
import { BusyButton, SexPick, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { FilePick, REGIONS, saveFile, SKILLS, useMakePlayer } from "../parts";
import { failed, type View } from "../types";
import type { TabProps } from "../tabProps";
import { FLAGS } from "./flags";
import { Hdr, P } from "./peopleKit";
import { divName } from "../league/names";
import { JoinWays } from "./JoinWays";

const MIN = 20;
const MAX = 95;
const GUNS = ["ak47", "m4a1", "awp", "mp5", "galil", "famas", "deagle"];
const STYLES: [string, number][] = [["calm", 25], ["balanced", 50], ["aggressive", 80]];
const styleOf = (a: number) => (a < 38 ? "calm" : a < 65 ? "balanced" : "aggressive");

export default function MakePage({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const c = view.career;
  const b = view.more?.budget ?? { cap: 340, full: 340, open: 260, custom: false, startShare: 0.8, growing: [] };
  const custom = b.custom;
  const { p, setP, used, setStat, file, fileName } = useMakePlayer(Math.min(MAX, Math.floor(b.cap / 5)));
  // (a voice is a man's or a woman's, of an age: a change it doesn't fit sets it back to Automatic, and says so)
  const voices = useVoices().data;
  const setAge = (age: number) => {
    const back = !!p.voice && !voiceFits(voices, p.voice, p.gender, ageBand("", age));
    setP({ ...p, age, voice: back ? "" : p.voice });
    if (back) toast(tr("looks:named.voiceResetAge"));
  };
  const setSex = (gender: "" | "m" | "f") => {
    const back = !!p.voice && gender !== p.gender;
    setP({ ...p, gender, voice: back ? "" : p.voice });
    if (back) toast(tr("looks:named.voiceReset"));
  };
  const limit = custom ? MAX * 5 : b.cap;
  const over = used - limit;
  const ok = p.name.trim().length >= 2 && over <= 0;
  const share = custom ? 1 : b.startShare || 0.8;
  const now = (v: number) => (custom ? v : Math.max(MIN, Math.round(v * share)));
  const div = c.league?.division || "open";
  const key = `career:import:${c.id}`;
  const bring = (text: string, after?: () => void) =>
    run(key, async () => {
      const r = await postJson<(View & { imported?: { candidates?: number } }) | { ok: false; error: string }>(`/api/career/${encodeURIComponent(c.id)}/import`, { as: "candidates", text }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      toast(t("make.brought", { count: r.imported?.candidates ?? 0 }));
      after?.();
    }, t("night.saving"));
  const scale = custom ? MAX * 5 : b.full;
  const at = (v: number) => `${Math.max(0, Math.min(100, (v / scale) * 100))}%`;
  const box = (k: (typeof SKILLS)[number]) => <NumBox value={p.stats[k]} min={MIN} max={MAX} label={t(P("make.ceilingOf"), { skill: t(`lineup.${k}`) })} onChange={(n) => setStat(k, n)} />;
  return (
    <div className="mp mp-make" data-more="MakePage">
      {/* (Recruit, while Tryouts are closed: how a player joins, before the editor; UX-d P4) */}
      {!view.tryouts && <JoinWays view={view} openTab={openTab} here="make" />}
      <Hdr title={t(P("make.title"))} sub={t(P(custom ? "make.subCustom" : "make.sub"))}>
        <FilePick label={t(P("make.import"))} accept=".lsplayer,.lsroster,.json" disabled={busy(key)} onText={(text) => bring(text)} />
        <button type="button" className="btn" disabled={!ok} onClick={() => saveFile(fileName(), file())}>{t(P("make.save"))}</button>
        <BusyButton className="btn mp-go" busy={busy(key)} label={t(P(p.gender === "f" ? "make.addF" : "make.add"))} busyLabel={t("night.saving")} disabled={!ok} onClick={() => bring(JSON.stringify(file()), () => setP((x) => ({ ...x, name: "", bio: "" })))} />
      </Hdr>
      <div className="mp-mk">
        <section className="mp-box">
          <div className="mp-f3">
            <label className="mp-fld"><span>{t("make.name")}</span><input type="text" value={p.name} maxLength={24} onChange={(e) => setP({ ...p, name: e.target.value })} data-make="name" /></label>
            <label className="mp-fld"><span>{t("make.age")}</span><select value={p.age} onChange={(e) => setAge(Number(e.target.value))}>{Array.from({ length: 27 }, (_, i) => 14 + i).map((a) => <option key={a} value={a}>{a}</option>)}</select></label>
            <label className="mp-fld"><span>{t(P("make.country"))}</span><select value={p.country} onChange={(e) => setP({ ...p, country: e.target.value })}>{REGIONS.map((r) => <option key={r} value={r}>{t(`regions.${r}`)}</option>)}</select></label>
          </div>
          <div className="mp-f3 mp-mt8">
            <label className="mp-fld"><span>{t("make.pos")}</span><select value={p.pos} onChange={(e) => setP({ ...p, pos: e.target.value, gun: e.target.value === "awp" ? "awp" : p.gun === "awp" ? "ak47" : p.gun })}>{["entry", "awp", "support", "lurk", "anchor"].map((x) => <option key={x} value={x}>{t(`lineup.pos.${x}`)}</option>)}</select></label>
            <label className="mp-fld"><span>{t("make.gun")}</span><select value={p.gun} onChange={(e) => setP({ ...p, gun: e.target.value })}>{GUNS.map((g) => <option key={g} value={g}>{t(P(`make.guns.${g}`))}</option>)}</select></label>
            <label className="mp-fld"><span>{t(P("make.style"))}</span><select value={styleOf(p.stats.aggression)} onChange={(e) => setStat("aggression", STYLES.find(([s]) => s === e.target.value)?.[1] ?? 50)}>{STYLES.map(([s]) => <option key={s} value={s}>{t(P(`make.styles.${s}`))}</option>)}</select></label>
          </div>
          <div className="mp-f3 mp-mt8">
            <label className="mp-fld" style={{ gridColumn: "span 2" }}><span>{t("make.bio")}</span><input type="text" value={p.bio} maxLength={240} placeholder={t("make.bioPlaceholder")} onChange={(e) => setP({ ...p, bio: e.target.value })} /></label>
            <label className="mp-fld" data-make="sex"><span>{tr("common:sexPick.label")}</span><SexPick value={p.gender} onChange={(gender) => setSex(gender)} /></label>
          </div>
          <p className="mp-dim mp-mt8 mp-sex-help"><b>{tr("common:sexPick.label")}:</b> {tr("common:sexPick.helpCareer")}</p>
          <div className="mp-budget mp-mt" data-budget>
            <span><b className={over > 0 ? "over" : ""}>{used}</b> <span className="mp-dim">{custom ? t(P("make.usedCustom")) : t(P("make.used"), { cap: b.cap })}</span></span>
            <span className="mp-tag">{custom ? t(P("make.capCustom")) : t(P("make.capTag"), { div: divName(t, c, div), cap: b.cap })}</span>
          </div>
          <div className="mp-cap" aria-hidden="true">
            <i className={over > 0 ? "over" : ""} style={{ width: at(used) }} />
            {!custom && b.cap < b.full && <s style={{ left: at(b.cap) }} />}
            {!custom && <em style={{ left: at(b.cap) }} />}
          </div>
          <div className="mp-capl" aria-hidden="true">
            <span>0</span>
            {!custom && b.cap < b.full && <span className="mid" style={{ left: at(b.cap) }}>{divName(t, c, div)} {b.cap}</span>}
            <span className="end">{custom ? t(P("make.maxCustom"), { n: MAX * 5 }) : t(P("make.full"), { n: b.full })}</span>
          </div>
          <p className="mp-note mp-mt8">{custom ? t(P("make.noteCustom"), { max: MAX }) : t(P("make.note"), { full: b.full })}</p>
          <div className="mp-sk">
            {SKILLS.map((k) => (
              <div key={k} style={{ display: "contents" }} data-skill={k}>
                <span>{t(`lineup.${k}`)}</span>
                <span className="tr">
                  <s style={{ width: `${p.stats[k]}%` }} />
                  <i style={{ width: `${now(p.stats[k])}%` }} />
                  <input type="range" min={0} max={100} value={p.stats[k]} aria-label={t(P("make.ceilingOf"), { skill: t(`lineup.${k}`) })} aria-valuetext={String(p.stats[k])} onChange={(e) => setStat(k, Math.max(MIN, Math.min(MAX, Number(e.target.value))))} />
                </span>
                {/* (the box is the ceiling, as the slider: what they grow to) */}
                <span className="v">{custom ? box(k) : <>{now(p.stats[k])} <small>→ {box(k)}</small></>}</span>
              </div>
            ))}
          </div>
          <div className="mp-leg2">
            {custom ? (
              <span>{t(P("make.legendCustom"))}</span>
            ) : (
              <>
                <span><i />{t(P("make.now"))}</span>
                <span><i className="p" />{t(P("make.ceiling"))}</span>
                <span>{t(P("make.grow"))}</span>
              </>
            )}
          </div>
          {over > 0 && <p className="mp-warn" data-over>{t(P("make.over"), { count: over, cap: limit })}</p>}
          {p.name.trim().length < 2 && <p className="mp-note mp-mt8">{t(P("make.needName"))}</p>}
        </section>
        <div>
          {FLAGS.voicePreview && <VoicePick gender={p.gender} age={p.age} band={ageBand("", p.age)} value={p.voice} onPick={(v) => setP({ ...p, voice: v })} />}
          <section className="mp-box">
            <h2>{t(P("make.fair"))}</h2>
            <ul className="mp-lst">
              <li>{t(P(custom ? "make.fair1Custom" : "make.fair1"))}</li>
              <li>{t(P(custom ? "make.fair2Custom" : "make.fair2"))}</li>
            </ul>
          </section>
        </div>
      </div>
    </div>
  );
}
