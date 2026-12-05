# id validation: what was applied

Inputs: two independent reviews of all Indonesian text (A: 265 findings, B: 201 blocks, many
grouping several keys), covering the app, the Studio node catalog and loner_id.txt. Many keys
were named by both; where they were, the better wording won, sometimes merged. 801 strings
changed in all (findings plus the sweeps below).

- **Applied: A 246, B 195** (as proposed, the better of A/B, merged, or with small wording changes
  so they fit the sweeps).
- **Rejected as written: A 19, B 6** (below). Each of those keys still got a fix.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A glossary console | "console" everywhere, glossary "password console" | About 290 strings and the glossary already say "konsol", the standard word; B asked for the same sweep the other way | Every CS/server console is "konsol" (36 strings swept) |
| A game GMS_GM_BF_BREAKABLES, B the same | "barang pecah belah" (crockery); "benda rapuh" (fragile) | Neither means breakable by gunfire | "Bot tembak benda yang bisa hancur" (matches editor "Bisa hancur") |
| A game LST_HUD_HELD | "Gelombang %d lolos" | "lolos" reads as the wave got through | "Gelombang %d beres", same as CP_WAVE_N_CLEARED |
| A servers newServer.likeFridayNightFrags | "Frag Malam Minggu" | Changes the day | B's "Mabar Jumat malam" (matches misc welcome.sampleServer) |
| A community modeMoreOwnGame | "melakukan lebih dari sekadar" | Still the calque B flagged | B's "melakukan hal di luar game-nya sendiri" (also risk.question, settingsRisky.note) |
| A studio/nodes world~team_limit.help | "Selisih pemain maksimal antara…" | Fine, but B's wording matched set_team_limit and the cvar choice | B's "Selisih jumlah pemain maksimal satu tim dengan tim lain" |
| A studio/nodes flow~for_loop_break.title | "Loop for dengan “Hentikan”" | Nested quotes in the example line | B's "Loop for dengan break" |
| B studio/nodes event~bomb_defused out.player | "Yang men-defuse" | Long for a pin; players say "defuser" | A's "Defuser" |
| B studio/nodes creature~count.title | "Jumlah makhluk tersisa" | "tersisa" adds a sense the node doesn't have | A's "Jumlah makhluk hidup" |
| B studio/nodes ent~remove.help | "(tidak bisa untuk pemain)" | Reads less clearly | A's "(pemain tidak bisa dihapus)" |
| B studio/nodes random~chance.help | "Ya dengan peluang…" | Pin name unquoted | A's "“Ya” dengan peluang “Persen”% (diundi ulang tiap kali dihitung)." |
| A server tools.community.bringsSharedCreaturesThose | "dibagikan di komunitas … dihubungi" | B's version keeps "dijangkau" used elsewhere | B's "makhluk yang dibagikan orang lain" |
| A server tools.spray.sprayInstalledPressGame | "untuk nge-spray" | Glossary: "nge-" only in chat lines | "Tekan T di game untuk memakai spray-nya." |
| A editor compilePanel.skipTeachingPlayNow / teachingBotsWasStopped | "Lewati ajari bot", "Proses ajari bot" | Bare imperative after a noun | B's "Jangan ajari bot, langsung main" / "Proses mengajari bot dihentikan." |
| A editor renderModes.breakablesPushables | "Breakable, pushable" | The entity classes already say "Bisa hancur" | B's "Bisa hancur, bisa didorong" |
| A studio ops.orphanedWires/Settings | "kabel tanpa pin tujuan", "setting yang sudah tidak terpakai" | Long for a count line | B's "kabel menggantung", "setting tak terpakai" |
| A panels doing | "Aksi" | B's pair reads better with its heading | B's "Kegiatan" + heading "Pikiran bot" |
| A setup games.ready | "Bisa disiapkan" | Loses "ready" | B's "Siap di-setup" |
| A spray laurel (3 keys) | "Laurel" | Unknown bare word for many readers | B's "Daun laurel" |
| A admins/moderation/misc busy labels | "Meng-ban…", "Meng-mute…" | Wrong me- allomorph for b/m stems | B's "Mem-ban…", "Me-mute…" (A's "Meng-kick…" kept) |
| B sharing listName.filter | "Kata kasar yang difilter" | Fine, but a list name reads better as a noun | A's "Daftar kata kasar" |

## Picks between A and B (and small changes)

- SC_GOING_LIVE(_OT): A's "yang duluan dapat %d round menang"; SC_TIED swept to "yang duluan".
- JB_RULES_2: B's shorter line (173 bytes, "tidak nurut setelah ditegur").
- GMS_LST_LIVES: B's "Nyawa (Mimpi buruk)".
- tour.thatsAMapSave: neither "Jadi deh" form; "Itu sudah jadi map. Simpan (…) supaya tersimpan sebagai proyek."
- faceSheet.treatAsOne: "Anggap satu permukaan"; misc quick.heal: "Isi darahku".
- playvoice keys: "Tekan untuk bicara" quoted as the feature name.
- friends invite: B's "Ayo masuk ke game {{game}} punyaku" (no suffix on the placeholder).
- dialogs.theEntityClassesKeys: B's "bawaan Loner-Strike" + A's "dipakai menggantikan".

## Patterns swept across all of id (app, nodes.json, loner_id.txt)

- "Nge-" busy and log labels (46 strings): Mem-ban…, Meng-kick…, Me-mute…, Men-slap…, Men-slay…;
  prose "nge-ban/nge-kick" → bare verb; "nge-host" → "meng-host"; "nge-aim" → "membidik".
- console → konsol (36 strings, incl. "konsolnya", "Konsol HLTV", "konsol web provider").
- helper (Shared control): "pembantu" → "helper" (16 strings), glossary changed.
- "simpanan" for a save → "versi tersimpan / terakhir kali disimpan" (14 strings incl. Studio
  "file data tersimpan").
- "kuasa admin" → "akses admin" (8).
- "Game sedang memuat {{map}}" → "Map {{map}} sedang terbuka di game" (4).
- "tidak terlihat/kelihatan seperti" → "sepertinya bukan"; "Ada yang salah" → "Ada yang error";
  "Coba lagi semenit lagi" → "Coba lagi dalam semenit" (9 incl. game).
- "Mode Studio mode game" → "mode buatan Studio" (14).
- Restart… / Logout… busy → Me-restart… / Me-logout…; "kesulitan bot" → "tingkat kesulitan bot".
- custom → kustom (not in paths); Pas-kan → Paskan; toolsCommon link → tautan.
- Editor: "bingkai" (frame) → fokus/fokuskan; "warnai" texture → pasang; mendatar/menurun →
  horizontal/vertikal (also Studio align); tersentuh → bersentuhan; brush "sisi" → "face" where
  the English says face (about 25 server strings).
- Studio nodes: "sebuah/seorang" for "a/an" dropped (about 130 strings); magazen → magasin; Penglihat →
  Pengamat; Bangkitkan cepat → Bangkit cepat; waktu bangkitkan → waktu membangkitkan; Normal kena →
  Normal permukaan; cast~ ok/fail helps; "Bingkai percakapan" → "Arahkan ke percakapan".
- In game: rapat → meeting, jatuh/tertahan/dibersihkan wording, menjatuhkan → menumbangkan.
