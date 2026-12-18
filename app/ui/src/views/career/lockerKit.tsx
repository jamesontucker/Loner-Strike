// The Locker room's questions with what they're about and what each answer does (career/deck.rs
// view: "locker" in the career's view). A first-time player sees, before picking, why it matters
// and what every answer changes (feelings, morale, money, the lineup, a rivalry, the reputation),
// and the answer that's picked for them if they don't reply before the next night.
import { hasText, useT } from "../../i18n";
import { careerKey, gk } from "./parts";
import type { Career as CareerData, Event, View } from "./types";
import "./locker.css";

export type Fx = { k: string; n?: number; role?: string; who?: string };
export type LockerPending = { i: number; id: string; key: string; ctx: string; choices: number; fx: Fx[][]; default: number | null; deck: boolean; /** what the clan fund can pay (deck.rs view; an older app's view has none) */ affordable?: boolean[] };
export type LockerView = { pending: LockerPending[] };

/** the view's Locker room part (an older app's view has none) */
export const lockerOf = (v: View | null | undefined) => (v as (View & { locker?: LockerView }) | null | undefined)?.locker;

export { careerKey };

/** what an effect does for you: good, bad, or neither */
export function fxTone(k: string) {
  if (/(Up|In|Good)$/.test(k) && k !== "heatUp") return "good";
  if (/(Down|Out|Bad)$/.test(k) && k !== "heatDown") return "bad";
  return "";
}

/** One effect in words ("Leek likes you more", "$40 out of the clan fund") */
export function useFxText() {
  const { t } = useT("lockerroom");
  return (fx: Fx, asker: string, hintKey: string, args: Record<string, unknown>) => {
    if (fx.k === "hint") return t(hintKey, args as Record<string, string>);
    const who = (fx.role ? fx.who : asker) || t("fx.someone");
    const big = (fx.k === "feelUp" || fx.k === "feelDown") && (fx.n ?? 0) >= 2 ? "Big" : "";
    return t(`fx.${fx.k}${big}`, { who, n: String(fx.n ?? "") });
  };
}

/** The waiting question in a conversation: what's going on, the answers with what each does, and
 *  what happens if you don't answer */
export function LockerAnswer({ c, e, info, count, textKey, sending, busyLabel, onPick }: {
  c: CareerData;
  e: Event & { i: number };
  info: LockerPending | undefined;
  count: number;
  textKey: string;
  sending: boolean;
  busyLabel: string;
  onPick: (choice: number) => void;
}) {
  const { t } = useT("career");
  const { t: tl } = useT("lockerroom");
  const fxText = useFxText();
  const asker = e.who === "*" ? "" : c.players.find((p) => p.id === e.who)?.name ?? e.who;
  const args = { ...(e.args as Record<string, string>), asker };
  const ctx = info?.ctx && hasText(info.ctx) ? t(info.ctx, args) : "";
  const label = (k: number) => t(gk(`${textKey}.choices.${k}.label`, e.args.g, e.args.off), e.args as Record<string, string>);
  return (
    <div className="career-irc-answer" aria-busy={sending || undefined} data-event={e.id}>
      <p>{asker ? t("locker.waiting", { name: asker }) : tl("ui.waiting")}</p>
      {ctx && (
        <div className="lk-ctx" role="note">
          <b>{tl("ui.why")}</b> {ctx}
        </div>
      )}
      {Array.from({ length: count }, (_, k) => {
        const fx = info?.fx[k] ?? [];
        // (money the clan fund doesn't have: greyed out with why, never spent; story.rs answer)
        const short = info?.affordable?.[k] === false;
        return (
          <button key={k} type="button" className={`career-irc-choice lk-choice${short ? " lk-short" : ""}`} disabled={sending || short} aria-describedby={short ? `lk-short-${e.i}-${k}` : undefined} onClick={() => onPick(k)} data-choice={k}>
            <span className="career-irc-n" aria-hidden="true">{sending ? <span className="spinner" /> : k + 1}</span>
            <span className="lk-choice-main">
              <span className="lk-label">{sending ? busyLabel : label(k)}</span>
              {info && !sending && (
                <span className="lk-fx" aria-label={tl("ui.does")}>
                  {fx.length === 0 ? (
                    <span className="lk-chip">{tl("ui.nothing")}</span>
                  ) : (
                    fx.map((x, j) => (
                      <span key={j} className={`lk-chip ${fxTone(x.k)}`} title={x.k.startsWith("morale") || x.k.startsWith("team") ? tl("fx.morale") : undefined}>
                        {fxText(x, asker, `${textKey}.choices.${k}.hint`, e.args)}
                      </span>
                    ))
                  )}
                </span>
              )}
              {short && !sending && <span className="lk-short-why" id={`lk-short-${e.i}-${k}`}>{tl("ui.cantAfford", { fund: String(c.fund) })}</span>}
            </span>
          </button>
        );
      })}
      {info && (
        <p className="lk-default">{info.default !== null ? tl("ui.defaultNote", { n: String(info.default + 1) }) : tl("ui.mustAnswer")}</p>
      )}
    </div>
  );
}

/** the choices' labels (for a typed answer: it counts as the nearest one) */
export function choiceLabels(t: (k: string, v?: Record<string, string>) => string, e: Event, textKey: string, count: number) {
  return Array.from({ length: count }, (_, k) => t(gk(`${textKey}.choices.${k}.label`, e.args.g, e.args.off), e.args as Record<string, string>));
}
