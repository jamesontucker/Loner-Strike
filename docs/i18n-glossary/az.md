# Azerbaijani (az) glossary

AMX Mod X code `az` (ours; file `loner_az.txt`). Azerbaijani in the **Latin** script (ə ç ğ ı i ö ş ü
x q; capital İ for i). Readers are Azerbaijani CS 1.6 / CZ players: the internet-club
("klub") generation, today's public servers (many of them Russian-speaking CIS servers or Turkish
ones), mixes and clans, Telegram/Discord groups and YouTube. They talk Azerbaijani with a lot of
Russian/English CS slang: bot, raund, frag, respawn, spawn, kemper, rush, klatç, eko, server, ping,
admin, ban, kik, AWP, HS. We write the UI in Azerbaijani (grammar, verbs, everyday words) and use the
slang nouns where players really say them; never a Russian sentence, and **never a Turkish word**
where Azerbaijani has its own (yadda saxla not kaydet, ləğv et not iptal, xəritə not harita, server
not sunucu, komanda not takım, oyunçu not oyuncu, məxluq not yaratık, tətbiq not uygulama, endir not
indir, xəta not hata, deyil not değil, üçün not için, çünki not çünkü, kimi not gibi).

## Spelling

- Azerbaijani letters always: ə (never ä or e for ə), x (not h: xəritə, xəta, xahiş), q (not k:
  qayda, qoşul, qumbara), ğ, ı, ö, ü, ş, ç. Capital of i is İ (İdarə, İcma), of ı is I.
- Loanwords follow official Azerbaijani spelling: server, fayl, plagin, versiya, rejim, menyu,
  konfiqurasiya (konfiq), kompilyasiya, simulyasiya, moderasiya, tekstur, kompüter, sertifikat,
  skrinşot, brauzer, proqram, qrafik, funksiya, massiv, obyekt, parametr, link (keçid in prose).
- **Suffixes after abbreviations, digits and unassimilated foreign words take a hyphen**, as the
  Azerbaijani spelling rules say: CT-lər, T-lər, HUD-da, FPS-i, SteamID-ni, VIP-lər, C4-ü, MB-dan,
  CS 1.6-da, entity-ni, AMX Mod X-də. Assimilated words take them directly: botlar, serverə,
  plaginlər, raundda, faylı, pinə, demolar.
- Vowel harmony on everything we write ourselves (raund-da, xəritə-də, bot-u → botu); never guess the
  harmony of a placeholder (below).

## Tone and form of address

- **siz, everywhere** (app, phone panel, in game), casual and short, never bureaucratic. Why: every
  Azerbaijani-language interface players use daily (Windows, Android, iOS, Google, Facebook,
  Telegram, banking and Steam-like store apps in Azerbaijani) talks to the user with the polite
  imperative -in/-ın/-un/-ün (Seçin, Basın, Yenidən cəhd edin). A bare sən imperative written by
  an app ("Xəritəni seç") reads curt in sentences. The friendly tone comes from short sentences and
  the slang nouns, not from sən. No "Hörmətli istifadəçi", no "zəhmət olmasa" in every sentence
  (only where English says please).
- **Buttons, tabs and menu items: bare imperative stem**, as Windows/Android in Azerbaijani: Yadda
  saxla, Ləğv et, Bağla, Aç, Quraşdır, Başlat, Dayandır, Seç, Sil, Əlavə et, Endir. Short nouns also
  work (Ayarlar, Tarixçə). **Instructions inside sentences: polite imperative** ("Xəritəni seçin",
  "F3 düyməsini basın", "Yenidən cəhd edin").
- **Busy labels: passive present -ılır/-ilir/-ulur/-ülür (or -nır/-nir) + "…"**: Yadda saxlanılır…,
  Yüklənir…, Endirilir…, Quraşdırılır…, Oxunur…, Göndərilir…, Yoxlanılır…, Qoşulur… (Connecting…),
  İşlənir… (Working…), Başladılır…, Dayandırılır…, Silinir…. Never first person. With a name:
  colon form "Kik: {{name}}…", "Başladılır: {{name}}…".
- **Errors**: "… alınmadı" with a verbal noun, or a short passive "-madı": "Yadda saxlamaq
  alınmadı.", "Tətbiqə qoşulmaq alınmadı.", "Fayl əlavə olunmadı." The reason in parentheses stays
  as given: "Linki açmaq alınmadı ({{reason}})." Never "edə bilmədik" (no "we").
- **Done. / OK / Got it**: Done. = "Hazırdır."; OK = "OK"; Got it = "Aydındır".
- **Lost track of X**: "X-in izi itdi" written with a noun we control: "Endirmənin izi itdi.",
  "Serverin izi itdi." Never a literal "izini itirdik".
- **Things, not people**: "another one" = başqası / başqa bir X (never "başqa biri" = someone else);
  "X's own" = X-in öz Y-i (oyunun öz səsi, növün öz ayarı).
- Azerbaijani has no grammatical gender, so "alone / sure / welcome" need no special care; still
  avoid "we" for the app or server ("Biz ...") except in players' spoken calls.

## Placeholders and suffixes

- **Never attach a case ending to `{{name}}`, `{{map}}`, `{{game}}`, `{{mode}}`, `{{file}}`, `%s`**:
  we can't know the last vowel (harmony) or whether it ends in a digit or quote. Use a helper noun
  that takes the ending: "{{map}} xəritəsini", "{{name}} oyunçusuna", "{{game}} oyununda", "{{mode}}
  rejimini", "{{file}} faylını", "{{name}} adlı server"; or a colon form: "Xəritə: {{map}}",
  "Silindi: {{name}}". Postpositions that are separate words are fine: "{{game}} üçün",
  "{{name}} ilə", "{{map}} haqqında", "{{path}} içində", "{{name}} tərəfindən".
- A placeholder as the subject needs no ending: "{{name}} serverə qoşuldu", "%s bombanı qoydu".
- Numbers go before a noun that takes the ending: "{{count}} botu", "{{n}} saniyədən sonra",
  "{{n}} dəq əvvəl".
- In game (`%s`): same rule: "%s oyunçusu", "Xəritə: %s".

## Plurals and numbers

- CLDR az: `_one` and `_other`. A noun after a number stays **singular**: "1 bot", "5 bot",
  "3 xəritə", "10 raund" (never "5 botlar"). So `_one` and `_other` are usually the same text.
- Ordinals: Azerbaijani writes "3-cü", but the suffix follows the number's sound (1-ci, 3-cü, 6-cı,
  9-cu), which a placeholder can't give. So ordinals with a placeholder use the noun/colon form
  ("{{count}}-ci dalğa" is wrong): "hər {{count}} dalğadan bir", "Dalğa {{n}}", "Yer: %d"
  (RC_PLACE "%d." as allowed). With a literal digit write it right: "1-ci yer", "2-ci raund".
- Decimal comma ("4,2 MB", "0,5 s"); thousands with a dot ("16.000", CLDR az), but keep "$16,000"
  where the text shows the game's own money.
- Units: KB, MB, GB, ms, s (saniyə), dəq (dəqiqə), saat, gün; Hz, kHz. "{{n}} dəq əvvəl",
  "{{n}} saat əvvəl", "dünən".

## Typography

- Quotes **«…»** (inner “…”), as Azerbaijani press, books and official texts. Em dash " — " with
  spaces. No space before : ? !
- Sentence case for buttons, titles and tabs (only the first word capitalized).
- `common:listSep` ", ", `listLastSep` " və ", `sentenceSep` ". ".
- **UI names inside sentences** (pages, tabs, buttons, settings, nodes, pins, choices) in «», the
  ending on a helper noun after the closing quote: «Ayarlar» bölməsində, «Quraşdır» düyməsini
  basın, «Demo yaz» ayarını aktiv edin, «Kim qoşula bilər» tabında, «Yox» variantı. Paths:
  «Ayarlar > Kömək» (written `&gt;` in markup texts). Button = "düymə", tab = "tab", page =
  "səhifə", section = "bölmə", setting = "ayar", option/choice = "variant", field = "sahə", panel =
  "panel", link = "link", tool = "alət", node = "düyün", pin = "pin".
- Azerbaijani keyboards print the English key labels: keyNames keep Ctrl, Shift, Alt, Enter, Esc,
  Tab, Backspace, Delete, Space, Page Up/Down, Home, End; "boşluq" (Space) only in prose. Arrows
  "Yuxarı / Aşağı / Sola / Sağa" (prose: "ox düymələri"). Mouse: "siçanın sol / sağ / orta düyməsi",
  wheel "siçan çarxı"; click in combos "klik" ("Shift + klik").
- In game: ə ç ğ ı ö ş ü İ are 2 bytes each; everything else ASCII. Chat ~190 bytes, toasts 128:
  prefer the short word, drop filler.

## Names that stay as they are

Loner-Strike, Counter-Strike, Condition Zero, CS 1.6, CZ, Steam, CrossOver, AMX Mod X, Metamod,
ReHLDS, ReGameDLL, GameBanana, Discord, GitHub, Telegram, YaPB, PODBot, playit.gg, Tailscale,
ZeroTier, Hamachi, Radmin VPN, map names (de_dust2), commands (`/rtv`, `/ready`), cvars, file names,
MR12/MR15, HLTV, RCON, UPnP, SteamID, FastDL, HUD, FPS, NPC. CS radio/announcer lines and Half-Life
soundtrack names stay English; bot command examples (go b, rush a...) stay English.

## CS gameplay

| English | Azerbaijani | Note |
|---|---|---|
| round | raund | raundda, raunddan, raundu |
| match | matç | matçı, matçda (Azerbaijani sports word) |
| map | xəritə | xəritəni, xəritədə; players also say "karta" in chat, but every Azerbaijani game UI and YouTube title writes xəritə |
| game mode / mode | oyun rejimi / rejim | "mod" only for installed content (Mods page) |
| bot / bots | bot / botlar | botu, botlara |
| player / human player | oyunçu / real oyunçu (bot deyil) | "canlı" means alive |
| team | komanda | |
| frag / kill | frag / öldürmə | scoreboard "Frag", stats "Öldürmələr"; "kill" in kill feed |
| death | ölüm | |
| headshot | headshot (HS) | "başa" only in prose ("başa dəydi") |
| spawn / spawn point | spawn / spawn nöqtəsi | |
| respawn | respawn (noun); "respawn olmaq" (intr.), "respawn etmək" (tr.) | "Respawn gecikməsi", "Ölüləri respawn et"; never "yenidən doğulmaq" |
| spawn protection | spawn qoruması | |
| bomb / plant / defuse | bomba (C4 only) / bombanı qoymaq (plant) / bombanı zərərsizləşdirmək (defuse) | "Bomba qoyuldu", "Bomba zərərsizləşdirildi" |
| defuse kit | defuse dəsti | |
| bombsite | bomba nöqtəsi / A nöqtəsi, B nöqtəsi | players say "A-ya", "B plant" |
| hostage | girov | rescue = xilas etmək |
| Terrorist / Counter-Terrorist | terrorçu / antiterrorçu; teams "Terrorçular" / "Antiterrorçular" | T / CT everywhere tight (CT-lər) |
| clutch / eco / rush / camp | klatç / eko / rush / kemp | camper "kemper", "kemp etmək", "rush etmək" |
| lurker / rusher | lurker / rusher | |
| knife / knife round | bıçaq / bıçaq raundu | |
| AWP, Scout, Deagle, AK, M4, Kevlar | same | weapon names as the game shows |
| grenade / HE / flash / smoke | qumbara / HE qumbarası / fləş / tüstü (smoke) | "bomba" alone is the C4 |
| bullet / ammo | güllə / patron | bullets that hit = güllə; ammo counts = patron ("ehtiyat patron") |
| buy / buy menu / buy time | almaq / alış menyusu / alış vaxtı | |
| money | pul | |
| health / armor | can (HP) / zireh | |
| freeze time | donma vaxtı (freeze time) | `mp_freezetime`; never "dondurma" (= ice cream) |
| warmup | isinmə (razminka) | label "İsinmə"; players also say "razminka" |
| half-time / overtime | fasilə (tərəf dəyişmə) / əlavə vaxt (overtime) | "Birinci hissə" |
| friendly fire | öz komandasına atəş (FF) | short "FF" |
| bunnyhop | bunnyhop / bhop | |
| spray (logo) / spraying bullets | sprey / ardıcıl atəş (sprey) | |
| scoreboard | hesab cədvəli | |
| ping / lag / FPS / HUD / AFK | ping / lag / FPS / HUD / AFK | |
| crosshair | nişangah | feature name "Nişangah və konfiq" |
| radar / overview | radar; the top-down map picture = radar (overview) | «Ümumi baxış» only for the Overview tab |
| nav / navigation mesh | nav (.nav faylı, naviqasiya faylı) | |
| waypoint | waypoint | other bot programs' files |
| hint (bot) | işarə (botlar üçün) | camp spot "kemp nöqtəsi", sniper spot "snayper nöqtəsi" |
| kick / ban / mute / gag | kik / ban / mute / gag | verbs "kik etmək", "ban etmək", "səsini bağlamaq (mute)"; slay, slap kept |
| admin / moderator / owner / VIP | admin / moderator / sahib (role "Sahib") / VIP | |
| server | server | serverə, serverdə |
| spectator | tamaşaçı | |
| vote / rtv | səsvermə / xəritə səsverməsi (rtv) | `/rtv`, `nominate` kept |
| pub server | pablik | |
| scrim / mix | klan döyüşü (scrim) / miks | |
| lobby | lobbi | |
| tilt / teabag | tilt / teabag | |
| wallhack / aimbot | WH (wallhack) / aimbot | cheat names stay English |
| cheater / hacker (bot style) | çiter / çiterlər | cheat = çit |
| teach a map | botlara xəritəni öyrətmək | builds the .nav |
| difficulty | çətinlik: Asan / Normal / Çətin / Ekspert | |
| personality | xarakter | |
| regular (returning bot) | daimi oyunçu | |
| radio commands | radio əmrləri | |
| side | tərəf | |
| draw | heç-heçə | |
| captain | kapitan | |
| ready / not ready | hazır / hazır deyil | |
| God mode / noclip | god mode (ölümsüzlük) / noclip | |
| kill feed | kill feed | |
| callouts | callout-lar | |

## Game modes

Kept as known worldwide: Deathmatch (DM), Gun Game, Zombie Plague, Zombie Escape, Surf, Warcraft 3,
Paintball, Kreedz, Deathrun, Jailbreak, Base Builder, SoccerJam, SuperHero, Battle Royale, Scoutz &
Knivez, Gun Game Lite. Translated: Classic «Klassik», Free for all «Hamı hamıya qarşı», (Teams)
«(komandalı)», (Solo) «(tək)», Match (5v5) «Matç (5v5)», Knife Arena «Bıçaq arenası», Pistols Only
«Yalnız tapança», Deagle Only «Yalnız Deagle», AWP Only «Yalnız AWP», Grenade War «Qumbara
müharibəsi», Fun «Əyləncə», Racing «Yarış», Last Stand «Son müdafiə», Hide and Seek «Gizlənpaç»,
Duos «Cütlər», Squads «Dəstələr», King of the Hill «Təpənin kralı», One in the Chamber «Lülədə bir
güllə». Presets: Rəqabətli 5v5, Arcade xaosu, Snayper dueli, Ayda bıçaq döyüşü, Zombi gecəsi, Surf
seansı, Rahat məşq.

## App terms

| English | Azerbaijani | Note |
|---|---|---|
| app | tətbiq | |
| game | oyun | "oyununuz" |
| Play (page/button) | Oyna | only for playing |
| play / playback (sound, demo, replay) | oxutmaq / ifa; button "Oxut" | |
| Servers / server | Serverlər / server | |
| dedicated server | ayrıca server (dedicated) | |
| host / hosting | server açmaq / hostinq | "özünüzün açdığı oyun" |
| Settings | Ayarlar | as Android/iOS/Google in Azerbaijani |
| Tools | Alətlər | |
| editor / map editor | redaktor / xəritə redaktoru | |
| mod (installed) | mod | |
| add-on / Add-ons | əlavə / Əlavələr | |
| preset / Presets | hazır ayar / Hazır ayarlar | |
| plugin | plagin | AMXX plugin |
| node / pin / wire | düyün / pin / kabel | "düyünlər", "pinə", "kabeli qır" |
| entity / brush | entity / brush | mapper words kept, hyphen before suffixes: entity-ni, brush-lar |
| texture | tekstur | teksturu, teksturlar |
| backup / restore | ehtiyat nüsxə / bərpa etmək | |
| defaults | standart ayarlar / standart | "Standarta qaytar" |
| install / reinstall / remove / delete | quraşdırmaq / yenidən quraşdırmaq / çıxarmaq / silmək | |
| update | yeniləmək; noun yeniləmə | |
| download / downloads | endirmək / endirmələr | |
| upload | yükləmək (serverə yükləmək) | "Yüklənir…" also = Loading… |
| folder / file | qovluq / fayl | |
| log | log (jurnal) | "log" in tech, "jurnal" for activity history |
| setup / Run full setup | quraşdırma / «Tam quraşdırma» | |
| Repair | Təmir et | |
| build / compile | yığmaq / kompilyasiya etmək | "yığılmadı" (didn't build) |
| Rules (page) | Qaydalar | |
| Players / Moderation / Admins | Oyunçular / Moderasiya / Adminlər | |
| Get more | Daha çox | page name |
| Community | İcma | |
| Maps / Mods / Sounds / Skins | Xəritələr / Modlar / Səslər / Skinlər | |
| Fun & effects | Əyləncə və effektlər; sidebar "Effektlər" | |
| favorite | seçilmiş | |
| hidden | gizli | |
| phone / phone panel | telefon / telefon paneli | |
| QR code | QR kod | |
| report (player) | şikayət / şikayət etmək | `/report` kept |
| rotation (maps) | xəritə rotasiyası / Rotasiya | |
| next map / map restart | növbəti xəritə / xəritəni restart etmək | |
| skin / player model | skin / oyunçu modeli | |
| sound pack | səs paketi | |
| track (music) | trek | |
| AI / AI agent / model | AI / AI agenti / model | gamers read "AI" (never "Sİ") |
| AI Conversation | «AI ilə söhbət» | feature name, in «» in sentences; ending on a helper noun: «AI ilə söhbət» funksiyasını |
| version | versiya | |
| token / port / router / firewall / relay | token / port / router (modem) / firewall (brandmauer) / relay | |
| beta | Beta | |
| badge | nişan | |
| kit | dəst | mode kit "rejim dəsti" |
| History & restore | Tarixçə və bərpa | |
| focus mode | fokus rejimi ("Fokus") | |
| Shared control | Ortaq idarə | |
| invite | dəvət / dəvət etmək | |
| join (a server) | qoşulmaq; button "Qoşul", busy "Qoşulur…" | |
| password | parol | join password "giriş parolu", console password "konsol parolu (RCON)" |
| crash | çökmə ("Çökdü") | |
| simulation | simulyasiya | |
| console / cvar | konsol / cvar | |
| built in | daxili (tətbiqin özündə) | |
| docs | sənədlər | |
| screenshot | skrinşot | |
| machine (VPS) / provider | maşın (VPS) / provayder | |
| bot brain | bot beyni | |
| player slots | slotlar | reserved slot "rezerv slot" |
| webhook / tunnel | webhook / tunel | |
| supporter / donation | dəstəkçi / ianə (donat) | |
| swear filter | söyüş filtri | star it out "ulduzla gizlət" |
| creation (Community) | iş / işlər | "Sizin işləriniz" |
| publish / unlist | dərc etmək / siyahıdan çıxarmaq | |
| credits | müəlliflər | |
| creature / creature type | məxluq / məxluq növü | |
| wave | dalğa | |
| design / layer / canvas / sticker (spray) | dizayn / qat / kətan / stiker | |
| kind of people / trait | insan tipi / xüsusiyyət | |
| welcome page / screen | Xoş gəlmisiniz səhifəsi / ekranı | |

## UI verbs (buttons)

Save — Yadda saxla; Cancel — Ləğv et; Close — Bağla; Back — Geri; OK — OK; Try again — Yenidən cəhd
et; Undo — Geri qaytar; Redo — Təkrarla; Delete — Sil; Rename — Adını dəyiş; Add — Əlavə et; Remove
— Çıxar; Copy / Copied — Kopyala / Kopyalandı; Paste — Yapışdır; Cut — Kəs; Open — Aç; Start —
Başlat; Stop — Dayandır; Restart — Yenidən başlat; Change — Dəyiş; Pick/Choose — Seç; Show — Göstər;
Hide — Gizlət; Search — Axtar; Apply — Tətbiq et; Reset — Sıfırla ("Standarta qaytar" when to
defaults); Refresh — Yenilə; Install — Quraşdır; Send — Göndər; Import — İdxal et; Export — İxrac et;
Edit — Redaktə et; Learn — Öyrən; Leave — Çıx; Dismiss — Bağla; Enable / Disable — Aktiv et /
Deaktiv et (a switch: Açıq / Bağlı; choices "On|Off" = "Açıq|Bağlı"); Switch (game) — Keç / Dəyiş;
Download — Endir; Upload — Yüklə; Browse — Bax; Join — Qoşul. Revive = dirilt (Knocked-down
teammates), Respawn = respawn et (different things).

## Feature names

Follows docs/i18n-glossary/feature-names.md, everywhere: sidebar, Tools, page titles, sentences,
Studio nodes, server.json and loner_az.txt.

| English | Azerbaijani |
|---|---|
| Game Mode Studio / Studio | Oyun rejimləri studiyası / Studiya |
| Creature Studio / Plugin Studio | Məxluq studiyası / Plagin studiyası |
| Game Mode Menu | Rejim menyusu (F3) |
| Tools | Alətlər |
| Map viewer / Radar maker / Spray maker / Nav fixer | Xəritə baxışı / Radar yaradıcı / Sprey yaradıcı / Nav düzəldici |
| Callouts | **Callout-lar** (kept: players say "callout"; "zona adları" only as an explanation) |
| Crosshair & config | Nişangah və konfiq |
| Replay | Təkrar baxış (button Watch in Replay "Təkrar baxışda aç") |
| Demo / Demos | **demo / demolar** (kept; tool "Demolar") |
| Timeline / Custom Event / Event Graph | Zaman xətti / Xüsusi hadisə / Hadisə qrafı |
| Community / Add-ons / Presets / Kit / Badges / Beta | İcma / Əlavələr / Hazır ayarlar / dəst / Nişanlar / **Beta** (kept) |
| Effects / Rotation / Overview / Mods / Skins | Effektlər / Rotasiya / Ümumi baxış / Modlar / Skinlər |
| Map doctor / Map simulator / Bot People | Xəritə həkimi / Xəritə simulyatoru / Bot insanları |

## Studio (studio, studio/nodes)

| English | Azerbaijani |
|---|---|
| event / function / macro | hadisə / funksiya / makros |
| variable / local variable | dəyişən / lokal dəyişən |
| struct / enum / array / map (collection) | struktur / enum / massiv / lüğət (map) |
| graph / canvas | qraf / kətan |
| Then / True / False | «Sonra» / «Bəli» / «Xeyr» |
| Each / Done / Found / None | «Hər dəfə» / «Bitdi» / «Tapıldı» / «Heç kim» (players), «Heç nə» (things) |
| Result / Value / Condition | «Nəticə» / «Dəyər» / «Şərt» |
| Branch / Sequence / Delay / Repeat | «Budaqlanma» / «Ardıcıllıq» / «Gecikmə» / «Təkrarla» |
| Events (titles) | past statement: «Raund başladı», «Oyunçu öldü», «Oyunçu respawn oldu», «Bomba qoyuldu» |
| Actions (titles) | noun + bare imperative like buttons: Set X «X təyin et» («Can təyin et», «Dəyişəni təyin et»); Give X «X ver»; Spawn/Create/Make X «X yarat»; Remove X «X-i sil» («Mərmini sil», «Silahı sil»); Find X «X tap» |
| Getters | noun phrase: «Oyunçunun canı», «Oyunçunun komandası» |
| Questions | end with «?» and mı/mi/mu/mü: «Sağdırmı?», «Botdurmu?» |
| reroute / comment / bookmark | yönləndirmə nöqtəsi / şərh / əlfəcin |
| breakpoint / debugger | dayanma nöqtəsi (breakpoint) / debugger |
| Test run / Playtest | sınaq oyunu (toolbar «Sınaq») / test oyunu |
| trigger volume | trigger zonası |
| cooldown | gözləmə vaxtı (cooldown) |
| perk / loot | perk / qənimət (loot) |
| knocked down / revive | yıxılıb («yerdə») / dirilt |
| capture point | ələ keçirmə nöqtəsi |
| projectile | mərmi |
| Rounding "Round" (math) vs CS round | «Yuvarlaqlaşdır» vs «Raund» |
| sound Volume vs zone | «Səs səviyyəsi» vs «Həcm/zona» |
| Pitch (sound) vs Pitch (angle) | «Ton» vs «Pitch» |
| Dot / Cross (vectors) | «Skalyar hasil» / «Vektor hasili» |
| Item (array) vs item (game) | «Element» vs «Əşya» |
| Key (keyboard) vs key (map/table/entity) | «Düymə» vs «Açar» |
| Stock help: "Runs this node." | «Bu düyünü işə salır.» |
| "Goes on when it's done." | «Bitəndə davam edir.» |
| "Optional." / "Needs a wire." | «İstəyə bağlı.» / «Kabel qoşulmalıdır.» |
| "Leave it empty to use the setting." | «Boş qalsa, ayardakı dəyər işlədilir.» |
| "A wire into the pin of the same name is used instead." | «Eyni adlı pinə kabel qoşulubsa, onun dəyəri işlədilir.» |

## Map editor (editor)

| English | Azerbaijani |
|---|---|
| select / selection | seçmək / seçilən |
| brush / face / edge / vertex | brush / üz / til / təpə (vertex) |
| entity / point entity / brush entity | entity / nöqtə entity-si / brush entity |
| texture | tekstur |
| grid / snap | tor / tora bağla (snap) |
| leak | sızma (leak) |
| compile / playtest / publish | kompilyasiya et / test oyunu / dərc et |
| pane / view (Top/Front/Side) | görünüş: Yuxarı / Ön / Yan |
| hollow / carve / merge | içini boşalt (hollow) / oy (carve) / birləşdir |
| group / ungroup | qrupla / qrupu ayır |
| key / value (entity) | açar / dəyər |
| cordon | kordon |
| Outline / Inspector / Checks / Budget | Struktur / İnspektor / Yoxlamalar / Büdcə |

## In game (loner_az.txt)

| English | Azerbaijani |
|---|---|
| Jailbreak: warden / guard / prisoner | komandir / gözətçi / məhbus |
| rebel / freeday / freekill / last request | üsyançı / freeday / freekill / son istək (/lr) |
| warday / special day | warday / xüsusi gün |
| zone / safe zone / supply drop | zona / təhlükəsiz zona / təchizat qutusu |
| squad / duos | dəstə / cütlər |
| crate / extraction | yeşik / evakuasiya |
| shop / armory | mağaza / cəbbəxana |
| down / out | yerdə / oyundan çıxdı |
| rarity | Adi, Qeyri-adi, Nadir, Epik, Əfsanəvi |
| compass (N NE E SE S SW W NW) | Şm, ŞmŞr, Şr, CŞr, C, CQ, Q, ŞmQ (şimal, şərq, cənub, qərb) |
| race place (RC_PLACE) | %d. |

## Added while translating

- Form of address check: Azerbaijani has no grammatical gender, so past tenses and "sure/alone" need no neutral rewording.
- OS names: macOS has no Azerbaijani UI and most players run Windows in English or Russian, so OS menu paths stay English in quotes («System Settings > Network > Firewall», «Settings > Network & internet», «Allow», «Trash»). CS's own menus stay English («New Game», «Find Servers», «Options»).
- Saved = "Yadda saxlanıldı" (never "saxlandı"); not saved = "yadda saxlanmayıb"/"yadda saxlanmamış".
- Rotation & extras = «Rotasiya və digərləri» (not "əlavələr", which is Add-ons); Fast downloads = «Sürətli endirmə».
- map knowledge = xəritə biliyi (bilik, never Turkish "bilgi").
- sprite = sprayt (spraytlar); texture = tekstur (dative tekstura, teksturu); unit (game) = vahid; fall height = "hündürlük: N vahid" / "N vahidə qədər hündürlükdən".
- mute: kept as players say it: "mute et", "Mute edilir…", unmute = "Mute-u götür"; gag kept.
- Bot styles: Orijinal, Yeni başlayanlar lobbisi, Pablik server, Qarışıq lobbi, LAN-parti, Matchmaking, Köhnə oyunçular, Veteranlar, Tam fokus, Tanrılar, Çiterlər.
- Setting labels: Fixed Sabit, Fill server Serveri doldur, Per human Hər insana, Minimal, Radio, None Yoxdur, Remove (map guns) Götür, Players vote Oyunçular səs verir, Next on the list Siyahıda növbəti, Random from the list Siyahıdan təsadüfi, Toxic Toksik, Friendly Mehriban, Plain Sadə, Closet/Mixed/Rage Gizli/Qarışıq/Rage, Mostly Əsasən, Always Həmişə, Their own way Öz bildiyi kimi, Bots can be rude «Botlar kobud ola bilər», Chameleon Buqələmun.
- Personality levels: Sadə / Yüngül / Normal / Güclü / Şişirdilmiş. Announcer = Diktor. Roll the Dice = «Zər at».
- People archetypes keep the bite of pub slang (AWP manyakı, Əsəbi veteran, Lagçı, Qumbara spamçısı); Lurker, Rusher, Tryhard, Ninja, Leetspeak, Troll (Trol) as players say them.
- Spray template texts players say in English stay English: Nice try, Noob, One tap, GAME OVER; "YOUR TAG" = "SƏNİN TEQİN".

### From the servers/game helper
- quick actions (F4) = sürətli əmrlər
- Tour of Duty = kept English (no Azerbaijani CZ localization)
- KOS / kill on sight = görüldüyü yerdə vurulur; HUD "Vurulacaq: %s"
- Simon Says = Simon deyir (JB_SIMON_* start with "Simon deyir:")
- armory = cəbbəxana; control room = idarə otağı; vent = ventilyasiya; the ring = rinq
- medkit = tibbi çanta; bandage = sarğı; vest / helmet = jilet / dəbilqə
- extraction = evakuasiya; mystery box = sirli qutu; upgrade bench = təkmilləşdirmə dəzgahı
- perks: Möhkəm, Cəld əllər, İkiqat atəş, Sürətli dirilmə, Yüngül addımlar (tags MÖH CƏ İA SD YA)
- seconds in GMS values: "5 s"; decimals "1,5x", "0,5 s"
- vote kick / vote ban = səsvermə ilə kik / ban
- nominate = nominasiya etmək; rtv as verb "rtv etmək"
- shopkeeper = satıcı; power-ups: Tam təchizat, İkiqat pul, Bir zərbəyə öldürmə, Hava zərbəsi
- setting labels per coordinator: Friendly=Mehriban, Per human=Hər insana, Remove=Götür, Mostly=Əsasən, Their own way=Öz bildiyi kimi, Chameleon=Buqələmun, Pub server=Pablik server, LAN party=LAN-parti, Old-timers=Köhnə oyunçular
- server tabs: Ümumi baxış, Kim qoşula bilər, Sağlamlıq, Rotasiya və digərləri, Tamaşaçılar və demolar, Sayt, endirmələr və Discord, Xoş gəlmisiniz səhifəsi, Skinlər və modellər, İcma məzmunu, AI və səs
- visibility: Bu şəbəkə / Ünvanı olan hər kəs / Steam-də siyahıda; Direct = «Birbaşa»; Play with friends = «Dostlarla oyna»; Find servers = «Server tap»
- activity log "What people changed" = «Kim nə dəyişdi»; log lines past tense without subject ("Serveri başlatdı"); cmdWords as label + colon ("Xəritəni dəyişdi:")
- helper = köməkçi; take away access = girişi götürmək; claim (a server) = sahibliyi təsdiqləmək («Sahibliyi təsdiqlə», «Sahiblik təsdiqlənib», unclaim «Sahiblikdən imtina et»); supporter VIP = dəstəkçi VIP
- machine = maşın; public address = açıq ünvan; listen address = dinləmə ünvanı; start options = başlanğıc parametrləri; tick rate kept
- hidden server = gizli server; map knowledge = xəritə biliyi; area (nav) = sahə; place name = yer adı; hints = işarələr
- Wipe and rebuild = Sil və yenidən qur; Reinstall = Yenidən quraşdır; Repair = Təmir et; Daily restart = Gündəlik restart
- mirror kept ("mirror-dan"); webhook / token / route / Hostname / Path kept (Cloudflare names)
- CrossOver bottle = CrossOver bottle-ı; Applications folder = «Applications» qovluğu
- snippet = parça; library item = kitabxana elementi; data table = məlumat cədvəli (matches studio.json); Tick = «Tik»
- crash-prone module = çökməyə meyilli modul; fast downloads = sürətli endirmələr
- reserved slot = rezerv slot; abilities = bacarıqlar; double jump = ikiqat tullanma; grappling hook = qarmaq (hook); spawn gear = spawn təchizatı
- ban for good = həmişəlik ban; Owner (role) = Sahib; chat log = çat logu; star it out = «Ulduzla gizlət»; Don't send it = «Göndərmə»; Acc. = «Dəq.»

### From the tools/editor helper
- map marker = xəritə markeri (nişan is badge); map advice = xəritə tövsiyəsi; map kit = xəritə dəsti; snippet = snippet; Details = Təfərrüatlar; scope = əhatə
- studio text uses node names: Get/Set/Add (variable) «Al»/«Təyin et»/«Əlavə et», Call «Çağır», Make/Break (struct) «Yarat»/«Ayır», Find Marker «Marker tap», Set Field «Sahəni təyin et» (check vs nodes.json titles)
- exec pin Run «İşə sal», Then «Sonra»; Switch on X «Switch: X»; Set Timer by X «Taymer qur: X»; Call X «Çağır: X»; Collapse to Function «Funksiyaya yığ»; Context Sensitive «Kontekstə görə»; Cost (server) «Yük»
- Test run «Sınaq oyunu», Playtest «Test oyunu», Quick check «Tez yoxlama», Full check «Tam yoxlama», data table «məlumat cədvəli», My library «Kitabxanam», My mode «Mənim rejimim», Favorites «Seçilmişlər»
- Make it mine «Özümə götür»; Compile (toolbar) «Kompilyasiya»; Test run toolbar «Sınaq»; example Rifle Reward «Tüfəng mükafatı»
- Timeline key = açar (keyframe «açar kadr»), track = trek, lane = zolaq, tick = tik, Loop (repeat) «Təkrarla»; code loops «dövr» (For dövrü), laps «dövrə»
- type names: Trigger Volume «Trigger zonası», Objective Marker «Hədəf markeri», Sound Loop «Təkrarlanan səs», Handles «Handle-lar», Decal «Dekal», Array of «Massiv:», Map from «Lüğət, açar:» to «→»; cast As Creature «Məxluq kimi»
- nodeName get/set/make/break: «{{name}} al / təyin et / yarat / ayır»; Set Timer by Event «Hadisə ilə taymer qur»; Get Row «Sətri al», For Each Row «Hər sətir üçün», Get Cell «Xananı al»; For Loop/While Loop «For dövrəsi/While dövrəsi»; ease in/out «Yavaş başlanğıc/son»; examples: King of the Hill «Təpənin kralı», One in the Chamber «Lülədə bir güllə», The Quest Giver «Tapşırıq verən», Infection/Juggernaut/Gun Game Lite kept
- editor: Content browser «Məzmun brauzeri», Budget «Büdcə», Precache kept, creature guard «məxluq qoruyucusu», world brush kept, unit «vahid», NULL/CLIP kept, Gameplay (group/menu) «Oyun prosesi», Mode kits «Rejim dəstləri», Made for «Nə üçün», key set «düymə dəsti»
- Teach bots «Botlara öyrət» (busy «Botlara öyrədilir…»); remix «remiks»; leak line «sızma xətti»; core «nüvə»; map knowledge «xəritə biliyi»
- Content drawer «Məzmun çəkməcəsi»; Mine «Mənimkilər»; Downloaded «Endirilənlər»; prefab «prefab»; props «dekor»; cordon «kordon»
- dock «yerləşdir», float «sərbəst burax/qoy»; seal «bağlama» (sky/black seal «səma/qara bağlama»); menu View > Panels «Görünüş > Panellər»; entity definitions «entity təsvirləri»
- editor panels: Content «Məzmun», Inspect «İnspektor», Outline «Struktur», Gameplay «Oyun prosesi», Checks «Yoxlamalar», Project «Layihə», History «Tarixçə», Hints «İşarələr»; set off «işə salmaq» (Sets off «İşə saldıqları», Set off by «İşə salanlar»); frame (camera) «kadra sal»; Move to world «World-ə köçür»; Transform «Transformasiya»; texture across/down «üfüqi/şaquli», shift «sürüşmə», justify «düzləndir», texture lock «tekstur kilidi»; Texture tool «Tekstur aləti»; Hint tool «İşarə aləti»
- dir words as adverbs: yuxarı/aşağı/şərqə/qərbə/şimala/cənuba; Roll/Pitch/Yaw kept; wireframe «karkas»; orbit «fırlanmaq»; pane «görünüş»; leak «sızma», gap «boşluq», hole «dəlik»
- editor menus: Fayl, Redaktə, Brush, Görünüş, Seçim, Xəritə, Alətlər, Kömək; box-pick «çərçivə ilə seçmək»; Leave them (unsaved) «Saxlamadan keç»
- tool names: Box «Qutu», Entity «Entity», Hollow «İçini boşalt»; preview «önizləmə»; tags «teqlər»
- Carve «Oy (carve)» / in sentences «Oy»; Group/Ungroup «Qrupla/Qrupu ayır»; Tie to entity «Entity-yə bağla»; Snap to grid «Tora bağla»; keys cheat sheet «Düymələr cədvəli»
- toolbar tools: Seç, Köçür, Döndər, Miqyas, Təpə (vertex), Qutu, Clip, Entity, Tekstur, Ölç, İşarə; shapes: Silindr, Paz, Sünbül, Kürə, Tağ, Konus, Torus; Snap on/off «Bağlanma açıq/bağlı»
- toolsCommon: focus mode «Fokus rejimi», button «Fokus»; Go to «Keç»; sprite frame «kadr»; History & restore versions «əvvəlki versiya»; route «marşrut»
- nodes helper uses For/While Loop «For dövrü/While dövrü», Gate «Keçid», Do Once/Do N «Bir dəfə/N dəfə»; I guessed Print String «Mətni çap et» (check nodes.json)
- hint kinds: camp spot «Kemp nöqtəsi», sniper spot «Snayper nöqtəsi», hold point «Müdafiə nöqtəsi», jump «Tullanma», duck «Çömbəlmə», avoid zone «Qaçınma zonası», preferred route «Üstün marşrut»; map knowledge «xəritə biliyi» (coordinator)
- creatures: type «növ», tier «səviyyə», enraged «qəzəbli», aggression «aqressivlik», weight «çəki», mix «qarışıq», hunt/guard «Ov/Keşik», home range «ev ərazisi»; HL creature + template names kept (Headcrab, Hound, Gonarch, Brute, Runner, Assassin)

### From the Studio nodes helper
# az studio/nodes notes
- runs (intransitive) = "işə düşür"; "Runs this node." = «Bu düyünü işə salır.»
- example captions: "X prints what it gives to the server console." = "«X» düyünü verdiyi hər şeyi server konsoluna yazır." / "When a round starts, X runs." = "Raund başlayanda «X» işə düşür." / "... X is read and printed to the server console." = "... «X» oxunur və server konsoluna yazılır." / "When a player spawns" = "Oyunçu spawn olanda"
- "X: an entity (a thing in the map)." = "X: entity (xəritədəki obyekt)."; "X: a number." = "X: ədəd."; "yes or no" = "bəli və ya xeyr"; "text" = "mətn"; "a player" = "oyunçu"
- "Pick one: a, b." = "Birini seçin: a, b."; "On or off." = "Açıq və ya bağlı."; "A number from 0.1 to 60." = "0,1 ilə 60 arası ədəd." (5+ digits with dots: 100.000)
- "Runs when the answer is yes/no." = "Cavab «bəli»/«xeyr» olanda işə düşür."; "Yes when ..." = "... «bəli»."
- "The player. Optional." = "Oyunçu. İstəyə bağlı."; "Picked from this mode's own pieces." = "Bu rejimin öz hissələrindən seçilir."
- A name as the map/game knows it = "Xəritənin və ya oyunun tanıdığı ad (hərflər, rəqəmlər, _ . -)."
- pin types: Flow Axın, Number Ədəd, Yes/No Bəli/Xeyr, Text Mətn, Timer Taymer, Anything İstənilən, Color Rəng, Decal Dekal, Objective Marker Hədəf markeri, Component Komponent, Sound Loop Təkrarlanan səs, Trigger Volume Trigger zonası
- titles: Player Spawned «Oyunçu spawn oldu», Player Joined/Left «Oyunçu qoşuldu/çıxdı», Player Used «Oyunçu düyməni basdı», Player Touched «Oyunçu trigger-ə girdi», Is Valid «Etibarlıdırmı?», Is Team «Komandadadırmı?», Count Alive «Sağ qalanların sayı», Compare «Müqayisə et», Math «Riyaziyyat», Not «Deyil», And / Or «Və / Və ya», Countdown «Geri sayım», Stop Timers «Taymerləri dayandır», Strip Weapons «Silahları al», Get/Set Variable «Dəyişəni al / təyin et», Add To Variable «Dəyişənə əlavə et»
- pins: Attacker Hücum edən, Victim Qurban, Killer Öldürən, Damage Zərər, Amount Miqdar, Min/Max Min/Maks, Every (s) Aralıq (s), Times Dəfə, Where (HUD) Yer, Spare bullets Ehtiyat patron, Type/Kind Növ
- words: barricade barrikada, checkpoint checkpoint, meeting yığıncaq, Ejected Çıxarılan, crate/container yeşik, supply drop təchizat qutusu, extract evakuasiya
- forward refs: Get Transform «Transformu al», Player About To Be Hurt «Oyunçu zərər almaq üzrədir», Switch To Weapon «Silaha keç», Select «Seç», Players In Radius «Radiusdakı oyunçular», Find Entities «Entity-ləri tap», Entities In Radius «Radiusdakı entity-lər», Arrays > For Each «Massivlər > Hər biri üçün», Make Color «Rəng yarat», For Each Creature «Hər məxluq üçün»
- spawn pins: At entity «Entity-də», At position «Mövqedə», Local offset «Lokal sürüşmə (irəli, sağa, yuxarı)», Rotation «Fırlanma (pitch, yaw, roll)», Rotation offset «Fırlanma sürüşməsi», Velocity «Sürət vektoru», Scale «Miqyas», Spawned «Yarandı», Failed «Alınmadı», Success «Uğurlu», Moved «Yeri dəyişdi», Failure reason «Uğursuzluq səbəbi», Face the way... «Entity-nin baxdığı tərəfə çevril»; blocked choices «Həmişə yarat, toqquşmaya baxma / Yaxında yer axtar, amma həmişə yarat / Yaxında yer axtar, yenə doludursa yaratma / Yer doludursa yaratma / Hər N saniyədən bir, ən çox M dəfə yenidən cəhd et»
- loops: Break (in) «Dövrü dayandır», Index «İndeks», Only these «Yalnız bunlar», Who «Kim», Which (by) «Necə», Found «Tapıldı», None «Heç kim»(players)/«Heç nə»
- Score (frags) «Xal», Tier «Səviyyə», Pay «Mükafat», Gravity «Qravitasiya», Glow «Parıltı», Item (game) «Əşya», Hit Position «Dəymə mövqeyi», Hit zone «Dəymə zonası», Hit where «Harasına dəydi», Direction «İstiqamət»
- Get Entity Transform «Entity transformunu al», Remove Weapon «Silahı sil», Play Sound «Səs oxut», Play Sound 2D «2D səs oxut», Set Setting «Ayarı təyin et», Use Entity «Entity-ni işlət», Menu «Menyu», Chat Message «Çat mesajı», Progress Bar «İrəliləyiş zolağı»
- modifier = əmsal (Set Player Modifier «Oyunçu əmsalını təyin et», Times (mult) «Əmsal»); pickup = bonus («Bonus burax», «Bonus götürüldü»); perks: Möhkəm, Cəld əllər, Double tap, Tez dirilmə, Yüngül ayaqlar; percent "+50%"
- knocked down: Knocked Down On «Yıxılmanı aç», Is Knocked Down «Yerdədirmi?», Knock Down «Yerə yıx», Get Up «Ayağa qaldır», Bleed Out In «Qan itirib ölməyə qalan vaxt»; Down «Yerdə»
- BR: squad «dəstə» (Squad Lobby «Dəstə lobbisi», Squad Size «Dəstə ölçüsü»), Drop In «Havadan endir», Landed «Yerə endi», Match HUD «Matç HUD-u», Kill Feed Line «Kill feed sətri», rarity «nadirlik», vest «jilet», helmet «dəbilqə», healing items «müalicə əşyaları» (Bint, Medkit, İçəcək)
- waves: Round Table On/Off «Raund cədvəlini aç/bağla», boss «boss», pack «sürü», stand-ins «əvəzedici modellər», Alive Cap «Eyni anda məxluq limiti», "X times" multiplier = «X əmsalı»; turret «turel» (kit «turel dəsti»)
- NPC: Say «De», Say and Choose «Danış və seçdir», Line «Replika», Reply «Cavab», Speaker «Danışan», interactable «interaktiv obyekt», prompt «Göstəriş»; projectile pins On Hit «Dəyəndə», On Expired «Vaxtı bitəndə», Owner «Sahib», Bounces «Sıçrama sayı», Falloff «Məsafə ilə zəifləmə»
- By: reviver «Qaldıran», knocker «Yıxan»; help "By: a player." «Kim tərəfindən: oyunçu.»
- world getters/setters: getter = setting name (Qravitasiya, Sürtünmə, Maks sürət, Raund vaxtı, Dondurma vaxtı, Alış vaxtı, Öz komandasına atəş, Komanda balansı, Komanda limiti, Başlanğıc pul, C4 taymeri, Yıxılma zərəri, Ayaq səsləri, Ümumi səsli çat, Vaxt limiti, Qələbə limiti, Frag limiti); setter = accusative + «təyin et» (Qravitasiyanı təyin et)
- Run Server/AMX Command «Server əmrini / AMX əmrini icra et», Ran «İcra olundu», Change Map «Xəritəni dəyiş», Restart Round «Raundu yenidən başlat», Get Setting «Ayarı al»
- player: Is Admin/VIP/Spectator/Supporter «Admindirmi? / VIP-dirmi? / Tamaşaçıdırmı? / Dəstəkçidirmi?», Has X «X varmı?», X Of «Oyunçunun X-i», Player By X «X-ə görə oyunçu», Set Transform «Transformu təyin et», Position «Mövqe», On ground «Ayağı yerdə», Ducking «Çöməlib», magazine «daraq», Spare «Ehtiyat», Set Kills «Frag təyin et», Kick «Kik et», Mute Voice «Səsini bağla (mute)», Gag Chat «Çatını bağla (gag)», Slap «Slap et», God mode / Noclip kept
- entities: Remove Entity «Entity-ni sil», Set Entity Position/Rotation/Visibility «Entity mövqeyini/fırlanmasını/görünməsini təyin et», Spawn Prop «Prop yarat», Collision «Toqquşma», Solid «Bərk»
- fx: Objective Marker «Hədəf markeri», Remove Marker «Markeri sil», Play Sound at Location «Mövqedə 3D səs oxut», old «Mövqedə səs oxut (köhnə)», Status Icon «Status ikonu», Set On Fire «Yandır», Put Out Fire «Yanğını söndür», Bury/Unbury «Basdır / Basdırılandan çıxart», Swap Places «Yerlərini dəyiş», Set Camera «Kameranı təyin et», View From «Kamera baxışı», Return View «Baxışı qaytar» (assumed), Third/First person «Üçüncü/Birinci şəxs»
- casts: As X «X kimi» (Oyunçu kimi, Məxluq kimi), help "Casting:" = "Cast:"; pins "Runs when it is one / isn't one" «Entity bu növdəndirsə / bu növdən deyilsə işə düşür.»; Kind Of «Entity növü», Component Kind Of «Komponent növü», Switch on Enum «Enum-a görə switch» (assumed title)
- plugins: Call Plugin Function «Plagin funksiyasını çağır», Fire Custom Event «Xüsusi hadisə göndər», On Custom Event «Xüsusi hadisə gələndə»
- bots: «Botlar: X» lowercase after colon (faza, alış etməsin, dostlar, etiket, qat seçimi, məxluqlarla vuruş, məqsəd, məqsədləri sil, təklif); Personality influence «Xarakter təsiri»; tag «etiket»; goal «məqsəd» (Target = «Hədəf»)
- downed (components, revive) vs knocked down: Is Downed «Yerdə yatırmı?», Make Downed «Dirilməyə qədər yerə sal», Player Revived «Oyunçu dirildi», Revived by «Dirildən», Downed Player Out «Yerdəki oyunçu oyundan çıxdı», Revive Pay «Diriltmə mükafatı»
- bot: Bot Go To/Hold/Follow/Free «Botu göndər / Botu saxla / Bota izlət / Botu sərbəst burax», Bot Nature «Botun təbiəti», Bot Trait «Botun xüsusiyyəti»
- damage: Player About To Be Hurt example "Oyunçu zərər almaq üzrə olanda «X» işə düşür.", Block/Scale/Set Damage «Zərəri blokla / miqyasla / təyin et»; squad FF «Dəstə daxilində atəş»; round clock «Raund saatı»; Details panel «Təfərrüatlar» (check studio.json)
- Player Spawned = «Oyunçu spawn oldu» (studio.json canvas.start too; runs at every round start, so not «respawn»); prose 'Oyunçu spawn olanda'; Sprite type = «Sprayt» (spraytlar), Sound Loop = «Təkrarlanan səs» (as studio.json typePicker)
- flow: Sequence «Ardıcıllıq» (Then N «Sonra N»), Do Once «Bir dəfə», Do N «N dəfə», Gate «Keçid» (Enter «Giriş», Open «Aç», Close «Bağla», Toggle «Aç/bağla»), Flip Flop kept, For Loop «For dövrü», While Loop «While dövrü», For Each «Hər biri üçün», Loop Body «Dövr gövdəsi», First/Last «Birinci/Sonuncu», Completed «Tamamlandı», Holds «Tərkib» ("the type set in Holds" = «Tərkib» ayarında seçilən tip), Item (array) «Element», Switch on Number/Text/Enum «Ədədə/Mətnə/Enum-a görə switch», Selection «Seçim», Default «Standart», Cases «Hallar», If Valid «Etibarlıdırsa» (pins «Etibarlıdır/Etibarlı deyil»), Retriggerable Delay «Yenidən başlanan gecikmə», Set Timer by Function/Event «Funksiya/Hadisə ilə taymer qur», Looping «Təkrarlanan», Custom Event «Xüsusi hadisə», Call Custom Event «Xüsusi hadisəni çağır», Call «Çağır», Call Pure «Pure çağırış», Macro Entry/Exit «Makros girişi/çıxışı»
- creatures: Creature Go To/Attack/Hold/Resume AI/Flee To «Məxluqu göndər / Məxluqu hücuma göndər / Məxluqu saxla / Məxluqu öz AI-ına qaytar / Məxluqu qaçır», Creature State «Məxluqun vəziyyəti», Creature Idle «Məxluq hərəkətsizdir»
- tables: Get Row/Cell «Sətri al / Xananı al», For Each Row «Hər sətir üçün», Find Rows «Sətirləri tap», Key «Açar», Row/Column «Sətir/Sütun»; timeline pins Oxut / Əvvəldən oxut / Dayandır / Tərsinə oxut / Sondan tərsinə oxut / Yeni vaxtı təyin et / Yeniləmə / Bitdi; curves as studio.json (Xətti, Sabit (pillə), Yavaş başlanğıc...)
- math: Math Function «Riyazi funksiya», Round «Yuvarlaqlaşdır», Clamp «Hüdudla», Lerp kept, In Range «Aralıqdadırmı?», Append «Mətni birləşdir», Format Text «Mətni formatla», To Text «Mətnə çevir», Make/Break Vector «Vektor yarat / Vektoru ayır», Direction (node) «Aradakı istiqamət», Normalize «Normallaşdır», Print String «Mətni yazdır», Select «Seç», Equal «Bərabərdir»
- array nodes name the array: Massivə əlavə et / Massivə daxil et / Massivdən elementi sil / Massivdən indeksə görə sil / Massiv elementini təyin et / Massivi təmizlə / qarışdır / sırala / Massivdən al / Massivin uzunluğu / Massivdə varmı? / Massivdə tap / Massivdən təsadüfi element; Make Array «Massiv yarat»
- map collection = «lüğət»: Lüğətə əlavə et / Lüğətdən sil / Lüğəti təmizlə / Lüğətdə tap / Lüğətdə varmı? / Lüğətin uzunluğu / açarları / dəyərləri
- struct: Make/Break Struct «Struktur yarat / Strukturu ayır», Make/Break Transform «Transform yarat / Transformu ayır», Field «Sahə»; Reroute «Yönləndirmə nöqtəsi»; Direction To «Hədəfə istiqamət», Distance Between «Aradakı məsafə»
- engine: Hide HUD Parts «HUD hissələrini gizlət», FOV «Görmə bucağını təyin et», Flashlight «Fənər», Night Vision «Gecə görmə», Silent Footsteps «Səssiz addımlar», Scoreboard Tag «Hesab cədvəli nişanı», Force Spectate «Məcburi izləmə», "Back to normal on death/respawn" «Ölüm/respawn-da normala qayıt»
- Player Used (func_button) renamed «Oyunçu xəritədəki düyməni basdı»; Player Pressed Button «Oyunçu oyun düyməsini basdı»; titles fixed by studio.json limits.*: Aim Point «Nişan nöqtəsi», On Tick «Hər tikdə», Player Command «Oyunçu əmri», Top Players «Ən yaxşı oyunçular»; Trigger Volume «Trigger zonası»
- input: Is Holding Button «Düyməni basılı saxlayırmı?», buttons Hücum (atəş) / Hücum 2 (sağ klik) / İstifadə (E) / Tullan / Çömbəl / Yenidən doldur / Yeriş (Shift) / İrəli / Geri / Sola / Sağa; Tell Player To Bind «Oyunçuya bind göstər»; Include bots «Botlar da daxil»
- cooldown «gözləmə vaxtı»: Start/Reset Cooldown «Gözləmə vaxtını başlat/sıfırla», Is Ready «Hazırdırmı?», Cooldown Time Left «Qalan gözləmə vaxtı», Ability «Bacarıq», For (scope) «Kim üçün»
- Picked Up «Götürdü», Dropped «Yerə atdı», Infinite Ammo «Sonsuz patron», Fire Rate «Atəş tempi», Recoil «Geri təpmə», Reset on death «Ölümdə sıfırla», Multiplier «Əmsal»; saves: Saved Text «Saxlanmış mətn», Save Text «Mətni saxla», Server Value «Server dəyəri»; Play Soundtrack «Saundtrek oxut», Loop (repeat) «Təkrarla»; code loops «dövr» (For dövrü), laps «dövrə»
- bones: Get Bone/Attachment Position «Sümüyün / Bağlantı nöqtəsinin mövqeyini al»; collision: Players Pass Through Each Other «Oyunçular bir-birinin içindən keçsin», Set Entity Collision/Size «Entity toqquşmasını/ölçüsünü təyin et», Done (bool) «Edildi», Pass-through «Keçilən»; Limits group «Limitlər»
- trigger volume: Spawn/Remove Trigger Volume «Trigger zonası yarat / Trigger zonasını sil», Begin/End Overlap «Zonaya girdi / Zonadan çıxdı», Is Overlapping «Zonadadırmı?», Volume (pin) «Zona», Shape «Forma» (Qutu/Kürə), Who counts «Kim sayılır»
- Entity Touched «Entity toxundu», Bullet Hit «Güllə dəydi», Shooter «Atan», Bots Avoid Area «Botlar sahədən qaçsın», Bots Stop Avoiding «Botlar qaçmağı dayandırsın», Player Landed «Oyunçu yerə düşdü», Deal Damage «Zərər vur» (kinds Ümumi, Güllə, Kəsik (bıçaq), Yanıq, Partlayış, Yıxılma, Elektrik zərbəsi, Əzilmə, Zəhər, Donma), Get/Set Entity Property «Entity xüsusiyyətini al/təyin et», Big HUD Text «Böyük HUD mətni», Colored Chat «Rəngli çat», Push «İtələ», Jump Rules «Tullanma qaydaları», Grenade Thrown/Exploded «Qumbara atıldı/partladı», Set Grenade Fuse «Qumbaranın fitilini təyin et» (forward ref)
- Set Grenade Fuse «Qumbaranın fitilini təyin et», Play Animation «Animasiya oxut» (sequence kept), Attach To «Bərkit», Detach «Bağlantını aç», Parent «Valideyn», Offset «Sürüşmə», On Map Entity Fired «Xəritə entity-si işə düşdü» (Activator «Aktivləşdirən», Caller «Çağıran»), Remove Map Objectives «Xəritə hədəflərini sil», Map Type «Xəritənin tipi», Weapon Switched «Silah dəyişdi», Voice Rules «Səsli çat qaydaları», Voice Override «Səs istisnası», Play Radio «Radio oxut» (lines English; "Announcer:" = «Diktor:»), In Map Zone «Xəritə zonasındadırmı?», Entered/Left Map Zone «Xəritə zonasına girdi / zonasından çıxdı», Show Info Window «İnfo pəncərəsini göstər», NPC Move To / Follow Path / Stop «NPC-ni göndər / NPC-ni yolla apar / NPC-ni dayandır», Arrived «Çatdı», Round End Rules «Raund bitmə qaydaları», Has Admin Flag «Admin bayrağı varmı?», Start Vote «Səsvermə başlat», Tie «Bərabərlik», No votes «Səs yoxdur», Vote Count «Səs sayı» (forward)
- sound: Play Sound 2D «2D səs oxut», Play Sound at Location «Mövqedə 3D səs oxut», Play Sound on Entity «Entity-də səs oxut», Loop Sound «Səsi dövrə ilə oxut», Stop Sound «Səsi dayandır», Handle «Tutacaq», Pitch (sound) «Ton», Volume (sound) «Səs səviyyəsi», Heard «Eşidilmə», Channel «Kanal»
- hostage Follow/Stop «Girov izləsin / Girov dayansın», Leader «Lider», Add/Remove Bots «Bot əlavə et / Botları çıxar», Beam Between Entities «Entity-lər arasında şüa», Icon Over Player «Oyunçunun üstündə ikon», Viewer «Baxan», Sprite At «Mövqedə sprayt», Tracer «Trasser», Radar Blip «Radarda nöqtə», Show Team Score «Komanda hesabını göstər», Set Weather «Havanı təyin et» (Clear «Açıq hava»), Set Fog «Duman təyin et», Dynamic Light «Dinamik işıq», Place Decal «Dekal qoy», Break Into Gibs «Qırıntılara ayır», Beam Ring «Şüa halqası», Spawn Entity «Entity yarat», Class «Sinif»
- spatial: Players/Entities In Radius «Radiusdakı oyunçular/entity-lər», Nearest Player/Entity «Ən yaxın oyunçu/entity», Line of Sight «Görüş xətti» (Clear «Görüş açıq»), Around point/entity «Nöqtə/Entity ətrafında», Spawn Weapon On Ground «Yerə silah qoy»
- random/math: Random Chance «Təsadüfi şans», Random Bool «Təsadüfi bəli/xeyr», Weighted Random Pick «Çəkili təsadüfi seçim», Map Range «Aralığı köçür» (In/Out Min/Max «Giriş/Çıxış min/maks»), Degrees/Radians «Dərəcə / Radian», Nearly Equal «Təxminən bərabərdirmi?», Tolerance «Dözümlülük»; Dot/Cross «Skalyar hasil / Vektor hasili»
- text: Split «Mətni böl», Replace «Mətni əvəz et», Substring «Alt sətir», Upper/Lower Case «Böyük/Kiçik hərflər», Trim «Mətnin kənarlarını təmizlə», Starts/Ends With «Bununla başlayırmı?/bitirmi?», Join Array «Massivi birləşdir», Format Time/Number «Vaxtı/Ədədi formatla», Separator «Ayırıcı»
- arrays: Sum «Cəm», Array Min/Max «Massivin minimumu/maksimumu», Average «Orta qiymət», Reverse «Massivi tərs çevir», Slice «Massivdən dilim al»; vectors: Rotate Vector «Vektoru fırlat», To Local/World Space «Lokal fəzaya / Dünya fəzasına»
- relative/aim: Relative Position Of «Nisbi mövqe», Angle To «Bucaq fərqi», Is In Front/Behind «Qarşıdadırmı? / Arxadadırmı?», Eye Position «Göz mövqeyi», Aim Direction «Nişan istiqaməti», Aim Point «Nişan nöqtəsi», Multi Gate kept (Out N «Çıxış N»), Do Once Per Player «Hər oyunçu üçün bir dəfə», Toggle Variable «Dəyişəni çevir», On Tick «Hər tikdə», debug draw «Debug xətti/qutusu/nöqtəsi çək», Log Line «Log sətri», Bitwise «Bit əməlləri», Find Free Spot Near «Yaxında boş yer tap», Player Language «Oyunçunun dili»
- color: Color «Rəng», Make/Break Color «Rəng yarat / Rəngi ayır», Blend Colors «Rəngləri qarışdır», Color From Hue «Çalardan rəng» (Hue/Saturation/Brightness «Çalar/Doyğunluq/Parlaqlıq»), Alpha «Alfa»; assets Model/Sprayt/Səs/Dekal, File Name Of «Faylın adı»
- Playtest = «Test oyunu», Test run = «sınaq oyunu» (glossary)

### Settled by the validation (2026-12)
- cover (in a fight) = sipər ("sipərin arxasına keçmək", «Sipər» label); never «sığınacaq» (= shelter/bunker).
- falling from a height = düşmək / düşmə ("Botların düşdüyü yerlər", "{{count}} düşmə", fall damage «Düşmə zərəri», fall death «hündürdən düşmə"); yıxılmaq only for a knock-down (yerə yıxıldı).
- shoot through walls = divarı deşib vurmaq (wallbang); fly through walls = divarlardan keçib uçmaq (never «divarların içindən»).
- takes effect = işləyir / tətbiq olunur ("növbəti xəritədən işləyir"); never «qüvvəyə minir» (laws).
- overview (the top-down map picture) = radar şəkli in sentences, «Radar yarat / Radarı quraşdır» on buttons; «overview rejimi» and «overview düyməsi» only for the spectator mode/key.
- dedicated server = ayrıca server ("(dedicated)" once on first mention); host as a person = server sahibi / oyunu açan; host as a verb = server açmaq.
- nav area = zona everywhere, Nav fixer too («Zona çək», «Nav zonası {{id}}»).
- recording (simulator replay file) = qeyd / oyun qeydi («Qeydi aç…»); never «yazı».
- copy (noun) = nüsxə (Duplicate = «Nüsxəsini çıxar»); Save as = «Fərqli saxla»; Save / Saved / without saving = «Yadda saxla» / «Yadda saxlanıldı» / «yadda saxlamadan».
- Made for (map's modes) = «Hazırlandığı rejimlər» / " (hazırlandığı rejim)" (never «Nə üçün» = why).
- Timeline key = «açar kadr» (keyframe).
- too many = həddən artıq çox (never «çox çoxdur»); keeps failing = "yenə alınmasa".
- Leave it empty for none = "X istəmirsinizsə, boş qoyun" (never «X-siz üçün»).
- up to {{max}} = "ən çoxu {{max}}" (no case ending on a number placeholder); with «…» names put the ending on a helper noun («X» düyməsini basın, «Tarixçə» bölməsində).
- Get (free community content) = «Endir» / «Hamısını endir» («Al» reads "buy"); Featured = «Tövsiyə olunur».
- lives (Last Stand, Deathrun) = həyat ("Həyat: %d"); can stays HP.
- Friday night = Cümə gecəsi («Cümə axşamı» is Thursday).
- people/personality words: show-off «Lovğa», goofy «dəli-dolu», nade thrower «Qumbaraçı» («qumbaraatan» is the launcher), objective player «Bomba-girov oyunçusu», girlfriend «sevgili», villain «cani».
- creature category Machine = «Mexanizm»; Wildlife = «Vəhşi heyvanlar».
- hold an angle = bucaq tutmaq; panic = panikaya düşmək; loot = qənimət in game too.
- Acc. (accuracy column) = «Dəqiq.» («Dəq.» is minutes).
- Studio nodes: tolerance «Yol verilən fərq», multiplier «əmsal» ("əmsala vurur", "×"), health kit «Tibbi çanta», HUD cross «Tibbi xaç», map cycle «xəritə rotasiyası», hold USE «USE düyməsini basılı saxlamaq», Strip Weapons «Silahları əlindən al», perk names as the game's CP_PK_*.

## Tools graduation batch (1.2: Studio checks, compiler help, drafts, quit dialog)

| English | Azerbaijani | Notes |
|---|---|---|
| Unsaved changes / Don't save | Yadda saxlanılmamış dəyişikliklər / Saxlama | "Yadda saxlanılmamış dəyişikliklər var: {{what}}."; Quit/Update/Restart without saving = Saxlamadan çıx / yenilə / yenidən başlat |
| recovery copy / draft | bərpa surəti / qaralama | Recover «Bərpa et» (busy «Bərpa olunur…»), Discard «Sil», Untitled «Adsız» |
| bad or repeated id | id-si səhvdir və ya təkrarlanır | |
| orphaned | yetim qalıb | |
| run-time error | icra xətası | |
| deprecated | köhnəlib (deprecated) | tag = teq (teqli, teqsiz); declaration = elan, defined = təyin olunub; indentation = abzas |
| stock maps | oyunun öz xəritələri / standart xəritələr | |
| *.what.theFunction... | Funksiya / Makros / Xüsusi hadisə / Struktur | '{{what}} «{{name}}»: ...' |
| gen.what.* | "model faylı (…)", counts "model və sprayt", "səs" | fit "{{label}}: {{what}} olmalıdır" and "{{count}} {{what}} yükləyir" |
| wave N / row N | Dalğa {{from}}, Dalğalar {{from}}-{{to}}, sətir {{row}} | no ordinal suffix on placeholders |
