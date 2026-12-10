// Rivalries (mockup v6 07-rivalries): the hottest rival's head-to-head, its heat meter and label
// (derby, grudge), how it got here, the memorable moments, what a derby night does, and the list
// of your rivals (three active at most; a cooled one turns friendly). rivalry.rs view.
import { useState } from "react";
import { fmtDate, useT } from "../../../i18n";
import { Crest } from "../art";
import type { TabProps } from "../tabProps";
import { clanOf, roundName } from "../weekKit";
import "../week.css";
import "./league-more.css";
import { ClanLink, nightKind, postText } from "./leagueKit";
import type { Rival } from "./types-league";
import { ShareButton } from "../../../share/ShareButton";
import { card } from "../../../share/cards";
import { clanRef, crestImages } from "../shareCards";
import { FLAGS } from "./flags";

/** how a rivalry stands now: "grudge", "derby", "rivals", "friendly", "quiet" */
export function rivalWord(r: Rival) {
  if (r.friendly) return "friendly";
  if (r.active && r.label === "grudge") return "grudge";
  if (r.active && r.label === "derby") return "derby";
  if (r.active) return "rivals";
  return "quiet";
}

export default function Rivals({ view, openTab }: TabProps) {
  const { t } = useT("career");
  const c = view.career;
  const rv = view.more?.rivalry;
  const list = (rv?.rivals ?? []).filter((r) => r.active || r.friendly || r.heat > 0 || r.w + r.l > 0).sort((a, b) => Number(b.active) - Number(a.active) || b.heat - a.heat || b.w + b.l - (a.w + a.l));
  const [pick, setPick] = useState<string | null>(null);
  const focus = list.find((r) => r.clan === pick) ?? list[0];
  const looks = (view.more?.looks.rivals ?? []).find((x) => x.clan === focus?.clan)?.looks as { champion?: boolean; jersey?: boolean; sponsor?: string | null } | undefined;
  return (
    <div className="wk-page lgm" data-more="Rivals">
      <section className="wk-hdr">
        <div>
          <h2>{t("moreLeague.rivals.title")}</h2>
          <p className="wk-dim">{t("moreLeague.rivals.sub")}</p>
        </div>
      </section>
      {!focus ? (
        <div className="wk-box lg-empty" data-empty="rivals">
          <h2>{t("moreLeague.rivals.noneTitle")}</h2>
          <p>{t("moreLeague.rivals.none")}</p>
        </div>
      ) : (
        <div className="lg-g21">
          <Focus r={focus} view={view} openTab={openTab} looks={looks} />
          <div>
            <div className="wk-box">
              <h2>{t("moreLeague.rivals.derbyTitle")}</h2>
              <ul className="lg-lst">
                {[0, 1, 2, 3].map((i) => <li key={i}>{t(`moreLeague.rivals.derby.${i}`)}</li>)}
              </ul>
            </div>
            <div className="wk-box lg-mt">
              <h2>{t("moreLeague.rivals.listTitle")}</h2>
              <table className="lg-tbl">
                <thead>
                  <tr>
                    <th>{t("moreLeague.rivals.clan")}</th>
                    <th>{t("moreLeague.rivals.h2h")}</th>
                    <th>{t("moreLeague.rivals.now")}</th>
                  </tr>
                </thead>
                <tbody>
                  {list.map((r) => {
                    const w = rivalWord(r);
                    const cl = clanOf(c, r.clan);
                    return (
                      <tr key={r.clan} data-rival={r.clan}>
                        <td>
                          <button type="button" className="lg-pickr" aria-pressed={r === focus} onClick={() => setPick(r.clan)}>
                            {cl && <Crest clan={cl} size={18} />}
                            {r.name}
                          </button>
                        </td>
                        <td>{`${r.w} – ${r.l}`}</td>
                        <td className={w === "grudge" ? "lg-bad" : w === "friendly" ? "lg-ok" : ""}>{t(`moreLeague.rivals.word.${w}`)}</td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
              <p className="lg-note lg-mt8">{t("moreLeague.rivals.listNote", { max: rv?.max ?? 3 })}</p>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

function Focus({ r, view, openTab, looks }: { r: Rival; view: TabProps["view"]; openTab: TabProps["openTab"]; looks?: { champion?: boolean; jersey?: boolean; sponsor?: string | null } }) {
  const { t } = useT("career");
  const c = view.career;
  const them = clanOf(c, r.clan);
  const next = c.nights.find((n) => n.state !== "done" && n.vs === r.clan);
  const label = r.active && (r.label === "derby" || r.label === "grudge") ? r.label : "";
  const nextText = next ? (next.at ? fmtDate(next.at * 1000, { weekday: "long", hour: "numeric", minute: "2-digit" }) : roundName(c, next) || nightKind(t, next)) : "";
  const why = r.why ?? [];
  const moments = [...(r.moments ?? [])].reverse();
  return (
    <div className="wk-box" data-focus={r.clan}>
      <div className="lg-mvs">
        <div>
          <Crest clan={c.clan} size={70} />
          <b>{c.clan.name}</b>
        </div>
        <span className="lg-sc small">{`${r.w} – ${r.l}`}</span>
        <div className="r">
          {them && <Crest clan={them} size={70} />}
          <b><ClanLink c={c} id={r.clan} openTab={openTab}>{r.name}</ClanLink></b>
        </div>
      </div>
      {FLAGS.share && (
        <div className="wk-row lg-mt8" style={{ justifyContent: "center" }}>
          <ShareButton
            card={async () => {
              const last = [...c.nights].reverse().find((n) => n.state === "done" && n.vs === r.clan && n.result?.score);
              return card(
                "rivalry",
                {
                  title: t(`moreLeague.rivals.word.${rivalWord(r)}`),
                  clan: clanRef(c.clan),
                  rival: clanRef(them ?? { name: r.name, tag: "" }),
                  head_to_head: `${r.w}-${r.l}`,
                  label: t("moreLeague.rivals.h2h"),
                  ...(last?.result ? { result: { score_a: last.result.score[0], score_b: last.result.score[1] }, map: last.map } : {}),
                },
                { images: await crestImages(c.clan, them) },
              );
            }}
          />
        </div>
      )}
      {(label || next || looks?.champion || looks?.jersey || looks?.sponsor) && (
        <div className="wk-row lg-mt8" style={{ justifyContent: "center" }}>
          {(label || next) && (
            <span className={`lg-tag${label ? " bad" : ""}`} style={{ fontSize: 14 }}>
              {[label ? t(`moreLeague.rivals.tag.${label}`) : t("moreLeague.rivals.tag.next"), nextText].filter(Boolean).join(" · ")}
            </span>
          )}
          {looks?.champion && <span className="lg-tag">{t("moreLeague.rivals.looks.champion")}</span>}
          {looks?.jersey && <span className="lg-tag">{t("moreLeague.rivals.looks.jersey")}</span>}
          {looks?.sponsor && <span className="lg-tag">{t("moreLeague.rivals.looks.sponsor")}</span>}
        </div>
      )}
      <h3 className="lg-mt">{t("moreLeague.rivals.meter")}</h3>
      <div className="lg-meter heat" role="meter" aria-label={t("moreLeague.rivals.meter")} aria-valuemin={0} aria-valuemax={100} aria-valuenow={r.heat} aria-valuetext={t(`moreLeague.rivals.word.${rivalWord(r)}`)}>
        <i style={{ left: `${Math.max(0.5, Math.min(99.5, r.heat))}%` }} />
      </div>
      <div className="lg-meterl">
        {["friendly", "rivals", "heated", "badBlood"].map((k) => <span key={k}>{t(`moreLeague.rivals.scale.${k}`)}</span>)}
      </div>
      <h3 className="lg-mt">{t("moreLeague.rivals.how")}</h3>
      <ul className="lg-deltas lg-mt8">
        {why.map((k, i) => (
          <li key={i} className="m">
            <u>+</u>
            {postText(k, {})}
          </li>
        ))}
        {r.w + r.l > 0 && (
          <li className="m">
            <u>+</u>
            {t("moreLeague.rivals.met", { count: r.w + r.l, w: r.w, l: r.l })}
          </li>
        )}
        <li className="c">
          <u>−</u>
          {t("moreLeague.rivals.cools")}
        </li>
      </ul>
      <h3 className="lg-mt">{t("moreLeague.rivals.moments")}</h3>
      {moments.length ? (
        <ul className="lg-lst lg-mt8">
          {moments.map((m, i) => (
            <li key={i}>{`${postText(m.key, m.args)}, ${t("moreLeague.when.long", { season: t(`seasons.${m.season || "spring"}`), year: m.year, week: m.week })}`}</li>
          ))}
        </ul>
      ) : (
        <p className="wk-sm wk-dim lg-mt8">{t("moreLeague.rivals.noMoments")}</p>
      )}
    </div>
  );
}
