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
const tx = (k: string, v?: Vars) => tr(k, v, "toolsCommon");

type Keys = [string, string][];

const MAC = typeof navigator !== "undefined" && /Mac|iPhone|iPad/.test(navigator.platform);
const mod = (k: string) => k.replace(/Mod\+/g, MAC ? "⌘" : "Ctrl+");

const EVERYWHERE = (): Keys => ([
  ["?", tx("thisListOfKeys")],
  ["/", tx("searchThePageSSearch")],
  ["Esc", tx("closeThisListLetGo")],
  [tx("altAlt"), "Back / forward (the mouse's back and forward buttons too; not in the map editor, where Alt+arrows nudge)"],
  ["Shift+Mod+Enter", tx("focusModeTheToolFills")],
]);

const VIEW_3D = (): Keys => ([
  ["O", tx("orbitCameraDragToTurn")],
  ["F", tx("flyCameraClickTheView")],
  ["T", tx("topDownCamera")],
  ["G", tx("goToASpotType")],
  ["B", tx("keepThisCameraAsA")],
  ["P", tx("saveAPictureOfThe2")],
]);

export const SHORTCUTS = (): Record<string, Keys> => ({
  map: VIEW_3D(),
  replay: [...VIEW_3D(), ["Space", tx("playOrPause")]],
  navfix: [
    ["V", tx("selectShiftClickAdds")],
    ["D", "Draw an area (left-drag; snaps to 8 units and the edges next door, Alt: no snapping)"],
    ["L", tx("linkClickOneAreaThen")],
    ["O / T / S", tx("n3dTopDownOrBoth")],
    ["F", tx("lookAtThePickedAreas")],
    ["Scroll", tx("zoomTowardTheMouse")],
    [tx("dragRightDrag"), "Turn around (3D) or pan (top-down) / pan; Shift+drag pans too"],
    ["Double-click", tx("goToThatSpot")],
    ["Delete", tx("deleteThePickedAreas")],
    ["Mod+Z", "Undo"],
    [tx("shiftModZCtrlY"), "Redo"],
    ["Esc", tx("oneStepBackTheLink")],
  ],
  spray: [[tx("dragCornerDot"), tx("moveResizeTurnShiftStraight")], ["Arrows", tx("nudgeThePickedLayerShift")], ["Mod+D", "Duplicate"], ["Delete", tx("deleteThePickedLayer")], ["[ / ]", tx("moveItDownUpThe")], ["Mod+Z", "Undo"], [tx("shiftModZCtrlY"), "Redo"], ["Esc", tx("pickNothing")]],
  radar: [
    ["1 / 2 / 3", tx("theNewPictureSideBy")],
    ["+ / − / 0", tx("zoomInOutFitScroll")],
  ],
  callouts: [
    ["V", tx("pickClickShiftClickDrag")],
    ["P", tx("paintTheNameInThe")],
    ["E", tx("eraseTakeTheNameOff")],
    [tx("rightDragSpace"), tx("moveTheMapScrollZooms")],
    ["Mod+Z", "Undo"],
    ["Shift+Mod+Z", "Redo"],
    ["Esc", tx("clearThePickAndWhat")],
  ],
  // (studio/StudioPage.tsx and studio/Canvas.tsx; never while typing in a box)
  studio: [
    ["Mod+S", "Save"],
    [tx("modZShiftModZ"), tx("undoRedo")],
    [tx("modCModXMod"), tx("copyCutPaste")],
    ["Mod+D", tx("duplicateTheSelection")],
    [tx("deleteBackspace"), tx("deleteTheSelection")],
    ["Mod+A", tx("selectEverythingOnThisGraph")],
    [tx("shiftClickModClick"), tx("addANodeToThe")],
    [tx("shiftDragOnEmptySpace"), tx("selectWithABox")],
    [tx("fTap"), tx("frameTheSelectionOrEverything")],
    ["Home", tx("frameEverything")],
    ["Mod+F", tx("findInThisMode")],
    [tx("spaceRightClick"), tx("addANode")],
    ["C", tx("commentAroundTheSelection")],
    ["Q", tx("straightenLineTheSelectedNodes")],
    ["F9", tx("breakpointOnTheSelectedNode")],
    [tx("modBOrF7"), tx("compileTheFullCheckThe")],
    ["F5", "Playtest"],
    ["Mod+W", tx("closeThisGraphTab")],
    [tx("ctrlTabCtrlShiftTab"), tx("nextPreviousGraphTab")],
    [tx("altClickAWire"), tx("breakIt")],
    [tx("doubleClickAWire"), tx("addAReroutePoint")],
    [tx("doubleClickACallOr"), tx("openItsGraph")],
    ["F1", tx("nodeHelpOnTheSelected")],
    [tx("shiftMod19Mod"), tx("keepThisViewAsA")],
    ["Esc", "Close a menu or the drop choice; with nothing open, show the mode's own Details"],
    // quick add: hold the key and click empty space
    [tx("bClick"), tx("quickAddBranch")],
    [tx("sClick"), tx("quickAddSequence")],
    [tx("dClick"), tx("quickAddDelay")],
    [tx("fClick"), tx("quickAddForEachPlayer")],
    [tx("lClick"), tx("quickAddForLoop")],
    [tx("gClick"), tx("quickAddGate")],
    [tx("oClick"), tx("quickAddDoOnce")],
    [tx("nClick"), tx("quickAddDoN")],
    [tx("rClick"), tx("quickAddRepeat")],
    [tx("pClick"), tx("quickAddPrintString")],
    [tx("wClick"), tx("quickAddWhileLoop")],
    // dragging from My mode
    [tx("modDragAVariable"), tx("dropAGetOntoA")],
    [tx("altDragAVariable"), tx("dropASetOntoA")],
    [tx("modDragACustomEvent"), tx("dropACallAltIts")],
    [tx("altDragATableOr"), tx("forEachRowBreakNo")],
  ],
  editor: [
    ["Q W E R", tx("selectMoveRotateScale")],
    ["V", tx("vertexDragABrushS")],
    ["B / C", tx("drawABoxAnotherShape")],
    ["X", tx("clipTabWhichSideStays")],
    ["N", tx("placeAnEntity")],
    ["T", tx("texturePaintSlideAndTurn")],
    ["M", "Measure"],
    ["F", tx("flyOrOrbit3dView")],
    ["Shift+1-4", tx("n3dTopFrontOrSide")],
    [tx("n19Ctrl19"), tx("goToKeepACamera")],
    ["[ ]", tx("smallerOrBiggerGrid")],
    ["Alt", tx("holdToIgnoreTheGrid")],
    [tx("arrowsPgupPgdn"), tx("nudgeOneGridStep")],
    ["Mod+D", "Duplicate"],
    [tx("modCModXMod"), tx("copyCutPasteShiftMod")],
    ["Mod+H", "Hollow"],
    [tx("hShiftHU"), tx("hideHideTheRestShow")],
    ["Mod+A", tx("pickEverything")],
    ["Delete", tx("deleteWhatSPicked")],
    [tx("modZShiftModZ2"), tx("undoRedo")],
    [tx("modSShiftModS"), tx("saveSaveAs")],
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
    if (await copyText(`ls-tools:${a || "overview"}`)) toast(tx("copiedPasteItInGo"));
    else toast(tx("couldnTCopy"), true);
  };
  return (
    <Sheet label={tx("keys")} onClose={() => setOpen(false)} className="sheet tools-keysheet">
      <h2><Trans t={tx} k="keys2" vars={{ v1: entry ? ` · ${entry.label}` : "" }} /></h2>
      {keys.length > 0 && <KeyTable keys={keys} />}
      <h3>{tx("onEveryTool")}</h3>
      <KeyTable keys={EVERYWHERE()} />
      <div className="row tools-keysheet-foot">
        {tool && (
          <button className="btn small" onClick={() => void copyLink()} title={tx("aLinkToThisTool")}>
            {tx("copyLinkToHere")}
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
                  {i > 0 && <span className="muted"> or </span>}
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
