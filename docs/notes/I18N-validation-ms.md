# ms validation: what was applied

Inputs: two independent reviews of all of Malay (A: 214 findings, B: 237), each covering the app,
the Studio node catalog and loner_ms.txt. 451 findings in all; about 60 keys were named by both.
Where they were, the better wording won, and some pairs were merged.

- **A: 210 applied, 4 rejected as written.**
- **B: 222 applied, 15 rejected as written.**
- Every rejected key still got a fix (the other validator's wording or one of ours) unless the
  row says "kept".

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A playercfg duck / jumpDuckOnce / secondDuckKey | "Cangkung" | Key-bind rows name the key as players say it, as toolsCommon and navfix do | B's "Crouch" (cangkung stays for sentences and JB calls) |
| A studio/nodes fx~icon_over / hud~radar_blip Viewer | "Yang melihat" | A clause, not a pin name | B's "Pemerhati" |
| A game GMS_LST_LIVES | "Nyawa mode Ngeri" | Nightmare is a difficulty level, not a mode | B's "Nyawa tahap Ngeri" |
| A game LST_DROPPED | "%s muncul!" | Bare name; B's says what appeared | "Power-up %s muncul!" |
| B game CP_RARITY_2 | "Tak biasa" (TB) | Casual "tak" in a fixed rarity ladder | "Kurang biasa" (KB) |
| B studio/nodes vec~dot / vec~cross out | "Hasil" | Glossary names the math results | "Hasil darab titik / silang" |
| B studio/nodes player~render / ent~set_visible | "Tetapkan keterlihatan" | Rare, stiff word | A's "Tetapkan rupa" (matches its Rupa field), "Tunjuk/sorok entity" |
| B studio/nodes comp~loot_roll | "Cabut loot" | "cabut" is slang for running off | A's "Rawak loot"; up~box "Cuba nasib kotak misteri" (B) |
| B studio/nodes event~vip_escaped | "VIP lolos" | "lolos" leans Indonesian; escape zones are "zon escape" | "VIP melarikan diri" |
| B studio/nodes comp~on_extract | "Pemain berjaya extract" | Extraction settled as "titik keluar" | "Pemain sampai titik keluar" |
| B panels vipEscapeZones | "Zon lolos VIP" | Same "lolos" issue | A's "Zon escape VIP" |
| B server setup.core.unknownAnnouncer | "Juruhebah tidak dikenali." | Announcer settled as "announcer" (A); juruhebah is a radio presenter | kept "Announcer tidak dikenali." |
| B sharing shareControl.notListening… | "port tidak dibuka" | Not what the check means | A's "tidak menerima sambungan" |
| B serverExtras kickers.youTheHostNeverAre | "…juga tidak pernah dipindah atau di-kick." | Keeps "tidak pernah" for a rule | A's "Anda sebagai host pun tidak." |
| B overview theGameHasLoadedIt | "Map {{map}} sedang dibuka dalam game." | "sedang dibuka" = being opened | A's "Game sedang guna map {{map}}…" |
| B health stuckSAll / stuckAll | "keseluruhannya" | Still trails the number | A's "tersangkut jumlah {{seconds}} s", "Jumlah {{duration}}…" |
| B people duplicate | "Buat salinan" | One button word everywhere | "Duplikat" (A, swept) |
| B game GMS_GM_HACK_LEVEL | "Tahap terang-terangan" | Long; A's reads as the question the choices answer | A's "Berapa ketara" |
| B friends invite.* / vlan / tailscale | drop "aku / kau" | The invite is the user's own message to friends; on purpose (glossary) | kept |

## Picks and small changes

- GMS respawn delays: neither "Lengah" nor "Tunda"; "Masa tunggu respawn".
- SC_GOING_LIVE / SC_TIED: "siapa dulu menang %d round" (A's verb, B's reach to SC_TIED and _OT).
- Studio limit "Loop sounds at once": "Gelung bunyi serentak" (A, matches the node), so B's
  glossary note went the other way; "Uji jalan" and "Berturutan" corrected to "Larian ujian" / "Urutan".
- editor contentBrowser.playOnHover: B's "Mainkan bila hover".
- creatures placed.*: B's quoted path “Permainan > Komponen > …”.
- community risk.*: A's "bukan sekadar menjalankan game", with "Mode Studio" (A's other finding).

## Patterns swept across all of ms (app, studio/nodes, loner_ms.txt)

- Glossary terms: Live (not "langsung") in every live/status badge and message; Uncommon =
  Kurang biasa (tag KB); Friendly creature = Sekutu; "mod" only for CS mods (Mode render ×9,
  mode software, mode debug, mode SSL/TLS, Mode bilangan bot); app "baharu" / "terbaharu" (3
  "terbaru" and one "Pemain baru" fixed; "baru" stays as the adverb).
- Busy and log lines with me- forms: Memulakan semula map…, Meng-unmute…, Me-respawn…,
  Menyertai…, Men-snap…, Menyahbeku…, Menyorokkan…, Memindahkan…, Sedang log keluar…, Menutup…,
  Mengembalikan…, and the game's restart lines.
- byte (12 "bait"), lut sinar (16 "lutsinar"), legap for opaque and "solid" for collision
  (every "pepejal/pejal"), Duplikat (16 "Duplikasi"), seret klik kanan / tengah (17), space
  character in "huruf, digit, space" (60), panduan for tours (editor and Studio), Tangga panjat
  for ladders, Baru dibuka / digunakan / dimainkan for Recent.
- Calques: "dan lagi" → "dan lain-lain", "X semuanya" → jumlah / kesemuanya, "ships" →
  "asal Loner-Strike", "di tengah jalan" → "separuh jalan", "Cuba lagi … lagi" → "Cuba semula …
  lagi" (9), "Contoh X" placeholders → "Contoh: X" (6), "tidak pernah" for rules → "tidak akan"
  / "bukan" (17), quoted option names in Rules notes.
- Word-sense: hidup/mati next to creatures and revive → aktif / tutup; Main → Mainkan for
  sounds, tracks, animations and the radio; pelayar server → server browser; juruhebah /
  pengumum → announcer (incl. the Studio radio choices); zon lolos → zon escape; pengeluaran →
  titik keluar; pertahanan → pasukan bertahan; pangkalan → base; Kevlar → armor in Studio
  items; tunduk → crouch / cangkung (JB calls); kill on sight with "kena"; SSH "kunci" → key;
  graph → graf in community/toolsCommon; field → medan in Studio; pilihan mula → pilihan permulaan.
- Short Studio labels fixed per node, not by shared text: In (logic~not, math~fn: Input; Gate's
  Enter keeps Masuk), map_range In/Out, Times (repeat's count = Bilangan kali; multipliers keep
  Pendarab), Dot (vec~dot vs radar dot), Cross (status icon Palang vs vec~cross), Viewer,
  Defenders, By (ent~find_all = Cari ikut; kd~ pins keep Oleh).
- Curly quotes: every straight-quoted phrase left in app text (only code samples keep ").
