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
