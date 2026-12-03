// The "?" menu next to Find: node help, the keyboard shortcuts and the Studio tour.

import { useEffect, useRef, useState } from "react";
import { tr } from "../../../i18n";

// (label: "?" in the toolbar; spelled out in the narrow layout's More menu, where a bare "?" says nothing)
export function HelpMenu({ onNodeHelp, onTour, label = "?" }: { onNodeHelp: () => void; onTour?: () => void; label?: string }) {
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const away = (e: PointerEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setOpen(false);
    };
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", esc);
    box.current?.querySelector<HTMLButtonElement>(".st-help-menu-list button")?.focus();
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", esc);
    };
  }, [open]);
  const pick = (f: () => void) => () => {
    setOpen(false);
    f();
  };
  return (
    <div className="st-help-menu" ref={box}>
      <button type="button" className="btn" data-testid="studio-help-menu" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)} title={tr("studio:helpMenu.helpTheNodesKeyboardShortcuts")} aria-label={tr("studio:helpMenu.help")}>
        {label}
      </button>
      {open && (
        <div className="st-help-menu-list" role="menu">
          <button type="button" role="menuitem" onClick={pick(onNodeHelp)}>
            {tr("studio:helpMenu.nodeHelp")} <kbd>F1</kbd>
          </button>
          <button type="button" role="menuitem" onClick={pick(() => document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "?", bubbles: true })))}>
            {tr("studio:helpMenu.keyboardShortcuts")} <kbd>?</kbd>
          </button>
          <a role="menuitem" className="st-help-menu-link" href="https://lonerstrike.com/docs#game-mode-studio" target="_blank" rel="noreferrer" onClick={() => setOpen(false)}>
            {tr("studio:helpMenu.studioGuideOnline")}
          </a>
          <a role="menuitem" className="st-help-menu-link" href="https://lonerstrike.com/docs#studio-why-not" target="_blank" rel="noreferrer" onClick={() => setOpen(false)}>
            {tr("studio:helpMenu.whyWontItCompile")}
          </a>
          {onTour && (
            <button type="button" role="menuitem" onClick={pick(onTour)}>
              {tr("studio:helpMenu.takeTheStudioTour")}
            </button>
          )}
        </div>
      )}
    </div>
  );
}
