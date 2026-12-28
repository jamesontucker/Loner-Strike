# What the AI features need

Everything AI in Loner-Strike runs on your own computer. None of it is needed to play: each
feature has a plain fallback, so a weaker computer gets a simpler version, never a broken one.
The app shows this next to each switch (Settings › Downloads & features, the setup chooser,
Bots › AI & voice) and says what your computer will get.

| Feature | Minimum | Recommended | On a weaker computer | Disk |
|---|---|---|---|---|
| Order understanding (small) | AVX2 processor (Intel 2013+, AMD 2015+), 2 free threads, 4 GB memory (estimated); no graphics card | 4 threads and 8 GB, or any graphics card with 1 GB free | An order not understood in 1.5 s goes to the game's phrase matcher ("hold B" still works) | 0.4 GB |
| Order understanding (big) | AVX2 processor, 4 threads, 8 GB (estimated) | A graphics card with 2 GB free, or an Apple chip with 16 GB | Only picked where it answers in about a second; else the small one | 1.3 GB |
| AI Conversation, Light | 4 threads, 8 GB (uses ~1.2-1.6 GB), any 64-bit processor | 8 threads, or a graphics card with ~1 GB to spare (0.2 s a reply) | A reply not ready in time is a written line | 0.55 GB |
| AI Conversation, Full | 6 cores / 12 threads, 16 GB (uses ~2.7 GB; estimated) | A graphics card with ~2 GB to spare (0.25 s a reply), or 8 cores / 16 threads, 16 GB+ | Slower replies, more written lines: pick Light | 1.3 GB |
| Bot voices (voice pack) | Any computer | Any computer | Nothing to run | 250 MB |
| Live voice lines | Graphics card with 4 GB (Vulkan), or Apple M chip with 16 GB (estimated) | Graphics card with 6 GB+, or Apple M chip with 16 GB+ | ~5 s a line on a processor: pack lines and typed chat instead; turns itself off if a line takes over 3 s | 2.3 GB |
| Talk to the bots, Base | AVX2 processor (Intel 2013+, AMD 2015+), 4 threads (estimated) | 8 threads, or any graphics card (Vulkan) | Slower to show what you said; no AVX2: type instead | 0.15 GB |
| Talk to the bots, Small | 16 threads with AVX2, or a graphics card (Vulkan, ~0.5 GB) | A graphics card (0.1 s a line), or 24 threads | Below 16 threads on the processor ~2 s a line: pick Base | 0.2 GB |

**The smallest computer we support for the AI features** (2.0): 64-bit Windows 10 or 11 (or a Mac),
a processor with AVX2 (Intel from 2013, AMD from 2015) and 4 threads, 8 GB of memory, no graphics card.
On a Windows test VM (a 4-thread Haswell Xeon E5-2660 v3, 8 GB, no graphics card, 2026-12-20) AI Conversation
Light and the small order model ran a whole game beside it: llama-server 1.27 GB working set (1.0 GB private),
ls-intent 0.73 GB, the game 0.4 GB; 7.4 GB committed of a 10.6 GB limit, 1.8-2.2 GB free. (That VM has no
microphone, so Talk to the bots wasn't part of that run.)
Without AVX2 only AI Conversation runs (llama.cpp picks a build for the processor); orders go to the
game's phrase matcher and talking to the bots isn't offered. Talking to the bots needs a microphone:
with none the app says "Voice: no microphone".

On Windows the app puts Microsoft's Visual C++ runtime (14.44) next to the llama-server it downloads:
llama.cpp's builds need 14.40 or later, and many PCs have an older one in System32 (Steam's installers
left 14.28 from 2020), which crashed llama-server as it started (exit code 0xC0000005 in msvcp140.dll).

The Career coach doesn't use AI: its notes come from rules over what happened in the night.
Typing to your players in the Locker room uses AI Conversation (written lines without it).

## Where each one runs

- **Order understanding**: on the graphics card when there's one it can use (Vulkan on Windows and
  Linux, Metal on a Mac), else on two processor threads.
  Languages: the small one reads orders in English, German, Spanish, Latvian, Polish, Portuguese
  (Brazil and Portugal), Russian, Turkish, Ukrainian, Chinese (Simplified and Traditional), French,
  Italian, Japanese and Korean; the big one in English. A line in any other language goes to the
  phrase matcher, as it does without the model.
- **AI Conversation**: on the graphics card on Windows and Linux when the card has room for it beside the
  game, live voice lines and the order model (llama.cpp's Vulkan build: NVIDIA, AMD and Intel cards with
  2 GB or more of their own memory; on Linux NVIDIA and AMD, whose drivers say how much), else on the
  processor; on an Apple chip's graphics on a Mac. An AMD APU on Linux (the Steam Deck) has no memory of
  its own beyond a small carve-out (the Deck's 1 GB): its graphics use the system's, so the app counts
  the carve-out plus half of what the driver lets them map (GTT), keeping 8 GB for the game and the
  system, at most 8 GB (the Deck: about 5 GB). Not measured on a real Deck yet.
- **Live voice lines**: on the graphics card (or Apple chip). The processor is too slow to use live.
- **Talk to the bots**: on the graphics card where it fits (Whisper with Vulkan, ls-voice-vk: Windows and
  Linux), else on the processor (a quarter of its threads, 2 to 8).

## What the numbers come from

Measured on one PC (Ryzen 9 3950X, 16 cores / 32 threads, 64 GB, RTX 2080 Ti 11 GB, Windows 10)
and one Mac (M3 Max, 64 GB). "Estimated" means worked out from these, not measured on a machine at
that level.

- Order model, small: 35 ms median / 73 ms p95 on the RTX 2080 Ti (+0.6 GB of its memory);
  0.3-0.5 s on 2 processor threads; 333 ms median in a real match. Big: 40 / 80 ms on the card
  (+1.3 GB), 0.6-1.3 s on 2 threads. Mac timing not taken yet.
- AI Conversation: Light 1.1 s a reply on the 3950X bench, 2.5 s median in a real match; Full
  1.4 s bench, 2.7 s median in a match on 4/8 threads (on 2 threads two in three asks timed out).
  M3 Max: Light ~0.1 s, Full ~0.2 s. Memory with 12 slots: Light ~1.6 GB, Full ~2.7 GB.
- Live voice lines (Qwen3-TTS 1.7B): RTX 2080 Ti 0.5 s a line, 0.7 s in a match (p90 1 s);
  M3 Max ~0.5 s; 3950X processor ~5 s; the 4-thread Linux bench 10-15 s. AMD and Intel cards
  through Vulkan aren't measured yet.
- Talk to the bots (Whisper): Base 0.25 / 0.4 / 0.7 s on 8 / 4 / 2 threads; Small 0.7 / 1.2 /
  2.1 s. (docs/notes/VOICE-LANGUAGES.md)

The app's own rules use the same lines: AI Conversation recommends Full from 16 threads and 16 GB
and warns below 12 threads or 16 GB (Light: 4 threads, 8 GB); speech recommends Small from 24
threads and warns below 16; live lines are recommended from a 6 GB card or a 16 GB Apple chip, and
once a line has been made here, its measured time decides (3 s at most).
