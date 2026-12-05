# Glossary: Malay (ms)

AMX Mod X code `ms` (file `loner_ms.txt`). Readers are Malaysian CS 1.6 / CZ players: the cyber
cafe ("CC") generation that grew up on LAN and public servers in the 2000s (lepak CC, geng CC),
today's public servers, Facebook groups ("CS 1.6 Malaysia"), Discord, Lowyat forum threads and
YouTube. They write Malaysian Malay with many English CS words left as they are: bot, map, round,
frag, kill, headshot, respawn, spawn, camp, rush, clutch, eco, AWP, server, ping, admin, kick, ban,
config, mod, plugin, game. We write the UI in plain, casual Malaysian Malay (grammar, verbs,
everyday words) and keep those words in English where players really say them; never word for word.

**Malaysian Malay, not Indonesian.** Always the Malaysian forms: fail (never berkas/file), muat
turun / muat naik (never unduh/unggah), tetapan (never pengaturan), padam (never hapus), kemas kini
(never perbarui), papar / tunjuk (never tampilkan), cipta / buat, boleh (can), kerana, sahaja / je
(never saja = "on purpose"), nombor, kata laluan, sila, cuba (never coba), semak (check), tetikus
is not used: "mouse". Spelling DBP style: kualiti, aktiviti, komuniti, versi, sistem, automatik,
pautan, rangkaian, telefon, kandungan, sambungan, akaun.

## Tone and address

- **"anda"** (lower case mid-sentence), the address of Malaysian apps and game launchers. Never
  "kau/korang" in UI text (too rough for a whole app), never "awak" (reads as talking to a
  classmate). Possessive "anda" after the noun: "server anda", "map anda", "komputer anda". Most
  short UI text needs no pronoun at all.
- The user's own things: "saya" ("Pustaka saya", "Mode saya"), as Malaysian apps write "Akaun saya".
- The app never says "saya" about itself: "Loner-Strike akan…", or no subject.
- Short, friendly, direct: "Siap.", "Belum ada apa-apa di sini.", "Ada yang tak kena." Casual
  "tak" is fine in short prose and in game ("Tak jumpa"); "tidak" in errors and longer prose.
  "Sila" only in rare polite requests; never "Dimohon" (bank tone).
- **Buttons and menu items: a bare verb (imperative), sentence case**: Simpan, Batal, Tutup,
  Kembali, Cuba lagi, Pasang, Padam, Buka, Mula, Henti, Main, Tambah, Salin.
- **Busy labels: me- verb + "…"**: Menyimpan…, Memuatkan…, Memasang…, Memuat turun…, Menyemak…,
  Memproses… (Working…). Where the code adds "…" itself, don't add it. English stems take a
  hyphen and the right me- form: Mem-ban…, Meng-kick…, Me-mute…, Men-slap…, Men-slay…,
  Meng-unban…, Meng-compile…. The same forms in activity-log lines ("Mem-ban pemain selamanya").
- **Errors**: "Gagal …" for a failed action ("Gagal menyimpan fail ({{reason}})."), "Tidak dapat …"
  for can't ("Tidak dapat menghubungi aplikasi."). The reason in parentheses stays at the end.
- **Done / OK**: "Siap." / "OK".
- **Lost track of X**: "Tidak dapat memantau X lagi." ("Tidak dapat memantau muat turun lagi."),
  never a literal "hilang jejak".
- Descriptions say what something does ("Menambah bot ke perlawanan."), not orders to the reader.
- No gender in Malay grammar: other players are "pemain", "dia", "mereka". Fine as is.
- Instructions: imperative ("Pilih map.", "Tekan F3.", "Cuba lagi nanti."). Passive "di-" forms
  for states ("Disimpan", "Dimuat turun", "Dipadam: {{name}}").

## Placeholders and inserted names

- Malay has no case endings, so names drop in unchanged. Still put a noun in front where it
  helps: "map {{map}}", "game {{game}}", "mode {{mode}}", "pemain {{name}}"; or a colon form:
  "Dipadam: {{name}}".
- Never attach a suffix to a placeholder ("{{name}}nya", "{{map}}-lah"): write "milik {{name}}",
  "map {{map}} itu".

## Plurals and numbers

- **No plural forms: write `_other` only** (and `_ordinal_other`; in game `_OTHER`). A number goes
  before the noun unchanged and **no reduplication**: "1 bot", "5 bot", "{{count}} fail", "3 map"
  (never "5 bot-bot", never "5 pemain-pemain").
- Unspecified groups: "semua pemain", "para pemain"; reduplication only in casual prose with no
  number ("bot-bot lain") and rarely.
- English "s" plurals of kept words drop the s: "3 map", "plugin", "10 round", "Add-on".
- Ordinals: "ke-" + number: "round ke-3", "gelombang ke-2", "setiap gelombang ke-3"; race place
  `RC_PLACE` = "ke-%d"; "pertama" for 1st in prose.
- **Decimal point, thousands comma** (Malaysia writes numbers like English): 1.5 saat; 16,000;
  0.5x. Money as the game prints it ($16,000).
- Units: saat, minit, jam, hari; "s" and "ms" in tight labels; "min" for minit in tight labels;
  MB/GB/KB, kHz, FPS kept.
- Times: "5 minit lalu", "dalam 10 saat", "baru sahaja" (just now).

## Typography

- Quotes **“…”** (U+201C/U+201D), inner ‘…’. UI names inside a sentence are quoted: Klik
  “Simpan”. Menu paths as “Tetapan > Aplikasi” (written `&gt;` inside markup texts).
- `common:listSep` ", ", `listLastSep` " dan ", `sentenceSep` ". ", `quoted` “{{text}}”.
- Sentence case everywhere (titles too): "Tetapan server", not "Tetapan Server".
- No space before : ? ! ; ellipsis "…" (one character).
- Examples: "contoh: …" / "cth. …".
- In game (loner_ms.txt): straight quotes "…" to save bytes (curly quotes are 3 bytes each).

## Key names

Malaysian keyboards are US layout and print the English labels: Ctrl, Shift, Alt, Tab, Enter,
Esc, Delete, Backspace, Insert, Home, End, Page Up, Page Down, Caps Lock, Pause, F1–F12, Space
(Malaysians say "space" / "spacebar"; "Space" kept). Arrows: Atas, Bawah, Kiri, Kanan. Mouse:
"Mouse kiri", "Mouse kanan", "Mouse tengah", "Mouse 4/5", "Scroll atas", "Scroll bawah"; "Enter
keypad", "Keypad {{key}}". In sentences: "tekan Ctrl+Z", "tahan Shift", "klik kanan", "seret
dengan klik kanan".

## In game (bytes)

Malay is plain ASCII (1 byte a letter) but about 1.2–1.4× longer than English: be concise. Chat
stops at ~190 bytes, toasts at 128, a menu page at 512. Keep `%s %d` order, `^1..^4`, `^n`,
`\y \r \w \d`; single line. Short forms allowed in tight lines: "s" (saat), "tak" (tidak); no chat
abbreviations ("yg", "dgn") in UI text.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, YaPB, PODBot, map names (de_dust2), console commands,
cvars, file names and extensions, Half-Life soundtrack names, CS radio/announcer lines (as the
game says them), bot command examples (go b, rush a: the bots' parser reads English), Tick, Update
(Studio pin names), Roll the Dice.

## CS gameplay

| English | ms | Notes |
|---|---|---|
| round | round | what Malaysian CS players say and write ("round pistol", "menang round"); "pusingan" only where "round" would be ambiguous (math rounding is "bundarkan") |
| match | perlawanan / match | "perlawanan" in UI and prose; Match mode = Kompetitif (5v5) |
| game (a running session / the program) | game | "dalam game", "buka game", "mula game"; "permainan" only for the abstract word (gameplay = permainan) |
| map | map | never "peta" in UI (peta = a real map); map names untranslated |
| mode / game mode | mode / mode game | "mod" is only the Mods page (CS mods) |
| bot | bot | "semua bot", "5 bot" |
| difficulty | tahap kesukaran | Easy Mudah · Normal Biasa · Hard Sukar · Expert Pakar |
| Terrorists / T | Terrorist / T | team names as the game prints them; Malaysian players say T and CT |
| Counter-Terrorists / CT | Counter-Terrorist / CT | |
| team / side | pasukan / belah | "belah T", "belah CT"; pick a side = pilih pasukan |
| kill / frag | kill / frag | "bunuh" as the verb in sentences; stats "Kill" |
| death | mati / kematian | stats column "Mati" |
| headshot | headshot | HS in tight columns |
| spawn / spawn point | spawn / titik spawn | spawn protection = perlindungan spawn |
| respawn | respawn | verb "respawn" ("bot respawn selepas 3 saat") |
| revive (teammate up) | hidupkan semula / dihidupkan semula | never "respawn" (different thing) |
| bomb / C4 | bom / C4 | |
| plant | tanam bom / plant | "bom sudah ditanam" |
| defuse | defuse | "defuse bom", "bom di-defuse"; defuse kit = defuse kit |
| bomb site | bombsite / site | "site A", "site B" |
| hostage | tebusan | rescue = selamatkan |
| VIP (as_ maps) | VIP | |
| buy / buy menu / buy zone | beli / menu beli / buy zone | buy time = masa beli |
| money | duit | what players say ("duit tak cukup") |
| freeze time | freeze time | |
| round time / time limit | masa round / had masa | |
| warmup | warmup | "memanaskan badan" never |
| friendly fire | friendly fire (FF) | "tembak kawan" in explanations |
| knife | pisau | knife round = round pisau; knife arena = Arena pisau |
| AWP / Scout / Deagle / AK / M4 | AWP / Scout / Deagle / AK / M4 | weapon names as in game |
| HE grenade / flashbang / smoke | grenade HE / flash / smoke | nade(s) = grenade |
| Kevlar / helmet | armor / helmet | |
| primary / secondary weapon | senjata utama / pistol (senjata kedua) | |
| bunnyhop / bhop | bhop | |
| camp / camper | camp / camper | UI: "camping" |
| rush / eco / force buy / clutch | rush / eco / force buy / clutch | |
| spray (logo) / spray (bullets) | spray / spray | |
| half-time / overtime | tukar belah (half-time) / overtime | |
| ready / pause | sedia / jeda | `/ready` kept; tactical pause = jeda taktikal |
| scrim / mix | scrim / mix | |
| draw | seri | |
| scoreboard | papan skor | the TAB scoreboard |
| spectate / spectator | tengok / penonton | spectator mode = mode penonton |
| ping / FPS / lag | ping / FPS / lag | |
| AFK / lobby | AFK / lobi | |
| teabag / trash talk / tilt | teabag / trash talk / tilt | "geram" in prose |
| hacker / cheats | cheater / cheat | wallhack, aimbot, spinbot, triggerbot kept |
| God mode / noclip | god mode / noclip | |
| callouts | callout | |
| rock the vote / rtv | undi tukar map (rtv) | keep `rtv`, `rtm` as typed |
| nominate / vote / map vote | calon / undi / undi map | players also say "vote"; UI uses "undi" |
| next map / map restart | map seterusnya / restart map | |
| demo / crosshair / radar / HUD | demo / crosshair / radar / HUD | record a demo = rakam demo |
| nav / navigation mesh | nav / mesh navigasi (nav) | the bots' .nav file |
| waypoint | waypoint | |
| kick / ban / unban | kick / ban / unban | busy Meng-kick… / Mem-ban… |
| mute (voice) / gag (chat) | mute / gag | |
| slay / slap / freeze | slay / slap / beku | AMXX command names kept |
| admin / owner / moderator / VIP | admin / pemilik / moderator / VIP | never "mod" for moderator |
| regular (player/bot) | pemain tetap | |
| player slot / kill feed | slot / kill feed | |
| personality | personaliti | Plain Biasa-biasa · Mild Sedikit · Normal Biasa · Strong Kuat · Exaggerated Melampau |

## Game modes

Translated: Classic Klasik · Free for all Semua lawan semua · (Teams) (Pasukan) · (Solo) (Solo) ·
Match (5v5) Kompetitif (5v5) · Knife Arena Arena pisau · Pistols Only Pistol sahaja · Deagle Only
Deagle sahaja · AWP Only AWP sahaja · Grenade War Perang grenade · Fun Suka-suka · Racing Lumba ·
Last Stand Pertahanan terakhir · Hide and Seek Sorok-sorok · Duos Duo · Squads Skuad · Quake sounds
Bunyi Quake (lines stay English).
Kept (Malaysian players use these names): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie
Escape, Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam,
SuperHero, Battle Royale, Scoutz & Knivez, Nemesis, Survivor. "zombie modes" = mode zombie.

## Bot styles and options

Bot styles: Original Asal · Newbie lobby Lobi budak baru · Pub server Server awam · Mixed lobby Lobi
campur · LAN party Geng CC (the Malaysian cyber cafe) · Matchmaking Matchmaking · Old-timers Pemain
lama · Veterans Veteran · Locked in Fokus habis · Gods Dewa · Hackers Hacker. Mood: Toxic Toxic ·
Friendly Peramah. Often / Sometimes / Rarely = Selalu / Kadang-kadang / Jarang. Fixed Tetap · Fill
server Penuhkan server · Per human Setiap manusia · None Tiada · Players vote Pemain undi · Next on
the list Seterusnya dalam senarai · Random from the list Rawak dari senarai · Always Sentiasa ·
Mostly Kebanyakan masa · Their own way Ikut cara masing-masing.

## App terms

| English | ms | Notes |
|---|---|---|
| app | aplikasi | desktop app = aplikasi desktop |
| computer / phone | komputer / telefon | phone panel = panel telefon |
| Play (page / button) | Main | |
| Servers / server | Server / server | never "pelayan" (no player says it) |
| dedicated server | dedicated server | |
| host (person) / host a game | host / buka server, host | "a game you host" = game yang anda host |
| machine (rented Linux) | mesin | |
| Settings / setting | Tetapan / tetapan | mode settings = tetapan mode |
| install / reinstall / uninstall | pasang / pasang semula / nyahpasang | busy Memasang…; installed = dipasang |
| setup (first run) / set up | persediaan / sediakan | Run full setup = Jalankan persediaan penuh |
| update (noun / verb) | kemas kini | button "Kemas kini"; busy "Mengemas kini…" |
| download / upload | muat turun / muat naik | busy Memuat turun… / Memuat naik… |
| Repair | Baiki | |
| file / folder | fail / folder | never "map" for folder |
| log | log | game log = log game; activity log = log aktiviti |
| backup / back up / restore | sandaran / sandarkan / pulihkan | "Backup & restore" = Sandaran & pulih |
| defaults | lalai | "Restore defaults" = Pulihkan lalai |
| Reset / Refresh | Set semula / Muat semula | never mix them |
| Restart | Mula semula | busy Memulakan semula…; "restart map" in CS speech |
| Rules (page) | Peraturan | |
| Mods (page) / mode | Mod / mode | |
| Add-ons / plugin / preset | Add-on / plugin / preset (kept) | |
| rotation | putaran map | Rotation & extras = Putaran & tambahan |
| Get more | Tambah kandungan | the downloads page |
| Community | Komuniti | |
| Moderation / Stats | Moderasi / Statistik | |
| Players / Friends / Admins | Pemain / Kawan / Admin | |
| Tools | Alatan | |
| editor / map editor | editor / editor map | |
| node / pin / wire | node / pin / wayar | |
| entity / brush / texture / sprite | entity / brush / texture / sprite | Malaysian mappers keep these |
| skin / player model | skin / model pemain | |
| sound pack / track | pek bunyi / lagu | |
| pack (maps) | pek | "map pack" = pek map |
| favorite / hidden | kegemaran / tersembunyi | |
| Delete / Remove / Clear | Padam / Buang (from a list or server; keeps files) / Kosongkan | |
| Save / Cancel / Close / Back | Simpan / Batal / Tutup / Kembali | |
| Try again / Retry | Cuba lagi | |
| Start / Stop | Mula / Henti | busy Memulakan… / Menghentikan… |
| Open / Add / Copy / Copied | Buka / Tambah / Salin / Disalin | |
| Undo / Redo | Buat asal / Buat semula | |
| Import / Export | Import / Eksport | |
| Rename | Namakan semula | |
| Search / Look again | Cari / Cari semula | |
| Show / Hide / Sort | Tunjuk / Sorok / Isih | |
| Switch / Pick / Choose | Tukar / Pilih / Pilih | |
| Got it | Faham | |
| Leave them (discard) | Buang perubahan | |
| Loading… / Saving… / Working… | Memuatkan… / Menyimpan… / Memproses… | |
| on / off (state) | hidup / mati | turn on/off = hidupkan / matikan; enabled = aktif |
| Welcome screen / page | Skrin alu-aluan / Halaman alu-aluan | |
| Play with friends | Main dengan kawan | |
| Who can join | Siapa boleh masuk | join = masuk / sertai (button "Sertai") |
| Overview (tab) | Ringkasan | |
| Health (tab) | Kesihatan | server/map Health tab only; HP of a player/creature is "darah" (HP) |
| just now | baru sahaja | |
| My library | Pustaka saya | |
| AI agent / AI Conversation | ejen AI / Perbualan AI | AI & voice = AI & suara |
| token, QR code, port, router, firewall, relay | token, kod QR, port, router, firewall, relay | |
| password | kata laluan | Join password = kata laluan masuk; console password (RCON) = kata laluan konsol; the game/server console is "konsol" |
| link (URL) | pautan | |
| CrossOver bottle | bottle CrossOver | |
| sign in / sign out | log masuk / log keluar | |
| invite | jemputan / jemput | |
| browse (file picker) | Semak imbas | community browse = Terokai |
| network | rangkaian | |
| content | kandungan | |
| check (verify) | semak | |

## Servers, sharing and moderation

| English | ms | Notes |
|---|---|---|
| run (server runs) | berjalan | badge "Berjalan"; keeps running = terus berjalan |
| run (a program/command) | jalankan | |
| listed / unlisted | tersenarai / tidak tersenarai | |
| Shared control | Kawalan bersama | helper / owner = helper / pemilik ("pembantu" reads as maid) |
| take away access | tarik balik akses | |
| tick rate / bot brain | tick rate / otak bot | |
| crash | crash | |
| fast downloads / mirror | muat turun pantas (FastDL) / mirror | |
| webhook / link / unlink | webhook / pautkan / nyahpaut | |
| SSH key / fingerprint / passphrase | SSH key / fingerprint / passphrase | |
| provider (hosting) | provider | |
| Daily restart | Mula semula harian | |
| vote kick / vote ban | vote kick / vote ban | |
| chat log / swear filter | log chat / penapis kata kesat | star it out = tukar jadi bintang |
| report / handled | laporan / selesai | |
| for good | selamanya | |
| claim / unclaim | tuntut / lepas tuntutan | |
| application / applicant | permohonan / pemohon | |
| supporter / VIP perks / reserved slot | supporter / kelebihan VIP / slot simpanan | |
| Stats & ranks / rank | Statistik & rank / rank | K/D, HS kept |
| tag / DM | tag / DM | |
| activity log lines | me- verb | "Started the server" = Memulakan server |
| delay (HLTV) / broadcast | delay / siaran | |
| Cloudflare / provider UI names | kept in English | Zero Trust, Tunnels, droplet, instance |

## Map editor and tools

| English | ms | Notes |
|---|---|---|
| Couldn't X ({{reason}}). | Gagal X ({{reason}}). | |
| creature / NPC | makhluk / NPC | |
| map kit / mode kit | kit map / kit mode | |
| screenshot | tangkapan skrin | |
| source (.sma) / include | kod sumber / include | |
| brush / face / entity / vertex | brush / face / entity / vertex | |
| grid | grid | snap to grid = snap ke grid |
| prefab, visgroup, WAD, decal, overview, leak, pointfile | kept | |
| compile / playtest / publish | compile / uji main / terbitkan | busy "Meng-compile…" |
| key / value (entity) | key / value | keyboard key = kekunci |
| Checks (panel) | Semakan | levels Masalah / Amaran / Nota |
| Inspect / Outline / History | Pemeriksa / Struktur / Sejarah | |
| pane / dock / float | panel / lekat (dock) / apung (float) | |
| Top / Front / Side views | Atas / Depan / Sisi | |
| tools Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure | Pilih, Alih, Putar, Skala, Vertex, Kotak, Clip, Entity, Texture, Ukur | |
| roll / pitch / yaw | roll / pitch / yaw | |
| Map editor / Map doctor | Editor map / Doktor map | |
| recording (Replay) | rakaman | |
| bot thoughts | fikiran bot | |
| frame (verb, camera) | fokus | never "bingkai"; Fit = Muatkan |
| Zoom in / Zoom out | Zum masuk / Zum keluar | |
| units (game units) | unit | |
| brush (Callouts paint) | berus | not the map-editor brush |

## Community, Creature Studio, spray maker, bot people

| English | ms | Notes |
|---|---|---|
| creation / entry | ciptaan / entri | |
| publish / unlist | terbitkan / keluarkan dari senarai | |
| Try it / Get | Cuba / Dapatkan | |
| Browse / Installed / Yours | Terokai / Dipasang / Milik anda | |
| credits / permission / ported | kredit / kebenaran / di-port | |
| creature type / built in / health | jenis / terbina dalam / darah (HP) | HL names kept |
| wave / weight | gelombang / pemberat | |
| boss / tier / enraged | bos / peringkat / mengamuk | |
| aggression / hunt / guard / patrol / wander / flee | keagresifan / buru / jaga / ronda / merayau / lari | |
| design / layer / canvas / sticker | reka bentuk / lapisan / kanvas / pelekat | |
| kind of people / trait | jenis orang / sifat | |
| play styles | Rusher, Roamer, Lurker, Camper kept | |

## Studio (studio, studio/nodes)

Blueprint words as Malaysian Unreal users say them: node · pin · wayar (wire) · aliran (flow) ·
Event Graph · fungsi · fungsi tulen (pure) · macro · pemboleh ubah (variable) · struct · enum ·
array · map (collection) "map (kunci → nilai)" · jadual data · Timeline · compile · breakpoint ·
debugger · snippet · pustaka · kanvas · komen.

- **Titles** translated, short, sentence case; quoted “…” in running text exactly as titled.
- **Events** noun + passive/participle: Round Started "Round bermula", Player Killed "Pemain
  terbunuh", Player Spawned "Pemain spawn", Player Joined/Left "Pemain masuk/keluar", Bomb
  Planted/Defused "Bom ditanam/di-defuse".
- **Actions** verb + object: Set X "Tetapkan X", Get X "Dapatkan X", Give X "Beri X", Spawn/Create X
  "Cipta X", Remove X "Buang X", Find X "Cari X", Play Sound "Mainkan bunyi", Delay "Tunggu".
- **Questions** end with "?": Is Alive "Masih hidup?", Is Bot "Bot?", Is Valid "Sah?".
- **Pins**: Then "Lepas itu" · True/False "Ya"/"Tidak" · Index "Indeks" · Done "Siap" · Result
  "Hasil" · Value "Nilai" · Item (array) "Elemen" · Condition "Syarat".
- **Word-sense traps**: Round (math) "Bundarkan" vs round (CS) "round"; Volume (sound) "Kelantangan"
  vs volume (zone) "zon"; Pitch (sound) "Nada" vs pitch (angle) "Pitch"; Dot / Cross (math)
  "Hasil darab titik / silang"; Clear (array) "Kosongkan"; Item (array) "Elemen" vs item (game)
  "item"; Key (keyboard) "kekunci" vs key (table) "kunci"; Times (multiplier) "Pendarab".

## In game (loner_ms.txt)

| English | ms | Notes |
|---|---|---|
| On / Off | Hidup / Mati | Yes / No = Ya / Tidak |
| seconds in values | `5 s`, `0.5 s` | decimal point |
| USE | USE | "tahan USE" |
| Jailbreak | banduan (prisoner), warden (guard), Simon, pemberontak (rebel) | freeday, freekill, LR kept |
| wave / barricade / power-up | gelombang / benteng / power-up | |
| down / out (LST, BR) | tumbang / keluar | revive = hidupkan semula |
| loot / crate / squad | loot / peti / skuad | |
| rarity | Biasa, Luar biasa, Jarang, Epik, Legenda | |
| compass | U, TL, T, TG, S, BD, B, BL | Utara, Timur Laut, Timur, Tenggara, Selatan, Barat Daya, Barat, Barat Laut |
| race place | `ke-%d` | |

## Feature names

Follows docs/i18n-glossary/feature-names.md.

| English | ms | |
|---|---|---|
| Game Mode Studio | Studio mode game | |
| Studio (short) | Studio | |
| Creature Studio | Studio makhluk | |
| Plugin Studio | Studio plugin | |
| Game Mode Menu | Menu mode | |
| Tools | Alatan | |
| Map viewer | Pemapar map | |
| Radar maker | Pembuat radar | |
| Spray maker | Pembuat spray | |
| Nav fixer | Pembaik nav | |
| Callouts | **Callout** (kept) | |
| Crosshair & config | **Crosshair & config** (kept) | |
| Replay (tool) | **Replay** (kept) | |
| Demo / Demos | **demo** (kept) | |
| Timeline (Studio) | **Timeline** (kept) | |
| Custom Event | Event tersuai | |
| Community (tool) | Komuniti | |
| Add-ons | **Add-on** (kept) | |
| Presets | **Preset** (kept) | |
| Kit | **kit** (kept) | |
| Badges | Lencana | |
| Beta | **Beta** (kept) | |
| Effects / Rotation / Overview / Mods / Skins | Kesan / Putaran / Ringkasan / Mod / Skin | |

Why kept: Malaysian gamers write these in English on Facebook groups, Lowyat and YouTube
(callout, crosshair, config, replay, demo, preset, addon, timeline, kit, beta); "main semula",
"pratetap", "tambahan" read like a Windows manual.

## Settled while translating (2026-12)
