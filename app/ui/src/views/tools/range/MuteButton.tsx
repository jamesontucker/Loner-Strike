// The range's sound, on or off, in both studios (remembered on this computer).
import { setMuted, useMuted } from "./sounds";
import { tr } from "../../../i18n";

export function MuteButton() {
  const muted = useMuted();
  const label = tr(muted ? "range:unmute" : "range:mute");
  return (
    <button type="button" className="btn small rg-mute" aria-label={label} title={label} data-muted={muted} onClick={() => setMuted(!muted)}>
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
        <path d="M4 9.5h3.5L12 5v14l-4.5-4.5H4z" />
        <path d={muted ? "M16 9.5l5 5M21 9.5l-5 5" : "M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"} />
      </svg>
    </button>
  );
}
