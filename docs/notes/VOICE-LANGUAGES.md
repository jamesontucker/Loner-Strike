# Voice commands in every app language (1.1.1)

Measured 2026-12-04 on the PC (Ryzen 9 3950X, 16 cores / 32 threads), ls-voice `--files` (the
real hearing path: Whisper, its prompt, the cleanup, ls-intent for English), 4 Whisper threads,
below-normal priority.

## Test audio

Piper TTS (rhasspy/piper 2023.11.14-2, voices v1.0.0), 12 short lines per language ("come here",
"everyone follow me", "drop me your AWP", "tell me a story", "what's up guys", "wait here",
"rush B", "fall back", "Derek, follow me", "how much money do you have", "go to A", "nice shot,
thanks"), two voices per language (one voice at two speeds for Latvian), each clean and with
Counter-Strike weapon sounds and footsteps mixed in at 8 dB SNR, band-limited to 100 Hz - 7 kHz
like voice chat. 48 clips per language (zh: 48, kk: 32).

- **Orders right**: the order lines whose key words came through (for example "folg" for
  "Folgt mir", "дай" + "AWP" for "Дай мне свою AWP"). What gm_botchat would need to act on.
- **WER**: word error rate over all 12 lines (characters for Chinese).
- Piper's low-quality voices (`x_low`, `low`, es_MX-ald) are much harder than a real player on a
  headset: numbers here are pessimistic. English with the same TTS is near perfect, and the
  user's own English recordings (F:\ls-dev\voice-dumps, 38 lines) agree with it.

## Results

| Language | Base: orders right (clean / noise) | Base WER (clean / noise) | Small: orders right (clean / noise) | Small WER (clean / noise) | Base ms | Small ms |
|---|---|---|---|---|---|---|
| en | 100% / 94% | 2.6 / 1.3 | 100% / 100% | 0.0 / 0.0 | 404 | 1312 |
| de | 78% / 56% | 30.0 / 54.3 | 78% / 56% | 22.9 / 34.3 | 410 | 1409 |
| es | 44% / 44% | 53.3 / 50.0 | 61% / 39% | 41.7 / 51.7 | 416 | 1295 |
| lv | 28% / 17% | 77.9 / 89.7 | 28% / 22% | 73.5 / 80.9 | 446 | 1338 |
| pl | 39% / 39% | 44.1 / 60.3 | 56% / 50% | 27.9 / 32.4 | 443 | 1331 |
| pt | 39% / 50% | 31.9 / 43.1 | 50% / 44% | 31.9 / 36.1 | 418 | 1288 |
| ru | 67% / 56% | 27.3 / 30.3 | 56% / 56% | 21.2 / 22.7 | 436 | 1313 |
| tr | 61% / 50% | 28.6 / 44.3 | 56% / 56% | 27.1 / 28.6 | 442 | 1314 |
| uk | 50% / 44% | 48.5 / 57.6 | 56% / 50% | 31.8 / 42.4 | 453 | 1367 |
| zh | 44% / 50% | 35.7 / 33.0 | 61% / 56% | 28.6 / 31.2 | 452 | 1295 |

Base is base.en for English and the multilingual ggml-base.bin for the rest; Small is
ggml-small-q5_1.bin (190 MB) for all. The full ggml-small.bin (488 MB) and small.en scored the
same as small-q5_1 within a clip or two (de 78/61 vs 78/56, en 100/100 vs small.en 94/94) at the
same speed, and on the user's English recordings small-q5_1 and small.en wrote the same lines
(median 1.3 s vs 1.6 s). base-q5_1 / small-q8_0 weren't needed. The multilingual base told
"English" is worse than base.en on the user's own voice (21 of 38 lines the same), so English
keeps base.en.

Latency is per line (1-3 s of talk) with 4 threads, the median. By Whisper's threads (the app
gives it a quarter of the computer's threads, 2 to 8), measured alone on the PC:

| Model | 2 threads | 4 threads | 8 threads |
|---|---|---|---|
| base.en (en) | 712 ms | 405 ms | 250 ms |
| base (de, ru, zh) | 727-749 ms | 413-428 ms | 262-268 ms |
| small-q5_1 (en, de, ru, zh) | 2115-2182 ms | 1170-1210 ms | 705-731 ms |

So Base fits the ~1 s budget on any computer with 8+ threads, and Small fits it from about 24
threads (6 for Whisper). The app recommends Small on 24+ threads, or from 16 threads for the
languages Base is poor at (where ~1.2 s is worth the better words), and warns below 16.

## Where Base is poor

- **Latvian**: poor with both (28% / 17% with Base, about the same with Small). Typed chat is the
  better way in Latvian.
- **Spanish, Polish, Ukrainian, Chinese**: Base is weak (39-50% of orders), Small clearly better
  (WER down 7-16 points). Small is recommended for these from 16 threads.
- **Portuguese, Turkish, German, Russian**: Base gets the orders roughly as often as Small; Small
  writes cleaner text (fewer wrong words), which helps the bot chat's reading of longer lines.
- Kazakh and Mongolian (not shipped), for the record: see the end.

## Whisper's prompt

Telling Whisper the language and a short prompt in that language (what it is, the bots' names,
place names and guns in English, and a few orders as players say them) beats both a prompt
without the example orders and no prompt, also on lines the examples don't contain:
orders right on the non-example lines, all languages together, 39% full prompt, 29% without
examples, 28% none (Base). The Chinese prompt is Simplified, so Whisper writes Simplified.

## ls-intent outside English

ls-intent (trained on English) given the non-English lines, what it answered vs the order meant:

| Language | right | a wrong or made-up order | no order |
|---|---|---|---|
| de | 23/48 | 19 | 6 |
| es | 18/48 | 24 | 6 |
| pl | 16/48 | 21 | 11 |
| pt | 19/48 | 20 | 9 |
| ru | 24/48 | 14 | 10 |
| tr | 16/48 | 28 | 4 |
| uk | 9/48 | 30 | 9 |
| en | 48/48 | 0 | 0 |

So outside English ls-intent isn't run at all (its model isn't even downloaded), and
clean::with_intent passes the words through for any language but English: no model can put an
order in a line that didn't say one. grounded() stays English-only.

## The game's order model in other languages (2.0, small-3)

That's ls-voice's own cleanup. The game's order model (gm_botchat asks ls-intent, typed or
spoken) reads other languages from 2.0: loner-orders-small-3 is small-2 (run 6) trained further
(LoRA, lr 1e-4, best of 2663 steps by the dev set at 2000) on 15 bot chat languages beside a
57k-line part of its English data. The data was written per language from the phrase tables
(orders/<lang>.ini), the glossary and how players type: loose orders, two at once and for later,
bots named as written, English CS words mixed in, hard negatives that use order words without
giving one, small talk, Whisper-style transcripts for the voice languages. Each line was then
varied about six ways (other names, more bots, lower case, no marks or accents), plus phrase
table lines for the languages train9 didn't have. 85k lines in all.

gm_orders_langs (the app tells the game with the model's address; Linux servers get it in
orders-model.cfg) lists the languages it passed in: a line in any other goes to the phrase
matching alone, as before. The big one is English only, so someone who speaks one of the others
(the app's language or the voice commands' one) gets the small one recommended.

In the game, on hidden test servers (de_dust2, the asker a T bot), each language's blind set
(written apart, never seen in training, about 200 lines: orders, mixed with English, hard
negatives, small talk, Whisper-style lines for the voice languages). Orders right with the model
against the phrase matcher alone; false orders on the order-free lines with the model (in all,
the matcher's included) and the matcher alone; the model's own. Three runs each (the model answers
the same each time: only the game's timing differs):

| Language | runs | orders right: model | matcher alone | false: model (all) | matcher alone | model's own | dangerous |
|---|---|---|---|---|---|---|---|
| de | 3 | 64% (258/405) | 41% | 1.3% | 18.2% | 0.0% | 0 |
| es | 3 | 63% (243/384) | 47% | 0.0% | 8.5% | 0.0% | 0 |
| lv | 3 | 62% (240/387) | 53% | 9.3% | 20.0% | 4.0% | 0 |
| pl | 3 | 68% (261/384) | 50% | 1.3% | 13.3% | 0.0% | 0 |
| pt-BR | 3 | 67% (243/363) | 54% | 4.2% | 21.1% | 0.0% | 0 |
| pt-PT | 2 | 66% (129/194) | 51% | 6.2% | 21.9% | 0.0% | 0 |
| ru | 3 | 71% (285/399) | 54% | 0.0% | 20.5% | 0.0% | 0 |
| tr | 3 | 65% (248/384) | 40% | 6.5% | 10.4% | 2.6% | 0 |
| uk | 3 | 70% (287/411) | 56% | 4.1% | 18.9% | 0.0% | 0 |
| zh-CN | 3 | 76% (330/435) | 50% | 2.6% | 29.5% | 1.3% | 0 |
| zh-TW | 2 | 73% (180/246) | 48% | 7.0% | 32.4% | 2.8% | 0 |
| fr | 2 | 65% (142/218) | 50% | 1.5% | 21.2% | 1.5% | 0 |
| it | 2 | 66% (144/218) | 50% | 1.6% | 9.4% | 0.0% | 0 |
| ja | 2 | 71% (161/228) | 54% | 10.4% | 40.3% | 0.0% | 0 |
| ko | 2 | 65% (145/224) | 54% | 9.7% | 37.1% | 0.0% | 0 |

No false order with the model dropped, shot, knifed or kicked anything. The false orders left are
mostly the phrase matcher's (it reads a hard negative's order words); with the model there are
fewer of them in every language, by half or more in most. English stayed where small-2 was: 129 of
150 orders right and no false order in each of three runs of its blind set (small-2: 130 in the
same harness). The data, the blind sets and the in-game harness (t7.py, zz_ordml.sma) are in
~/loner-strike-sim/intent-ml.

## Windows build

whisper-rs-sys on MSVC got CMAKE_C/CXX_FLAGS_RELEASE without /O2 from the cmake crate, so Whisper
was built unoptimised: base.en heard a 2 s line in ~3.0 s instead of ~0.4 s (same model, same
threads). The release workflow now sets those flags for ls-voice's Windows build. For a dev build
on Windows, set them too:

    set CMAKE_C_FLAGS_RELEASE=/O2 /Ob2 /DNDEBUG
    set CMAKE_CXX_FLAGS_RELEASE=/O2 /Ob2 /DNDEBUG

## Not shipped, for the record

- **Kazakh** (kk_KZ-iseke-x_low, one voice at two speeds, 32 clips, told `kk`): 1 of 24 orders
  with Base, 1 of 24 with Small, WER over 100% (Base writes Latin-letter guesses: "Munda-kir"
  for "Мұнда кел"). Unusable with either; typed chat only.
- **Mongolian**: not measured, Piper has no Mongolian voice and nothing else offline was at
  hand. Whisper's own tables put it among its weakest languages, so expect Kazakh-like results.
