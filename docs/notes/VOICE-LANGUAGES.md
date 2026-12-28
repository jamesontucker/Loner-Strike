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
| fr * | 44% / 56% | 38.8 / 37.5 | 72% / 56% | 21.2 / 33.8 | 838 | 2495 |
| it * | 44% / 28% | 74.1 / 67.2 | 44% / 39% | 53.4 / 67.2 | 953 | 2396 |
| lv | 28% / 17% | 77.9 / 89.7 | 28% / 22% | 73.5 / 80.9 | 446 | 1338 |
| pl | 39% / 39% | 44.1 / 60.3 | 56% / 50% | 27.9 / 32.4 | 443 | 1331 |
| pt | 39% / 50% | 31.9 / 43.1 | 50% / 44% | 31.9 / 36.1 | 418 | 1288 |
| ru | 67% / 56% | 27.3 / 30.3 | 56% / 56% | 21.2 / 22.7 | 436 | 1313 |
| tr | 61% / 50% | 28.6 / 44.3 | 56% / 56% | 27.1 / 28.6 | 442 | 1314 |
| uk | 50% / 44% | 48.5 / 57.6 | 56% / 50% | 31.8 / 42.4 | 453 | 1367 |
| zh | 44% / 50% | 35.7 / 33.0 | 61% / 56% | 28.6 / 31.2 | 452 | 1295 |

\* fr and it added in 2.0, measured 2026-12-23 the same way (Piper fr_FR-siwis-medium and fr_FR-tom-medium,
it_IT-paola-medium and it_IT-riccardo-x_low), with their ms taken on a busy PC (about twice the times above for
the same models): see "French, Italian, Japanese and Korean" below, with Japanese and Korean.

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

## French, Italian, Japanese and Korean (2.0, measured 2026-12-23)

Added so voice to text covers the same languages as the bots' spoken voices. Measured on the same PC's processor
(no graphics card: it was training the order model), ls-voice `--files` with 4 Whisper threads, below normal, while
the release build and the order model's training were running: the times are about twice the quiet-PC ones above.
The models are the same as every other language's, so on a quiet PC they hear as fast as the table above says.

**1. The 12 lines** (as above), in natural pub French and Italian (the orders files' phrases: "Viens là",
"Suivez-moi tout le monde", "Donne-moi ton AWP", "T'as combien de thunes ?"; "Vieni qui", "Dammi l'AWP", "Ritiratevi"),
Piper voices: in the results table above (fr, it). Piper has no Japanese or Korean voice.

**2. The pack's callouts**: the shipped bot voice pack 2e's native casts (Qwen3-TTS voices, decoded as the game
plays them) saying their own callout lines (lines.ini ids 51 and up: "bombe posée", "couvrez-moi", "B ラッシュ",
"나 따라와", "drop l'AWP"...), two voices per language (a man and a woman: fr_m27 fr_f24, it_m27 it_f24, ja_m25
ja_f27, ko_m23 ko_f27), 20 to 26 lines each, clean and with the same game noise at 8 dB. No text to speech was made
for this. A line counts as heard when what goes to the bots is within a third of its words of one of the line's
spellings (letters for Japanese and Korean; "B" and "비" are the same letter). To compare, three languages voice
already ships went through the same test with their own native casts (de_m27 de_f24, es_m27 es_f24, ru_m22 ru_f24).

| Language | Base: heard (clean / noise) | Base WER (clean / noise) | Small: heard (clean / noise) | Small WER (clean / noise) | Base ms | Small ms |
|---|---|---|---|---|---|---|
| fr | 40% / 42% | 56.0 / 56.0 | 50% / 50% | 45.2 / 46.4 | 804 | 2167 |
| it | 45% / 35% | 55.7 / 61.4 | 68% / 52% | 30.3 / 43.3 | 771 | 1984 |
| ja | 53% / 37% | 39.2 / 56.8 | 73% / 61% | 26.9 / 43.2 | 837 | 2063 |
| ko | 60% / 44% | 27.8 / 47.1 | 62% / 48% | 27.2 / 40.5 | 795 | 2261 |
| de (ships) | 46% / 24% | 53.0 / 69.6 | 57% / 51% | 39.1 / 47.0 | 1110 | 3164 |
| es (ships) | 38% / 33% | 58.3 / 63.9 | 85% / 59% | 15.3 / 36.1 | 934 | 2739 |
| ru (ships) | 60% / 56% | 40.3 / 50.0 | 76% / 64% | 26.4 / 40.3 | 1222 | 2552 |

WER is characters for Japanese and Korean (Korean spacing varies too much for words). The pack's lines are written
the way bots type them (lowercase, no accents, "ㄱㄱ"), so WER here runs higher than on the 12 lines.

So all four ship, none weak: on the same test they land where German, Spanish and Russian do (Small with noise
48-61% vs 51-64%). Italian's 39% on the 12 lines is Piper's Italian (its x_low voice and "AWP" read as Italian
letters); the native casts give 52%, like German. Small is clearly better than Base in French, Italian and Japanese
(Base poor list); Korean's Base is about as good as its Small, like German's.

What changed in ls-voice for them (lang.rs, clean.rs):
- each has its own Whisper prompt (Japanese in its own script, without spaces, like Chinese), made-up lines
  ("Merci d'avoir regardé", "Sottotitoli a cura di", "ご視聴ありがとうございました", "시청해주셔서 감사합니다",
  "MBC 뉴스"), fillers and the words a line starts or ends with ("mec", "raga", "おい", "야");
- full-width letters as plain ones ("ＡＷＰ", "Ｂ": the orders files have plain ones);
- Japanese and Chinese: a word looped with nothing between ("行け行け行け行け行け…", which Whisper did on a
  Japanese "行け行け行け") is kept to three; a Japanese start word goes only as its own clause ("おいで" keeps its "おい");
- any language: Whisper writing its prompt's places back on noise ("A, B, long, short, mid, catwalk, tunnels...",
  seen once in Korean) is dropped, like the made-up lines;
- French's space before "!" and "?" no longer hides a made-up line.

Not done: bot names Whisper writes in kana or Hangul ("デレク", "데릭") aren't matched back to the Latin name
the way Cyrillic ones are.

The app's language list now shows only the languages voice understands (voice.rs LANGS, sent with the choice), and
Automatic in another app language says English, which is what it hears.

## Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh and Uzbek (2.0.1, measured 2026-12-24)

Added so voice to text covers the top countries that play (seven of the eight: Uzbek was measured, not shipped; Hungarian
below): each has its own Whisper prompt (Serbian and Uzbek in
Latin letters, as players type them and the orders files have them; Bulgarian and Kazakh in Cyrillic), made-up lines
("Titulky vytvořil JohnyX", "Vă mulțumesc pentru vizionare", "Хвала што сте гледали", "Көргеніңіз үшін рахмет"), fillers
and start and end words ("bre", "brate", "kámo", "абе", "xullas"). Serbian that Whisper writes in Cyrillic goes to the
bots in Latin letters (letter for letter); AMX Mod X's codes "cz" and "kz" are Czech and Kazakh.

Measured on the PC's processor with ls-voice `--files` (the real path: the prompt, the cleanup), 4 Whisper threads:
**FLEURS** (google/fleurs, CC-BY-4.0, the dev split's 40 shortest recordings a language, 3-10 s, real speakers;
experiments/bot-voice/langs fleurs8.py, sttcer8.py) and, for short orders, the 12 lines above said by the free voices
pack 2g's words come from (orders8.py; two voices or two paces, 24 clips; Uzbek has none on the processor). CER is the
share of characters wrong in what Whisper wrote (accents folded, Serbian and Uzbek compared in Latin letters); "< 20%"
counts the clips with at most a fifth of their characters wrong. Four languages voice already ships went through the
same FLEURS test to compare.

| Language | Base CER | Small CER | clips < 20%: Base / Small (of 40) | Base ms | Small ms | Small CER, 24 short orders |
|---|---|---|---|---|---|---|
| ro | 18.7% | 11.9% | 21 / 32 | 593 | 1515 | 16.7% |
| bg | 25.7% | 14.1% | 14 / 34 | 654 | 1546 | 28.8% |
| cs | 21.7% | 14.9% | 15 / 29 | 693 | 1653 | 16.0% |
| sr | 17.4% | 10.3% | 28 / 39 | 683 | 1753 | 27.2% |
| hr | 19.0% | 13.0% | 32 / 36 | 661 | 1657 | 25.2% |
| lt | 29.8% | 24.9% | 4 / 9 | 601 | 1422 | 21.5% |
| kk | 34.7% | 18.3% | 3 / 23 | 889 | 2186 | 20.4% |
| uz | 71.7% | 46.1% | 0 / 0 | 1298 | 2183 | - |
| de (ships) | 6.4% | 4.3% | 38 / 39 | 526 | 1332 | |
| pl (ships) | 12.0% | 6.2% | 35 / 39 | 649 | 1407 | |
| uk (ships) | 15.4% | 8.9% | 29 / 39 | 648 | 1778 | |
| lv (ships) | 19.9% | 13.2% | 18 / 32 | 668 | 1650 | |

The short orders run high in Serbian, Croatian and Bulgarian because of the voices saying them (NeonGecko's Common
Voice VITS mumbles; Piper's Bulgarian), not Whisper: FLEURS is the real-speaker number. Whisper wrote all 40 Serbian
clips in Latin letters with the Latin prompt.

- **Romanian, Bulgarian, Czech, Serbian, Croatian, Kazakh**: Base's error is at or above Polish's and Ukrainian's,
  Small clearly better: in the Base poor list (Small recommended from 16 threads). Kazakh most of all (35% vs 18%;
  the 2.0 Piper test's "unusable" was its x_low voice).
- **Lithuanian**: weak with both (30% / 25%). Offered, and the voice page says typed chat is more reliable (voice.rs
  WEAK).
- **Uzbek**: unusable with both models: 72% with Base, 46% with Small, no clip under 20% (Whisper writes Latin-letter
  guesses: "Uwai feix, kon'gora kon'in yasade dedu."). Not offered (owner, 2026-12-24): Uzbek players type their
  orders. ls-voice keeps its prompt and cleanup (lang.rs), so turning it on later is one word in voice.rs LANGS.

## Hungarian and Thai (2.0.1, measured 2026-12-25)

The same FLEURS test (40 shortest dev recordings, ls-voice `--files` with each language's own prompt; Thai compared with
its vowel and tone marks, which are letters there):

| Language | Base CER | Small CER | clips < 20%: Base / Small (of 40) | Base ms | Small ms |
|---|---|---|---|---|---|
| hu | 14.6% | 10.0% | 29 / 33 | 812 | 2153 |
| th | 40.2% | 24.1% | 3 / 15 | 1078 | 2324 |

- **Hungarian**: like Ukrainian (15.4% / 8.9%). Offered, in the Base poor list.
- **Thai**: Base is unusable, Small weak (about Lithuanian's). Not offered. Voice to text only ever goes to a game (Play
  voice and servers' voice: the bot chat's "ask", gm_extras), and there Thai can't work well: the game can't draw Thai, so
  the "Heard:" note shows boxes, and gm_botchat has no Thai phrases to match (Thai bots chat in English). Only the order
  model could act on a Thai line, if it reads Thai and gm_orders_langs lists it. There is no app-only conversation that
  listens to the microphone. voice.rs has Thai in BASE_POOR and WEAK for if it's offered later; ls-voice keeps its prompt.

## Where Base is poor

- **Latvian**: poor with both (28% / 17% with Base, about the same with Small). Typed chat is the
  better way in Latvian.
- **Spanish, Polish, Ukrainian, Chinese**: Base is weak (39-50% of orders), Small clearly better
  (WER down 7-16 points). Small is recommended for these from 16 threads.
- **French, Italian, Japanese** (2.0): the same, Small recommended from 16 threads. **Korean**: Base about as
  good as Small, like German.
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
| pt-PT | 3 | 66% (193/291) | 51% | 6.2% | 21.9% | 0.0% | 0 |
| ru | 3 | 71% (285/399) | 54% | 0.0% | 20.5% | 0.0% | 0 |
| tr | 3 | 65% (248/384) | 40% | 6.5% | 10.4% | 2.6% | 0 |
| uk | 3 | 70% (287/411) | 56% | 4.1% | 18.9% | 0.0% | 0 |
| zh-CN | 3 | 76% (330/435) | 50% | 2.6% | 29.5% | 1.3% | 0 |
| zh-TW | 3 | 73% (270/369) | 48% | 7.0% | 32.4% | 2.8% | 0 |
| fr | 3 | 65% (213/327) | 50% | 1.5% | 21.2% | 1.5% | 0 |
| it | 3 | 66% (216/327) | 50% | 1.6% | 9.4% | 0.0% | 0 |
| ja | 3 | 70% (241/342) | 54% | 10.4% | 40.3% | 0.0% | 0 |
| ko | 3 | 65% (218/336) | 54% | 9.7% | 37.1% | 0.0% | 0 |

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
  for "Мұнда кел"). Unusable with either; typed chat only. (2.0.1: with real speakers and a Kazakh prompt it does
  far better, see above; it ships.)
- **Mongolian**: not measured, Piper has no Mongolian voice and nothing else offline was at
  hand. Whisper's own tables put it among its weakest languages, so expect Kazakh-like results.
