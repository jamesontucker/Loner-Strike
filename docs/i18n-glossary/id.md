# Glossary: Indonesian (id)

AMX Mod X code `id` (file `loner_id.txt`). Readers are Indonesian CS 1.6 / CZ players: the warnet
generation that grew up on LAN and public servers (CS 1.6 never died in Indonesian warnets), today's
public servers, mix teams, Facebook groups ("CS 1.6 Indonesia"), Discord, Kaskus threads and YouTube.
They write Indonesian with many English CS words left as they are: bot, map, round, frag, kill,
headshot, respawn, spawn, camp, rush, clutch, eco, AWP, server, ping, admin, kick, ban, setting,
config, mod, plugin. We write the UI in plain, casual Indonesian (grammar, verbs, everyday words)
and keep those words in English where players really say them; never word for word.

**Indonesian, not Malay.** A Malay translation comes separately. Never use Malay forms: "kemas
kini" (→ perbarui / update), "muat turun / muat naik" (→ unduh / unggah), "fail" (→ file),
"tetapan" (→ pengaturan), "pelayan" (→ server), "padam" (→ hapus), "papar" (→ tampilkan), "cipta"
(→ buat), "pemain-pemain" only where needed, "anda" (→ kamu), "sila" (→ silakan), "boleh" for
"can" (→ bisa), "kerana" (→ karena), "sahaja" (→ saja), "nombor" (→ nomor), "kata laluan"
(→ password / kata sandi).

## Tone and address

- **"kamu"**, casual, like a teammate in a warnet; never "Anda", never "lo/gue" (Jakarta slang
  reads too local). Possessive "-mu" on Indonesian words ("temanmu", "komputermu"), "kamu" after
  English words ("server kamu", "map kamu", "config kamu"). Most short UI text needs no pronoun.
- The app never says "saya/aku" about itself: "Loner-Strike akan…", or no subject.
- Short, friendly, direct: "Beres.", "Belum ada apa-apa di sini.", "Ada yang error." No "Mohon"
  or "Harap" in short UI text (bank tone); "Silakan" only in rare polite requests.
- **Buttons and menu items: a bare verb (base form, imperative), sentence case**: Simpan, Batal,
  Tutup, Kembali, Coba lagi, Instal, Hapus, Buka, Mulai, Stop, Main, Tambah, Salin.
- **Busy labels: me- verb + "…"**: Menyimpan…, Memuat…, Menginstal…, Mengunduh…, Memeriksa…,
  Memproses… (Working…). Where the code adds "…" itself, don't add it. English stems take a
  hyphen and the right me- form: Mem-ban…, Meng-kick…, Me-mute…, Men-slap…, Men-slay…, Me-restart…,
  Me-logout…, Meng-unban…. The same forms in activity-log lines ("Mem-ban pemain permanen").
  Never "Nge-…" in UI text (chat lines only); in prose use the bare verb: "Moderator bisa ban".
- **Errors**: "Gagal …" for a failed action ("Gagal menyimpan file ({{reason}})."), "Tidak bisa …"
  for can't ("Tidak bisa terhubung ke app."). The reason in parentheses stays at the end.
- **Done / OK**: "Selesai." / "OK".
- **Lost track of X**: "Tidak bisa lagi memantau proses X." ("Tidak bisa lagi memantau proses
  unduhan."), never a literal "kehilangan jejak".
- Descriptions say what something does ("Menambahkan bot ke match."), not orders to the reader.
- No gender in Indonesian grammar: other players are "pemain", "dia", "mereka". Fine as is.
- Instructions: imperative base verb ("Pilih map.", "Tekan F3.", "Coba lagi nanti.").
  Passive "di-" forms are natural for states ("Disimpan", "Diunduh", "Dihapus: {{name}}").

## Placeholders and inserted names

- Indonesian has no case endings, so names drop in unchanged. Still put a noun in front where it
  helps: "map {{map}}", "game {{game}}", "mode {{mode}}", "pemain {{name}}"; or a colon form:
  "Dihapus: {{name}}".
- Never attach a suffix to a placeholder ("{{name}}-mu", "{{map}}nya"): write "milik {{name}}",
  "map {{map}} itu".

## Plurals and numbers

- **No plural forms: write `_other` only** (and `_ordinal_other`; in game `_OTHER`). A number
  goes before the noun with no change and **no reduplication**: "1 bot", "5 bot", "{{count}} file",
  "3 map" (never "5 bot-bot", never "5 pemain-pemain").
- Unspecified groups: "para pemain", "semua bot", "bot-bot" only in casual lines; prefer "semua".
- English "s" plurals of kept words drop the s: "3 map", "plugin", "10 round", "Add-on".
- Ordinals: "ke-" + number: "round ke-3", "gelombang ke-2", "tiap gelombang ke-3"; race place
  `RC_PLACE` = "ke-%d"; "pertama" for 1st in prose.
- **Decimal comma, thousands dot**: 1,5 detik; 16.000; 0,5x. Studio number examples typed into
  fields stay as typed (0.1 to 60: the field reads a point). Money as the game prints it ($16,000).
- Units: detik, menit, jam, hari; "dtk"/"s" and "ms" in tight labels; MB/GB/KB, kHz, FPS kept.
- Times: "5 menit lalu", "dalam 10 detik", "barusan" (just now).

## Typography

- Quotes **“…”** (U+201C/U+201D), inner ‘…’. UI names inside a sentence are quoted: Klik
  “Simpan”. Menu paths as “Pengaturan > App” (written `&gt;` inside markup texts).
- `common:listSep` ", ", `listLastSep` " dan ", `sentenceSep` ". ", `quoted` “{{text}}”.
- Sentence case everywhere (titles too): "Pengaturan server", not "Pengaturan Server".
- No space before : ? ! ; ellipsis "…" (one character).
- Examples: "contoh: …" / "mis. …".
- In game (loner_id.txt): straight quotes "…" to save bytes (curly quotes are 3 bytes each).

## Key names

Indonesian keyboards are US layout and print the English labels: Ctrl, Shift, Alt, Tab, Enter,
Esc, Delete, Backspace, Insert, Home, End, Page Up, Page Down, Caps Lock, Pause, F1–F12. Space
= "Spasi" (what Indonesian Windows and typing tutors call it). Arrows: Atas, Bawah, Kiri, Kanan.
Mouse: "Mouse kiri", "Mouse kanan", "Mouse tengah", "Mouse 4/5", "Scroll atas", "Scroll bawah";
"Enter keypad", "Keypad {{key}}". In sentences: "tekan Ctrl+Z", "tahan Shift", "klik kanan",
"seret dengan klik kanan".

## In game (bytes)

Indonesian is plain ASCII (1 byte a letter) but about 1,2–1,4× longer than English: be concise.
Chat stops at ~190 bytes, toasts at 128, a menu page at 512. Keep `%s %d` order, `^1..^4`, `^n`,
`\y \r \w \d`; single line. Use short forms in tight lines: "dtk" (detik), "yg" never (no chat
abbreviations in UI text, write "yang").

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, YaPB, PODBot, map names (de_dust2), console commands,
cvars, file names and extensions, Half-Life soundtrack names, CS radio/announcer lines (as the
game says them), bot command examples (go b, rush a: the bots' parser reads English), Tick, Update
(Studio pin names), Roll the Dice.

## CS gameplay

| English | id | Notes |
|---|---|---|
| round | round | what Indonesian CS players say and write ("round pistol", "menang round"); "ronde" only in casual chat lines |
| match | match / pertandingan | "match" in UI (Match mode = Kompetitif (5v5)); "pertandingan" in longer prose |
| game (a running session) | game | "start a game" = mulai game; the program is also "game" |
| map | map | never "peta" in UI (peta = a real map); map names untranslated |
| mode / game mode | mode / mode game | |
| bot | bot | "semua bot", "5 bot" |
| difficulty | tingkat kesulitan | Easy Mudah · Normal Normal · Hard Sulit · Expert Ahli |
| Terrorists / T | Teroris / T | team names; short "T" |
| Counter-Terrorists / CT | Counter-Teroris / CT | short "CT" (what everyone says) |
| team / side | tim / sisi | "sisi T", "sisi CT"; pick a side = pilih tim |
| kill / frag | kill / frag | "membunuh" as the verb in sentences; stats "Kill" |
| death | mati / kematian | stats column "Mati" |
| headshot | headshot | HS in tight columns |
| spawn / spawn point | spawn / titik spawn | spawn protection = proteksi spawn |
| respawn | respawn | verb "respawn" ("bot respawn setelah 3 detik") |
| revive (teammate up) | bangkitkan / dibangkitkan | never "respawn" (different thing) |
| bomb / C4 | bom / C4 | |
| plant | tanam bom / plant | "menanam bom"; "bom sudah ditanam" |
| defuse | defuse | "men-defuse bom", "bom di-defuse"; defuse kit = defuse kit |
| bomb site | bombsite / site | "site A", "site B" |
| hostage | sandera | rescue = selamatkan |
| VIP (as_ maps) | VIP | |
| buy / buy menu / buy zone | beli / menu beli / buy zone | buy time = waktu beli |
| money | uang | |
| freeze time | freeze time | |
| round time / time limit | waktu round / batas waktu | |
| warmup | warmup | "pemanasan" only in prose where clearer |
| friendly fire | friendly fire (FF) | "tembak teman" in explanations |
| knife | pisau | knife round = round pisau; knife arena = Arena pisau |
| AWP / Scout / Deagle / AK / M4 | AWP / Scout / Deagle / AK / M4 | weapon names as in game |
| HE grenade / flashbang / smoke | granat HE / flash / smoke | nade(s) = granat |
| Kevlar / helmet | armor / helm | Kevlar + Helmet = armor + helm |
| primary / secondary weapon | senjata utama / pistol (senjata sekunder) | |
| bunnyhop / bhop | bhop | |
| camp / camper | camp, nge-camp (chat) / camper | UI: "camping" |
| rush | rush | |
| eco / force buy | eco / force buy | |
| clutch | clutch | |
| spray (logo) / spray (bullets) | spray / spray | |
| half-time / overtime | ganti sisi (half-time) / overtime | |
| ready / pause | siap / jeda | `/ready` kept; tactical pause = jeda taktis |
| scrim / mix | scrim / mix | |
| draw | seri | |
| scoreboard | papan skor | the TAB scoreboard |
| spectate / spectator | nonton / penonton | spectator mode = mode penonton |
| ping / FPS / lag | ping / FPS / lag | |
| AFK | AFK | |
| lobby (players on a server) | lobi | |
| teabag / trash talk / tilt | teabag / trash talk / tilt | "kesal" in prose |
| hacker / cheats | cheater / cheat | wallhack, aimbot, spinbot, triggerbot kept; closet = cheat halus, rage = cheat brutal |
| God mode / noclip | god mode / noclip | |
| callouts | callout | Indonesian players say "callout" |
| rock the vote / rtv | vote ganti map (rtv) | rtm = vote ganti mode; keep `rtv`, `rtm` as typed |
| nominate / vote / map vote | nominasi / vote / vote map | next map = map berikutnya |
| map restart | restart map | |
| demo | demo | record a demo = rekam demo |
| crosshair | crosshair | what players say |
| radar / HUD | radar / HUD | |
| nav / navigation mesh | nav / mesh navigasi (nav) | the bots' .nav file |
| waypoint | waypoint | |
| kick / ban / unban | kick / ban / unban | "nge-kick" only in chat lines; UI: "kick pemain"; busy Meng-kick… / Mem-ban… |
| mute (voice) / gag (chat) | mute / gag | mute + gag = mute chat dan suara |
| slay / slap / freeze | slay / slap / bekukan | AMXX command names kept |
| admin / owner / moderator / VIP | admin / pemilik / moderator / VIP | never "mod" for moderator (Mod = Mods page) |
| regular (player/bot) | pemain tetap | "the regulars" = para pemain tetap |
| player slot | slot | |
| kill feed | kill feed | |
| personality | kepribadian | Plain Polos · Mild Ringan · Normal Normal · Strong Kuat · Exaggerated Berlebihan |

## Game modes

Translated: Classic Klasik · Free for all Semua lawan semua · (Teams) (Tim) · (Solo) (Solo) ·
Match (5v5) Kompetitif (5v5) ("mode Kompetitif") · Knife Arena Arena pisau · Pistols Only Pistol
saja · Deagle Only Deagle saja · AWP Only AWP saja · Grenade War Perang granat · Fun Seru-seruan
· Racing Balapan · Last Stand Bertahan terakhir · Hide and Seek Petak umpet · Duos Duo · Squads
Skuad · Kreedz (climb) Kreedz (panjat) · Quake sounds Suara Quake (lines stay English).
Kept (Indonesian players use these names): Deathmatch, Gun Game, Zombie Plague (Advanced), Zombie
Escape, Surf, Warcraft 3, Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam,
SuperHero, Battle Royale, Scoutz & Knivez, Nemesis, Survivor. "zombie modes" = mode zombie.

## Bot styles and options

Bot styles: Original Original · Newbie lobby Lobi pemula · Pub server Server publik · Mixed lobby
Lobi campuran · LAN party Warnet (the warnet where Indonesia played CS 1.6) · Matchmaking
Matchmaking · Old-timers Pemain lawas · Veterans Veteran · Locked in Fokus penuh · Gods Dewa ·
Hackers Hacker. Mood: Toxic Toxic · Friendly Ramah. Often / Sometimes / Rarely = Sering / Kadang /
Jarang. Fixed Tetap · Fill server Penuhi server · Per human Per manusia · Minimal Minimal · None
Tidak ada · Players vote Pemain vote · Next on the list Berikutnya di daftar · Random from the
list Acak dari daftar · Always Selalu · Mostly Hampir selalu · Their own way Gaya masing-masing.

## App terms

| English | id | Notes |
|---|---|---|
| app | app | "the app" = app; desktop app = app desktop |
| computer / phone | komputer / HP | HP is what Indonesians call a phone; phone panel = panel HP |
| Play (page / button) | Main | |
| Servers / server | Server / server | never "peladen" (no player says it) |
| dedicated server | dedicated server | |
| host (person) / host a game | host / bikin server, meng-host | "a game you host" = game yang kamu host; "nge-host" chat only |
| machine (rented Linux) | mesin | |
| Settings / setting | Pengaturan / setting | "a setting" = setting / opsi; mode settings = setting mode |
| install / reinstall / uninstall | instal / instal ulang / uninstal | busy Menginstal… |
| setup (first run) / set up | setup / siapkan | Run full setup = Jalankan setup lengkap |
| update (noun / verb) | pembaruan, update / perbarui | button "Perbarui"; "Update tersedia" in short badges |
| download / upload | unduh / unggah | busy Mengunduh… / Mengunggah… |
| Repair | Perbaiki | |
| file / folder | file / folder | never "berkas"/"map" (map = CS map!) |
| log | log | game log = log game; activity log = log aktivitas |
| backup / back up / restore | backup / backup / pulihkan | "Backup & restore" = Backup & pulihkan |
| defaults | bawaan | "Restore defaults" = Kembalikan ke bawaan |
| Reset / Refresh | Reset / Muat ulang | never mix them |
| Rules (page) | Aturan | |
| Mods (page) / mode | Mod / mode | |
| Add-ons | Add-on (kept) | |
| plugin | plugin | |
| preset | preset (kept) | |
| rotation | rotasi map | Rotation & extras = Rotasi & ekstra |
| Get more | Tambah konten | the downloads page (maps, mods, packs); "Cari lagi" is Look again |
| Community | Komunitas | |
| Moderation / Stats | Moderasi / Statistik | |
| Players / Friends / Admins | Pemain / Teman / Admin | |
| Tools | Alat | |
| editor / map editor | editor / editor map | |
| Studio | Studio | |
| node / pin / wire | node / pin / kabel | |
| entity / brush / texture / sprite | entity / brush / texture / sprite | Indonesian mappers keep these |
| skin / player model | skin / model pemain | |
| sound pack / track | paket suara / lagu | |
| pack (maps) | paket | "map pack" = paket map |
| favorite / hidden | favorit / tersembunyi | |
| Delete / Remove / Clear | Hapus / Lepas (from a list or server; keeps files) / Bersihkan | |
| Save / Cancel / Close / Back | Simpan / Batal / Tutup / Kembali | |
| Try again / Retry | Coba lagi | |
| Start / Stop / Restart | Mulai / Stop / Restart | Indonesians say "restart" (server, map) |
| Open / Add / Copy / Copied | Buka / Tambah / Salin / Disalin | |
| Undo / Redo | Urungkan / Ulangi | |
| Import / Export | Impor / Ekspor | |
| Rename | Ganti nama | |
| Search / Look again | Cari / Cari lagi | |
| Show / Hide / Sort | Tampilkan / Sembunyikan / Urutkan | |
| Switch / Pick / Choose | Ganti / Pilih / Pilih | |
| Got it | Oke, paham | |
| Leave them (discard) | Buang perubahan | |
| Loading… / Saving… / Working… | Memuat… / Menyimpan… / Memproses… | |
| Couldn't reach the app | Tidak bisa terhubung ke app | |
| on / off (state) | aktif / nonaktif | turn on/off = aktifkan / matikan; toggles in menus "On/Off" fine where tight |
| Welcome screen / page | Layar sambutan / Halaman sambutan | |
| Play with friends | Main bareng teman | |
| Who can join | Siapa yang bisa masuk | join = masuk / gabung (button "Gabung") |
| Overview (tab) | Ringkasan | |
| Health (tab) | Kesehatan | server/map Health tab only; HP of a player/creature is "darah" (HP) |
| just now | barusan | |
| side by side | berdampingan | |
| My library | Pustakaku | |
| AI agent | agen AI | |
| AI Conversation | Obrolan AI | |
| AI & voice (server tab) | AI & suara | |
| token, QR code, port, router, firewall, relay | token, kode QR, port, router, firewall, relay | |
| password | password | Join password = password masuk; console password (RCON) = password konsol; the game/server console is always "konsol" (buka konsol (~), perintah konsol, konsol HLTV), never "console" |
| CrossOver bottle | bottle CrossOver | |
| Find servers | Cari server | |
| sign out | keluar | |
| invite | undangan / undang | Make an invite = Buat undangan |

## Servers, sharing and moderation

| English | id | Notes |
|---|---|---|
| run (server runs) | jalan / berjalan | badge "Berjalan"; keeps running = tetap jalan |
| run (a program/command) | jalankan | |
| listed / unlisted | terdaftar / tidak terdaftar | Listed on Steam = Terdaftar di Steam |
| This network / Anyone with the address | Jaringan ini / Siapa pun yang punya alamatnya | |
| Spectators & demos | Penonton & demo | |
| Website, downloads & Discord | Website, unduhan & Discord | |
| Shared control | Kontrol bersama | helper / owner = helper / pemilik (never "pembantu": reads as house maid) |
| take away access | cabut akses | |
| start options | opsi start | |
| tick rate | tick rate | |
| bot brain | otak bot | |
| Wipe and rebuild | Hapus & bangun ulang | |
| Can't reach (badge) | Tidak terjangkau | |
| crash | crash | "server crash" |
| fast downloads / mirror | unduhan cepat (FastDL) / mirror | |
| webhook / link / unlink | webhook / tautkan / lepas tautan | |
| SSH key / fingerprint / passphrase | SSH key / fingerprint / passphrase | |
| provider (hosting) | provider | |
| Browse (file picker) | Telusuri | |
| Daily restart | Restart harian | |
| vote kick / vote ban | vote kick / vote ban | |
| chat log / swear filter | log chat / filter kata kasar | star it out = sensor dengan bintang |
| report / handled | laporan / beres | |
| for good | permanen | |
| claim / unclaim (a server) | klaim / lepas klaim | |
| application / applicant | lamaran / pelamar | |
| supporter | supporter | supporter VIP = VIP supporter |
| DM (Discord) | DM | |
| VIP perks / reserved slot | keuntungan VIP / slot cadangan | |
| Grappling hook / Double jump | Grappling hook / Lompat ganda | |
| Stats & ranks / rank | Statistik & rank / rank | K/D, HS kept; Acc. = Akurasi |
| tag (chat / clan) | tag | |
| activity log lines | verb, base form with me- | "Started the server" = Memulai server |
| delay (HLTV) / broadcast | delay / siaran | |
| Cloudflare / provider UI names | kept in English | Zero Trust, Tunnels, droplet, instance |

## Backend messages and map editor (server, editor namespaces)

| English | id | Notes |
|---|---|---|
| Couldn't X ({{reason}}). | Gagal X ({{reason}}). | |
| Couldn't reach {{host}} | Tidak bisa terhubung ke {{host}} | |
| hidden server | server tersembunyi | |
| put back (files) | kembalikan | |
| locked with a password | dikunci dengan password | |
| unpack | ekstrak | |
| package (community) | paket | |
| remix | remix | |
| creature / NPC | makhluk / NPC | |
| graph (Studio) | graph | Event Graph kept |
| map kit / mode kit | kit map / kit mode | |
| screenshot | screenshot | |
| source (.sma) | source / kode sumber | editable source = source yang bisa diedit |
| include (.inc) | include | |
| brush / face / entity | brush / face / entity | brush face = "face" everywhere (mappers say it); "sisi" only for sides of a shape (cylinder, tube) |
| vertex | vertex | |
| grid | grid | snap to grid = snap ke grid |
| shear / extrude / hollow / carve / merge | miringkan / extrude / lubangi (hollow) / potong (carve) / gabungkan | |
| prefab, visgroup, WAD, decal | prefab, visgroup, WAD, decal | |
| overview (map image) | overview | |
| place name (nav) | nama tempat | BombsiteA etc. kept |
| map knowledge | pengetahuan map | |
| leak / pointfile | leak / pointfile | "map-nya bocor (leak)" |
| compile / playtest / publish | compile / tes main / publikasikan | busy "Meng-compile…"; noun "compile" |
| point entity / brush entity | point entity / brush entity | |
| key / value (entity) | key / value | keyboard key = tombol |
| set off / triggered by | memicu / dipicu oleh | |
| Budget (limits panel) | Batas | precache kept |
| Checks (panel) | Pemeriksaan | levels Masalah / Peringatan / Catatan |
| Inspect / Outline / History | Inspektor / Struktur / Riwayat | |
| Content browser | Browser konten | Mine = Punyaku |
| pane / dock / float | panel / tempel (dock) / lepas (float) | |
| Top / Front / Side views | Atas / Depan / Samping | |
| tools Select, Move, Rotate, Scale, Vertex, Box, Clip, Entity, Texture, Measure, Hint | Pilih, Pindah, Putar, Skala, Vertex, Kotak, Clip, Entity, Texture, Ukur, Hint | |
| flip / turn / snap | balik / putar / snap | |
| texture lock | kunci texture | |
| roll / pitch / yaw | roll / pitch / yaw | 3D angle names kept |
| wireframe / textured / flat | wireframe / bertekstur / datar | |
| mouse, right-drag, scroll | mouse, seret kanan, scroll | |

## Tools (tools, toolsCommon, panels, viewer, navfix, doctor...)

| English | id | Notes |
|---|---|---|
| Map editor / Map doctor / Map simulator | Editor map / Dokter map / Simulator map | |
| recording (Replay) | rekaman | |
| bot thoughts / trace | pikiran bot / trace | |
| History & restore / version | Riwayat & pulihkan / versi | |
| focus mode | mode fokus | |
| spot / Go to / link | titik / Pergi ke / tautan (nav link = koneksi) | |
| bookmark | bookmark | |
| frame (sprite) / frame (camera, verb) | frame / fokuskan, fokus ke (Frame selection = Fokus ke pilihan; Frame the whole map = Tampilkan seluruh map; F: fokus) | never "bingkai" (picture frame); Fit = Paskan (no hyphen) |
| hint kinds | Titik camp, Titik sniper, Titik bertahan, Tombol, Lompat, Jongkok, Hindari area, Rute pilihan | |
| layers / heat map / hiding spot / cover | layer / heat map / tempat sembunyi / perlindungan | |
| island / one-way link | pulau (terisolasi) / koneksi satu arah | |
| Orbit / Fly / Top-down | Orbit / Terbang / Dari atas | |
| units (game units) | unit | |
| area (nav) | area | |
| both ways / one way / drop | dua arah / satu arah / jatuh | |
| check passed | lolos | "3 masalah · 2 peringatan · 10 lolos" |
| Fix all safe | Perbaiki yang aman | |
| get stuck / fights | nyangkut / pertarungan | |
| hurt area / crusher | area damage / penghancur | |
| crosshair / sensitivity / duck | crosshair / sensitivitas / jongkok | |
| Take out / Put back | Keluarkan / Kembalikan | |
| template / debug mode | template / mode debug | My plugins = Plugin-ku |
| native, forward, stock | native, forward, stock | kept |
| brush (Callouts paint tool) | kuas | not the map-editor brush |
| Zoom in / Zoom out | Perbesar / Perkecil | |

## Community, Creature Studio, spray maker, bot people

| English | id | Notes |
|---|---|---|
| creation / entry | karya / entri | |
| publish / unlist / list again | publikasikan / sembunyikan dari daftar / tampilkan lagi di daftar | |
| Must fix / Worth a look | Wajib diperbaiki / Layak dicek | Works with bots = Jalan dengan bot; Featured = Unggulan |
| Try it / Get | Coba / Ambil | |
| Browse / Installed / Yours | Jelajahi / Terinstal / Punyamu | |
| credits / permission / ported | kredit / izin / di-port | |
| GameBanana UI words | kept in English | Technical, Tags, Authors, Credits |
| creature type / built in / health | jenis / bawaan / darah (HP) | HL names kept: headcrab, houndeye, snark, gonarch, vortigaunt |
| wave / weight / lineup | gelombang / bobot / susunan gelombang | "tiap gelombang ke-3" |
| boss / pack round | bos / round kawanan | |
| tier / enraged | tingkat / mengamuk | |
| aggression / hunt / guard / patrol / wander / keep away / flee | agresi / buru / jaga / patroli / keliling / jaga jarak / kabur | |
| design / layer / canvas / sticker | desain / layer / kanvas / stiker | spray maker |
| one color / full color | satu warna / warna penuh | |
| kind of people / trait | tipe orang / sifat | bot people |
| play styles | Rusher, Roamer, Lurker, Camper kept; Hati-hati, Jago pisau, Tukang granat, Main objektif | |

## Studio (studio, studio/nodes)

Blueprint words as Indonesian Unreal users say them: node · pin · kabel (wire) · alur (flow; flow
pins = pin alur) · Event Graph · fungsi (function) · fungsi murni (pure function) · macro ·
variabel, variabel lokal · struct · enum · array · map (collection) "map (kunci → nilai)", written
"Map dari {{key}} ke {{type}}" so it reads apart from game maps · tabel data · Timeline · key
(Timeline keyframe) · compile · breakpoint · debugger · snippet · pustaka (library) · kanvas ·
komentar · titik reroute.

- **Titles** translated, short, sentence case; quoted “…” in running text exactly as titled.
- **Events** as noun + passive/participle: Round Started "Round dimulai", Round Ended "Round
  berakhir", Player Killed "Pemain terbunuh", Player Spawned "Pemain spawn", Player Joined/Left
  "Pemain masuk/keluar", Player Hurt "Pemain terluka", Bomb Planted/Defused "Bom ditanam/di-defuse",
  Wave Started "Gelombang dimulai", Creature Killed "Makhluk terbunuh", Map Started "Map dimulai".
- **Actions** base verb + object: Set X "Atur X" (Atur darah, Atur variabel), Get X "Ambil X",
  Give X "Beri X", Spawn/Create/Make X "Buat X", Remove X "Hapus X", Find X "Cari X", Add Score
  "Tambah skor", Call Function "Panggil fungsi", Respawn "Respawn", Kill "Bunuh", Freeze
  "Bekukan", Teleport "Teleport", Play Sound "Putar suara", Show Message "Tampilkan pesan",
  Delay "Tunggu", Repeat "Ulangi", Countdown "Hitung mundur".
- **Getters** a noun: Health Of "Darah pemain", Team Of "Tim pemain", Name Of "Nama pemain",
  Money Of "Uang pemain", Score Of "Skor pemain".
- **Questions** end with "?": Is Alive "Masih hidup?", Is Bot "Bot?", Is Valid "Valid?", Is Team
  "Tim ini?", Has Perk "Punya perk?".
- **Pins**: Then "Lalu" · True/False "Ya"/"Tidak" (type Yes/No "Ya/Tidak") · Each "Tiap kali" ·
  Break "Hentikan" · Index "Indeks" · Done "Selesai" · Result "Hasil" · Value "Nilai" · Item
  (array) "Elemen" · Condition "Syarat" · Who "Siapa" · Attacker "Penyerang" · Victim "Korban".
- **Pin types**: Alur, Pemain, Entity, Tim, Angka, Ya/Tidak, Teks, Vektor, Timer, Enum, Struct,
  Apa saja, Model, Sprite, Suara, Decal, Warna, NPC, Makhluk, Proyektil, Komponen, Variabel.
- **Word-sense traps**: Round (math) "Bulatkan" vs round (CS) "round"; Volume (sound) "Volume"
  vs volume (zone) "Volume trigger / zona"; Pitch (sound) "Nada" vs pitch (angle) "Pitch"; Dot /
  Cross (math) "Dot product / Cross product" (Hasil kali titik / silang); Clear (array) "Kosongkan"
  vs Clear (weather) "Cerah"; Item (array) "Elemen" vs item (game) "item"; Key (keyboard) "tombol"
  vs key (table) "kunci" vs key (entity) "key"; Times (multiplier) "Pengali"; Normal (vector)
  "Normal".
- **Stock phrases**: "Runs this node." "Menjalankan node ini." · "Goes on when it's done." "Lanjut
  setelah selesai." · "Optional." "Opsional." · "Needs a wire." "Butuh kabel." · "On or off."
  "Aktif atau nonaktif." · "Pick one: a, b." "Pilih satu: a, b." · "Leave it empty to use the
  setting." "Kosongkan untuk memakai setting node."
- **Mode words**: role "peran" · perk "perk" · pickup "pickup" · supply drop "supply drop" ·
  spawner "spawner" · turret "turret" · knocked down "tumbang" (knock down "jatuhkan") vs downed
  (components) "terkapar" · bleed out "kehabisan darah" · mystery box "kotak misteri" · squad
  "skuad" · HUD slot "slot HUD".

## In game (loner_id.txt)

| English | id | Notes |
|---|---|---|
| On / Off (GM_ON/OFF, setting values) | Aktif / Nonaktif | Yes / No = Ya / Tidak |
| seconds in values | `5 dtk`, `0,5 dtk` | decimal comma; `1,5x` |
| USE (the use key) | USE | "tahan USE"; key letters E, F, B kept |
| ultimate / cooldown (WC3) | ultimate / cooldown | race names kept |
| Jailbreak | tahanan (prisoner), sipir (guard), Simon (warden), pemberontak (rebel) | freeday, freekill, warday, LR kept; last request = permintaan terakhir (`/lr`) |
| Simon Says / red light green light | Simon bilang / lampu merah, lampu hijau | |
| wave / armory / barricade / power-up | gelombang / gudang senjata / barikade / power-up | |
| down / out (LST, BR) | tumbang (TUMBANG) / keluar | revive = bangkitkan |
| loot / crate / squad | loot / peti / skuad | Solo, Duo, Skuad 4 orang |
| supply drop / zone / safe zone | supply drop / zona / zona aman | |
| rarity | Biasa, Tidak biasa, Langka, Epik, Legendaris | |
| compass | U, TL, T, TG, S, BD, B, BL | Utara, Timur Laut, Timur, Tenggara, Selatan, Barat Daya, Barat, Barat Laut |
| race place | `ke-%d` | lap kept, checkpoint kept |
| healing items | perban, medkit, minuman energi | |
| bot chatter (voice) / bot chat (text) | suara bot / chat bot | |

## Feature names

Follows docs/i18n-glossary/feature-names.md.

| English | id | |
|---|---|---|
| Game Mode Studio | Studio mode game | |
| Studio (short) | Studio | |
| Creature Studio | Studio makhluk | |
| Plugin Studio | Studio plugin | |
| Game Mode Menu | Menu mode | in game `\yMenu mode \d> ...` |
| Tools | Alat | |
| Map viewer | Penampil map | |
| Radar maker | Pembuat radar | |
| Spray maker | Pembuat spray | |
| Nav fixer | Perbaikan nav | |
| Callouts | **Callout** (kept) | |
| Crosshair & config | **Crosshair & config** (kept) | |
| Replay (tool) | **Replay** (kept) | "replay" for recordings too |
| Demo / Demos | **demo** (kept) | |
| Timeline (Studio) | **Timeline** (kept) | |
| Custom Event | Event kustom | |
| Community (tool) | Komunitas | |
| Add-ons | **Add-on** (kept) | |
| Presets | **Preset** (kept) | |
| Kit | **kit** (kept) | defuse kit, kit mode, kit turret |
| Badges | Lencana | |
| Effects / Rotation / Overview / Mods / Skins | Efek / Rotasi / Ringkasan / Mod / Skin | |

Why kept: Indonesian gamers write these words in English in every Facebook group, Kaskus thread and
YouTube title (callout, crosshair, config, replay, demo, preset, addon, timeline, kit); the
Indonesian forms ("tayangan ulang", "rekaman demo", "prasetel", "pengaya") read like a manual.

## Settled while translating (2026-12)

### Studio nodes
- Runs when X = Berjalan saat X · Runs this node = Menjalankan node ini · Goes on when it's done = Lanjut setelah selesai
- "X prints what it gives to the server console." = “X” menampilkan apa yang diberikannya di konsol server.
- "When a round starts, X runs / is read and printed..." = Saat round dimulai, “X” berjalan / dibaca dan ditampilkan di konsol server.
- Leave it empty to use the setting = Kosongkan untuk memakai setting node · A wire into the pin of the same name is used instead = Kalau ada kabel di pin dengan nama yang sama, kabel itu yang dipakai.
- an entity (a thing in the map) = entity (benda di map) · Picked from this mode's own pieces = Dipilih dari bagian-bagian milik mode ini.
- nobody (empty player) = kosong
- Branch = Percabangan · Compare = Bandingkan · And / Or = Dan / Atau · Not = Bukan · Math = Matematika · Random Number = Angka acak
- For Each Player = Untuk tiap pemain · For Each Creature = Untuk tiap makhluk · Strip Weapons = Lucuti senjata · Count Alive = Hitung yang hidup
- Get/Set Variable = Ambil/Atur variabel · Add To Variable = Tambah ke variabel · Stop Timers = Stop timer
- Zone Hurt Player = Zona melukai pemain · Point Captured/Lost = Titik direbut/lepas · capture point = titik rebut
- Spawn collision: Selalu spawn, abaikan tabrakan · Coba tempat terdekat, tapi tetap spawn · Coba tempat terdekat, jangan spawn kalau masih terhalang · Jangan spawn kalau terhalang · Coba lagi tiap N detik, sampai M percobaan; If the spot is blocked = Kalau tempatnya terhalang; Face the way At entity faces = Ikuti arah hadap entity
- Pins: At entity Di entity · At position Di posisi · Local offset (forward, right, up) Offset lokal (depan, kanan, atas) · Rotation offset Offset rotasi · Spawned Muncul · Failed Gagal · Success Berhasil · Moved Dipindah · Failure reason Alasan gagal · Max distance Jarak maks · Do (op) Operasi · In Masuk
- Times (repeat count) label = Berapa kali; Every (s) = Setiap (dtk)
- Knock Down (kd node) = Tumbangkan (not "Jatuhkan": clashes with Drop Weapon "Jatuhkan senjata"); Knocked Down event = Pemain tumbang; Got Up = Pemain bangun; Get Up = Bangunkan; Bled Out = Kehabisan darah; Is Knocked Down = Tumbang?; Knocked Down On = Aktifkan tumbang
- Get Transform = Ambil transform · Get Entity Transform = Ambil transform entity · Select = Pilih nilai · Players In Radius = Pemain dalam radius · Entities In Radius = Entity dalam radius · Find Entities = Cari entity · Arrays > For Each = Array > Untuk tiap
- Player About To Be Hurt = Pemain akan terluka · Play Sound 2D = Putar suara 2D · Remove Weapon = Hapus senjata · Switch To Weapon = Ganti ke senjata · Color (node) = Warna · Make Color = Buat warna
- modifier = modifier · Times (multiplier) = Pengali · percent written 40% (no space)
- Casting = Casting (kept, programming term) · As Player/Creature = Sebagai pemain/makhluk · Kind Of = Jenis entity · Component Kind Of = Jenis komponen · Switch on Enum = Switch pada enum
- View From = Lihat dari · Return View = Kembalikan pandangan · Set Camera = Atur kamera · interactable = benda interaktif
- Fire Custom Event = Picu event kustom · On Custom Event = Saat event kustom · Call Plugin Function = Panggil fungsi plugin
- Objective Marker = Penanda objektif · Remove Marker = Hapus penanda · Kill Feed Line = Baris kill feed · Play Sound at Location = Putar suara di lokasi
- Bots: X (group nodes) = Bot: <lowercase> (Bot: fase, Bot: tag, Bot: tujuan...); Personality influence = Pengaruh kepribadian; layer (map level) = layer; goal = tujuan; offer = tawaran
- single-bot nodes: Bot pergi ke · Bot bertahan · Bot ikuti · Bebaskan bot · Bot Nature = Watak bot · Bot Trait = Sifat bot? · downed (components) = terkapar (Make Downed = Buat terkapar); Damage nodes: Block/Scale/Set Damage = Blokir/Skalakan/Atur damage
- Function Entry = Entri fungsi · Return Node = Node return · Call = Panggil · Call Pure = Panggil murni · Macro Entry/Exit = Entri/Keluar macro · Sequence = Berurutan (pins Lalu 0, Lalu 1) · Details panel = “Detail” · + Add pin = “+ Tambah pin” · Saved Value = Nilai tersimpan · round clock = jam round
- Do Once = Sekali saja · Do N = Lakukan N kali · Gate = Gerbang · Flip Flop = Flip flop · For Loop = Loop for · While Loop = Loop while · For Each (array) = Untuk tiap · Switch on Number/Text/Enum = Switch pada angka/teks/enum · If Valid = Jika valid (pins Valid / Tidak valid) · Retriggerable Delay = Tunggu ulang · Set Timer by Function/Event = Atur timer lewat fungsi/event · Call Custom Event = Panggil event kustom · pins: Loop Body = Isi loop, Completed = Selesai, Holds = Berisi, Selection = Pilihan, Cases = Kasus, Default = Default, Looping = Berulang · My mode panel = “Mode-ku”
- Creature verbs: Makhluk: pergi ke / serang / bertahan / kembali ke AI / kabur ke · Creature Idle = Makhluk diam · Data table: Ambil baris, Ambil sel, Untuk tiap baris, Cari baris, Jumlah baris, Kunci baris; key (table) = Kunci · Timeline pins: Putar, Putar dari awal, Stop, Mundur, Mundur dari akhir, Atur waktu baru, Waktu baru, Update (kept), Selesai; curve names Linear/Constant/Ease In... kept English
- Print String = Cetak teks · Select = Pilih nilai · Is Valid = Valid? · Math Function = Fungsi matematika · Clamp = Batasi · Lerp = Lerp · Append = Gabung teks · Format Text = Format teks · To Text = Ke teks · Clear Timer = Hapus timer
- Map (collection) nodes = "Map: tambah/hapus/kosongkan/cari/berisi?/panjang/kunci/nilai"; help says "map (kunci → nilai)" · Array: Buat array, Array pemain, Tambah, Sisipkan, Hapus elemen, Hapus indeks, Atur elemen array, Kosongkan, Acak urutan, Urutkan, Ambil, Panjang, Berisi?, Cari, Elemen acak · Make/Break Struct = Buat/Pecah struct · field = field · Reroute = Titik reroute · Set Field of View = Atur FOV
- Player Command = Perintah pemain · Tell Player To Bind = Suruh pemain bind · cooldown kept: Mulai cooldown, Siap?, Sisa cooldown, Reset cooldown · Limits settings referenced as “Pemakaian Perintah pemain per detik”, “Jumlah peringkat Pemain teratas” in group “Batas” (check against studio.json limits.*) · Top Players = Pemain teratas · On Tick = Saat tick
- Trigger volume: Spawn volume trigger · Hapus volume trigger · Overlap? · Mulai overlap · Selesai overlap (overlap kept, Unreal term) · Players Pass Through Each Other = Pemain saling tembus · bone/attachment kept (Ambil posisi bone / attachment) · Bullet Hit = Peluru kena · Entity Touched = Entity disentuh

### Servers, game, community
- warden (Jailbreak) = Simon (as glossary); kill on sight (KOS) = KOS, explained once as "KOS (tembak di tempat)" in JB_RULES_2
- Simon Says = Simon bilang; shot for shot = Gantian tembak; gun toss = Lempar senjata; Russian roulette = Rolet Rusia
- link code (/link) = kode tautan
- Get more (page) = “Tambah konten”
- Direct (join option) = Langsung
- Remove (from list, keeps files) = Lepas; removed toast = "{{name}} dilepas"
- Keep running after I close Loner-Strike = Tetap jalan setelah Loner-Strike ditutup
- crash-prone module = Modul rawan crash; uptime "up 5 min" = "nyala 5 mnt"
- in game: perk names Tangguh/Tangan cepat/Double tap/Bangkit cepat/Kaki ringan; rarity tags B/TB/L/E/LG

### Tools, editor, Studio panels
- cordon (editor) = Cordon (kept, mapper term); seal = penutup (penutup langit / hitam)
- Playtest (editor button) = Tes main; Mine (content) = Punyaku; Content drawer = Laci konten
- teach bots (the map) = ajari bot (map ini)
- My mode (Studio left panel) = Mode-ku; sections: Graph, Fungsi, Variabel, Event kustom, Event, Macro, Timeline, Tabel data, Struct, Enum, Penanda map, Snippet
- Promote to Variable = Jadikan variabel; Break (wire/link) = putuskan; Make/Break struct node words = Buat / Pecah
- map marker = penanda map; map advice = saran map; reroute point = titik reroute
- Studio names used in studio.json (for nodes agent): Set Timer by {{name}} = Atur timer lewat {{name}}; Switch on {{name}} = Switch pada {{name}}; Call {{name}} = Panggil {{name}}; Find Marker = Cari penanda; Collapse to Function/Macro = Ringkas jadi fungsi/macro; Context Sensitive = Sesuai konteks
- Test run (Studio) = Uji coba; Quick check / Full check = Cek cepat / Cek penuh; server cost = beban server
- Studio node words used in studio.json: Make/Break {{name}} = Buat/Pecah {{name}}; Macro In/Out = Masuk/Keluar; Multi Gate "Out n" = Keluar n; Get Row = Ambil baris; For Each Row = Untuk tiap baris; Player Command = Perintah pemain; Aim Point = Titik bidik; On Tick = Tiap tick; Top Players = Pemain teratas; (aligned to nodes.json: Loop for, Loop while, Berurutan, Atur timer lewat event)

### App pages
- Restart labels: Restart / Me-restart… (busy) · Repair = Perbaiki · Run full setup = Jalankan setup lengkap
- Backups & defaults (page) = Backup & bawaan · Light / Everything included = Ringan / Lengkap
- AI Conversation = Obrolan AI · bot voice commands = perintah suara bot · Push to talk = Tekan untuk bicara · Always on = Selalu aktif
- Who can join = Siapa yang bisa masuk · People who can run it = Orang yang bisa mengelolanya · Shared control › Loner-Strike roles = Kontrol bersama › Peran Loner-Strike
- Add a shared server = Tambah server bersama · invite = undangan · take away access = cabut akses
- Swear filter = Filter kata kasar · Star it out / Don't send it = Sensor dengan bintang / Jangan kirim
- Rotation & extras tabs: Rotasi map, Pesan chat, Masuk & vote, Saat kosong, Unduhan cepat · Daily restart = Restart harian
- Map doctor = Dokter map; check passed = lolos; Fix all safe = Perbaiki yang aman
- Bot styles card notes and archetypes: Budak AWP (AWP whore), Bucin (girlfriend guy), Anak warnet (LAN rat), Kalong (night owl), Wibu (anime fan), Polisi grammar
- Replay fall height: "jatuh dari ketinggian {{drop}}" (never "dijatuhkan")
- Bot command example lines (misc botCommands.lines.*) stay English; the note says bots only understand English
- Mac/Windows menu paths in Indonesian: “Pengaturan Sistem > Privasi & Keamanan > Mikrofon”, “Pengaturan > Jaringan & internet”, “Jaringan pribadi”, Tong Sampah, “Izinkan”

### Settled by the validation (2026-12)
- a save (saved version) = versi tersimpan / versi yang disimpan ("50 versi tersimpan terakhir", "sebelum terakhir kali disimpan"); never "simpanan" (savings / mistress)
- Keep (button next to Remove/New name) = Pertahankan (Simpan is Save); Remove from game (Studio, keeps graph) = Keluarkan dari game
- Heal (player action) = Isi darah (Mengisi darah…); "Pulihkan" stays the backup Restore
- Admin powers = akses admin ("kuasa" reads supernatural); honor supporters' VIP = berlakukan
- "The game has {{map}} loaded" = "Map {{map}} sedang terbuka di game" (never "sedang memuat" = still loading)
- "doesn't look like a X" = "Sepertinya itu bukan X"; "Something went wrong" = "Ada yang error"; "Try again in a minute" = "Coba lagi dalam semenit"
- Game Mode Studio mode = mode buatan Studio (never "mode Studio mode game")
- paint a texture = pasang texture (never "warnai"); Callouts paint = Lukis; across / down (texture axes, align) = horizontal / vertikal
- touching (box select) = bersentuhan; upstream/downstream wires = terhubung sebelumnya / sesudahnya; orphaned wires/settings = kabel menggantung / setting tak terpakai
- Pitch (rotation) = Pitch; keyboard Key (bind) = Tombol; Corner (box) = Pojok; array Items = Elemen; Hit (yes/no) = Kena; Hit normal = Normal permukaan; In/Out value pins and ranges = Input/Output (flow pins stay Masuk/Keluar); Viewer = Pengamat; magazine = magasin
- Quick revive = Bangkit cepat; revive time = waktu membangkitkan (no bare imperative after a noun)
- no "sebuah"/"seorang" for English "a/an" in Studio help and choice labels
- in game: meeting (Among Us style) = meeting; knocked down = tumbang / menumbangkan; wave held = berhasil ditahan / beres; cleared = beres / tersapu; Unfreeze = Lepas beku; footrace start = LARI!
- prewritten bot lines = kalimat bawaan; Latency column = Ping; Friday night = Jumat malam; Laurel = daun laurel; clan = clan; Backseat gamer = Tukang ngatur; nerd = Maniak


## Settled in the 1.2 tools graduation batch (2026-12-06)

- Quit guard: Unsaved changes Perubahan belum disimpan · Don't save Jangan simpan · Quit/Update/Restart without saving
  Keluar / Update / Restart tanpa menyimpan. Drafts: recovery copy salinan pemulihan · draft draf · Recover Pulihkan ·
  Discard Buang · Untitled Tanpa judul · kept (when the app closed) sudah diamankan.
- Studio checks: bad or repeated id id yang salah atau dobel · plain punctuation tanda baca biasa · hidden copy salinan
  tersembunyi · run-time error error saat jalan · crash crash · stock maps map bawaan · Advanced (risk note) Lanjutan.
- Compiler explanations (plugins.diag): deprecated kept · tag kept (ber-tag) · nesting kept · stray nyasar · assignment kept ·
  forward/native/public/const/case/switch/default kept.
- Waves: "Gelombang {{from}} dan seterusnya", "Gelombang {{from}}-{{to}}"; overlap bertumpuk.

## 2.0 terms

- Career = Career (name, never inflected; helper noun where needed: "mode Career", "Career ini", "Career baru" = New career)
- clan = clan · clan tag = tag clan · clan fund = kas clan · roster = roster · the five = lima pemain · Tonight's five = Lima malam ini (the team's five) · bench = cadangan
- night = malam: malam match (match night), malam scrim, malam latihan (off-night / practice night, counts for the clan), malam libur (rest night); Free day = Hari libur
- league week / match week = pekan / pekan match · season = musim · off-season = jeda musim · Sunday = Minggu
- Play it / Watch / Let bots play = Main / Tonton / Biar bot yang main (one exact label everywhere) · hidden server = server tersembunyi
- Locker room = Ruang ganti (capital R, a name) · memories = ingatan · Locker room memory = ingatan Ruang ganti (one fixed form)
- Tryouts = Tryout · Transfers = Transfer · ringer = pemain cabutan · Make a player = Buat pemain
- Captain / Coach = Kapten / Coach (role); "the coach" (reviews, notes) = coach · caller = caller · IGL kept · positions Entry, AWPer, Lurker, Support, Anchor kept
- morale / form / nerve / tired = moral / performa / mental / capek
- Consequences = Konsekuensi: Santai / Standar / Hardcore · Pace = Tempo: Tempo sendiri / Waktu nyata · Rival skill = Kekuatan rival: Ringan / Normal / Berat
- table = klasemen · playoffs = playoff · semifinal / final kept · cup = cup · Weekend cup = cup akhir pekan · forfeit = kalah WO · no-show = absen tanpa kabar
- Hall of Fame kept · Legacy = Warisan · finale = finale · carry-overs = bekal (New career with carry-overs = Career baru dengan bekal)
- Trophy cabinet = Lemari trofi · Scoreboards (page) = Papan skor · Gear = Gear · Co-op = Co-op · officer = pengurus
- Practice = Latihan · Dry run = Gladi · Practice match = Match latihan · sparring clan = clan sparing · plan = rencana · Plan trail = Jejak rencana
- Recordings = Rekaman · Scrim reputation = Reputasi scrim · Played together = Main bareng · Grudge = Dendam
- Skin Studio / Weapon Studio / Class Studio = Studio skin / Studio senjata / Studio kelas
- Parsed chat phrases (gm_tactics "how about…", "lets do…") stay English, marked "(dalam bahasa Inggris)"
- (app-05) IRC system lines, one fixed format each (full letters; the code adds author/"*" only where English has none): topic change "topic changed: X" = `* topik diganti: “X”` · "{{name}} sets topic: X" = `* {{name}} mengganti topik: “X”` · nick change = `* {{name}} sekarang bernama {{name}}|x` · away ("sets away" / "is away" / "has set away") = `* {{name}} sedang away: …` (no message: `* {{name}} sedang away`) · quit = `* {{name}} keluar (Ping timeout)` (IRC reasons kept) · part = `* {{name}} keluar dari #chan (…)` · join = `* {{name}} masuk ke #chan` · mode = `* {{name}} pasang mode +m` · netsplit = `* netsplit: …`; channel = channel. [league] admin lines: formal full Indonesian, no slang, "kalian" for the clan.
- (app-05) Locker room chat voice: lowercase warnet chat as shipped botchat/id (gw/lu, anjir, wkwk, gg, ez, nt, sabi, cupu, noob kept); the captain's own answers (choices.*.label) also lowercase but without gw/lu where it reads rude unless English is harsh.
- (app-02) Living world = Dunia hidup: Fokus / Ramai / Penuh (presets Focused / Lively / Full) · Custom world = Dunia kustom (badge KUSTOM) · Away (page) = Absen · Gear shop = Toko gear · poaching = bajak pemain · Match simulation = Simulasi match (Quick = Cepat) · Careers (list, back links) = Daftar Career · More menu = Lainnya
- (app-02) Fates: graveyard = Kuburan · memorial = batu nisan ("Mengenang" as its heading) · relegated = dicoret dari liga · last in the table = juru kunci · Crest & tag = Lambang & tag · Earned (looks) = Didapat · topic display line "topic: X" = `topik: “X”` (same quotes as the topic change format)
- (app-01) Bot friends = Teman bot · bring / always bring = ajak / Selalu ajak · ringer button "Bring a ringer" = Bawa pemain cabutan · sits out = duduk dulu · Sign him/her (tryouts) = Rekrut
- (app-01) bots' Memory (Bots tab, botmemory) = Ingatan (one word with Career's ingatan; "memori" only for RAM) · Bots remember you = Bot mengingatmu · Forget / Forget me / Clear all = Lupakan / Lupakan aku / Bersihkan semua · bad memory = ingatan buruk · nickname = julukan
- (app-01) Men and women (bots + Career) = Laki-laki dan perempuan · Talk vs type = Bicara vs ketik · Bot voices = Suara bot · voice pack = paket voice · pack lines / live lines = kalimat paket / kalimat live · voice model = model suara · Mic spammers = Mic spammer · Soundboard kept · Spray pool = Kumpulan spray
- (app-01) player numbers: Aim · Refleks · Mental · Kerja sama · Utility · Agresi; form Panas / Stabil / Dingin; moods -5..5: Sudah muak, Murka, Sakit hati, Kesal, Cuek, Biasa saja, Oke, Senang, Setia, Rela mati demi kamu, Sudah keluarga
- (app-01) Career tabs: Beranda · Pekan (The week = Pekan ini) · Ruang ganti · Hasil · Liga · Tryout · Tim · Latihan · Scouting · Clan · Overlay · Pengaturan · Web; seasons Musim semi / Musim panas / Musim gugur / Musim dingin ("{{season}} {{year}}, pekan {{week}}")
- (app-01) Match simulation = Simulasi match: Cepat / Ringan / Seimbang / Semua match · Weekend cups: Perempat final / Semifinal / Final, third-place game = perebutan peringkat ketiga · Player of the match = Pemain terbaik match
- (app-01) rivalry scale Akrab / Rival / Panas / Musuh bebuyutan; Derby kept (DERBY); reputation Mencurigakan / Tidak dikenal / Disegani / Terkenal; Cheating claim = Tuduhan cheat, verdicts Bersih / Tidak terbukti / Bersalah
- (app-01) more IRC system lines (no "*" unless English has it): "Now talking in #chan" = `Sekarang mengobrol di #chan` · "Topic is 'X'" (topic shown on join) = `topik: “X”` · "X has joined" (no channel named) = `X masuk`
- (app-01) correction to the line above: the topic shown on join uses app-02's lowercase `topik: “X”`, not `Topik:`
- (app-06) Tactics (tool) = Taktik · plan = rencana · group = grup · stop (route point) = titik · spot (post-plant hold) = posisi · Playbook = Playbook · Saved throws = Lemparan tersimpan · a grenade throw/lineup = lemparan · "Bots use tactics" (GMS_BOT_LS_PLANS) = Bot pakai taktik · template names stay CS words (Rush, Execute, Split, Fake, Eco rush, Stack, Plant dan tahan, Tahan dan retake)
- (app-06) Weapon Studio: custom weapon = senjata kustom · base weapon = senjata dasar · power (bh) = kekuatan (Special powers = Kekuatan khusus) · Logic graph = Graph logika · weapon logic = logika senjata · clip = magasin · spare ammo = peluru cadangan · alt fire = tembakan alternatif · split / children = pecah / pecahan · Part only = Hanya bagian · Lifetime = Umur · fuse = sumbu · homing = pengejar · knockback (push) = Knockback, recoil (kick) = Recoil: both kept English, never swapped · stock weapons = senjata bawaan
- (app-06) weapon event node titles (nodes-01, keep apart from shipped "Senjata ditembakkan"/"Proyektil kena"): On Weapon Fire = Saat senjata ini menembak · On Weapon Hit = Saat senjata ini kena · On Projectile Land = Saat proyektil mendarat · Set Class = Atur kelas
- (app-06) Skin Studio: sticker = stiker · recolor = warnai ulang (badge diwarnai ulang) · modes Tint / Hue / Warna · slots Orang pertama / Di tangan / Di tanah / Model pemain · Mirror = Cermin · Send to my server = Kirim ke server-ku · Take off (server) = Lepas
- (app-06) Overlay = Overlay · overlay key = tombol overlay · Use on your phone = Pakai di HP · Color vision = Penglihatan warna · Quiet hours = Jam tenang · Downloads & features = Unduhan & fitur · Chat commands = Perintah chat · Export for any server = Ekspor untuk server mana pun · share card = kartu (caption kept, Story kept)
- (app-03) Class Studio: class = kelas · ability = kemampuan (ability menu = Menu kemampuan) · power (class tune) = kekuatan · stock player = pemain standar · Get ready (Career button) = Siap-siap (app-02 form) · Match reviews = Review match (nav label; the noun in text = ulasan) · Get maps & more = Ambil map & lainnya (nav label, quoted everywhere) · Create = Kreasi · coach review buys full / eco / force / pistol kept · traded = di-trade · co-op ready check = cek siap · Clans you play in = Clan tempat kamu main · Join a friend's clan = Gabung clan teman · order model = model perintah, Order understanding (small/big) = Pemahaman perintah (kecil/besar) · speech tiers Base / Small kept (shipped) · Steam Deck UI: Mode Game, Edit Tata Letak, Menu Radial, template Keyboard (WASD) dan Mouse · creature drops = drop · Jailbreak warden in chat lines = Simon, guard = sipir, prisoner = tahanan
- (app-04) Map editor Terrain tool: Terrain kept (tool, panel, help) · modes Buat / Pahat / Pasang texture · Sculpt brush = Kuas pahat (a paint brush = kuas; the map brush stays brush) · Raise / Lower / Flatten / Smooth / Noise / Walkable = Naikkan / Turunkan / Ratakan / Haluskan / Noise / Landaikan · Paint by slope = Pasang menurut kemiringan · walkable = bisa dipijak · Falloff, Resample, heightmap kept
- (app-04) invalid solid = solid tidak valid · Triangulate = Triangulasi (busy Mentriangulasi…, passive ditriangulasi) · surf ramp = ramp surf (tool Ramp) · Smooth / Arcs = Mulus / Busur · Bank = Miring · Flat top = Puncak datar · End caps = Ujung miring · Keep as brushes = Jadikan brush biasa · Background pictures = Gambar latar
- (app-04) editorParity: Sky box kept · texture light(s) = lampu texture · decal, path corner kept · compile profile = profil compile · switch (compiler option) = switch · stages CSG (brush) / BSP (map-nya) / VIS (visibilitas) / RAD (pencahayaan)
- (app-04) Quick bot test = Tes bot cepat · Timings = Waktu tempuh · hot spot = titik ramai · stuck spot = titik nyangkut · Weapon test = Tes senjata · Time to kill = Waktu bunuh · Win share = Persentase menang · Test plans = Tes rencana · a Map simulator run = simulasi
- (app-04) Locker room chips: likes you more / a lot more = makin suka padamu / jauh lebih suka padamu; likes you less / a lot less = agak kesal padamu / sangat kesal padamu; fx.someone = Dia · cold / hot form in prose = performa dingin / lagi panas (labels Panas / Stabil / Dingin) · LAN café = warnet, overnight session = paket malam · sunday (match day) in chat = hari minggu · /me action lines third person (`* {{name}} mengirim …`)
- (app-05) nav: Create (section) = Kreasi (Open in Create = Buka di Kreasi) · Get maps & more = Ambil map & lainnya (Get maps = Ambil map) · library hub = Pustaka · Quick play = Main cepat · Bot memory = Ingatan bot · Named bots = Bot bernama · Bot people = Orang bot · Looks = Penampilan · Pin / Unpin = Sematkan / Lepas sematan · Jump to = Pergi ke…
- (app-05) Practice: drill = drill (Build a drill = Buat drill) · grenade lineup = lemparan (Lineup library = Pustaka lemparan, Rethrow = Lempar ulang, Path preview = Pratinjau jalur, Flash check = Cek flash) · off-night = malam latihan · sparring side/style = tim sparing · overview (map picture) = radar · custom = kustom in UI (Model kustom, Senjata kustom) · test range = Arena tes (stock player = pemain standar, Telefrag kept)
- (app-03 V1) correction to the app-03 line: order model tiers stay English like speech Base / Small (lead ruling Base/Small/Big): Order understanding (small/big) = Pemahaman perintah (Small) / (Big), tier label Big = Big; knockback = Knockback (kept, as shipped gm_ze_knockback)
- (app-03 v2) correction to the app-03 line: order model tiers follow the lead ruling like speech tiers: Small / Big kept English (Pemahaman perintah (Small) / (Big), Downloads page Small / Big), not kecil/besar
- (app-05 v2) a language name from {{lang}}: “dalam bahasa {{lang}}” when the app passes the UI-language name (people hobbies: Jerman, Indonesia); colon form “dalam bahasa ini: {{lang}}” when the backend passes an English name (looks voice notes) · off-night limit = “maksimal N kali sepekan (sisa N pekan ini)”
- (botchat-01) Jailbreak bot chat: rebel = pemberontak, KOS kept (kos), freeday / freekill / lr kept, last request = permintaan terakhir; the bot warden's orders use the game's JB_ORDER_* words (tetap di sel, diam di tempat, ikuti simon, pergi ke ring, lomba ke ring, tinju, simon bilang, lampu merah lampu hijau, petak umpet); what a player types stays English ("simon says")
- (botchat-01) English slot values in bot lines: {said} after "kata lu:" ("{other} kata lu: {said}"), {ask}/{job}/{moment_when} in parentheses ("gw turutin ({ask})", "kerja ({job})"); {spot} {item} {plan} {nick} {moment_map} bare after a noun or preposition, no -nya
- (rust-01) gamelimits fence = pagar game · live lines program (bot voices on Linux) = program kalimat live · My League = Liga-ku · Division 1 = Divisi 1 · Play voice toggle quoted as “Ngobrol dengan bot” (misc:playVoice.use) · terrain Fill holes quoted as “Isi lubang” · map budget rows: Brush, Plane, Clipnode (collision), Face, Leaf (visibilitas), Marksurface · weapon behavior (bh) = kekuatan, trigger = pemicu · Windows/Steam labels (unverified): “Izinkan”, “Jalankan program ini sebagai administrator”, “Properti” › “Kompatibilitas”, Steam “Verifikasi integritas file game”
- (game-01) GMS value lists (Rules page; app-05 rules:notes quote them): GM_WOMEN Semua laki-laki|Kebanyakan laki-laki|Beberapa perempuan|Setengah-setengah|Semua perempuan · GM_BOTVOICE_TALK Selalu ketik|Lebih sering ketik|Sesekali bicara|Seperti pub|Lebih sering bicara|Selalu bicara · GM_MICSPAM_BOTS Jarang|Sebagian|Banyak · GM_MICSPAM_RATE Sesekali|Sering|Terus-terusan · BOT_LS_PLANS Tidak pernah|Kadang|Selalu · BOT_LS_DRIVE Tidak pernah|Kadang|Setiap ada kesempatan · DEATHRUN_LIFESYSTEM Nonaktif|Dari kill|Kill dan kemenangan T · PBR_GUNMODE Pilih dari menu|Dari kill|Acak · BB_UNLOCKS Klasik|Lebih cepat|Semua terbuka · SH_SAVEXP Disimpan|Map ini saja · SH_LVLLIMIT Nonaktif|1 di level tertinggimu|2 di level tertinggimu · SH_ALIVEDROP Diizinkan|Hanya saat mati · SH_MERCYXPMODE Level rendah saja|Nonaktif · HNS_REMOVEDOORS / REMOVEBREAKABLES Dihapus|Dibiarkan · HNS_FOOTSTEPS Tidak ada|Yang sembunyi|Pencari|Semua · HNS_NOBOOSTING Diizinkan|Tidak di atas rekan setim|Tidak di atas siapa pun · HNS_NUBSLASH Setelah kalah 3 round|Setelah kalah 5 round|Tidak pernah · HNS_TEAMCHANGE Saat pencari menang|Tiap 3 round|Tiap 5 round|Tiap 10 round · HNS_LIGHTS Normal|Redup|Gelap · KZ_CHECKPOINTS Diizinkan|Nonaktif (khusus run pro) · KZ_HOOK_SPEED Lambat (klasik)|Normal|Cepat · KZ_SHOW_TIMER Timer round|HUD|Nonaktif · LS_AMMO_SCARCE Langka|Normal · LST_ALIVE_MAX Otomatis|24|48|96 · LST_SHOP_SCALE Setengah|Normal|1,5x|Dua kali · LST_FLIERS Nonaktif|Sesuai tabel round|Lebih awal · LST/BR_WAIT_HUMAN Tunggu manusia|Bot tetap main · BR_DROPIN Terjun dari langit|Di darat · BR_BLEED Tanpa tumbang|30 dtk|45 dtk|60 dtk · MP_FORCECAMERA Siapa saja|Tim sendiri|Tim sendiri, orang pertama · GM_HOSTAGE_AI Condition Zero|1.6 klasik · ZP_REMOVE_DOORS Biarkan|Yang berputar|Semua · ZP_HUMAN_UNLIMITED_AMMO Nonaktif|Peluru cadangan|Tanpa reload · ZP_NVISION_ZOMBIE Langsung aktif|Di inventaris|Tidak ada · GG_HANDICAP_ON Level 1|Level rata-rata|Level terendah · GG_TEAMPLAY_*_MOD Sepertiga|Setengah|Semua · SJ_KICK Pelan|Normal|Keras|Sangat keras · DEATHRACE_TOUCH_BREAKTYPE Disentuh (peti)|Disentuh (semua yang bisa pecah)|Ditembak saja · "(classic ZE)" = (ZE klasik), "(the game's)" = (bawaan game); seconds "N dtk"
- (game-01) setting names: Men and women = Laki-laki dan perempuan · Bots remember you = Bot mengingatmu · Plan trail = Jejak rencana · Talk vs type = Bicara vs ketik · Mic spammers = Mic spammer · Show what voice heard = Tampilkan yang didengar bot · Shop prices = Harga toko · Bots use tactics = Bot pakai taktik · Death Race kept (mode name) · death crates (Death Race) = peti maut, death crates (BR/LS dead player's crate) = Peti pemain mati · F3 mode groups: Klasik, Deathmatch, Senjata khusus, Zombie, Bertahan hidup, Gerakan, Pesta, RPG, Mode lainnya
- (game-01) Practice in game: lineup = lemparan (Next lineup = Lemparan berikutnya; landed from the lineup = mendarat N u dari sasaran) · Jump throw kept, Stand / Crouch / Run = Berdiri / Jongkok / Lempar sambil lari · Practice page = halaman "Latihan" · Build a drill here = Buat drill di sini · bot spot / bomb spot = spot bot / spot bom (Practice spots), your spot in a plan = posisimu · trail on the floor = jejak · the exec side in PRAC_*EXEC* = "%s (sisi %s)" · meetings made (coach) = titik kumpul tepat · materials kayu, logam, jeruji, ventilasi, ubin, kaca, komputer, tanah, beton
- (game-01) Jailbreak typed orders in game text follow orders/id.ini: ikut aku (follow me), baris (line up); unmapped stay English: open the cells, freeze, Simon says jump, go · Career night menu (equals app-02 career:overlay2): Timeout = Timeout, order items Ikut aku / Jaga sini / Ke B / Save / Drop AWP dong (the game sends the English) · LIVE ON %d, LIVE! LIVE! LIVE!, Good luck, have fun, OVERTIME, MATCH POINT kept · CHAMPIONS / WORLD CHAMPIONS = JUARA / JUARA DUNIA
- (game-01) Studio nodes (nodes-01): new "On X" events = "Saat ..." (Saat senjata ini menembak / kena, Saat proyektil mendarat / menyentuh / memantul, Saat tembakan alternatif, Saat kelas dipilih, Saat kemampuan dipakai, Saat jadi Simon, Saat checkpoint dilewati, Saat balapan dimulai / berakhir, Saat terinfeksi...) · Set Class = Atur kelas · Get Class = Kelas pemain · Use Ability = Pakai kemampuan · Reset Ability Cooldown = Reset cooldown kemampuan · Apply Power / Clear Powers / Has Power = Pasang kekuatan / Hapus kekuatan / Punya kekuatan? · Strength (power) = Kadar · powers = weapons:bh labels (Perlambat, Bekukan, Bakar, Racun, Tandai (cahaya merah), Knockback, Isi darah, Kecepatan, Perisai, Power-up damage, Tak terlihat, Gravitasi, Lompat ganda, Panjat tembok, Jetpack) · Take Custom Weapon = Cabut senjata kustom · Open Weapons Menu = Buka menu senjata kustom · Bot Say = Bot kirim chat · hint spot = titik hint · Jailbreak warden pin/label = Simon · race Place = Peringkat
- (rust-01 v1) correction to the rust-01 line: the gamelimits fence follows app-06 serverDetails (“game dikurung”): noun kurungan game, verb dikurung, not pagar · terrain Fill holes has no bare label (shipped “Isi {{count}} lubang”): quote it as “Isi … lubang”
- (rust-01 v2) corrections to the rust-01 line: My League = Ligaku (no hyphen on a native word, like Pustakaku) · terrain Fill holes button shows a count (“Isi {{count}} lubang”): quote it as “Isi … lubang” in text without a count
- (game-01 v1) correction to the game-01 Career night menu line: the in-game menu equals app-02 career:overlay2: Timeout = Timeout (not Jeda taktis), orders Ikut aku / Jaga sini / Ke B / Save / Drop AWP dong, calls hint “Usulkan atau timpa lewat chat tim” (overrule = timpa) · class changer (map entity) = pengubah kelas · carried item (Weapon Studio) = item yang dibawa, touch item = item sentuh

- (top-up t7) Add existing / adopt servers: Remove from this computer only = “Lepas dari komputer ini saja” · Look for servers = Cari server · Look again = Cari lagi · Where it runs = Jalan di mana · attempt (career stop.try*) = Percobaan {{try}} · call a plan (gm_tactics) = call / di-call
