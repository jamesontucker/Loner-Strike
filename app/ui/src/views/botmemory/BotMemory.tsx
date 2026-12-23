// Bots › Memory (2.0, BEYOND-CAREER.md section 2, step A2): what bots remember about you in Play.
// The switch first; then one compact row per bot (name, its nickname for you, how it feels, how many
// memories, last played; newest first), found by a search and filters, 20 at a time with Show more.
// A row opens inline: its memories in plain words by kind, Forget on each, Forget me for the bot.
// Clear all at the foot. Your hosted servers' bots have their own switch and clear, each in its own
// AI & voice tab (ServerMemory.tsx). Everything here stays on this computer.
import { useMemo, useState } from "react";
import { useActions } from "../../api";
import { useT } from "../../i18n";
import { BusyButton, LoadError, useConfirm, useToast } from "../../ui";
import { useBotMemory, useMemoryPost, type BotMemory as Bot } from "./api";
import { BotMemoryDetail, feelingWord, lastPlayed, shortDate } from "./Detail";
import "./botmemory.css";
import { MemorySwitch } from "./MemorySwitch";
import { EditInPeople } from "../tools/people/editLink";

const PAGE = 20;
type Filter = "all" | "likes" | "dislikes" | "bad";
const FILTERS: Filter[] = ["all", "likes", "dislikes", "bad"];

const passes = (b: Bot, f: Filter) =>
  f === "all" || (f === "likes" ? (b.numbers?.feeling ?? 0) >= 10 : f === "dislikes" ? (b.numbers?.feeling ?? 0) <= -10 : b.moments.some((m) => !m.good));

function Row({ b, open, onToggle }: { b: Bot; open: boolean; onToggle: () => void }) {
  const { t } = useT("botmemory");
  const bad = b.moments.filter((m) => !m.good).length;
  const at = lastPlayed(b);
  const feel = b.numbers ? feelingWord(b.numbers.feeling) : null;
  const id = `bm-row-${b.bot.replace(/[^A-Za-z0-9_-]/g, "_")}`;
  return (
    <li className={`bm-row${open ? " open" : ""}`}>
      <button type="button" className="bm-row-head" aria-expanded={open} aria-controls={id} onClick={onToggle}>
        <span className="bm-chev" aria-hidden="true" />
        <span className="bm-row-name">
          <b>{b.bot}</b>
          {b.nickname && <span className="bm-nick">{t("nick", { nick: b.nickname })}</span>}
        </span>
        <span className={`bm-feel ${feel ?? "none"}`}>{feel ? t(`feelShort.${feel}`) : t("feelShort.none")}</span>
        <span className="bm-count">
          {b.moments.length ? t("count", { count: b.moments.length }) : t("countNone")}
          {bad > 0 && <span className="bm-bad"> · {t("countBad", { count: bad })}</span>}
        </span>
        <span className="bm-last muted">{at ? t("last", { date: shortDate(at) }) : ""}</span>
      </button>
      {open && (
        <div id={id} className="bm-row-body">
          <BotMemoryDetail b={b} />
          {/* (who they are: Bot people's editor, on them) */}
          {!b.bot.includes("#") && <p className="bm-edit"><EditInPeople name={b.bot} /></p>}
        </div>
      )}
    </li>
  );
}

export default function MemoryTab() {
  const { t } = useT("botmemory");
  const q = useBotMemory();
  const ask = useConfirm();
  const toast = useToast();
  const post = useMemoryPost();
  const { run, busy } = useActions();
  const [find, setFind] = useState("");
  const [filter, setFilter] = useState<Filter>("all");
  const [shown, setShown] = useState(PAGE);
  const [open, setOpen] = useState<string | null>(null);
  const v = q.data;
  const all = useMemo(() => [...(v?.bots ?? [])].sort((a, b) => lastPlayed(b) - lastPlayed(a) || a.bot.localeCompare(b.bot)), [v]);
  const list = useMemo(() => {
    const w = find.trim().toLowerCase();
    return all.filter((b) => passes(b, filter) && (!w || b.bot.toLowerCase().includes(w) || b.nickname.toLowerCase().includes(w)));
  }, [all, find, filter]);
  const clearAll = async () => {
    if (!(await ask(t("clearAll.ask"), { ok: t("clearAll.ok"), danger: true }))) return;
    await run("botmemory:clear:all", async () => {
      const r = await post("clear", {});
      if (r.ok === false) return toast(r.error ?? t("unreachable"), true);
      toast(t("clearAll.done"));
    }, t("clearing"));
  };
  if (q.isError) return <LoadError title={t("title")} text={t("unreachable")} onRetry={() => q.refetch()} />;
  if (!v) return <p className="muted"><span className="spinner" aria-hidden="true" />{t("loading")}</p>;
  const total = all.length;
  const page = list.slice(0, shown);
  return (
    <div className="stack bm-page">
      <p className="muted page-note">{t("note")}</p>
      <section className="panel settings-list bm-settings" aria-label={t("switch.title")}>
        <MemorySwitch on={v.on} game={v.game} />
        {!v.game && <p className="muted bm-nogame">{t("noGame")}</p>}
        <p className="muted bm-small bm-servers-line">{t("serversLine")}</p>
      </section>

      <section className="bm-bots" aria-label={t("botsTitle")}>
        <div className="bm-bots-head">
          <div>
            <h3>{t("botsTitle")}</h3>
            <p className="muted bm-small">{total ? t("botsNote", { count: total }) : ""}</p>
          </div>
          {total > 0 && (
            <input type="search" className="search bm-find" placeholder={t("find")} aria-label={t("find")} value={find} onChange={(e) => (setFind(e.target.value), setShown(PAGE))} />
          )}
        </div>
        {total > 0 && (
          <div className="chips bm-filters" role="group" aria-label={t("filters")}>
            {FILTERS.map((f) => (
              <button key={f} type="button" className="chip" aria-pressed={filter === f} onClick={() => (setFilter(f), setShown(PAGE))}>
                {t(`filter.${f}`)}
              </button>
            ))}
          </div>
        )}
        {total === 0 ? (
          <div className="panel bm-empty">
            <p>{t("empty")}</p>
            <p className="muted bm-small">{t("emptyHow")}</p>
          </div>
        ) : list.length === 0 ? (
          <p className="muted">{find.trim() ? t("noMatch", { q: find.trim() }) : t("noFilterMatch")}</p>
        ) : (
          <>
            <ul className="panel bm-list">
              {page.map((b) => (
                <Row key={b.bot} b={b} open={open === b.bot} onToggle={() => setOpen(open === b.bot ? null : b.bot)} />
              ))}
            </ul>
            <div className="bm-more">
              <span className="muted bm-small">{t("showing", { shown: page.length, count: list.length })}</span>
              {list.length > shown && (
                <button type="button" className="btn" onClick={() => setShown(shown + PAGE)}>
                  {t("showMore", { count: Math.min(PAGE, list.length - shown) })}
                </button>
              )}
            </div>
          </>
        )}
      </section>

      <section className="panel bm-danger">
        <div>
          <b>{t("clearAll.title")}</b>
          <p className="muted bm-small">{t("clearAll.note")}</p>
        </div>
        <BusyButton className="btn danger" busy={busy("botmemory:clear:all")} disabled={!v.game || total === 0} label={t("clearAll.button")} busyLabel={t("clearing")} onClick={clearAll} />
      </section>
      <p className="muted bm-small bm-foot">{t("careerNote")}</p>
    </div>
  );
}
