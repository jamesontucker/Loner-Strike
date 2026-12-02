# match

Match mode: competitive 5v5 scrims and pick-up games run by Loner-Strike's match plugin.
Hosts see who's ready, the score, pauses, past matches and match settings, and start, pause,
restart or stop the match. Readers are players who know competitive CS.

## Terms

- **Match mode**: the game mode for scrims, not a single "match" result.
- **warmup**: free play before the match starts. **ready / /ready / .ready**: players type it when ready; keep commands as typed (`/ready`, `/notready`, `/unpause`).
- **knife round**: a round with knives only; the winners pick a side.
- **MR15 / MR12**: "max rounds" formats (first to 16 / first to 13); keep as-is.
- **half-time**, **overtime**, **freeze time**, **tactical pause**, **captain**, **side**, **draw** (a tie result): use the competitive CS words of your language.
- **Terrorists / Counter-Terrorists / T / CT**: the CS teams; use the game's official names.
- Keep: $800, $10,000, 1:45, 0 - 0.

## Keys

- `now`: section heading "Now" (the current match state), not an adverb in a sentence.
- `busy.*`: busy labels; the code adds "…" after them, so don't add one.
- `sending`: generic busy label; code adds "…".
- `goAhead`: confirm button in a dialog.
- `draw` / `won`: small tags on past matches. `noNames`: shown when a team list is empty.
- `startingUp`: state label while the match plugin starts.
- `ctsPicking` / `tsPicking`: status lines after the knife round.
- `pauseLeft_*`: `{{count}}` seconds before anyone can end the pause.
- `commands.*`: explanations after each chat command in the commands list (lowercase, start mid-sentence).
- `settings.length` options `mr12`/`mr15`: dropdown items.
- `readyCount`: `{{ready}}` of `{{needed}}` players ready. `roundFirstHalf` etc.: `{{round}}` current round, `{{max}}` total.
- `scoreLabel`: score text. `dateOvertime`: a past match's date (`{{date}}`) when it went to overtime.
- `restart.knife`: checkbox/option in the restart dialog. `stop.confirm`: confirm button.
- `missing.*`: tell the user how to add Match mode; Repair, Mods, Run full setup are button/page names.
