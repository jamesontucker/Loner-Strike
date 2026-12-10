// Parts of the Career additions that wait on other branches. Off: the page shows nothing for them,
// or a plain "not available yet" line, never a button that pretends to work.
export const FLAGS = {
  /** share cards (share-120: ShareButton, cards.ts) */
  share: false,
  /** the bot voice cast and its preview (voice-120: botvoice.rs) */
  voicePreview: false,
  /** Skin Studio visuals for earned looks (skins-120: make_skin) */
  skinStudio: false,
} as const;
