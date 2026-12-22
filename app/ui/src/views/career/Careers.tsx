// Careers, the start page (mockup v5 01-careers, 02-careers-first-time): Continue the last
// career, your other careers with Open and More, New career, import a career file, the Hall of
// Fame and graveyard with a memorial. With no career yet: the first-time hero and Quick start.
import { useEffect, useState, useSyncExternalStore } from "react";
import { TO_HALL } from "./PastSeasons";
import { getJson, ON_THIS_COMPUTER, postJson, useActions } from "../../api";
import { fmtDate, fmtFixed, Trans, useT, type T } from "../../i18n";
import { Menu } from "../../menu";
import { BusyButton, useConfirm, useToast } from "../../ui";
import { Crest } from "./art";
import { Term } from "./glossary";
import { Portrait } from "./models";
import { FilePick, MemorialBody, saveFile, type Tab } from "./parts";
import { careerPart, fetchParts, saveBlob, sizeText, type ExportSize } from "./careerFile";
import { failed, type Fail, type Memorial, type Moment, type Summary, type View } from "./types";
import "./rooms.css";
import CareerReminders from "../notify/CareerReminders";
import { CoopClan, CoopJoined } from "./coop/CoopFriend";
import { useAppInfo } from "../../queries";
import { NoGameHelp } from "../NoGameHelp";
import { DocsLink } from "../DocsLink";

type HallEntry = Memorial & { clan?: string; career?: string };

/** a size on disk: "420 MB", "1.8 GB" */
export function diskSize(mb: number) {
  return mb >= 1000 ? `${fmtFixed(mb / 1024, 1)} GB` : `${Math.round(mb)} MB`;
}

/** "tonight, 9:52 pm", "Sunday, 9:14 pm", "three weeks ago" */
function lastPlayed(at: number, t: T) {
  if (!at) return "";
  const d = new Date(at * 1000);
  const now = new Date();
  const time = fmtDate(d, { hour: "numeric", minute: "2-digit" });
  const days = Math.floor((new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime() - new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime()) / 86400000);
  if (days <= 0) return t(d.getHours() >= 18 ? "rooms.careers.today" : "rooms.careers.todayDay", { time });
  if (days === 1) return t("rooms.careers.yesterday", { time });
  if (days < 7) return t("rooms.careers.daysAgo", { day: fmtDate(d, { weekday: "long" }), time });
  if (days < 28) return t("rooms.careers.weeksAgo", { count: Math.floor(days / 7) });
  return fmtDate(d, { month: "long", day: "numeric" });
}

export default function Careers({ list, current, view, open, create, quick, starting, importCareer, importing, reload, onDeleted, setView }: { list: Summary[]; current: string; view: View | null; open: (id: string, tab?: Tab) => void; create: () => void; quick?: () => void; starting?: boolean; importCareer: (file: File) => void; importing: boolean; reload: () => void; onDeleted: (id: string) => void; setView: (v: View) => void }) {
  const { t } = useT("career");
  const app = useAppInfo();
  const noGame = app.isSuccess && !app.data?.game;
  const [hall, setHall] = useState<HallEntry[] | null>(null);
  const [rounds, setRounds] = useState<GreatRound[]>([]);
  // co-op: a clan this app plays in as a friend, open in place of the list
  const [clan, setClan] = useState<string | null>(null);
  useEffect(() => {
    getJson<{ hall: HallEntry[]; rounds?: GreatRound[] }>("/api/career/hall")
      .then((r) => (setHall(Array.isArray(r?.hall) ? r.hall : []), setRounds(Array.isArray(r?.rounds) ? r.rounds : [])))
      .catch(() => setHall([]));
  }, []);
  // (League › Past seasons' Hall of Fame: the page opens at it, once the hall is in; UX-d P6)
  useEffect(() => {
    if (hall === null) return;
    let go = false;
    try {
      go = sessionStorage.getItem(TO_HALL) === "1";
      sessionStorage.removeItem(TO_HALL);
    } catch {
      /* private window */
    }
    if (go) requestAnimationFrame(() => document.querySelector(".career-graveyard")?.scrollIntoView({ block: "start" }));
  }, [hall]);
  const alive = list.filter((s) => !s.dead);
  const fallen = list.filter((s) => s.dead);
  const cur = alive.find((s) => s.id === current) ?? alive[0];
  const rest = alive.filter((s) => s !== cur);
  const total = alive.reduce((n, s) => n + (s.card?.mb ?? 0), 0);
  const graveyard = <Graveyard hall={hall ?? []} fallen={fallen} open={open} rounds={rounds} />;
  if (clan) return <CoopClan id={clan} back={() => setClan(null)} />;
  const joined = <CoopJoined openClan={setClan} />;

  if (!cur) {
    return (
      <div className="career rooms-start">
        <section className="rooms-first">
          <div>
            <span className="rooms-kicker">{t("rooms.careers.firstKicker")}</span>
            <h1>{t("rooms.careers.firstTitle")}</h1>
            <ul className="rooms-why">
              <li><b>{t("rooms.careers.why1b")}</b> {t("rooms.careers.why1")}</li>
              <li><b>{t("rooms.careers.why2b")}</b> <Trans t={t} k="rooms.careers.why2" components={{ 0: <Term k="scrim" /> }} /></li>
              <li><b>{t("rooms.careers.why3b")}</b> {t("rooms.careers.why3")}</li>
            </ul>
            {noGame ? (
              // B-W3 (c13 Windows bench): Career needs the game; said here, before any setting up
              <NoGameHelp className="no-game-help rooms-nogame" title={t("rooms.noGame.title")} need={t("rooms.noGame.need")} compact />
            ) : (
              <div className="rooms-first-go">
                <button type="button" className="btn primary large rooms-xl" disabled={!!starting} onClick={create}>{t("rooms.careers.startFirst")}</button>
                <DocsLink to="career-start" what={t("rooms.careers.firstTitle")} small={false} />
                {/* (careerux: New career opens on Quick start, which shows what you get before you start) */}
              </div>
            )}
            <p className="rooms-dim rooms-small">
              <Trans t={t} k="rooms.careers.newWords" components={{ 0: <Term k="scrim" />, 1: <Term k="open" /> }} />
            </p>
          </div>
          <div className="rooms-first-art" aria-hidden="true">
            <Portrait id="first-t" name="" game={app.data?.game?.id ?? "cstrike"} size={220} className="rooms-first-man" />
            <Portrait id="first-ct" name="" game={app.data?.game?.id ?? "cstrike"} size={190} className="rooms-first-man two" />
          </div>
        </section>
        {/* (careerux: a first-timer gets the hero and two small links: import, a friend's clan; no
            "No careers yet" box; the Hall of Fame only once there's something in it) */}
        <p className="rooms-dim rooms-small">
          <Trans t={t} k="rooms.careers.noneText" components={{ 0: <FilePick link accept=".lscareer,.json" disabled={importing} onFile={importCareer} /> }} />
        </p>
        {joined}
        {(fallen.length > 0 || (hall?.length ?? 0) > 0 || rounds.length > 0) && graveyard}
      </div>
    );
  }

  return (
    <div className="career rooms-start">
      <header className="rooms-hdr">
        <div>
          <h1>{t("rooms.careers.title")}</h1>
          <p className="rooms-dim">{t("rooms.careers.sub")}</p>
        </div>
        <div className="rooms-row">
          <FilePick label={t("rooms.careers.import")} accept=".lscareer,.json" disabled={importing} onFile={importCareer} />
          {/* (Continue is the page's one main button; New career is the second way) */}
          <BusyButton className="btn" busy={importing} label={t("rooms.careers.newCareer")} busyLabel={t("first.starting")} onClick={create} />
          <DocsLink to="career" what={t("rooms.careers.title")} small={false} />
        </div>
      </header>
      {/* the phone: the computer's Career notifications and the next nights */}
      {!ON_THIS_COMPUTER && <CareerReminders />}
      <ContinueCard s={cur} view={view?.career.id === cur.id ? view : null} open={open} reload={reload} onDeleted={onDeleted} setView={setView} />
      {rest.length > 0 && (
        <>
          <h2 className="rooms-subh">{t("rooms.careers.other")} <span className="rooms-dim">{rest.length}</span></h2>
          <section className="rooms-cars">
            {rest.map((s) => <CareerRow key={s.id} s={s} total={total} open={open} reload={reload} onDeleted={onDeleted} />)}
          </section>
        </>
      )}
      {joined}
      {(fallen.length > 0 || (hall?.length ?? 0) > 0 || rounds.length > 0) && graveyard}
    </div>
  );
}

const gameName = (g: string, t: (k: string) => string) => t(`rooms.careers.games.${g === "czero" ? "czero" : "cstrike"}`);

/** Relaxed / Standard / Hardcore, Own pace / Real time, and what was lost */
function Badges({ s }: { s: Summary }) {
  const { t } = useT("career");
  const level = s.consequences ?? "standard";
  const pace = s.pace === "realtime" ? "realtime" : "own";
  return (
    <div className="rooms-bdgs">
      <span className={`rooms-bdg ${level}`}>{t(`rooms.careers.badges.${level}`)}</span>
      <span className={`rooms-bdg ${pace}`}>{t(`rooms.careers.badges.${pace}`)}</span>
      {level === "hardcore" && pace === "realtime" && <span className="rooms-bdg ultimate">{t("rooms.careers.badges.ultimate")}</span>}
      {s.badgeLost && <span className="rooms-bdg gone">{t("rooms.careers.badges.wasHardcore")}</span>}
      {s.custom && <span className="rooms-bdg custom" data-custom-badge>{t("morePeople.nc.badge")}</span>}
      {s.length === "short" && <span className="rooms-bdg own" data-length="short">{t("rooms.newc.lengths.short.season")}</span>}
      {s.startYear && s.startYear !== 2004 && <span className="rooms-bdg own" data-start-year={s.startYear}>{t("rooms.careers.fromYear", { year: s.startYear })}</span>}
    </div>
  );
}

/** "CS 1.6, CXL Open (North America), Open league. Spring 2004, week 5." */
function LeagueLine({ s, long }: { s: Summary; long?: boolean }) {
  const { t } = useT("career");
  const k = s.card;
  const when = t("header.when", { season: t(`seasons.${s.season || "spring"}`), year: s.year, week: s.week });
  if (!k?.league) return <>{t("rooms.careers.noLeague", { game: gameName(s.game, t), when })}</>;
  const vars = { game: gameName(s.game, t), league: k.league.name, region: t(`regions.${k.region || "us"}`), division: k.league.divisionName || t(`ladder.divisions.${k.league.division}`), when };
  if (!long) return <>{t("rooms.careers.leagueLineShort", vars)}{k.takeover ? `. ${t("rooms.careers.tookOver")}` : ""}</>;
  return <Trans t={t} k="rooms.careers.leagueLine" vars={vars} components={{ 0: <Term k="open" /> }} />;
}

/** "Captain, Anchor. A bot calls." */
function roleLine(s: Summary, t: T) {
  const r = s.card?.role;
  if (!r) return "";
  const who = r.caller === "you" ? t("rooms.careers.callsYou") : t("rooms.careers.callsBot", { name: r.caller });
  return r.kind === "coach" ? `${t("rooms.careers.role.coach")}. ${who}` : `${t("rooms.careers.role.player")}, ${t(`lineup.pos.${r.pos}`)}. ${who}`;
}

/** "3 won, 1 lost, 2nd" */
function recordLine(s: Summary, t: T) {
  const place = s.card?.place;
  return place ? t("rooms.careers.placeLine", { won: s.wins, lost: s.losses, place: t("header.ord", { count: place, ordinal: true, n: place }) }) : t("rooms.careers.recordLine", { won: s.wins, lost: s.losses });
}

/** What's up next: the next two nights */
function UpNext({ s }: { s: Summary }) {
  const { t } = useT("career");
  const next = s.card?.next ?? [];
  const line = (n: NonNullable<Summary["card"]>["next"][number]) => {
    const d = n.at ? new Date(n.at * 1000) : null;
    const day = d ? fmtDate(d, { weekday: "long" }) : "";
    const at = d ? `, ${fmtDate(d, { hour: "numeric", minute: "2-digit" })}` : "";
    return <Trans t={t} k={`rooms.careers.nightLine.${n.kind}`} vars={{ day, vs: n.vs, at }} components={{ 0: <Term k="scrim" /> }} />;
  };
  const label = (n: NonNullable<Summary["card"]>["next"][number], i: number) => (i === 0 ? t("rooms.careers.upNext") : n.at ? fmtDate(new Date(n.at * 1000), { weekday: "long" }) : t("rooms.careers.thenNight"));
  const waiting = s.card?.waiting ?? 0;
  return (
    <ul className="rooms-upn">
      {next.map((n, i) => (
        <li key={i}><b>{label(n, i)}</b> <span>{line(n)}</span></li>
      ))}
      <li>
        <b>{t("rooms.careers.lockerRoom")}</b>{" "}
        {waiting > 0 ? (
          <span><span className="rooms-cnt" title={t("rooms.careers.waitingTip")}>{waiting}</span> {t("rooms.careers.waiting")}</span>
        ) : (
          <span className="rooms-dim">{t("rooms.careers.nobodyWaiting")}</span>
        )}
      </li>
    </ul>
  );
}

function ContinueCard({ s, view, open, reload, onDeleted, setView }: { s: Summary; view: View | null; open: (id: string, tab?: Tab) => void; reload: () => void; onDeleted: (id: string) => void; setView: (v: View) => void }) {
  const { t } = useT("career");
  return (
    <article className="rooms-box rooms-hero" aria-label={s.clan}>
      <div className="rooms-hlg"><Crest clan={{ id: s.id, name: s.clan, tag: s.tag }} size={132} /></div>
      <div className="rooms-hmain">
        {s.played > 0 && <span className="rooms-kicker">{t("rooms.careers.lastPlayed", { when: lastPlayed(s.played, t) })}</span>}
        <h2>{s.clan}</h2>
        <p className="rooms-dim"><LeagueLine s={s} long /></p>
        <Badges s={s} />
        <UpNext s={s} />
      </div>
      <div className="rooms-hact">
        <button type="button" className="btn primary large rooms-xl" onClick={() => open(s.id)}>{t("rooms.careers.continue")}</button>
        <dl className="rooms-mini">
          <div><dt>{t("rooms.careers.recordSeason")}</dt><dd>{recordLine(s, t)}</dd></div>
          <div><dt>{t("rooms.careers.you")}</dt><dd>{roleLine(s, t)}</dd></div>
          <div><dt>{t("rooms.careers.onDisk")}</dt><dd>{diskSize(s.card?.mb ?? 0)}</dd></div>
        </dl>
        <CareerMore s={s} view={view} current reload={reload} onDeleted={onDeleted} setView={setView} openSettings={() => open(s.id, "settings")} />
      </div>
    </article>
  );
}

function CareerRow({ s, total, open, reload, onDeleted }: { s: Summary; total: number; open: (id: string, tab?: Tab) => void; reload: () => void; onDeleted: (id: string) => void }) {
  const { t } = useT("career");
  const k = s.card;
  const warn = k?.warnings?.[0];
  const pct = total > 0 ? Math.round(((k?.mb ?? 0) / total) * 100) : 0;
  return (
    <article className="rooms-box rooms-car" aria-label={s.clan}>
      <div className="rooms-clg"><Crest clan={{ id: s.id, name: s.clan, tag: s.tag }} size={64} /></div>
      <div className="rooms-cmain">
        <h3>{s.clan}</h3>
        <p className="rooms-dim rooms-small"><LeagueLine s={s} /></p>
        <Badges s={s} />
        {warn && <p className="rooms-warn rooms-small">{t(`warnings.${warn.key}.title`)} {t(`warnings.${warn.key}.text`, warn.args as Record<string, string | number>)}</p>}
      </div>
      <dl className="rooms-cfacts">
        <div><dt>{t("rooms.careers.season")}</dt><dd>{t(`seasons.${s.season || "spring"}`)} {s.year}{k?.since && <small>{t("rooms.careers.since", { season: t(`seasons.${k.since.season || "spring"}`), year: k.since.year })}</small>}</dd></div>
        <div><dt>{t("rooms.careers.recordSeason")}</dt><dd>{t("rooms.careers.recordLine", { won: s.wins, lost: s.losses })}{k?.place ? <small>{t("header.ord", { count: k.place, ordinal: true, n: k.place })}{k.clans ? ` / ${k.clans}` : ""}</small> : null}</dd></div>
        <div><dt>{t("rooms.careers.you")}</dt><dd>{roleLine(s, t)}</dd></div>
        <div><dt>{t("rooms.careers.lastPlayedShort")}</dt><dd>{lastPlayed(s.played, t)}</dd></div>
        <div><dt>{t("rooms.careers.onDisk")}</dt><dd>{diskSize(k?.mb ?? 0)}<small>{t("rooms.careers.share", { pct })}</small></dd></div>
      </dl>
      <div className="rooms-cact">
        <button type="button" className="btn" onClick={() => open(s.id)}>{t("rooms.careers.open")}</button>
        <CareerMore s={s} reload={reload} onDeleted={onDeleted} openSettings={() => open(s.id, "settings")} />
      </div>
    </article>
  );
}

// ---- where a moved career's transfer file is, besides its folder (S-014, T-018) ----------------
/** "saved": a copy the app knows of (the computer's save dialog, the phone's share sheet, or a
 *  download picked and read back whole); "downloaded": a phone or tablet download nothing said
 *  finished (a browser never does). By career id, for every panel and menu of it on the page: a
 *  save in one is seen by the delete in another. */
type TransferCopy = "saved" | "downloaded";
const transferCopies = new Map<string, TransferCopy>();
const copyListeners = new Set<() => void>();
function setTransferCopy(id: string, copy: TransferCopy) {
  if (transferCopies.get(id) === "saved" && copy === "downloaded") return;
  transferCopies.set(id, copy);
  copyListeners.forEach((f) => f());
}
function useTransferCopy(id: string): TransferCopy | undefined {
  return useSyncExternalStore(
    (f) => (copyListeners.add(f), () => void copyListeners.delete(f)),
    () => transferCopies.get(id),
  );
}

/** The downloaded transfer file, picked on the device it went to (null: none picked). A browser
 *  without the picker's cancel event: given up a few seconds after the page has its focus back. */
function pickDownload(): Promise<File | null> {
  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.accept = ".lscareer,application/json";
    input.hidden = true;
    // (in the page: some phone browsers open no picker for one that isn't)
    document.body.appendChild(input);
    let done = false;
    const finish = (f: File | null) => {
      if (done) return;
      done = true;
      window.removeEventListener("focus", back);
      input.remove();
      resolve(f);
    };
    const back = () => setTimeout(() => finish(input.files?.[0] ?? null), 3000);
    input.addEventListener("change", () => finish(input.files?.[0] ?? null));
    input.addEventListener("cancel", () => finish(null));
    window.addEventListener("focus", back);
    input.click();
  });
}

/** A Hardcore career's transfer file, kept in the career's folder by the app (R-006): saved where
 *  the person picks through the computer's file dialog, or on a phone through its share sheet
 *  (Save to Files: the app knows when it's done) or as a download (it doesn't: `check()` reads the
 *  downloaded file back). `save(file)` right after the transfer (the file it answered with),
 *  `again()` for a career that moved. */
export function useSaveTransfer(s: Pick<Summary, "id" | "tag">) {
  const { t } = useT("career");
  const toast = useToast();
  const { run, busy } = useActions();
  const copy = useTransferCopy(s.id);
  const id = encodeURIComponent(s.id);
  const name = `${s.tag.replace(/[^A-Za-z0-9_-]/g, "") || "career"}-transfer.lscareer`;
  /** tells the app the file reached this device: `checked` when it's known to be there whole */
  const note = (transfer: unknown, checked: boolean) =>
    typeof transfer === "string"
      ? postJson<{ ok: true; saved: boolean } | Fail>(`/api/career/${id}/transfer-file/downloaded`, { transfer, checked }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }))
      : Promise.resolve({ ok: false as const, error: t("fate.checkNotTransfer") });
  /** "saved" when the app knows there's a copy now, "downloaded" when a download started that
   *  nothing will say finished, false when nothing was saved */
  const save = async (file?: unknown): Promise<TransferCopy | false> => {
    if (ON_THIS_COMPUTER) {
      const r = await postJson<{ ok: true; file: string } | { cancelled: true } | Fail>(`/api/career/${id}/transfer-file/save`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if ("cancelled" in r) return (toast(t("fate.transferKept")), false);
      if (failed(r)) return (toast(`${r.error} ${t("fate.transferKept")}`, true), false);
      toast(t("fate.transferredTo", { file: r.file }));
      setTransferCopy(s.id, "saved");
      return "saved";
    }
    const f = file ?? (await getJson<Record<string, unknown> | Fail>(`/api/career/${id}/transfer-file`).catch(() => ({ ok: false as const, error: t("errors.unreachable") })));
    if (failed(f)) return (toast(`${f.error} ${t("fate.transferKept")}`, true), false);
    const transfer = (f as Record<string, unknown>).transfer;
    // (the file as the app keeps it, recordings and all: in parts; K-27)
    const blob = await fetchParts(`/api/career/${id}/transfer-file/part`).catch(() => null);
    if (!blob) return (toast(`${t("errors.unreachable")} ${t("fate.transferKept")}`, true), false);
    // the share sheet (a secure page only): it says when the file was saved, or that it wasn't
    const shared = new File([blob], name, { type: "application/zip" });
    if (typeof navigator.canShare === "function" && navigator.canShare({ files: [shared] })) {
      try {
        await navigator.share({ files: [shared], title: name });
        const r = await note(transfer, true);
        if (failed(r)) {
          // (saved on the phone, but the app couldn't note it: its delete still asks)
          setTransferCopy(s.id, "downloaded");
          return (toast(r.error, true), "downloaded");
        }
        setTransferCopy(s.id, "saved");
        toast(t("fate.transferred"));
        return "saved";
      } catch (e) {
        if (e instanceof DOMException && e.name === "AbortError") return (toast(t("fate.transferKept")), false);
        // (sharing refused: a download instead)
      }
    }
    saveBlob(name, blob);
    void note(transfer, false);
    setTransferCopy(s.id, "downloaded");
    toast(t("fate.downloadedUnchecked"));
    return "downloaded";
  };
  /** the downloaded file, picked and read back: true when it's whole and this career's (the app
   *  counts it as a copy now), else what's wrong */
  const check = async (): Promise<true | string> => {
    const picked = await pickDownload();
    if (!picked) return t("fate.checkNone");
    // (cut short: a download that didn't finish doesn't read as a whole file)
    const part = await careerPart(picked).catch(() => "cut" as const);
    if (part === "cut") return t("fate.checkIncomplete");
    const transfer = part?.transfer;
    const r = await note(transfer, true);
    if (failed(r)) return r.error;
    setTransferCopy(s.id, "saved");
    return true;
  };
  const key = `career:transfer-file:${s.id}`;
  const checkKey = `career:transfer-check:${s.id}`;
  return {
    save,
    check,
    saved: copy === "saved",
    downloaded: copy === "downloaded",
    again: () => run(key, () => save(), t("fate.savingFile")),
    busy: busy(key),
    checkAgain: () =>
      run(checkKey, async () => {
        const r = await check();
        toast(r === true ? t("fate.checkedOk") : r, r !== true);
      }, t("fate.checking")),
    checking: busy(checkKey),
  };
}

/** A career that moved to another computer: locked here, with its transfer file to save again.
 *  `onlyHere`: the file was never saved anywhere else (S-014); `downloaded`: when it went to a
 *  phone or tablet as a download nothing said finished (T-018). */
export function MovedPanel({ s, onlyHere, downloaded }: { s: Pick<Summary, "id" | "tag">; onlyHere?: boolean; downloaded?: number | null }) {
  const { t } = useT("career");
  const saveTransfer = useSaveTransfer(s);
  const unsure = onlyHere && !saveTransfer.saved && (saveTransfer.downloaded || !!downloaded);
  return (
    <section className="panel career-moved">
      <h2>{t("fate.movedTitle")}</h2>
      <p>{t("fate.movedText")}</p>
      {onlyHere && !saveTransfer.saved && !unsure && <p className="rooms-bad" data-transfer-only-here>{t("fate.movedOnlyHere")}</p>}
      {unsure && <p className="rooms-bad" data-transfer-downloaded>{t(ON_THIS_COMPUTER ? "fate.movedDownloadedComputer" : "fate.movedDownloaded")}</p>}
      <div className="row">
        <BusyButton className="btn" busy={saveTransfer.busy} label={t("fate.saveAgain")} busyLabel={t("fate.savingFile")} onClick={() => void saveTransfer.again()} />
        {/* (the check reads the file on the device it was downloaded to) */}
        {!ON_THIS_COMPUTER && onlyHere && !saveTransfer.saved && <BusyButton className="btn" busy={saveTransfer.checking} label={t("fate.checkDownload")} busyLabel={t("fate.checking")} onClick={() => void saveTransfer.checkAgain()} />}
      </div>
    </section>
  );
}

/** A career's More menu: what the old career header's menu did (export, roster, easing the
 *  consequences, Real time to your own pace, the Hardcore transfer, the world code, delete) */
export function CareerMore({ s, view, current, reload, onDeleted, setView, openSettings }: { s: Summary; view?: View | null; current?: boolean; reload: () => void; onDeleted: (id: string) => void; setView?: (v: View) => void; /** opens this career on its Settings */ openSettings?: () => void }) {
  const { t } = useT("career");
  const ask = useConfirm();
  const toast = useToast();
  const { run, busy } = useActions();
  const id = encodeURIComponent(s.id);
  const file = s.tag.replace(/[^A-Za-z0-9_-]/g, "");
  // (the open career: what its page has, the freshest)
  const level = view?.consequences?.level ?? s.consequences ?? "standard";
  const live = view ? !view.consequences?.dead && !view.consequences?.moved : !s.dead && !s.moved;
  const moved = view ? !!view.consequences?.moved : s.moved;
  const seed = view?.seed ?? s.card?.seed;
  // (the career file with everything: its size said first; K-27)
  const sizeOf = () => getJson<ExportSize | Fail>(`/api/career/${id}/export/size`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
  const sizeLine = (z: ExportSize) => t("header.exportSize", { total: sizeText(z.total), recordings: sizeText(z.recordings), count: z.files?.recordings ?? 0, pictures: sizeText(z.pictures), site: sizeText(z.site) });
  const exportCareer = async () => {
    // (asked first, with its size; "Making the career file…" only once it's being made)
    const z = await sizeOf();
    if (failed(z)) return toast(z.error, true);
    if (z.fits === false) return toast(t("header.exportTooBig", { total: sizeText(z.total) }), true);
    if (!(await ask(`${t("header.exportAsk")} ${sizeLine(z)}`, { ok: t("header.exportOk") }))) return;
    await run(`career:export:${s.id}`, async () => {
      if (ON_THIS_COMPUTER) {
        const r = await postJson<{ ok: true; file: string; size: number } | { cancelled: true } | Fail>(`/api/career/${id}/export/save`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
        if ("cancelled" in r) return;
        if (failed(r)) return toast(r.error, true);
        return toast(t("header.exportedCareer", { file: r.file, size: sizeText(r.size) }));
      }
      const m = await postJson<{ ok: true; name: string; size: number } | Fail>(`/api/career/${id}/export/make`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(m)) return toast(m.error, true);
      const blob = await fetchParts(`/api/career/${id}/export/part`).catch(() => null);
      if (!blob) return toast(t("errors.unreachable"), true);
      saveBlob(m.name || `${file || "career"}-${s.season}${s.year}.lscareer`, blob);
      toast(t("header.exportedCareerPhone", { size: sizeText(blob.size) }));
    }, t("header.exporting"));
  };
  const exportStats = () =>
    run(`career:stats:csv:${s.id}`, async () => {
      const r = await postJson<{ ok: true; folder?: string } | { cancelled: true } | Fail>(`/api/career/${id}/stats/export`, { format: "csv" }).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if ("cancelled" in r) return;
      if (failed(r)) return toast(r.error, true);
      toast(t("stats.savedFolder", { folder: r.folder ?? "" }));
    }, t("stats.saving"));
  const exportRoster = async () => {
    const r = await getJson<Record<string, unknown> | Fail>(`/api/career/${id}/roster`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
    if (failed(r)) return toast(r.error, true);
    saveFile(`${file || "clan"}.lsroster`, r);
    toast(t("header.exported"));
  };
  const saveTransfer = useSaveTransfer(s);
  // (the app writes the file into the career's folder before the career stops here, so a lost
  // reply or a cancelled save never loses it: "Save the transfer file again" gives it back)
  const transfer = async () => {
    // (its size first: the transfer file carries everything; K-27)
    const z = await sizeOf();
    const known = !failed(z) && typeof z.total === "number";
    const size = known ? ` ${sizeLine(z as ExportSize)}` : "";
    if (known && (z as ExportSize).fits === false) return toast(t("header.exportTooBig", { total: sizeText(z.total) }), true);
    if (!(await ask(`${t("fate.transferAsk")}${size}`, { ok: t("fate.transferOk"), danger: true }))) return;
    await run(`career:transfer:${s.id}`, async () => {
      const r = await postJson<{ ok: true; file: unknown } | Fail>(`/api/career/${id}/transfer`).catch(() => ({ ok: false as const, error: t("errors.unreachable") }));
      if (failed(r)) return toast(r.error, true);
      reload();
      // (the open career's page shows it moved now, with its file to save again)
      if (setView) {
        const v = await getJson<View | Fail>(`/api/career/${id}`).catch(() => null);
        if (v && !failed(v)) setView(v);
      }
      await saveTransfer.save(r.file);
    }, t("fate.transferring"));
  };
  // S-014: a moved career whose transfer file was never saved anywhere else loses its only copy
  // with it, so that's asked on its own, with a way to save the file first. T-018: a copy the app
  // knows of (the computer's dialog, the phone's share sheet, a download read back whole) makes it
  // an ordinary delete; a phone download nothing said finished is said as that, with its check.
  const onlyHere = !saveTransfer.saved && (view ? !!view.consequences?.transferOnlyHere : !!s.transferOnlyHere);
  const downloaded = saveTransfer.downloaded || !!(view ? view.consequences?.moved?.downloaded : s.transferDownloaded);
  const askLoseTransfer = () => {
    if (ON_THIS_COMPUTER) {
      return ask(t(downloaded ? "header.deleteDownloadedElsewhereAsk" : "header.deleteTransferAsk", { name: s.clan }), {
        ok: t("header.deleteTransferOk"),
        danger: true,
        save: { label: t("header.saveTransferFirst"), busy: t("fate.savingFile"), failed: t("header.saveTransferFailed"), run: async () => (await saveTransfer.save()) === "saved" },
      });
    }
    // on a phone: download it (or share it) first, then check the download, in the one question
    let step: "download" | "check" = downloaded ? "check" : "download";
    let why = "";
    const run = async () => {
      if (step === "download") {
        const r = await saveTransfer.save();
        if (r === "saved") return true;
        if (r === "downloaded") step = "check";
        why = t(r === "downloaded" ? "header.downloadedCheckNow" : "header.saveTransferFailed");
        return false;
      }
      const r = await saveTransfer.check();
      if (r === true) return true;
      why = `${r} ${t("header.nothingDeleted")}`;
      return false;
    };
    return ask(t(downloaded ? "header.deleteDownloadedAsk" : "header.deleteTransferAsk", { name: s.clan }), {
      ok: t("header.deleteTransferOk"),
      danger: true,
      save: { label: () => t(step === "check" ? "fate.checkDownload" : "header.downloadTransferFirst"), busy: () => t(step === "check" ? "fate.checking" : "fate.savingFile"), failed: () => why, run },
    });
  };
  const remove = async () => {
    if (!(await (onlyHere ? askLoseTransfer() : ask(t("header.deleteAsk", { name: s.clan }), { ok: t("header.deleteOk"), danger: true })))) return;
    type Deleted = { ok: boolean; error?: string; code?: string };
    const key = `career:delete:${s.id}`;
    const got: { r?: Deleted } = {};
    const del = (loseTransfer: boolean) =>
      run(key, async () => {
        got.r = await postJson<Deleted>(`/api/career/${id}/delete`, loseTransfer ? { lose_transfer: true } : {}).catch((): Deleted => ({ ok: false, error: t("errors.unreachable") }));
      }, t("header.deleting"));
    await del(onlyHere);
    // (the page didn't know the file is only here: the app said so, and it's asked about now)
    if (got.r?.code === "transferOnlyHere") {
      got.r = undefined;
      if (!(await askLoseTransfer())) return;
      await del(true);
    }
    const r = got.r;
    if (!r) return;
    if (failed(r)) return toast(r.error, true);
    toast(t("header.deleted"));
    onDeleted(s.id);
  };
  return (
    <Menu
      label={t("rooms.careers.more")}
      ariaLabel={t("rooms.careers.moreOf", { name: s.clan })}
      className="btn rooms-more"
      items={[
        // (consequences, pace and the rest live in the career's own Settings: one place for them)
        ...(live && openSettings ? [{ label: t("rooms.careers.settings"), on: openSettings }] : []),
        ...(live ? [{ label: t("header.exportRoster"), on: () => void exportRoster() }] : []),
        // (the stats are saved through a file dialog on the computer's screen: not from a phone)
        ...(ON_THIS_COMPUTER ? [{ label: t("stats.menu"), on: () => void exportStats(), busy: busy(`career:stats:csv:${s.id}`), busyLabel: t("stats.saving") }] : []),
        ...(seed ? [{ label: t("era.copyCode", { code: seed }), on: () => void navigator.clipboard?.writeText(seed).then(() => toast(t("era.copied")), () => toast(seed)) }] : []),
        ...(level === "hardcore" && live ? [{ label: t("fate.transfer"), on: () => void transfer(), busy: busy(`career:transfer:${s.id}`), busyLabel: t("fate.transferring") }] : moved ? [{ label: t("fate.saveAgain"), on: () => void saveTransfer.again(), busy: saveTransfer.busy, busyLabel: t("fate.savingFile") }] : [{ label: t("header.exportCareer"), on: () => void exportCareer(), busy: busy(`career:export:${s.id}`), busyLabel: t("header.exporting") }]),
        // (T-018: a phone's download read back, so the app knows it's there)
        ...(moved && onlyHere && !ON_THIS_COMPUTER ? [{ label: t("fate.checkDownload"), on: () => void saveTransfer.checkAgain(), busy: saveTransfer.checking, busyLabel: t("fate.checking") }] : []),
        { label: t("header.delete"), on: () => void remove(), danger: true, busy: busy(`career:delete:${s.id}`), busyLabel: t("header.deleting") },
      ]}
    />
  );
}

/** The Hall of Fame and graveyard: every Hardcore clan that died and every career that saw the
 *  era out (era.rs hall), the dead careers still on this computer, the best moments, and one
 *  memorial at a time */
/** A great round in the Hall of Fame (career/feel.rs add_hall_round) */
type GreatRound = { career: string; night: string; round: number; kind: string; who: string; n: number; clan: string; tag: string; vs: string; score: [number, number]; map: string; season: string; year: number };

function Graveyard({ hall, fallen, open, rounds = [] }: { hall: HallEntry[]; fallen: Summary[]; open: (id: string, tab?: Tab) => void; rounds?: GreatRound[] }) {
  const { t } = useT("career");
  // the dead careers the hall doesn't have yet (an older save)
  const extra: HallEntry[] = fallen
    .filter((s) => !hall.some((h) => h.career === s.id && h.how !== "finale"))
    .map((s) => ({ how: s.dead?.how ?? "broke", at: 0, season: s.dead?.season ?? s.season, year: s.dead?.year ?? s.year, division: s.card?.league?.division ?? "open", place: 0, clans: 0, seasons: s.seasons ?? 1, won: s.careerWins ?? s.wins, lost: s.careerLosses ?? s.losses, titles: 0, best: null, players: [], moments: [], fund: 0, clan: s.clan, career: s.id }));
  const all = [...hall.filter((h) => h.how !== "finale"), ...extra, ...hall.filter((h) => h.how === "finale")];
  const [pick, setPick] = useState(0);
  const sel = all[Math.min(pick, all.length - 1)];
  const moments = hall.flatMap((h) => h.moments.map((m) => ({ m, h }))).slice(0, 5);
  const moment = (x: Moment) => t(`fate.moments.${x.key}`, { ...x, who: x.who === "you" ? t("lineup.you") : x.who });
  const ended = (h: HallEntry) => (h.how === "finale" ? t("rooms.careers.sawEra") : t(`fate.how.${h.how}.short`));
  return (
    <section className="rooms-grave career-graveyard">
      <div className="rooms-gl">
        <h2>{t("rooms.careers.graveTitle")}</h2>
        <p className="rooms-small rooms-dim">{t("rooms.careers.graveNote")}</p>
        <ul className="rooms-stones">
          {all.map((h, i) => (
            <li key={`${h.career}-${h.how}-${i}`}>
              <button type="button" className={`rooms-stone career-grave${h.how === "finale" ? " legacy" : ""}`} aria-pressed={sel === h} onClick={() => setPick(i)}>
                <Crest clan={{ name: h.clan ?? "?" }} size={54} className={h.how === "finale" ? "" : "rooms-gs"} />
                <span>
                  <b>{h.clan}</b>
                  {/* (a finale career isn't gone: it finished; K-34) */}
                  <small>{t(h.how === "finale" ? "fate.finished" : "fate.ended", { season: t(`seasons.${h.season || "spring"}`), year: h.year })}</small>
                  <small className={h.how === "finale" ? "rooms-ok" : "rooms-bad"}>{ended(h)}</small>
                </span>
              </button>
            </li>
          ))}
        </ul>
        {rounds.length > 0 && (
          <>
            <h3 className="rooms-hof-title">{t("gameFeel.hall.title")}</h3>
            <ol className="rooms-hof rooms-small" data-great-rounds>
              {rounds.slice(-6).reverse().map((r, i) => (
                <li key={`${r.career}-${r.night}-${r.round}`}><span className="rooms-pin">{i + 1}</span><span>{t("gameFeel.hall.line", { round: r.round, what: t(`gameFeel.after.hl.${r.kind}`, { who: r.who === "you" ? t("lineup.you") : r.who, n: r.n }), clan: r.clan, vs: r.vs, a: r.score[0], b: r.score[1], map: r.map })}<small className="rooms-dim">{r.clan}, {t(`seasons.${(r.season || "spring").toLowerCase()}`)} {r.year}</small></span></li>
              ))}
            </ol>
          </>
        )}
        {moments.length > 0 && (
          <>
            <h3 className="rooms-hof-title">{t("rooms.careers.hofTitle")}</h3>
            <ol className="rooms-hof rooms-small">
              {moments.map(({ m, h }, i) => (
                <li key={i}><span className="rooms-pin">{i + 1}</span><span>{moment(m)}<small className="rooms-dim">{h.clan}, {t(`seasons.${h.season || "spring"}`)} {h.year}</small></span></li>
              ))}
            </ol>
          </>
        )}
      </div>
      {sel && <MemorialCard h={sel} open={fallen.some((s) => s.id === sel.career) ? () => open(sel.career!) : undefined} moment={moment} />}
    </section>
  );
}

function MemorialCard({ h, open, moment }: { h: HallEntry; open?: () => void; moment: (m: Moment) => string }) {
  const { t } = useT("career");
  const legacy = h.how === "finale";
  return (
    <article className="rooms-box rooms-memo">
      <div className="rooms-mh">
        <Crest clan={{ name: h.clan ?? "?" }} size={96} className={legacy ? "" : "rooms-gs"} />
        <div>
          <span className="rooms-small rooms-dim">{t(legacy ? "rooms.careers.legacyOf" : "rooms.careers.inMemory")}</span>
          <h2>{h.clan}</h2>
          <p>{t("rooms.careers.memLineShort", { season: t(`seasons.${h.season || "spring"}`), year: h.year, won: h.won, lost: h.lost })} {legacy ? t("era.legacyLine", { seasons: h.seasons, won: h.won, lost: h.lost, titles: h.titles, best: h.best ? t("fate.bestLine", { division: t(`ladder.divisions.${h.best.division}`), place: h.best.place }) : "-" }) : t("rooms.careers.badges.hardcore") + "."}</p>
        </div>
      </div>
      {h.startYear && <p className="rooms-small rooms-dim rooms-setup">{t("rooms.careers.setupLine", { year: h.startYear, length: t(`rooms.newc.lengths.${h.length === "short" ? "short" : "normal"}.season`) })}</p>}
      <p className="rooms-how"><b>{legacy ? t("rooms.careers.sawEra") + "." : t("rooms.careers.howEnded")}</b> {legacy ? t("era.hallLegacy", { year: h.year }) : t(`fate.how.${h.how}.text`, { clan: h.clan ?? "", place: h.place, clans: h.clans })}</p>
      <MemorialBody players={h.players} moments={h.moments} moment={moment} game="cstrike" max={6} coach={h.coach}>
        {open && <button type="button" className="btn rooms-memo-open" onClick={open}>{t("rooms.careers.openMemorial")}</button>}
      </MemorialBody>
    </article>
  );
}
