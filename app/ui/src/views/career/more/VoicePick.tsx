// The Voice box (Make a player's, and every person's Looks, Named bots and bot friend cards): the
// voice pack's voices that fit, nearest their age first, each with Play sample; "" leaves it to the
// game (one by their name). Nothing without the pack (FLAGS.voicePreview; /api/botvoice/voices).
//
//   gender  "m" / "f" ("" any: Make a player before a sex is picked)
//   fit     the ids that fit (career/persona.rs voices_for, /api/botvoice/fit: their sex and the
//           cast of the language they chat in); without it, every voice of their sex
//   compact just the box's row (a card's own line), no heading or note
import { useQuery } from "@tanstack/react-query";
import { useRef, useState } from "react";
import { getJsonAt } from "../../../api";
import { useT } from "../../../i18n";
import { P } from "./peopleKit";
import "../looks.css";

export type Voices = {
  installed: boolean;
  voices: { id: string; sex: string; age: number; language: string; preview: boolean }[];
  /** gm_people's ages (kid, teen, adult, old) and gm_botvoice's age table for them: [lowest, highest] */
  ages?: string[];
  bands?: [number, number][];
};

/** Someone's age group (an index of Voices.ages): their traits' "age=" word, else from years (botvoice
 *  age_band's rule), else null (any age) */
export function ageBand(traits: string | undefined, years: number | null | undefined, ages = ["kid", "teen", "adult", "old"]): number | null {
  const w = /(?:^|\s)age=(\w+)/.exec(traits ?? "")?.[1]?.toLowerCase();
  const i = w ? ages.indexOf(w) : -1;
  if (i >= 0) return i;
  if (years == null || !Number.isFinite(years)) return null;
  return years <= 16 ? 0 : years <= 19 ? 1 : years >= 40 ? 3 : 2;
}

/** Whether a voice still fits a sex and age group (true when there's no pack, no voice, or it's not known
 *  here: the app checks again). The same reach as the app's: the group, else 8 years either side when the
 *  group has none of that sex. */
export function voiceFits(d: Voices | undefined, id: string, sex: string, band: number | null): boolean {
  if (!id || !d?.installed) return true;
  const v = d.voices.find((x) => x.id === id);
  if (!v) return true;
  if (sex !== "m" && sex !== "f") return false;
  if (v.sex !== sex) return false;
  const b = band == null ? undefined : d.bands?.[band];
  if (!b) return true;
  const same = d.voices.filter((x) => x.sex === sex);
  for (const slack of [0, 8]) {
    const near = same.filter((x) => x.age >= b[0] - slack && x.age <= b[1] + slack);
    if (near.length) return near.includes(v);
  }
  return true;
}

export function useVoices() {
  return useQuery({ queryKey: ["botvoice-voices"], queryFn: ({ signal }) => getJsonAt<Voices>("/api/botvoice/voices", null, signal), staleTime: 60000 });
}

export function VoicePick({ gender, age, value, onPick, fit, compact, disabled, busy, band }: { gender: string; age: number; value: string; onPick: (v: string) => void; fit?: string[] | null; compact?: boolean; disabled?: boolean; busy?: boolean; band?: number | null }) {
  const { t } = useT("career");
  const q = useVoices();
  const audio = useRef<HTMLAudioElement | null>(null);
  const [playing, setPlaying] = useState("");
  const d = q.data;
  if (!d?.installed) return null;
  const fits = d.voices
    .filter((v) => (fit ? fit.includes(v.id) : (!gender || v.sex === gender) && (band == null || !gender || voiceFits(d, v.id, gender, band))))
    .sort((a, b) => Math.abs(a.age - age) - Math.abs(b.age - age) || a.id.localeCompare(b.id));
  const cur = d.voices.find((v) => v.id === value);
  const play = (id: string) => {
    audio.current?.pause();
    if (playing === id) return setPlaying("");
    const a = new Audio(`/api/botvoice/preview/${encodeURIComponent(id)}`);
    a.onended = () => setPlaying("");
    a.onerror = () => setPlaying("");
    audio.current = a;
    setPlaying(id);
    a.play().catch(() => setPlaying(""));
  };
  const label = (v: Voices["voices"][number]) => t(P("make.voiceOption"), { sex: t(P(v.sex === "f" ? "make.voiceWoman" : "make.voiceMan")), age: v.age, language: v.language, id: v.id });
  const row = (
    <div className={compact ? "vp-row" : "mp-f3 mp-mt8"}>
      <label className="mp-fld" style={compact ? undefined : { gridColumn: "span 2" }}>
        <span>{t(P("make.voice"))}</span>
        <select value={value} disabled={disabled || busy} onChange={(e) => onPick(e.target.value)} data-make="voice">
          <option value="">{t(P("make.voiceAuto"))}</option>
          {value && !fits.some((v) => v.id === value) && cur && <option value={cur.id}>{label(cur)}</option>}
          {fits.map((v) => (
            <option key={v.id} value={v.id}>{label(v)}</option>
          ))}
        </select>
      </label>
      <button type="button" className="btn" disabled={!value || !cur?.preview} aria-pressed={playing === value && !!value} onClick={() => play(value)} data-make="voice-play">
        {playing === value && value ? t(P("make.voiceStop")) : t(P("make.voicePlay"))}
      </button>
      {busy && (
        <span className="muted" role="status">
          <span className="spinner" aria-hidden="true" /> {t("night.saving")}
        </span>
      )}
    </div>
  );
  if (compact) return row;
  return (
    <section className="mp-box" data-voice>
      <h2>{t(P("make.voice"))}</h2>
      <p className="mp-note">{t(P("make.voiceNote"))}</p>
      {row}
    </section>
  );
}

type Fit = { installed: boolean; lang: string; langName: string; voices: string[] };

/** The Voice row outside Career (Named bots, a bot friend's card): the voices that fit their name's chat
 *  language with the Bots page's settings now and their sex (/api/botvoice/fit). No sex picked: a note to
 *  pick Man or Woman first (a voice is a man's or a woman's). */
export function FitVoicePick({ name, sex, value, onPick, busy, age = 25, ageWord = "" }: { name: string; sex: string; value: string; onPick: (v: string) => void; busy?: boolean; age?: number; /** gm_people's age word (kid, teen, adult, old), or "" (by years: age; none for a named bot without one) */ ageWord?: string }) {
  const { t } = useT("looks");
  const q = useQuery({
    queryKey: ["botvoice-fit", name, sex, ageWord],
    queryFn: ({ signal }) => getJsonAt<Fit>(`/api/botvoice/fit?name=${encodeURIComponent(name)}&sex=${encodeURIComponent(sex)}&age=${encodeURIComponent(ageWord)}`, null, signal),
    staleTime: 60000,
    enabled: sex === "m" || sex === "f",
  });
  const all = useVoices();
  if (!all.data?.installed) return null;
  if (sex !== "m" && sex !== "f") return <p className="muted vp-need" data-voice-need>{t("named.voiceNeedsSex")}</p>;
  return (
    <div className="vp-fit" data-voice-fit>
      <VoicePick compact gender={sex} age={age} value={value} fit={q.data?.voices ?? []} busy={busy || q.isFetching} onPick={onPick} />
      {q.data && <small className="muted">{t("named.voiceNote", { lang: q.data.langName })}</small>}
    </div>
  );
}
