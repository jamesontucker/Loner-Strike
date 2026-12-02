// Keys that work on every Tools page, and the sheet that lists each tool's keys (press ?).
//
//   ?          this sheet
//   /          the page's search box (Ctrl/⌘+F too, when the page has one)
//   Alt+← →    back and forward, Shift+Mod+Enter focus mode (common/shell.tsx)
//
// The lists below are what each tool's own key handlers do; keep them in step when a tool
// gains a key. "Mod" shows as ⌘ on a Mac and Ctrl elsewhere.

import { useEffect, useState } from "react";
import { copyText } from "../../../api";
import { useToolPage } from "../../../stores/toolPage";
import { Sheet, useToast } from "../../../ui";
import { TOOLS } from "../registry";
import { currentAddress } from "./address";
import "./qol.css";
import { tr, Trans, type Vars } from "../../../i18n";
import { keysText } from "../../../i18n/keys";
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

type Keys = [string, string][];

// (the key column: "Mod" and key names the app's way, i18n/keys.ts)
const mod = (k: string) => keysText(k);

const EVERYWHERE = (): Keys => ([
  ["?", tx("listKeys")],
  ["/", tx("searchPagesSearchBox")],
  [tx("esc"), tx("closeListLetGo")],
  [tx("altAlt"), tx("backForwardMousesBack")],
  [tx("shiftModEnter"), tx("focusModeToolFills")],
]);

const VIEW_3D = (): Keys => ([
  ["O", tx("orbitCameraDragTurn")],
  ["F", tx("flyCameraClickView")],
  ["T", tx("topDownCamera")],
  ["G", tx("goSpotTypeX")],
  ["B", tx("keepCameraBookmark")],
  ["P", tx("savePictureView")],
]);

export const SHORTCUTS = (): Record<string, Keys> => ({
  map: VIEW_3D(),
  replay: [...VIEW_3D(), [tx("space"), tx("playPause")]],
  navfix: [
    ["V", tx("selectShiftClickAdds")],
    ["D", tx("drawAreaLeftDrag")],
    ["L", tx("linkClickOneArea")],
    ["O / T / S", tx("n3dTopDownBoth")],
    ["F", tx("lookPickedAreasWhats")],
    [tx("scroll"), tx("zoomTowardMouse")],
    [tx("dragRightDrag"), tx("turnAround3dPan")],
    ["Double-click", tx("goSpot")],
    [tr("common:keyNames.delete"), tx("deletePickedAreas")],
    [tx("modZ"), tx("undo")],
    [tx("shiftModZCtrl"), tx("redo")],
    [tx("esc"), tx("oneStepBackLinks")],
  ],
  spray: [[tx("dragCornerDot"), tx("moveResizeTurnShift")], [tx("arrows"), tx("nudgePickedLayerShift")], [tx("modD"), tx("duplicate")], [tr("common:keyNames.delete"), tx("deletePickedLayer")], ["[ / ]", tx("moveDownLayers")], [tx("modZ"), tx("undo")], [tx("shiftModZCtrl"), tx("redo")], [tx("esc"), tx("pickNothing")]],
  radar: [
    ["1 / 2 / 3", tx("newPictureSideSide")],
    ["+ / − / 0", tx("zoomFitScrollDrag")],
  ],
  callouts: [
    ["V", tx("pickClickShiftClick")],
    ["P", tx("paintNameBoxArea")],
    ["E", tx("eraseTakeNameOff")],
    [tx("rightDragSpace"), tx("moveMapScrollZooms")],
    [tx("modZ"), tx("undo")],
    [tx("shiftModZ"), tx("redo")],
    [tx("esc"), tx("clearPickWhatsShown")],
  ],
  // (studio/StudioPage.tsx and studio/Canvas.tsx; never while typing in a box)
  studio: [
    [tx("modS"), tx("save")],
    [tx("modZShiftMod"), tx("undoRedo")],
    [tx("modCModX"), tx("copyCutPaste")],
    [tx("modD"), tx("duplicateSelection")],
    [tx("deleteBackspace"), tx("deleteSelection")],
    [tx("mod"), tx("selectEverythingGraph")],
    [tx("shiftClickModClick"), tx("addNodeSelectionTake")],
    [tx("shiftDragEmptySpace"), tx("selectBox")],
    [tx("fTap"), tx("frameSelectionEverything")],
    [tx("home"), tx("frameEverything")],
    [tx("modF"), tx("findMode")],
    [tx("spaceRightClick"), tx("addNode")],
    ["C", tx("commentAroundSelection")],
    ["Q", tx("straightenLineSelectedNodes")],
    ["F9", tx("breakpointSelectedNode")],
    [tx("modBF"), tx("compileFullCheckReal")],
    ["F5", tx("playtest")],
    [tx("modW"), tx("closeGraphTab")],
    [tx("ctrlTabCtrlShift"), tx("nextPreviousGraphTab")],
    [tx("altClickWire"), tx("break")],
    [tx("doubleClickWire"), tx("addReroutePoint")],
    [tx("doubleClickCallMacro"), tx("openGraph")],
    ["F1", tx("nodeHelpSelectedNode")],
    [tx("shiftModMod"), tx("keepViewBookmarkJump")],
    [tx("esc"), tx("closeMenuDropChoice")],
    // quick add: hold the key and click empty space
    [tx("bClick"), tx("quickAddBranch")],
    [tx("sClick"), tx("quickAddSequence")],
    [tx("dClick"), tx("quickAddDelay")],
    [tx("fClick"), tx("quickAddPlayer")],
    [tx("lClick"), tx("quickAddLoop")],
    [tx("gClick"), tx("quickAddGate")],
    [tx("oClick"), tx("quickAddOnce")],
    [tx("nClick"), tx("quickAddN")],
    [tx("rClick"), tx("quickAddRepeat")],
    [tx("pClick"), tx("quickAddPrintString")],
    [tx("wClick"), tx("quickAddWhileLoop")],
    // dragging from My mode
    [tx("modDragVariable"), tx("dropGetOntoPin")],
    [tx("altDragVariable"), tx("dropSetOntoFlow")],
    [tx("modDragCustomEvent"), tx("dropCallAltEvent")],
    [tx("altDragTableStruct"), tx("rowBreakNoKey")],
  ],
  editor: [
    ["Q W E R", tx("selectMoveRotateScale")],
    ["V", tx("vertexDragBrushsCorners")],
    ["B / C", tx("drawBoxAnotherShape")],
    ["X", tx("clipTabSideStays")],
    ["N", tx("placeEntity")],
    ["T", tx("texturePaintSlideTurn")],
    ["M", tx("measure")],
    ["F", tx("flyOrbit3dView")],
    [tx("shift"), tx("n3dTopFrontSide")],
    [tx("ctrl"), tx("goKeepCamera")],
    ["[ ]", tx("smallerBiggerGrid")],
    [tx("alt"), tx("holdIgnoreGrid")],
    [tx("arrowsPgupPgdn"), tx("nudgeOneGridStep")],
    [tx("modD"), tx("duplicate")],
    [tx("modCModX"), tx("copyCutPasteShift")],
    [tx("modH"), tx("hollow")],
    [tx("hShiftHU"), tx("hideHideRestShow")],
    [tx("mod"), tx("pickEverything")],
    [tr("common:keyNames.delete"), tx("deleteWhatsPicked")],
    [tx("modZShiftModAlt"), tx("undoRedo")],
    [tx("modSShiftMod"), tx("saveSave")],
  ],
});

const isField = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName));

/** The page's search box: the first visible one in the content area. */
function searchBox(): HTMLInputElement | null {
  const boxes = document.querySelectorAll<HTMLInputElement>('.content input[type="search"], .tools-dev input[type="search"]');
  for (const b of boxes) if (b.offsetParent !== null && !b.disabled) return b;
  return null;
}

/** ? opens the keys for the open tool; / goes to the page's search. Mounted once by Tools. */
export function ToolKeys() {
  const [open, setOpen] = useState(false);
  const tool = useToolPage((s) => s.tool);
  const toast = useToast();

  useEffect(() => {
    const on = (e: KeyboardEvent) => {
      if (e.altKey || document.querySelector(".sheet-backdrop:not(.tools-keysheet-backdrop)")) return;
      const typing = isField(e.target);
      if (e.key === "?" && !typing && !e.metaKey && !e.ctrlKey) {
        e.preventDefault();
        setOpen((v) => !v);
        return;
      }
      const find = (e.key === "/" && !typing && !e.metaKey && !e.ctrlKey) || (e.key.toLowerCase() === "f" && (e.metaKey || e.ctrlKey) && !e.shiftKey);
      if (find) {
        const box = searchBox();
        if (!box) return;
        e.preventDefault();
        box.focus();
        box.select();
      }
    };
    window.addEventListener("keydown", on);
    return () => window.removeEventListener("keydown", on);
  }, []);

  if (!open) return null;
  const entry = TOOLS.find((t) => t.id === tool);
  const keys = SHORTCUTS()[tool] ?? [];
  const copyLink = async () => {
    const a = currentAddress();
    if (await copyText(`ls-tools:${a || "overview"}`)) toast(tx("copiedPasteGoG"));
    else toast(tx("couldntCopy"), true);
  };
  return (
    <Sheet label={tx("keys")} onClose={() => setOpen(false)} className="sheet tools-keysheet">
      <h2><Trans t={tx} k="keysAlt" vars={{ entry: entry ? ` · ${entry.label}` : "" }} /></h2>
      {keys.length > 0 && <KeyTable keys={keys} />}
      <h3>{tx("everyTool")}</h3>
      <KeyTable keys={EVERYWHERE()} />
      <div className="row tools-keysheet-foot">
        {tool && (
          <button className="btn small" onClick={() => void copyLink()} title={tx("linkToolMapSpot")}>
            {tx("copyLinkHere")}
          </button>
        )}
        <span className="push" />
        <button className="btn small primary" onClick={() => setOpen(false)}>
          {tx("done")}
        </button>
      </div>
    </Sheet>
  );
}

function KeyTable({ keys }: { keys: Keys }) {
  return (
    <dl className="tools-keysheet-list">
      {keys.map(([k, what]) => (
        <div key={k + what}>
          <dt>
            {mod(k)
              .split(" / ")
              .map((part, i) => (
                <span key={part}>
                  {i > 0 && <span className="muted"> {tx("or")} </span>}
                  <kbd>{part}</kbd>
                </span>
              ))}
          </dt>
          <dd>{what}</dd>
        </div>
      ))}
    </dl>
  );
}
