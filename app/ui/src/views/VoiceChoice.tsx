// Voice commands' language and speech model (voice.rs: Prefs), one choice for this computer:
// Play voice and every server's voice use it, and a Linux server gets it when voice is set up
// there. Shown in both voice blocks (PlayVoice.tsx, Voice.tsx).
//
// - The language people talk in: Automatic (the app's language) or one of the app's languages.
//   Whisper is told it rather than guessing each line (a guess on two words is often wrong).
// - Base or Small, like AI Conversation's Light/Full: the one recommended for this PC tagged
//   (Small on a strong PC, or for a language Base is poor at), with an (i) that says what each
//   is. A pick that isn't downloaded downloads when voice is in use (its progress shows in the
//   block's model line).

import { AiSpecs } from "./AiSpecs";
import { useEffect } from "react";
import { ON_THIS_COMPUTER, postJson, useActions } from "../api";
import { Info, OptionsInfo, useToast } from "../ui";
import { LANGUAGES, isPseudo, serverText, tr, useLang } from "../i18n";
import { size } from "./SmarterChat";

export type VoiceSize = { size: "base" | "small"; bytes: number; downloaded: boolean; recommended: boolean; slow: boolean };
export type VoiceChoiceInfo = { lang: string; app_lang: string; effective: string; size: "base" | "small"; sizes: VoiceSize[]; cores: number; langs?: string[]; weak?: boolean };
type Reply = Partial<VoiceChoiceInfo> & { error?: string };

const tv = (k: string, v?: Record<string, string | number>) => tr(`misc:voiceChoice.${k}`, v);
/** Whisper's code for one of the app's ("pt-BR" -> "pt"), as voice.rs has it. */
const whisperCode = (code: string) => code.toLowerCase().split(/[-_]/)[0];
/** The app's languages voice understands (voice.rs LANGS, `known`; not the layout-test ones). */
const langs = (known?: string[]) => Object.entries(LANGUAGES).filter(([code]) => !isPseudo(code) && (!known || known.includes(whisperCode(code))));

let sentLang = "";
/** The app's language goes to voice.rs (for Automatic) at start and whenever it changes, from
 *  this computer's own window only (a phone in another language doesn't change it). App.tsx. */
export function useVoiceAppLang() {
  const lang = useLang((s) => s.lang);
  useEffect(() => {
    if (!ON_THIS_COMPUTER || isPseudo(lang) || sentLang === lang) return;
    sentLang = lang;
    postJson("/api/voice/prefs", { app_lang: lang }).catch(() => {
      sentLang = "";
    });
  }, [lang]);
}

/** `specs`: what the size needs on this computer (off where the page shows it by the switch) */
export function VoiceChoice({ choice, onChange, disabled, specs = true }: { choice?: VoiceChoiceInfo; onChange: () => void; disabled?: boolean; specs?: boolean }) {
  const toast = useToast();
  const { run, busy } = useActions();
  const saving = busy("voice:prefs");
  if (!choice) return null;

  const save = (body: { lang?: string; size?: string }) =>
    run("voice:prefs", async () => {
      const r = await postJson<Reply>("/api/voice/prefs", body).catch((): Reply => ({ error: tr("misc:voice.unreachable") }));
      if (r.error) toast(serverText(r), true);
      onChange();
    }, tr("misc:voice.saving"));

  // (Automatic in an app language voice doesn't understand is English, as voice.rs hears it)
  const appKnown = !choice.langs || choice.langs.includes(whisperCode(choice.app_lang || "en"));
  const appName = (appKnown ? LANGUAGES[choice.app_lang]?.name : undefined) ?? LANGUAGES.en?.name ?? "English";
  const current = choice.lang === "auto" ? "auto" : langs(choice.langs).find(([code]) => whisperCode(code) === whisperCode(choice.lang))?.[0] ?? choice.lang;
  const sizeName = (s: string) => (s === "small" ? tv("small") : tv("base"));
  const sizeNote = (s: string) => (s === "small" ? tv("smallInfo") : tv("baseInfo"));
  const label = tv("model");
  const cur = choice.sizes.find((s) => s.size === choice.size);

  return (
    <div className="stack-tight voice-choice">
      <div className="row between setting-line pv-row">
        <label className="pv-mic">
          <b>
            {tv("language")} <Info text={tv("languageInfo")} />
          </b>
          <select value={current} disabled={disabled || saving} onChange={(e) => save({ lang: e.target.value })}>
            <option value="auto">{tv("auto", { name: appName })}</option>
            {langs(choice.langs).map(([code, meta]) => (
              <option key={code} value={code}>
                {meta.name}
              </option>
            ))}
          </select>
        </label>
      </div>
      {choice.effective !== "en" && <p className="muted small-note">{tv("asSaid")}</p>}
      {choice.weak && <p className="muted small-note">{tv("weakLang")}</p>}

      <div className="sc-choice">
        <div className="sc-choice-head">
          <b id="voice-size">{label}</b>
          <OptionsInfo name={label} current={choice.size} options={choice.sizes.map((s) => ({ value: s.size, label: sizeName(s.size), note: sizeNote(s.size) }))} />
        </div>
        <div className="sc-choice-list" role="radiogroup" aria-labelledby="voice-size">
          {choice.sizes.map((s) => (
            <label key={s.size} className={`sc-choice-opt${s.size === choice.size ? " on" : ""}`}>
              <input type="radio" name="voice-size" value={s.size} checked={s.size === choice.size} disabled={disabled || saving} onChange={() => save({ size: s.size })} />
              <span className="sc-choice-body">
                <span className="sc-choice-title">
                  <b>{sizeName(s.size)}</b> <span className="muted">{size(s.bytes)}</span>
                </span>
                <small>{s.size === "small" ? tv("smallShort") : tv("baseShort")}</small>
                {s.recommended && <span className="tag ok">{tv("recommended")}</span>}
                <small className="muted">{s.downloaded ? tv("downloaded") : tv("notDownloaded")}</small>
              </span>
            </label>
          ))}
        </div>
        {saving && (
          <p className="sc-status" aria-live="polite">
            <span className="spinner" aria-hidden="true" />
            {tr("misc:voice.saving")}
          </p>
        )}
        {!saving && cur?.size === "small" && cur.slow && <p className="sc-status warn">{tv("smallSlow")}</p>}
        {specs && <AiSpecs k={choice.size === "small" ? "speech_small" : "speech_base"} />}
      </div>
    </div>
  );
}
