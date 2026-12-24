// The scrapbook (mockup v7 01, Clan > Scrapbook): each night's final scoreboard, drawn by the
// app from the real result in the game's TAB look (feel/art.rs), and the person's own F5
// screenshots from that night, newest first. The cards are pictures in the career's folder.
import { useState } from "react";
import { postJson, useActions } from "../../../api";
import { useT } from "../../../i18n";
import { nightKind } from "../more/leagueKit";
import { BusyButton, useConfirm, useToast } from "../../../ui";
import { Hdr } from "../more/peopleKit";
import { moreArg } from "../more/pages";
import type { TabProps } from "../tabProps";
import { failed, type Fail, type View } from "../types";
import { clanName } from "../weekKit";
import { goalText, scrapUrl } from "./types";
import "./feel.css";

const K = (s: string) => `gameFeel.scrap.${s}`;

export default function Scrapbook({ view, setView, openTab }: TabProps) {
  const { t } = useT("career");
  const toast = useToast();
  const ask = useConfirm();
  const { run, busy } = useActions();
  const c = view.career;
  const book = view.feel?.scrapbook ?? [];
  const [pick, setPick] = useState(() => moreArg());
  const [pic, setPic] = useState(0);
  // (picked by the night's uid, unique across seasons: After the match opens it by this season's)
  const at = Math.max(0, book.findIndex((b) => b.night === pick));
  const s = book[at];
  if (!s) {
    return (
      <div className="mp" data-feel-scrapbook>
        <Hdr title={t(K("title"))} sub={t(K("sub"))} />
        <section className="mp-box feel-empty mp-dim">
          {t(K("empty"))}{" "}
          {/* (careerux: the empty scrapbook says how to fill it) */}
          {openTab && <button type="button" className="link inline" onClick={() => openTab("m-world")}>{t("menu.scrapOn")}</button>}
        </section>
      </div>
    );
  }
  // (this season's night, for its label: a cup round, a rest night; a past season's has only its kind)
  const night = !s.past && s.id ? c.nights.find((n) => n.id === s.id) : undefined;
  const nameOf = (b: typeof s) => (b.past && b.vsName ? b.vsName : clanName(c, b.vs));
  const vs = nameOf(s);
  const shown = s.pictures[Math.min(pic, s.pictures.length - 1)];
  const tag = c.others.find((o) => o.id === s.vs)?.tag ?? vs;
  const remove = async () => {
    if (!(await ask(t(K("deleteAsk")), { ok: t(K("delete")), danger: true }))) return;
    await run(`feel:scrap:${s.night}`, async () => {
      const v = await postJson<View | Fail>(`/api/career/${encodeURIComponent(c.id)}/feel`, { do: "scrapDelete", night: s.night }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(v)) return toast(v.error, true);
      setView(v);
      setPic(0);
    }, t(K("deleting")));
  };
  return (
    <div className="mp" data-feel-scrapbook>
      <Hdr title={t(K("title"))} sub={t(K("sub"))} />
      <section className="mp-box feel-scrap">
        <figure className="feel-polaroid">
          <img src={scrapUrl(c.id, shown)} alt={t(K("alt"), { us: c.clan.tag, them: tag, map: s.map })} />
          <figcaption>{t(K("caption"), { us: c.clan.tag, a: s.score[0], b: s.score[1], them: vs, map: s.map })}</figcaption>
        </figure>
        <div className="feel-scrap-side">
          <h2>{night ? nightKind(t, night) : s.kind ? t(`night.${s.kind}`) : ""} · {t("night.vs", { clan: vs })}</h2>
          {s.past && s.season && <p className="mp-dim mp-sm" data-scrap-past>{t(K("from"), { season: t(`seasons.${s.season}`), year: s.year })}</p>}
          <ul className="feel-list">
            <li>{t(K("fromStats"))}</li>
            {s.pictures.length > 1 && <li>{t(K("shots"), { count: s.pictures.length - 1 })}</li>}
            {s.lines.map((l, i) => <li key={i} className="done"><b>{goalText(l, "done")}</b><small>{goalText(l, "rewardText")}</small></li>)}
          </ul>
          {s.pictures.length > 1 && (
            <div className="feel-thumbs" role="group" aria-label={t(K("pictures"))}>
              {s.pictures.map((p, i) => (
                <button key={p} type="button" aria-pressed={i === pic} onClick={() => setPic(i)}>
                  <img src={scrapUrl(c.id, p)} alt={t(K("thumb"), { n: i + 1 })} />
                </button>
              ))}
            </div>
          )}
          <div className="feel-row">
            <a className="btn" href={scrapUrl(c.id, shown)} download={shown}>{t(K("save"))}</a>
            <BusyButton className="btn danger" busy={busy(`feel:scrap:${s.night}`)} label={t(K("delete"))} busyLabel={t(K("deleting"))} onClick={() => void remove()} />
          </div>
        </div>
      </section>
      {book.length > 1 && (
        <section className="mp-box mp-mt">
          <h2>{t(K("all"))}</h2>
          <div className="feel-thumbs">
            {book.map((b) => (
              <button key={b.night} type="button" aria-pressed={b.night === s.night} onClick={() => (setPick(b.night), setPic(0))} title={`${nameOf(b)} ${b.score[0]} : ${b.score[1]}${b.past && b.season ? ` · ${t(`seasons.${b.season}`)} ${b.year}` : ""}`}>
                <img src={scrapUrl(c.id, b.pictures[0])} alt={t(K("caption"), { us: c.clan.tag, a: b.score[0], b: b.score[1], them: nameOf(b), map: b.map })} />
              </button>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
