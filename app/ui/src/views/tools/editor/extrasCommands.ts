// 2.0 (editor extras): the commands for Triangulate, .rmf/.jmf export, background pictures,
// texture animation and the portal view (menus, the palette, the keys editor).
import type { Command } from "./commands";
import { allInvalid, clearPortalFile, exportOther, loadPortalFile, pickedInvalid, setViewPref, triangulate, useExtras } from "./extrasStore";
import { tr } from "../../../i18n";

const X = () => useExtras.getState();

export function extrasCommands(): Command[] {
  return [
    { id: "file.exportRmf", get label() { return tr("editor:extras.cmd.exportRmf"); }, menu: "File", get hint() { return tr("editor:extras.cmd.exportRmfHint"); }, run: () => void exportOther("rmf") },
    { id: "file.exportJmf", get label() { return tr("editor:extras.cmd.exportJmf"); }, menu: "File", get hint() { return tr("editor:extras.cmd.exportJmfHint"); }, run: () => void exportOther("jmf") },
    {
      id: "edit.triangulate",
      get label() { return tr("editor:extras.cmd.triangulate"); },
      menu: "Brush",
      get hint() { return tr("editor:extras.cmd.triangulateHint"); },
      when: () => pickedInvalid().length > 0 || allInvalid().length > 0,
      get needs() { return tr("editor:extras.cmd.triangulateNeeds"); },
      // the picked invalid solids, else every one in the map
      run: () => void triangulate(pickedInvalid().length ? pickedInvalid() : allInvalid()),
    },
    { id: "view.backgrounds", get label() { return tr("editor:extras.cmd.backgrounds"); }, menu: "View", sep: true, get hint() { return tr("editor:extras.cmd.backgroundsHint"); }, run: () => X().set({ bgOpen: true }) },
    { id: "view.animate", get label() { return tr("editor:extras.cmd.animate"); }, menu: "View", get hint() { return tr("editor:extras.cmd.animateHint"); }, run: () => void setViewPref({ animate: !X().view.animate }), fly: true },
    { id: "view.toggled", get label() { return tr("editor:extras.cmd.toggled"); }, menu: "View", get hint() { return tr("editor:extras.cmd.toggledHint"); }, run: () => void setViewPref({ toggled: !X().view.toggled }), fly: true },
    { id: "map.portals", get label() { return tr("editor:extras.cmd.portals"); }, menu: "Map", sep: true, get hint() { return tr("editor:extras.cmd.portalsHint"); }, run: () => void setViewPref({ portals: !X().view.portals }) },
    { id: "map.loadPortals", get label() { return tr("editor:extras.cmd.loadPortals"); }, menu: "Map", get hint() { return tr("editor:extras.cmd.loadPortalsHint"); }, run: () => void loadPortalFile() },
    { id: "map.clearPortals", get label() { const p = X().portals; return p?.loaded && p.file ? tr("editor:extras.cmd.clearPortalsOf", { file: p.file }) : tr("editor:extras.cmd.clearPortals"); }, menu: "Map", when: () => !!X().portals?.loaded, get needs() { return tr("editor:extras.cmd.noPortals"); }, run: () => void clearPortalFile() },
  ];
}
