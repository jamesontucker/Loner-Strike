// A small Share button any page can put next to what it shows: it opens the share dialog with
// the card the page builds (only when pressed, so building it can take a picture of the page).
//
//   <ShareButton card={() => card("match", { map, teams, winner })} />
//   <SharePageButton target={() => panelRef.current} title="My server's stats" />
import { useState, type ReactNode } from "react";
import { tr } from "../i18n";
import { useToast } from "../ui";
import { capture, card as makeCard, type Card } from "./cards";
import { ShareDialog } from "./ShareDialog";

export function ShareButton({ card, label, title, className = "btn small share-btn", children }: { card: () => Card | Promise<Card>; label?: string; title?: string; className?: string; children?: ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button" className={className} data-share-hide="" title={title ?? tr("share:buttonTitle")} aria-label={label ?? tr("share:buttonTitle")} onClick={() => setOpen(true)}>
        {children ?? <><ShareIcon />{label ?? tr("share:button")}</>}
      </button>
      {open && <ShareDialog make={card} onClose={() => setOpen(false)} title={title} />}
    </>
  );
}

/** Share a picture of a part of the page (a panel, a clan website), framed as a card. */
export function SharePageButton({ target, title, kicker, full, template = "screenshot", data, label, className }: { target: () => HTMLElement | null | undefined; title?: string; kicker?: string; full?: boolean; template?: "screenshot" | "clan_site"; data?: Record<string, unknown>; label?: string; className?: string }) {
  const toast = useToast();
  return (
    <ShareButton
      label={label ?? tr("share:page")}
      title={tr("share:pageTitle")}
      className={className}
      card={async () => {
        const el = target();
        if (!el) throw new Error(tr("share:captureFailed"));
        let png: string;
        try {
          png = await capture(el, { full });
        } catch (e) {
          toast(tr("share:captureFailed"), true);
          throw e;
        }
        const base = template === "clan_site" ? makeCard("clan_site", { url: "", ...(data ?? {}), mode: full ? "full" : "header" } as never) : makeCard("screenshot", { title, kicker, ...(data ?? {}) });
        return { ...base, images: { main: png }, size: full ? "tall" : undefined, captured: true };
      }}
    />
  );
}

export function ShareIcon() {
  return (
    <svg className="share-icon" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
      <path d="M8 1.5 4.5 5h2.3v5h2.4V5h2.3L8 1.5ZM2.5 8v6h11V8H11v3.6H5V8H2.5Z" fill="currentColor" />
    </svg>
  );
}
