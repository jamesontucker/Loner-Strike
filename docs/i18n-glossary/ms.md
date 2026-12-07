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
| mode / game mode | mode / mode game | "mod" is only the Mods page and CS mods; every other mode is "mode": mode render, mode debug, mode software, mode overview, mode SSL/TLS, Mode bilangan bot |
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
| bomb / C4 | bom / C4 | defuse bom, never "jinak bom" |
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
| crouch / duck | crouch (key names, binds: "Crouch", "Lompat dan crouch serentak") / cangkung, mencangkung (sentences, JB calls "Cangkung!") | never "tunduk" (= bow the head) |
| knife | pisau | knife round = round pisau; knife arena = Arena pisau |
| AWP / Scout / Deagle / AK / M4 | AWP / Scout / Deagle / AK / M4 | weapon names as in game |
| HE grenade / flashbang / smoke | grenade HE / flash / smoke | nade(s) = grenade |
| Kevlar / helmet | armor / helmet | also in Studio item choices: "Armor dan helmet", "Armor sahaja" |
| primary / secondary weapon | senjata utama / pistol (senjata kedua) | |
| bunnyhop / bhop | bhop | |
| camp / camper | camp / camper | UI: "camping" |
| rush / eco / force buy / clutch | rush / eco / force buy / clutch | |
| spray (logo) / spray (bullets) | spray / spray | |
| half-time / overtime | tukar belah (half-time) / overtime | |
| live (a match or stream that's on) | Live / live | badges "Live"; "mesej status live", "status live server"; never "langsung" for live (reads as "directly" or "direct message"); real-time values = "semasa" (Nilai semasa) |
| ready / pause | sedia / jeda | `/ready` kept; tactical pause = jeda taktikal |
| scrim / mix | scrim / mix | |
| draw | seri | |
| scoreboard | papan skor | the TAB scoreboard |
| spectate / spectator | tengok / penonton | spectator mode = mode penonton |
| ping / FPS / lag | ping / FPS / lag | |
| server browser (the game's list) | server browser | never "pelayar server"; the app's map list = senarai map |
| announcer (Quake/UT voice, radio announcer) | announcer | "Announcer: Terrorists win!"; never juruhebah / pengumum |
| escape zone (es_ / as_ maps) | zon escape / zon escape VIP | VIP Escaped = VIP melarikan diri; never "lolos" |
| base (Last Stand, Base Builder) | base | never "pangkalan" (military base / database) |
| extraction (point) | titik keluar | never "pengeluaran" (production, withdrawal) |
| defenders (waves) | pasukan bertahan / pemain yang bertahan | never "pertahanan" (the defenses) |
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
| byte | byte | "{{count}} byte lagi", "pada byte {{byte}}"; never DBP "bait" |
| log | log | game log = log game; activity log = log aktiviti |
| backup / back up / restore | sandaran / sandarkan / pulihkan | "Backup & restore" = Sandaran & pulih |
| defaults | lalai | "Restore defaults" = Pulihkan lalai |
| Reset / Refresh | Set semula / Muat semula | never mix them |
| Restart | Mula semula | busy Memulakan semula… ("Memulakan semula map…"); "Restart map" only as the button |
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
| Duplicate (button) | Duplikat | "Duplikat pilihan", "Duplikat di tempat"; never the noun "Duplikasi" |
| Recent (files, textures, maps) | Baru dibuka / Baru digunakan / Baru dimainkan | "terkini" only for up to date / latest version |
| tour (onboarding) | panduan | "Panduan map pertama", "Ikuti panduan"; "lawatan" only for real visits (visit counter) |
| Play (sound, animation, track) | Mainkan | "Mainkan {{name}}", "Mainkan atau jeda"; "Main" only for playing a game/map |
| Unfreeze | Nyahbeku / Menyahbeku… | |
| Shuffle | Rombak (rotation) / Rawakkan pasukan (teams) | never "kocok" |
| right-drag / middle-drag | seret klik kanan / seret klik tengah | "seret kanan" reads as drag to the right |
| space (character) | space | "huruf, digit, space dan tanda baca biasa" |
| See-through / opaque | lut sinar (two words) / legap | collision solid = solid ("Tak solid", "Dinding solid"); never "pepejal" |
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
| on / off (state) | hidup / mati | turn on/off = hidupkan / matikan; enabled = aktif; next to creatures, kills, death or revive use aktif / tutup ("Mengamuk (tutup)", "jika aktif… jika tidak…") so it can't read as alive / dead |
| ships (how Loner-Strike ships it) | asal Loner-Strike | "seperti asal Loner-Strike"; never "hantar / dihantar" |
| and more (in a list) | dan lain-lain | never "dan lagi" |
| in all (a total) | jumlah / kesemuanya | "jumlah {{size}}", "direkodkan kesemuanya"; never "X semuanya" |
| N left | tinggal N | "Tunjuk lagi (tinggal {{count}})" |
| Try again shortly | Cuba semula sebentar lagi / sekejap lagi | never "Cuba lagi … lagi" |
| never (a rule or guarantee) | tidak akan / bukan | "Bot tidak akan di-kick", "Bukan selamanya"; "tidak pernah" only for "has never" or habits (Bot tak pernah berlari) and option labels "Tidak pernah" |
| Like X (placeholder) | Contoh: X | always with the colon |
| new / newest | baharu / terbaharu | app always "baharu", "terbaharu dahulu"; "baru" only as the adverb (baru sahaja, baru dibuka, baru-baru ini) and in idioms (budak baru) and the game file |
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
| graph (Studio) | graf | "Event Graph" and the game's "net graph" stay; YaPB .graph files stay |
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
| start options | pilihan permulaan | "Pilihan permulaan tambahan" |
| listen address / not listening | alamat listen / tidak menerima sambungan | |
| SSH key | key | "Fail key", "key OpenSSH"; keyboard key = kekunci, table key = kunci |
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
| rarity | Biasa, Kurang biasa, Jarang, Epik, Legenda | "Luar biasa" means amazing and would outrank Rare; the word "rarity" itself is kept (Cahaya rarity) |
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

### App pages
- Spelling "baharu" (new) in the app ("Server baharu", "Kod baharu"); the shorter "baru" is fine in game lines and idioms ("budak baru", "baru sahaja" = just now).
- Map hints (bot hints) = petunjuk ("Simpan petunjuk", "Petunjuk map"); hint kinds: Tempat camp, Tempat sniper, Titik bertahan, Butang, Lompat, Crouch, Zon elak, Laluan pilihan.
- Direct (join option) = Terus; Get more = “Tambah kandungan”; Backups & defaults = “Sandaran & lalai”; Welcome page = Halaman alu-aluan.
- Jailbreak: prisoner = banduan, guard = pengawal (team “Pengawal”), warden = warden, rebel = pemberontak.
- Option labels quoted in Rules notes match the game's GMS choices: Tetap / Penuhkan server / Setiap manusia; Pemain undi / Seterusnya dalam senarai / Rawak dari senarai; Toxic / Peramah; Biasa-biasa; “Bot boleh kurang ajar”; “Perlindungan spawn”; Kebanyakan masa / Sentiasa / “Ikut cara masing-masing”; hacker Senyap-senyap / Campur / Rage.
- Stats columns: Kill, Mati, K/D, HS, Tepat (Acc.); sort "Ketepatan".
- Windows, macOS, Discord, Cloudflare and GameBanana UI names stay English (Malaysians run them in English): “Settings, Network & internet”, Allow, Edit Channel, Technical tab, Custom Tag.
- Invite message to friends (friends:invite.*) speaks as a mate: "aku / kau" ("Jom masuk game {{game}} aku."); the app itself always says "anda".
- Archetypes keep the CS slang: Hantu AWP (AWP whore), Budak CC (LAN rat), Polis grammar, Tukang arah (backseat gamer), Burung hantu (night owl), Mulut murai (yapper), Ulat statistik (stats nerd).
- Map vote/rtv = undi; vote kick / vote ban kept; swear filter = penapis kata kesat; star it out = tukar jadi bintang.
- Map simulator words: minit-bot (bot-minute), tersangkut (stuck), jatuh (fall; "jatuh dari ketinggian sehingga N unit").

### Tools and Studio (from the helpers' notes)
- Nav fixer: kawasan (area), pautan / paut / nyahpaut (link), dua hala / sehala (both ways / one way), tempat jatuh (drop), semakan capaian (reach check), tempat sorok (hiding spot), alang (beam), birai (ledge), bucu (corner).
- Shortcut sheet: "+ klik", "seret kanan", "Anak panah"; sprite: frame kept, Pangkas (crop), lut sinar (see-through); frame (camera verb) = fokus ("Fokus pada pilihan").
- Studio: Test run = Larian ujian; timer = pemasa; Sequence = Urutan; Gate = Pintu pagar; For Loop / While Loop = Gelung for / while; Branch = Cabang; Delay = Tunggu; Print String = Cetak teks; Details = Butiran; My mode = Mode saya; Custom Event = Event tersuai.
- Editor: menus Fail, Sunting, Brush, Paparan, Pilih, Map, Alatan, Bantuan; Playtest = Uji main; Publish = Terbitkan; Hollow / Carve kept; Content browser = Pelayar kandungan; Mine = Milik saya.

### Helper notes (raw)
- guard (JB, CT) = pengawal; prisoner = banduan; warden = warden; rebel = pemberontak
- Simon Says = Simon kata (JB_SIMON_* start with "Simon kata:"); Red light, green light = Lampu merah, lampu hijau
- crouch / duck = crouch (key rows) / cangkung (calls); stand up = berdiri; jump = lompat
- out (eliminated in a game) = terkeluar; down (LST/BR) = tumbang
- Hide and seek (JB game/day) = Sorok-sorok; warday / freeday / freekill / KOS / LR kept
- Shot for shot = Tembak bergilir; Gun toss = Baling senjata; Russian roulette = Rolet Rusia
- Closet (hacker level) = Senyap-senyap; Minimal (chatter) = Minimal
- GM_PREFIX Game Mode (chat tag) = Mode game; Game Mode Menu = Menu mode
- point (capture, CP_) = titik; take a point = rampas titik; contested = sedang direbut
- extraction = titik keluar; meeting (vote-out) = mesyuarat; perk = perk; upgrade = naik taraf
- rarity tags = B, KB, J, E, L; compass U TL T TG S BD B BL
- Barney/G-Man lines: casual Malay with G-Man's "..." pauses
- seconds in game values = "5 s"; delay (HLTV) = delay
- Lost track of X = Tidak dapat memantau X lagi
- New (server/design) = baharu (matches servers.json "Server baharu")
- overview (radar picture) = overview (kept); roof = bumbung; floor (storey) = tingkat
- layer = lapisan; sticker = pelekat; template = templat; opacity = kelegapan; see-through = lut sinar; read-only kept
- stand-in model = model ganti; tier = peringkat; enraged = mengamuk; flee = lari; home range = jarak dari tempat asal
- announcer (Quake) = announcer; track (music) = lagu; round-end music = muzik hujung round
- push to talk = Tekan untuk cakap; Always on = Sentiasa hidup
- AI agent = ejen AI; bridge = bridge (kept)
- Runs when X = Berjalan apabila X
- Runs this node. = Menjalankan node ini.
- Goes on when it's done. = Diteruskan selepas siap.
- Leave it empty to use the setting. = Biarkan kosong untuk guna tetapan.
- A wire into the pin of the same name is used instead. = Jika ada wayar ke pin yang sama nama, wayar itu yang digunakan.
- Needs a wire. / Optional. = Perlu wayar. / Pilihan.
- On or off. = Hidup atau mati.  Pick one: = Pilih satu:
- X: a number / text / yes or no = X: nombor / teks / ya atau tidak
- X: an entity (a thing in the map). = X: entity (benda dalam map).
- X: a position or direction (X, Y, Z). = X: kedudukan atau arah (X, Y, Z).
- X prints what it gives to the server console. = “X” mencetak apa yang diberinya ke konsol server.
- When a round starts / player spawns, X runs. = Apabila round bermula / pemain spawn, “X” berjalan.
- ... is read and printed to the server console = “X” dibaca dan dicetak ke konsol server.
- ... runs and its result is printed = “X” berjalan dan hasilnya dicetak.
- Pins: Then = Lepas itu · True/False = Ya/Tidak · Each = Setiap kali · Break = Henti · Index = Indeks · Done = Siap · Result = Hasil · Value = Nilai · Condition = Syarat · Who = Siapa · Only these = Hanya ini · Found = Jumpa · None = Tiada · Attacker = Penyerang · Victim = Mangsa · Amount = Jumlah · Seconds = Saat · Times (multiplier) = Pendarab · Times (count) = Kali · Health = Darah · Damage = Kerosakan · By = Oleh · At = Pada · Spawned/Failed/Success/Moved/Failure reason = Di-spawn/Gagal/Berjaya/Dialihkan/Sebab gagal
- Pin types: Aliran, Pemain, Entity, Pasukan, Nombor, Ya/Tidak, Teks, Vektor, Pemasa, Enum, Struct, Apa-apa, Model, Sprite, Bunyi, Decal, Warna, NPC, Makhluk, Projektil, Zon trigger, Penanda objektif, Komponen, Gelung bunyi, Pemboleh ubah
- At entity = Pada entity · At position = Pada kedudukan · Local offset (forward, right, up) = Ofset setempat (depan, kanan, atas) · Rotation = Putaran · Rotation offset = Ofset putaran · Velocity = Halaju · Scale = Skala · Face the way At entity faces = Hadap arah Pada entity
- Spawn collision choices = Sentiasa spawn, abaikan perlanggaran / Cuba tempat berdekatan, tetapi sentiasa spawn / Cuba tempat berdekatan, jangan spawn jika masih terhalang / Jangan spawn jika terhalang / Cuba semula setiap N saat hingga M kali
- Titles: Round Started = Round bermula · Round Ended = Round tamat · Player Killed = Pemain terbunuh · Player Spawned = Pemain spawn · Player Hurt = Pemain cedera · Player About To Be Hurt = Pemain akan cedera · Branch = Cabang · Compare = Banding · Delay = Tunggu · Repeat = Ulang · Countdown = Kira detik · For Each Player = Untuk setiap pemain · For Each Entity = Untuk setiap entity · Arrays > For Each = Array > Untuk setiap · Select = Pilih · Is Valid = Sah? · Get/Set Variable = Dapatkan/Tetapkan pemboleh ubah · Function = Fungsi · Call Function = Panggil fungsi · Get Transform = Dapatkan transform · Get Entity Transform = Dapatkan transform entity · Strip Weapons = Lucut senjata · Remove Weapon = Buang senjata · Switch To Weapon = Tukar ke senjata · Set Setting / Get Setting = Tetapkan / Dapatkan tetapan game · Make Color = Buat warna · Play Sound 2D = Mainkan bunyi 2D · Play Sound at Location = Mainkan bunyi di lokasi · Show HUD Text = Papar teks HUD · Kill Feed Line = Baris kill feed · Notify Admins = Beritahu admin · Find Entities = Cari entity · Players In Radius = Pemain dalam jejari · Entities In Radius = Entity dalam jejari
- Knocked down = tumbang (Knock Down = Tumbangkan, Get Up = Bangunkan, Got Up = Bangun semula, Bled Out = Kehabisan darah)
- barricade = benteng · crate = peti · loot container = bekas loot · wave = gelombang · pack (creatures) = kawanan · tier = peringkat · rarity = rarity · capture point = titik tawan · shrinking zone = zon mengecil · interactable = objek interaktif · prompt = arahan · round table (waves) = jadual round · upgrade = upgrade · perk/pickup/turret/supply drop kept
- Normal (choice) = Biasa · Normal (vector) = Normal · Volume (sound) = Kelantangan · Pitch (sound) = Nada, (angle) = Pitch · Clear (array) = Kosongkan, (line of sight) = Jelas, (weather) = Cerah · Key (keyboard) = Kekunci, (map/table) = Kunci, (entity/marker) = Key · Item (array) = Elemen
- Downed (components, revive) = terbaring · Knocked down (kd~) = tumbang · Out (downed) = tersingkir
- Map (collection) titles = "Map: tambah / buang / kosongkan / cari / mengandungi? / panjang / kunci / nilai"
- Casting nodes = "Sebagai pemain / makhluk / NPC / projektil / zon trigger / penanda objektif / komponen"; Switch on X = Switch pada X
- On Tick = Bila tick · On Custom Event = Bila event tersuai · Fire Custom Event = Cetuskan event tersuai · Custom Event = Event tersuai
- Do Once = Sekali sahaja · Do N = Buat N kali · Gate = Pintu pagar · Flip Flop = Flip flop · Multi Gate = Multi gate (Out 0 = Keluar 0) · Sequence = Urutan (Then 0 = Lepas itu 0) · For Loop = Gelung for · While Loop = Gelung while · Loop Body = Badan gelung · Completed = Selesai · Holds = Mengandungi
- Spawn X = Spawn X (Spawn makhluk, Spawn NPC, Spawn prop, Spawn projektil, Spawn zon trigger, Spawn entity)
- Trigger volume = zon trigger · Begin/End Overlap = Mula/Tamat bertindih
- UI names referenced from other namespaces (please align with studio.json): Details = “Butiran”, Test run = “Larian ujian”, Problems panel = “Masalah”, + Add pin = “+ Tambah pin”, Game settings = “Tetapan game”, My mode = Mode saya
- Limits names referenced: Player Command uses a second = “Penggunaan Arahan pemain sesaat”, Top Players places = “Tempat Pemain teratas”, Loop sounds at once = “Gelung bunyi serentak”, Trigger volumes at once = “Zon trigger serentak”
- Community badges quoted: "Runs server commands" = “Menjalankan arahan server”, "Runs AMX Mod X commands" = “Menjalankan arahan AMX Mod X”, "Can kick players" = “Boleh kick pemain”, "calls other plugins" = “memanggil plugin lain”
- Radio lines / soundtrack names stay English; "Announcer:" stays "Announcer:"
- hidden server = server tersembunyi
- fixed Ham Sandwich = Ham Sandwich versi baiki
- claim (roles) = tuntutan / tuntut; Loner-Strike roles = Peranan Loner-Strike
- shared server = server kongsi
- sharing certificate = sijil perkongsian
- start options = pilihan permulaan
- listen address = alamat listen
- Teach bots (Maps) = Ajar bot
- Copy to my game = Salin ke game saya (as hltv.json)
- Add your own (Tools) = Tambah sendiri (guess; assets helper may differ)
- My plugins = Plugin saya
- editable source (remix) = sumber boleh sunting
- thumbnail = gambar kecil
- leak line = garis leak; cordon box = kotak cordon
- face/brush/key/value (editor) kept English; corner = bucu; shear kept (di-shear)
- caps.what.* nouns capitalized (start of sentence); tools.editor.what.* lowercase after "Nilai {{what}}"
- hints (bot map hints) = petunjuk
- knowledge (map knowledge) = pengetahuan map
- run-time error = ralat masa jalan
- Details (Studio panel) = Butiran; My mode = Mode saya; New data table… = Jadual data baharu…
- Content browser = Pelayar kandungan; Content drawer = Laci kandungan; Mine = Milik saya
- editor menus: Fail, Sunting, Brush, Paparan, Pilih, Map, Alatan, Bantuan
- Playtest = Uji main; Publish = Terbitkan; Budget = Bajet; Hints = Petunjuk; Project = Projek
- across/down (texture) = mendatar/menegak; paint texture = pasang texture
- Hollow, Carve kept (Hammer ops); Merge = Gabung; Group/Ungroup = Kumpulkan/Nyahkumpul
- pick = pilih; frame (camera) = fokus; dock = lekat, float = apung; pane = panel (paparan)
- set off (trigger) = mencetuskan / dicetuskan oleh
- seal (cordon) = penutup; Teach bots = Ajar bot
- Studio names used in studio.json (for nodes helper): Set Timer by {{name}} = Tetapkan pemasa melalui {{name}}; Switch on {{name}} = Switch pada {{name}}; Call {{name}} = Panggil {{name}}; Find Marker = Cari penanda; Custom Event = Event tersuai; Collapse to Function/Macro = Ringkaskan jadi fungsi/macro; Context Sensitive = Ikut konteks; Promote to Variable = Jadikan pemboleh ubah; Pure = tulen; local variable = pemboleh ubah setempat; Run pin = Jalankan; Looping = Berulang
- bookmark (canvas view) = penanda halaman; Map advice = Saranan map; Details = Butiran
- timer = pemasa (as nodes helper); Get Row = Dapatkan baris; Get Cell = Dapatkan sel; For Each Row = Untuk setiap baris; Make/Break = Buat/Pecahkan; Then N = Lepas itu N; Out N = Keluar N; Test run = Larian ujian; Quick/Full check = Semakan pantas/penuh; server cost = Beban server; Make it mine = Jadikan milik saya; Sequence = Urutan
- Simulator map (Map simulator); Orang bot (Bot people); Larian ujian; tool groups (renamed in 1.2, the new ones not translated yet): Studios, Test & fix, Map extras, Watch, Customize, Share

### Settled by the validation (2026-12)
- Friendly (a creature or NPC on the players' side) = **sekutu** ("Sekutu", "{{what}} sekutu"); "Peramah" / "mesra" only for personality (bot mood, warmth).
- Studio struct fields = medan ("Tetapkan medan", "Tambah medan"); loops = gelung (“Gelung for”, "Langkah gelung", “Gelung bunyi serentak”).
- Studio node words: Input / output for value pins (In, In Min… = Input, Min input…; "Masuk" only for Gate's Enter); Viewer = Pemerhati; Roll = rawak / cuba nasib (never "undi", that's vote); Prompt = Teks gesaan; Set Visibility = Tetapkan rupa; Set Entity Visibility = Tunjuk/sorok entity; Voice Override = Pengecualian suara; Player Said = Pemain chat; Player Used = Pemain guna butang map; Reloaded = Pemain reload; Player Extracted = Pemain sampai titik keluar; Set Timer by Event/Function = Tetapkan pemasa melalui event/fungsi; Defuser = Yang defuse; Find all By = Cari ikut.
- Busy labels on English stems: Me-respawn…, Meng-unmute…, Men-snap…, Meng-compile…; joining = Menyertai…; hiding a thing = menyorokkan (menyorok = hide oneself).
- Live is "Live"; Uncommon is "Kurang biasa"; the app writes "baharu" (see the tables above).
- Invite messages to friends keep aku / kau on purpose (the user's own voice); the app itself always says "anda".
- Jailbreak "kill on sight" stays English with a verb: "kena kill on sight" ("anda kena kill on sight", "yang kalah kena kill on sight").

### Tools graduation batch (2026-12-06)
- Unsaved changes dialog: Perubahan belum disimpan · Jangan simpan · Keluar / Kemas kini / Mula semula tanpa simpan; recovery copy = salinan pemulihan; Recover / Discard / Untitled = Pulihkan / Buang / Tanpa tajuk; autosave = simpan automatik.
- Studio checks: bad or repeated id = id yang rosak atau berulang; orphaned (pin) = tergantung; plain punctuation = tanda baca biasa; letters, digits = huruf, digit; up to N = sehingga N; at most N = paling banyak N; column / row / cell = lajur / baris / sel; track (Timeline) = trek; field (struct) = medan.
- `studio.check.what.*` are bare nouns at sentence start (Fungsi, Macro, Event tersuai, Struct); `gen.what.*` lowercase noun phrases; table cell rules start "di sini letak …".
- Compiler diag: error = ralat; declaration = deklarasi; defined = ditakrifkan; deprecated = sudah lapuk (deprecated); expression = ungkapan; constant = pemalar; whole number = nombor bulat; nesting, assignment, tag, const, public, forward, native kept.
- Test run steps: me- verbs without "…" ("Memuatkan mode", "Memulakan semula round"); run-time error = ralat masa jalan; stock maps = map asal.
