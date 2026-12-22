# downloads: Downloads & features

Two places: the **Downloads** button in the title bar (a popover with running downloads,
pause, resume, cancel, low-space notes) and the **Downloads & features** page (Settings ›
Downloads & features), which lists everything the app downloads for this computer: AI
Conversation models, the speech model (Talk to the bots), the order model, the bot voice pack
and the live lines voice model, with sizes, Download / Remove, and whether this computer can
run each one well. Readers are players, often not technical: say plainly what a feature does
and whether their PC runs it. Hardware wording must stay exact.

## Terms

- **AI Conversation**: the feature where bots talk back (feature name; use your glossary's
  word, e.g. de „KI-Gespräche“). **Talk to the bots**: speaking orders by voice.
- **order model**: understands what players tell bots ("hold B", "rush A": keep CS callouts
  as players say them). **phrase matcher**: the game's simple built-in fallback.
- **voice pack**: pre-made bot voice lines. **live lines**: lines made on the fly in the bot's
  voice when the pack doesn't have them. **written line**: a reply typed in chat instead.
- **Light / Full**, **Base / Small**, **Small / Big**: size variants of a model; short labels.
- **threads**, **cores**, **memory** (RAM), **graphics card** (GPU), **processor** (CPU),
  **Apple chip / Apple M chip**, **disk**: plain hardware words; use what your language's PC
  shops and Steam's system requirements say.
- Keep untranslated: AVX2, Vulkan, NVIDIA, AMD, Intel, RTX 2080 Ti, GB, MB, ms, s.
- **Play › Bots › AI & voice**, **Settings › Downloads & features**: page paths; match those
  pages' translated names and keep the › arrows.

## Keys

- `button`, `pause`, `resume`, `cancel`, `pauseAll`, `resumeAll`: tight popover buttons.
- `buttonLabel_*`: screen-reader label of the title-bar button.
- `cancelAsk`: `{{got}}` and `{{size}}` are sizes like "120 MB".
- `lowSpace`: `{{need}}`, `{{free}}` sizes, `{{place}}` a drive or folder name.
- `waitingRetry`: `{{list}}` names from `what.*` (lowercase where English is: "the speech
  model").
- `page.switchesIn`: keep the `<bots>…</bots>` tag (a link).
- `page.machine*`: "This computer: {{cores}} threads · {{ram}} memory · {{gpu}}".
- `fit.*`: a badge (Recommended / Works / Slow on this computer); `fitWhy.*`: its tooltip.
- `specs.here.*` + `specs.why.*`: a heading ending in ":" followed by a lowercase reason.
  `specs.why.*` start lowercase and end with a period.
- `specs.feature.*.name` / `.short` / `.min` / `.rec` / `.weaker`: system requirements per
  feature: name, one-line summary, minimum, recommended, what happens on a slower computer.
  Keep every number and unit exactly; translate the sentences around them.
- `specs.min` / `rec` / `weaker` / `measured`: row labels ending in ":".
