# Bot voices for lv, pl, tr, uk (pack 2f, work in progress)

Native bot voice casts for the four speech-to-text languages that the voice model (Qwen3-TTS) doesn't speak.

## Model picks and licenses (checked 2026-12-23)

| Use | Model | License | Notes |
|---|---|---|---|
| Polish, Turkish: voice design and lines | VoxCPM2 (openbmb, 2B) | Apache-2.0, "free for commercial use" | Voice design is the description in parentheses before the text. Lines are cloned from each voice's own designed reference (prompt + reference). |
| Latvian, Ukrainian: the words | Piper voices lv_LV-aivars-medium, uk_UA-ukrainian_tts-medium | CC0 datasets (model cards) | Native pronunciation, one or three fixed speakers. |
| Latvian, Ukrainian: the voice | Chatterbox VC (Resemble AI, chatterbox-tts 0.1.7) | MIT | Turns Piper's speech into the invented voice. Its reference is VoxCPM2-designed and speaks Russian, which only gives the timbre. |
| Check | Whisper small (the app's Small model), told the language | MIT | evalsay.py's rule: cer <= 0.5, the last word heard, not silent or clipped. |

Ruled out:
- OmniVoice (k2-fsa) and X-Voice: their weights are CC-BY-NC (Emilia data).
- XTTS-v2, F5-TTS, Fish/OpenAudio: non-commercial weights.
- MOSS-TTS v1.5: Apache-2.0, but 8B and no uk/lv.
- Chatterbox Multilingual: MIT, but no uk/lv.
- Piper's Turkish dfki voice: CC-BY-NC-SA data.
- No open model with a free license speaks Latvian or Ukrainian with a designed or cloned voice.

All voices are invented: plain voice descriptions (castspec4.py). No real person, no names, no cloning of anyone.

## Speed on the PC (RTX 2080 Ti)

- VoxCPM2 in bf16 (the checkpoint's dtype) ran about 2.7 steps a second, because Turing has no fast bf16 path.
- Forced to fp16 (v4vox.py patches pick_runtime_dtype, V4_DTYPE), it ran about 5 steps a second.
- It uses about 7.4 GB of the card.

## Files

- castspec4.py -> cast4.json: 42 voices a language. That is 15 men and 11 women, plus kids 12-15 (boys breaking at 13-14) and the very old. ids lv 5001+, pl 5101+, tr 5201+, uk 5301+.
- natlines4.py -> natreg4.json, natlines4.ini, said4.json: natlines2.py's choice from the shipped bot chat. The lines a voice says: lv 66, pl 65, tr 56, uk 47.
- spoken4.json: each line as a player says it, written by hand. It puts back the diacritics players leave out and spells out "gg", "ns" and "1 hp" the local way.
- v4lib.py: vlc2.py's guard and Whisper checks, plus the clip finishing (trim, loudness -23.6 dB).
- v4vox.py: VoxCPM2 design and the Polish and Turkish lines.
- v4vc.py: Piper + Chatterbox VC for the Latvian and Ukrainian lines and previews.
- PC workspace: S:\ls-agents\voices4. It holds the venvs vx (VoxCPM2, torch 2.7.1 cu126) and cb (chatterbox-tts + piper-tts, torch 2.6 cu124), piper\ voices, refs\, wav\, design4.json.

## Result: pack 2f (2026-12-23)

- **Pack:** gm_botvoice-2f.zip, 194,952,408 bytes, sha256 8811c36a8c245f8cf9184406ca8840719f74b57ff76206aa4954c542e34ee8c0, 622 voices.
  - It is 2e's 545 plus 77 new voices.
  - It's at https://dl.lonerstrike.com/voices/gm_botvoice-2f.zip. The upload was upload-only, and the download-back hash matches.
- **The casts** are the first 20 voices a language, in castspec4.py's order. The rest of the 42 weren't made, for time.
  - pl_km12, tr_km12 and uk_km12 failed voice design (pitch window) and are out.

| lang | voices | of them kids / very old | lines a voice | clips heard right | pass rate |
|---|---|---|---|---|---|
| lv | 20 | 4 / 3 | 66 | 795 of 1320 | 60% |
| pl | 19 | 3 / 3 | 65 | 1008 of 1235 | 82% |
| tr | 19 | 3 / 3 | 56 | 793 of 1064 | 75% |
| uk | 19 | 3 / 3 | 47 | 612 of 893 | 69% |

- **"Heard right" is evalsay.py's rule** (v4lib.verdict), with these changes for the new languages:
  - Latvian and Ukrainian skip the language-guess condition. Whisper small calls one-second Ukrainian clips "ru" even when it writes the words right.
  - Latvian is judged by Whisper large-v3-turbo. Small hears Latvian badly whoever speaks it.
  - The typed form of a line counts as its words ("1 хп").
  - Words that are nearly all right (cer <= 0.25) count as having their end.
  - A line no take passes isn't in the pack, so the bot types it.
- **Samples** (4 voices x 6 order lines a language, samples4.py, F:/ls-voices4/samples/table.md). Heard right:
  - pl 21/24
  - tr 22/24
  - uk 18/24
  - lv 8/24
  - Latvian is the weakest: Piper's single Latvian voice through voice conversion.
- **In game** (ingame4.py, hidden server on 27963, -nomaster): with gm_botlang pl, all 9 bots got Polish native voices and said pack clips ("tak tak" -> pl_11, "dzieki" -> pl_05, "ggs" -> gg).
- **Tests:**
  - cargo test botvoice: 54 passed.
  - the_built_pack_unpacks with LS_PACK_ZIP set to the 2f zip: passed.
  - gm_botvoice compiles with the language selftest (selftest_langs).

## Next (2.0.1)

- Voices 21-42 of each cast.
- A better Latvian source voice.
- More of each language's lines.

## Pack 2g (2.0.1): Romanian, Bulgarian, Czech, Serbian, Croatian, Lithuanian, Kazakh, Uzbek, Hungarian (2026-12-24 to 27)

The same idea as 2f for the speech-to-text languages added in 2.0.1 (Hungarian came a day later): invented native voices
saying each language's most typed bot chat lines, made offline; live speech stays Qwen3-TTS's ten languages. The scripts
are in experiments/bot-voice/langs (castspec8.py, natlines8.py, get8.py, v8lib.py, v8vox.py, v8vc.py, v8mtl.py, v8uz.py,
choose8.py, rescore8.py, rejudge8.py, v8spk.py, pack2g.py, v8chain.py), the data in voices8/; the PC workspace is
F:\ls-dev\voices8 (models), with S:\ls-agents\voices8 for the pack, the Uzbek judge and the test server.

### Sources and licenses (checked 2026-12-24)

None of the eight is a VoxCPM2 language, so every voice is designed by VoxCPM2 from its castspec8.py description saying
Russian (only its timbre is used), and each language's words come from a free source; get8.py pins every download (a
revision and a sha256 a file, the toolkit's commit zip).

| Use | Source | License |
|---|---|---|
| Romanian, Bulgarian, Czech, Kazakh, Hungarian words (piloted) | Piper ro_RO-mihai, bg_BG-dimitar, cs_CZ-jirka (CC0; base hifi_tts_92, CC BY 4.0), cs_CZ-kasandra (CC BY 4.0, the author's own recordings), kk_KZ-issai-high (ISSAI KazakhTTS, CC BY 4.0, trained from scratch), hu_HU-imre (CC0), anna and berta (CC0; base hifi_tts_92) | as listed |
| Croatian, Lithuanian words (piloted), Serbian in Latin letters | NeonGecko tts-vits-cv-hr, tts-vits-cv-lt (Coqui VITS on Common Voice) | BSD-3-Clause; data CC0 |
| Serbian, Croatian, Lithuanian (chosen) | Chatterbox Multilingual (Resemble AI), the line written in Polish letters ("povlačim se" -> "powlaczim se"), language "pl" | MIT |
| Uzbek | UAzimov/Uzbek-tts-chatterbox (a LoRA on Chatterbox, loaded with gokhaneraslan/chatterbox-finetuning, Apache-2.0); data: ISSAI USC (CC BY 4.0), Common Voice (CC0), YouTube-derived sets published as Apache-2.0 (the owner OK'd this provenance, 2026-12-24) | MIT |
| Voice conversion | Chatterbox VC | MIT |
| Checks | Whisper small and large-v3-turbo (MIT); Uzbek: BuzzASR/uzbek (MIT, Whisper large-v3 fine-tuned for Uzbek, FLEURS CER 6.6%) | MIT |

Ruled out: Piper sr_RS-serbski_institut (CC BY-NC-SA, and Sorbian data), Piper cs_CZ-jirka-low and the Lithuanian
reginute1/ingute voices (built on the en_US-lessac base, the open licensing question in piper-voices discussion 94;
ingute also OpenRAIL-D), MMS-TTS (CC BY-NC), the gated Central Asian Chatterbox/CosyVoice models, abbos2332/uzbek-tts
(no redistribution), Sayro (gated terms).

### Lines

natlines8.py: natlines4.py's choice (the pack's lines each chat types at least 3 times, its 16 most typed own lines, the
core calls in its words), with two fixes: a translated section pairs with the English one only when it lines up (no
English line kept in it sits elsewhere; ro and sr [smalltalk] paired "glhf" with "parallel parking is impossible"), and
phrases that don't mean what the line's clip says are left out (OFF_PHRASE, reviewed by hand: "nice spray" doesn't play
"good round", "over there" doesn't play "I'm here"); sites are found in Cyrillic too. Lines a voice: ro 65, bg 61, cs 66,
sr 59, hr 66, lt 64, kk 50, uz 56, hu 64. spoken8.json, written by hand: diacritics put back, gamer English as players say
it ("ghe ghe", "gé gé", "гэ гэ", "nájsz sot"), Czech sites as "áčko", "béčko".

### Pilot and route (2 voices a language, every line; choose8.py)

| lang | Piper/Neon + voice conversion | VoxCPM2 | Chatterbox Multilingual | route |
|---|---|---|---|---|
| ro | 60% | 88% | | VoxCPM2 |
| bg | 65% | 86% | | VoxCPM2 |
| cs | 83% | 79% | | conversion |
| sr | 34% | 78% | 85% | Chatterbox Multilingual |
| hr | 29% | 77% | 89% | Chatterbox Multilingual |
| lt | 29% | 89% | 93% | Chatterbox Multilingual |
| kk | 51% | 69% | | VoxCPM2 |
| hu | 62% | 81% | | VoxCPM2 |

NeonGecko's voices drop the first sounds of short lines ("kupujte" -> "Ukujite"), which no conversion mends.

### Result: pack 2g (2026-12-27, not uploaded)

- **Pack:** gm_botvoice-2g.zip, 250,237,760 bytes, sha256 3f4f29cbd58a5da2105c67ac7b291ced30c52bbe50327c1549b4ce18e24ae2e8,
  802 voices (2f's 622 plus 180), 54,099 clips. S:\ls-agents\voices8\pack. Its url waits for the owner's OK
  (pack.rs NOT_UPLOADED; https://dl.lonerstrike.com/voices/gm_botvoice-2g.zip).
- **The casts:** the first 20 voices a language with a designed voice (castspec8.py's order; a kid whose design failed
  makes room for the next), each with 4 kids and 3 very old.

| lang | voices | of them kids / very old | lines a voice | clips heard right | pass rate |
|---|---|---|---|---|---|
| ro | 20 | 4 / 3 | 65 | 1110 of 1300 | 85% |
| bg | 20 | 4 / 3 | 61 | 1077 of 1220 | 88% |
| cs | 20 | 4 / 3 | 66 | 1096 of 1320 | 83% |
| sr | 20 | 4 / 3 | 59 | 1064 of 1180 | 90% |
| hr | 20 | 4 / 3 | 66 | 1184 of 1320 | 89% |
| lt | 20 | 4 / 3 | 64 | 1197 of 1280 | 93% |
| kk | 20 | 4 / 3 | 50 | 769 of 1000 | 76% |
| uz | 20 | 4 / 3 | 56 | 853 of 1120 | 76% |
| hu | 20 | 4 / 3 | 64 | 1005 of 1280 | 78% |

- **"Heard right"** is v4lib.verdict as in 2f, with no language guess for any of the nine (Whisper calls a one-second
  Serbian clip "hr" or "bs", Bulgarian "ru", Kazakh "ru"; "Mindegy!" heard exactly failed as another language: Hungarian
  was rescored from the stored hearing, rescore8.py). Kazakh is judged by Whisper large-v3-turbo; Uzbek by BuzzASR/uzbek
  (rejudge8.py re-heard the takes made before it: 72% against Whisper turbo's 46% on the same takes; Whisper's own Uzbek
  is 46-72% of characters wrong, so with it "heard right" measured Whisper). Serbian and Uzbek are compared in Latin
  letters. The English game phrases heard as English count ("Nice shot!").
- **29 clips** (hr 12, lt 8, sr 8, ro 1, mostly breathy Chatterbox takes) failed lsv-encode's read-back check: they aren't
  in the pack, those voices type those lines (gm_botvoice-2g.zip.dropped.txt).
- **Countries to voices** (gm_botvoice region_lang, 2.0.1's 42 countries): a bot from cn/tw, jp, kr gets a Chinese, Japanese,
  Korean native voice even when it chats in English; pl lv tr ua ro bg rs hr cz lt kz uz hu their pack cast's; de ru by br
  pt fr es it the main cast's as before; the rest (th too) English. gm_botvoice_selftest on a hidden test server
  (selftest8.py): 103 passed, 0 failed.
- **Problems on the way:** Chatterbox Multilingual (0.1.7) let a special token (7363 > 6561) into s3gen: a device-side
  assert left the card unusable mid-run; only speech tokens go there now, and a line that breaks a model is that line's
  failed take. A llama-server on the processor was counted as a card user (about 25 needless stops): a card user is now
  one nvidia-smi lists.
