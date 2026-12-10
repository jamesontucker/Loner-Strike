// 2.0's cross-links between hubs (hubs.ts): pages that sound alike say what each is for and link
// to the other ("overlaps": Skins & models ↔ Skin Studio, Get more ↔ Community, Bots ↔ Bot
// people), studios have "Test in Play", and Play says "Edit in …" for what you made. A cross-link
// remembers where it came from, so the page it opens has a "Back to …" pill (App.tsx BackPill).

import { crossGo, openPage, pageOf, useOrigin } from "./hubs";
import { tr, useT } from "./i18n";
import { Icon } from "./icons";
import { Banner, BusyButton, useConfirm } from "./ui";
import { useStudioPlay } from "./stores/studioPlay";

/** the overlapping pages: from → [to, the link's text key] */
// (Skins & models has its own banner for Skin Studio, and Get more its "Made with Loner-Strike"
// link to Community: both cross-links too)
const SEE: Record<string, [string, string][]> = {
  "tools:skins": [["skins", "seeSkins"]],
  "tools:community": [["more", "seeGetMore"]],
  bots: [["tools:people", "seeBotPeople"]],
  "tools:people": [["bots", "seeBots"]],
};

/** The line under a page's title linking to the page that sounds alike (none on a phone for the
 *  tools, which work on the computer only). */
export function SeeAlso({ from }: { from: string }) {
  const { t } = useT("nav");
  const ask = useConfirm();
  const links = (SEE[from] ?? []).filter(([to]) => pageOf(to));
  if (!links.length) return null;
  return (
    <span className="see-also">
      {links.map(([to, k]) => (
        <button key={to} type="button" className="link inline" onClick={() => void crossGo(to, ask)}>
          {t(`crossLink.${k}`)} →
        </button>
      ))}
    </span>
  );
}

/** "Test in Play": the same button in the same place in every studio, and each studio's one way
 *  to play: it runs what the studio registered (stores/studioPlay.ts: the map editor's Playtest,
 *  Weapon and Class Studio's Play it, Plugin Studio's Try it in my game…), so the game starts with
 *  what's open. Off, with the reason, while the studio has nothing open to play. */
export function TestInPlay({ tool }: { tool: string }) {
  const { t } = useT("nav");
  const play = useStudioPlay((s) => (s.tool === tool ? s.play : null));
  const reason = play ? play.reason : t("crossLink.testInPlayNothing");
  if (play?.inPage) return null;
  return (
    <span className="test-in-play-wrap" title={reason || play?.info || t("crossLink.testInPlayInfo")}>
      <BusyButton
        className="btn small test-in-play"
        busy={!!play?.busy}
        busyLabel={play?.busyLabel ?? t("crossLink.testInPlayBusy")}
        disabled={!play || !!reason}
        onClick={() => play?.run()}
        label={
          <>
            <Icon name="play" size={14} />
            {t("crossLink.testInPlay")}
          </>
        }
      />
    </span>
  );
}

/** Play's banners: a studio sent you here (Test in Play), or the mode or map picked is your own. */
export function PlayCrossBanners({ ownMode, ownMap }: { ownMode?: { id: string; name: string } | null; ownMap?: string | null }) {
  const ask = useConfirm();
  const from = useOrigin((s) => s.from);
  const fromTool = from?.key.startsWith("tools:") && from.key !== "tools:overview" ? pageOf(from.key) : undefined;
  const edit = (label: string, to: string) => (
    <button type="button" className="btn small" onClick={() => void openPage(to, ask)}>
      {tr("nav:crossLink.editIn", { tool: label })}
    </button>
  );
  const studio = pageOf("tools:studio");
  const editor = pageOf("tools:editor");
  return (
    <>
      {fromTool && <Banner action={edit(fromTool.label(), fromTool.key)}>{tr("nav:crossLink.cameFrom", { tool: fromTool.label() })}</Banner>}
      {ownMode && studio && fromTool?.key !== "tools:studio" && <Banner action={edit(studio.label(), `tools:studio:${ownMode.id}`)}>{tr("nav:crossLink.ownMode", { mode: ownMode.name })}</Banner>}
      {ownMap && editor && fromTool?.key !== "tools:editor" && <Banner action={edit(editor.label(), "tools:editor")}>{tr("nav:crossLink.ownMap", { map: ownMap })}</Banner>}
    </>
  );
}
