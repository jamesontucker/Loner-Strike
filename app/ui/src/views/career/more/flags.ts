// Parts of the Career additions that wait on other branches. Off: the page shows nothing for them,
// or a plain "not available yet" line, never a button that pretends to work.
export const FLAGS = {
  /** share cards (share-120: ShareButton, cards.ts): on the result, the season's end, rivals,
   *  transfers, a claim's verdict, the cup bracket and the trophy cabinet */
  share: true,
  /** the bot voice cast and its preview (voice-120: botvoice.rs, /api/botvoice/voices) */
  voicePreview: true,
  /** Skin Studio visuals for earned looks (skins-120: make_skin, looks.rs sync_skins) */
  skinStudio: true,
} as const;
