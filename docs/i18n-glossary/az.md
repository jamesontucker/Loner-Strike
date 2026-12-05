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
| freeze time | dondurma vaxtı (freeze time) | `mp_freezetime` |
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

(Terms settled during the work go here, one line each.)
