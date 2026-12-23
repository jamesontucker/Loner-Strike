# Glossary: Turkish (tr)

AMX Mod X code `tr`. Readers are Turkish CS 1.6 / CZ players: the net kafe generation and
today's public server, mix and clan players. Turkish CS keeps a lot of English (bot, HS,
kick, ban, rush, eco, clutch, frag, spawn) next to its own words (harita, sunucu, raunt,
takım, kampçı, tarama). Write what they type in chat and on forums, not a dictionary.

## Tone

- **sen**, informal and direct ("Haritayı seç", "Oyunu aç"), never "siz" or "lütfen ...
  ediniz". Loner-Strike talks like a teammate.
- **Buttons and menu items: bare imperative** (Kaydet, İptal, Kur, Başlat, Harita değiştir),
  like Windows and Steam in Turkish. Instructions in sentences: imperative sen.
- **Busy labels**: passive progressive + "…": Kaydediliyor…, Yükleniyor…, Kuruluyor…,
  Okunuyor…, Gönderiliyor…
- **Errors**: "... yapılamadı" / "...-amadık" ("Uygulamaya ulaşılamadı.", "Dosya eklenemedi.").
- **Placeholders and suffixes (vowel harmony)**: never glue a suffix to `{{name}}`; we can't
  know its last vowel. Either rephrase so the placeholder needs no suffix ("{{name}} adlı
  harita", "Harita: {{map}}", "{{game}} için" works because "için" is a separate word) or,
  for numbers, keep them in front of a noun ("{{count}} bot", "{{n}} dk"). Never "{{map}}'de".
- **Plurals**: Turkish has only `_other` (CLDR). A noun after a number stays singular:
  "3 bot", "5 harita", "10 raunt" (never "3 botlar"). Ordinals: `_ordinal_other` only, written
  with a dot ("her {{count}}. dalga").
- **Typography**: double quotes "…", decimal comma (1,5), thousands with a dot (16.000), but
  keep `$16,000` where it's the game's own money. No space before : ? ! Turkish letters
  always (ı İ ş ğ ç ö ü); capital of "i" is "İ".
- **Units**: KB, MB, GB, ms, sn (seconds), dk (minutes), sa (hours), g (days, in compact
  spots); "{{n}} sa önce".
- Length: Turkish runs ~20-30% longer; keep tabs, sidebar items and buttons to the shortest
  common word.
- **UI names inside sentences** (pages, tabs, buttons, settings, options, pins): in double quotes,
  the suffix after the closing quote ("Ayarlar"da, "Kur"a bas, "Hepsi"ni seç) or on a helper noun
  ("Onar" düğmesine tıkla, "Demo kaydet" ayarını aç, "Kimler girebilir" sekmesinde, "Yok"
  seçeneği). Never a bare name with an apostrophe (Ayarlar'da, Kur'a, Şimdi güncelle'ye): a
  common Turkish word takes no apostrophe, and a bare imperative reads as a command to the user.
  Paths: "Ayarlar › Yardım", "Araçlar › Topluluk" bölümünde. Short buttons and links use a helper
  noun without quotes (Modlar sayfasını aç, Sesler sayfasından açıp kapat, Modum panelini katla).
  The Community page declines as a common noun: topluluğa ekle, topluluktan kuruldu, toplulukta
  görünür. Button = "düğme" ("düğmesine bas"), not "buton".
- **Things, not people**: "another one" = başkası / başka bir X, never "başka biri" (someone else);
  "X's own" = X'in kendi Y'si (oyunun kendi sesi, türün kendi ayarı), never "kendisi" (itself).
- **Busy / done**: Working… = İşleniyor… (not Çalışıyor…, which reads "it's running"); Done. =
  Bitti. (not Tamam., which is "OK"); putting back = geri konuluyor / geri yükleniyor (restore).
- **Lost track of X**: "X'in izini kaybettik." (İndirmenin izini kaybettik.), never "takip
  edilemedi".
- **Game and OS menus** keep the names the user sees: CS 1.6 has no Turkish UI ("New Game",
  "Find Servers"); Windows/macOS in Turkish ("Ağ ve İnternet", "İzin Ver", "Çöp Sepeti").

## Gameplay terms

| English | Turkish | Notes |
|---|---|---|
| round | raunt | "raunt" (raundu, raunda); "el" only in chat-like lines ("bu eli aldık") |
| match | maç | |
| map | harita | map names never translated |
| game mode / mode | oyun modu / mod | |
| bot / bots | bot / botlar | |
| bomb | bomba (C4 only) | "bombayı kurmak" (plant); never for a grenade |
| defuse | bombayı çözmek (defuse) | defuse kit = defuse kiti |
| bomb site | A / B bölgesi | "A bölgesi", players say "A'ya" |
| hostage | rehine | rescue = kurtarmak |
| team | takım | |
| Terrorist / T | Terörist / T | |
| Counter-Terrorist / CT | Anti-Terörist / CT | short form CT everywhere |
| frag | frag | |
| kill | öldürme (stats), leş (chat-like) | "kill" in compact labels is fine |
| death | ölüm | |
| headshot | HS / kafa | "headshot (HS)" in explanations |
| spawn / respawn | spawn / respawn | spawn point = spawn noktası; respawn: noun "respawn", intransitive "respawn olmak" (Respawn ol, respawn oldun, respawn olunca), transitive "respawn etmek" (Ölüleri respawn et, node "Respawn et", busy "Respawn ediliyor…"); respawn delay = respawn gecikmesi. Never "doğur" (give birth) or "yeniden doğ" |
| buy / buy menu | satın al / satın alma menüsü | |
| freeze time | donma süresi (freeze time) | |
| knife | bıçak | knife round = bıçak raundu |
| AWP, Scout, Deagle, AK, M4 | same | weapon names as the game shows |
| grenade / HE grenade | el bombası / HE bombası | flash = flaş, smoke = sis bombası; grenades = el bombaları; "bomba" alone is the C4 |
| bullet (hit, impact) / ammo | kurşun / mermi | bullets that hit = kurşun (Kurşun isabet etti, kurşun delikleri); ammo counts = mermi (yedek mermi); tracers = mermi izleri; projectile (Studio) = mermi |
| primaries | birincil silahlar | |
| friendly fire | dost ateşi (FF) | |
| bunnyhop / bhop | bunny hop / bhop | |
| spray (logo) | spray | spraying bullets = tarama / taramak |
| clutch, eco, rush, camp | clutch, eko, rush, kamp | camper = kampçı, "kamp yapmak" |
| AFK, ping, lag | AFK, ping, lag | |
| scoreboard | skor tablosu | |
| clan tag | klan tagı | |
| warmup | ısınma | |
| half-time / overtime | devre arası / uzatma | |
| side | taraf | |
| draw | berabere / beraberlik | |
| captain | kaptan | |
| ready / not ready | hazır / hazır değil | commands like `/ready` kept |
| scrim / mix | scrim / mix | |
| pub server | public sunucu / pub | |
| God mode | god mode (ölümsüzlük) | |
| noclip | noclip | |
| wallhack, aimbot, spinbot, triggerbot | wallhack (WH), aimbot, spinbot, triggerbot | |
| hacker / cheater | hileci | "hile" = cheat |
| teabag | teabag | |
| tilt | tilt olmak | |
| callouts | callout'lar (bölge isimleri) | |
| rock the vote / rtv | harita oylaması (rtv) | keep `rtv`, `rtm` |
| nominate | aday göstermek | |
| demo (.dem) | demo | |
| kill feed | kill feed | |
| difficulty | zorluk | Kolay, Normal, Zor, Uzman |
| personality | kişilik | |
| regular (bot/player) | müdavim | a bot that keeps coming back |
| radio commands | telsiz komutları | |

## App terms

| English | Turkish | Notes |
|---|---|---|
| app | uygulama | |
| game | oyun | |
| Play (page/button) | Oyna | |
| server | sunucu | |
| dedicated server | dedicated sunucu | |
| host / hosting | sunucu açmak / host etmek | "a game you host" = senin açtığın oyun |
| setup / set up | kurulum / kurmak | "Run full setup" = Tam kurulumu çalıştır |
| install / reinstall | kur / yeniden kur | not "yükle" (that's upload); updates going in = "güncellemeler kuruluyor" |
| mods | modlar | page name "Modlar" |
| add-ons | eklentiler | page name "Eklentiler" |
| plugin | plugin | AMXX plugin; "eklenti" is taken by add-ons |
| Rules (page) | Kurallar | match settings |
| Fun & effects | Eğlence ve efektler; sidebar "Eğlence" | |
| settings | ayarlar | page name "Ayarlar" |
| preset | hazır ayar | |
| admin | admin | roles: Sahip, Admin, Moderatör, VIP |
| moderation | moderasyon | page name "Moderasyon" |
| ban / kick / mute | banla / kickle / sustur; noun ban, kick, susturma | |
| slay / slap | slay (öldür) / slap (tokat) | |
| map rotation | harita döngüsü | |
| Tools | Araçlar | page name |
| editor | editör | |
| Studio / Game Mode Studio | Stüdyo / Oyun Modu Stüdyosu | translated 2026-12-03 (feature-names.md); proper name, suffix after an apostrophe: Oyun Modu Stüdyosu'nda / 'nu / 'na, Stüdyo'da; Creature Studio = Yaratık Stüdyosu, Plugin Studio = Plugin Stüdyosu |
| built in | yerleşik | never "dahili" or "hazır" |
| docs | dokümanlar | |
| bot −/+ buttons | Bir bot çıkar / Bir bot ekle | |
| star it out / don't send (swear filter) | Yıldızla / Gönderme | "Gönderme" blocks the message ("mesajın tamamını engeller"), never "mesajı atar" |
| revoke (access) | yetkiyi al | "Geri al" is Undo only |
| Game Mode Menu | Mod Menüsü (F3) | translated since 2026-12-02 (PC check), in game and app; suffixes after an apostrophe: Mod Menüsü'nü / 'ne / 'nün |
| nav / nav file | nav / .nav dosyası | |
| learn (a map) | öğrenmek | Re-learn = Yeniden öğren |
| waypoint | waypoint | |
| build / compile | derlemek | "didn't build" = derlenmedi |
| Repair | Onar | |
| Get more | Daha fazlası | page name |
| Skins & models | Skinler ve modeller | |
| player model | oyuncu modeli | |
| sound pack | ses paketi | |
| pack (maps) | paket | |
| favorite | favori | |
| hidden | gizli | |
| Community | Topluluk | page name |
| backup / restore | yedek / geri yükle | |
| defaults | varsayılanlar | "Restore defaults" = Varsayılanlara dön |
| phone / phone panel | telefon / telefon paneli | |
| QR code | QR kod | |
| token | token | |
| port | port | |
| router | modem (router) | Turkish homes call it modem |
| firewall | güvenlik duvarı | |
| Find servers | Sunucu bul | |
| player slots | slot | |
| upload / download | yükle / indir | |
| update | güncelleme / güncelle | |
| next map | sonraki harita | |
| map restart | harita yeniden başlatma (restart) | |
| Stats | İstatistikler | |
| Welcome page | Karşılama sayfası | |
| Play with friends | Arkadaşlarla oyna | |
| Servers | Sunucular | |
| Maps | Haritalar | |
| Sounds | Sesler | |
| My library | Kütüphanem | |
| AI agent | AI ajanı | |
| AI Conversation (was "Smarter chat") | AI sohbeti | "AI sohbetini kullan"; longer: "AI destekli sohbet" |
| AI & voice (server tab) | AI ve ses | |
| console | konsol | |
| cvar | cvar | |
| log | log / kayıt | |

## UI verbs

| English | Turkish |
|---|---|
| Save / Saving… | Kaydet / Kaydediliyor… |
| Cancel | İptal |
| Close | Kapat |
| Back | Geri |
| Try again | Tekrar dene |
| Delete / Remove | Sil / Kaldır |
| Install / Reinstall | Kur / Yeniden kur |
| Start / Stop | Başlat / Durdur |
| Restart | Yeniden başlat |
| Open | Aç |
| Add | Ekle |
| Copy / Copied | Kopyala / Kopyalandı |
| Undo / Redo | Geri al / Yinele |
| Import / Export | İçe aktar / Dışa aktar |
| Rename | Yeniden adlandır |
| Search | Ara |
| Show / Hide | Göster / Gizle |
| Switch (game) | Değiştir / Geç |
| Got it | Anladım |
| Couldn't … | … yapılamadı / -amadık |

## Setting option labels (quoted in rules notes)

Fixed = Sabit, Fill server = Sunucuyu doldur, Per human = İnsan başına, Minimal = Minimum,
Radio = Telsiz, None = Yok, Remove = Kaldır, Players vote = Oyuncular oylar,
Next on the list = Listedeki sonraki, Random from the list = Listeden rastgele,
Toxic = Toksik, Friendly = Dostça, Plain = Sade, Closet / Mixed / Rage =
Gizli / Karışık / Rage, Mostly = Çoğunlukla, Always = Her zaman, Their own way = Kendi
tarzıyla, "Bots can be rude" = Botlar kaba olabilir, "Spawn protection" = Spawn koruması,
"Bots answer you" = Botlar sana cevap verir, "Welcome screen" = Karşılama ekranı,
Random (spawns) = Rastgele.

## Bot styles

Orijinal, Çaylak lobisi, Public sunucu, Karışık lobi, Net kafe (LAN party), Matchmaking,
Eski toprak (Old-timers), Veteranlar, Tam odak (Locked in), Tanrılar, Hileciler. One old-timer
= "Eski toprak" (not "Eski kurt").

## Servers, sharing and moderation (added with servers/sharing/moderation)

| English | Turkish | Notes |
|---|---|---|
| Join (server button) | Katıl; busy "Bağlanılıyor…" | |
| Who can join (tab) | Kimler girebilir | options: Bu ağ, Adresi olan herkes, Steam'de listelenir |
| join password | giriş şifresi | |
| console password (RCON) | konsol şifresi | |
| Overview / Health (tabs) | Genel bakış / Sağlık | |
| Rotation & extras | Döngü ve ekstralar | |
| Website, downloads & Discord | Site, indirmeler ve Discord | tab name |
| Spectators & demos | İzleyiciler ve demolar | |
| Shared control | Ortak kontrol | "What people changed" = Kim ne değiştirdi |
| People who can run it | Yönetebilen kişiler | |
| helper | yardımcı | |
| owner | sahip; role name Sahip | |
| invite | davet | |
| Fast downloads | Hızlı indirme | |
| Daily restart | Günlük yeniden başlatma | |
| machine (VPS) | makine | "Linux server" = Linux sunucu |
| provider (hosting) | sağlayıcı | |
| bot brain | bot beyni | |
| Wipe and rebuild | Sil ve yeniden kur | |
| player slots | oyuncu slotu | |
| tick rate | tick rate | |
| public address | genel adres | |
| SSH key / private key / public key | SSH anahtarı / özel anahtar / public key | passphrase kept |
| fingerprint | parmak izi | |
| service (systemd / web) | servis | |
| mirror | mirror | |
| crash | çökme | |
| report (player) | şikâyet / şikâyet etmek | `/report` kept |
| chat log | sohbet kaydı | |
| mute / gag | sustur / gag | |
| swear filter / star it out | küfür filtresi / yıldızla | |
| ban for good | kalıcı ban | "· kalıcı" |
| claim (a server) | sahiplenmek | official server = resmî sunucu |
| supporter | destekçi | supporter VIP = destekçi VIP'i |
| VIP & donations | VIP ve bağışlar | donate link = bağış linki |
| spawn gear | spawn ekipmanı | |
| reserved slot | ayrılmış slot | |
| abilities | yetenekler | double jump = çift zıplama, grappling hook = kanca (hook) |
| away (AFK) | AFK | |
| vote kick / vote ban | oylamayla kick / oylamayla ban | |
| timed chat messages | sohbet mesajları | prefix = önek |
| server browser / Find servers | sunucu listesi / Sunucu bul | |
| latency (column) | Ping | |
| webhook | webhook | |
| tunnel / token | tünel / token | Cloudflare UI names kept in English |

## Backend messages and map editor (added with server)

| English | Turkish | Notes |
|---|---|---|
| Couldn't X ({{reason}}). | X yapılamadı ({{reason}}). | passive "-ılamadı/-enemedi", reason stays at the end |
| hidden server | gizli sunucu | bot training / test runs |
| simulation | simülasyon | |
| map knowledge | harita bilgisi | |
| area (nav) / place name | alan / bölge adı | |
| hints (bot) | ipuçları | |
| creature / creature type | yaratık / yaratık türü | Creature Studio = Yaratık Stüdyosu |
| kinds of people (people.ini) | insan tipleri | |
| graph (Studio) | grafik | Tick, Update, node kept; Timeline = zaman çizelgesi |
| data table | veri tablosu | |
| brush, entity, texture, classname, prefab, visgroup, WAD, grid | same, apostrophe for suffixes (brush'ı, entity'nin, texture'ı) | |
| face (brush) | yüzey | |
| corner / vertex | köşe | |
| shear, carve, hollow | shear, oyma (carve), hollow | |
| component (ls_ entities) | bileşen | |
| kit (mode map kit) | kit / mod harita kiti | |
| compiler | derleyici | |
| remix | remix | |
| editable source | düzenlenebilir kaynak | |
| screenshot | ekran görüntüsü | |
| catalog (setup) | katalog | |
| install record | kurulum kaydı | |
| checksum | checksum | |
| CrossOver bottle | CrossOver bottle'ı | |
| Applications (Mac folder) | Uygulamalar klasörü | |
| My plugins | Pluginlerim | "plugin" takes suffixes without apostrophe: plugini, pluginler |
| picker (file) | seçici | |
| design (spray) | tasarım | |
| claim (token) | sahiplenme (token'ı) | |

## Map editor UI (added with editor)

| English | Turkish | Notes |
|---|---|---|
| pick / what's picked | seç / seçilen, seçili | "Önce bir şey seç." |
| frame (camera) | odakla | "Seçimi odakla" |
| pane / view | görünüm | Top / Front / Side = Üst / Ön / Yan |
| dock / float (panel) | yerleştir / yüzdür | |
| Outline (panel) | Ana hat | |
| Inspect / Inspector | İncele / Inspector | panel tab "İncele" |
| Content browser / drawer | İçerik tarayıcısı / İçerik çekmecesi | Mine = Benimkiler |
| Budget (panel) | Bütçe | Precache kept |
| Checks (panel) | Kontroller; tab "Kontrol" | Problem/Warning/Note = Sorun/Uyarı/Not |
| compile / Playtest / Publish | derle / Test et (noun: test) / Yayınla | |
| leak / leak line | leak / leak çizgisi | pointfile kept |
| cordon / box / seal | cordon / kutu / kapatma | sky/black seal = gökyüzü/siyah kapatma |
| key / value (entity) | key / değer | key'i, key'ler |
| set off (trigger) | tetiklemek | Sets off / Set off by = Tetikledikleri / Tetikleyenler |
| world brush / point entity / brush entity | world brush / point entity / brush entity | Move to world = World'e taşı |
| Transform | Dönüşüm | |
| texture lock / scale lock | texture lock / scale lock | |
| grid / snap | grid / snap; "Grid'e oturt" for the Snap command | |
| tool names | Seç, Taşı, Döndür, Ölçek, Köşe (vertex), Kutu, Clip, Entity, Texture, Ölç, İpucu | |
| shapes | Silindir, Kama, Diken, Küre, Kemer, Koni, Simit | |
| hollow / carve / merge | Hollow (sentence: içini boşalt) / Oyma (carve), oy / Birleştir | |
| tie to entity / group / ungroup | Entity'ye bağla / Grupla / Grubu dağıt | |
| across / down (texture) | yatay / dikey | shift = kaydır, fit = sığdır, justify = yasla |
| orbit / pan / fly | yörüngede dön / kaydır / uç | scroll = tekerlek |
| render modes | Texture'lı, Düz, Tel kafes, Çarpışma | |

## Game Mode Studio and Tools (added with studio/tools/toolsCommon/panels/viewer)

| English | Turkish | Notes |
|---|---|---|
| node / pin | node / pin | node'u, pin'ler |
| wire | kablo | "Kabloyu kopar" (break the wire); link = bağlantı |
| flow | akış | flow pins = akış pin'leri |
| event / Custom Event / Event Graph | event / özel olay (Özel olay in labels) / Event Graph | event'ler; "event grafiği" in sentences; Custom events (panel) = Özel olaylar; default name My Event = Olayım |
| Function / Pure Function / Macro | fonksiyon (Fonksiyon in labels) / Pure Fonksiyon / makro (Makro) | as Turkish UE users say |
| variable / local variable | değişken / yerel değişken | Promote to Variable = Değişkene dönüştür |
| struct, enum, array, map (collection) | struct, enum, array, map | typePicker "Array:", "Map:" |
| snippet / reroute point / breakpoint | snippet / reroute noktası / breakpoint | |
| comment (box) / bookmark / minimap | yorum / yer imi / mini harita | |
| canvas | kanvas | |
| My mode (panel) / Your modes | Modum / Modların | Details = Detaylar |
| Make it mine | Kendime al | |
| Quick check / Full check | Hızlı kontrol / Tam kontrol | |
| Test run | Deneme turu | automatic run on a hidden server, distinct from Playtest (Test et) |
| debugger / debugging | debugger / debug | Stop debugging = Debug'ı durdur |
| Timeline (Studio) | zaman çizelgesi (Zaman çizelgesi in labels) | plural zaman çizelgeleri; node title "Zaman çizelgesi: {{name}}" |
| track / key (Timeline) / tangent | track / key / tanjant | keyframe kept |
| map marker / map advice | harita işareti / harita önerisi | |
| Context Sensitive | Bağlama duyarlı | |
| Tool names | Harita editörü, Harita doktoru, Harita simülatörü, Nav düzeltici, Callout'lar, Radar yapıcı, Nişangâh ve config, Bot insanları, Spray yapıcı, Harita görüntüleyici, Tekrar izleme, Demolar, Texture ve modeller, Topluluk, Oyun Modu Stüdyosu, Yaratık Stüdyosu, Plugin Stüdyosu | see "Feature names (2026-12-03)" |
| crosshair | nişangâh | |
| recording (Tekrar izleme) | kayıt | in sentences "Tekrar izleme aracında" |
| History & restore / version | Geçmiş ve geri yükleme / sürüm | |
| focus mode | odak modu; button "Odak" | |
| frame (camera verb) / frame (sprite) | odakla / kare | |
| hint (map hints) | ipucu | camp/sniper spot = kamp/sniper noktası, hold point = tutma noktası, avoid zone = kaçınma bölgesi, preferred route = tercih edilen rota |
| layers / heat map / cover / wallbang | katmanlar / ısı haritası / siper / wallbang | |
| orbit / fly / top-down (camera) | Yörünge / Uç / Kuşbakışı | |
| units (game) | birim | |
| see-through / clear (color) | saydam | |
| click (in key combos) | tık | "B + tık", "Shift+tık" |

### Studio node titles (studio/nodes.json)

Node titles are translated, short, sentence case (only the first word capitalized). In
running text a node, pin or choice is named in double quotes as translated ("Sonra", "Her
seferinde", "Evet"); never glue a suffix to the quotes' content when it can be avoided, or
put it after the closing quote ("Raunt başladı"da, "Sonra"yı).

- **Events**: short past-tense sentence: Round Started "Raunt başladı", Round Ended "Raunt
  bitti", Player Killed "Oyuncu öldü", Player Spawned "Oyuncu spawn oldu", Player Joined /
  Left "Oyuncu katıldı / ayrıldı", Player Hurt "Oyuncu hasar aldı", Bomb Planted / Defused /
  Exploded "Bomba kuruldu / çözüldü / patladı", Player Used "Butona bastı", Player Touched
  "Tetikleyiciye girdi", Point Captured / Lost "Nokta alındı / kaybedildi", Wave Started
  "Dalga başladı", Creature Killed "Yaratık öldü", Creature Hurt "Yaratık hasar aldı",
  Knocked Down "Yere düştü", Got Up "Ayağa kalktı", Bled Out "Kan kaybından öldü", Chat
  Command "Sohbet komutu", Map Started "Harita başladı", New Round "Yeni raunt", Team Changed
  "Takım değişti", Projectile Hit "Mermi çarptı".
- **Actions**: noun + bare imperative, like buttons: Set X "X ayarla" (Set Health "Can
  ayarla", Set Variable "Değişken ayarla", Set Setting "Ayar değiştir", world setters "Raunt
  süresi ayarla"), Give X "X ver" (Silah ver, Para ver, Perk ver), Spawn/Create/Make X "X
  oluştur" (Bileşen oluştur, Yaratık oluştur, Mermi oluştur, Sandık oluştur), Remove X "X'i
  kaldır" (Mermiyi kaldır), Find X "X bul", Strip Weapons "Silahları al", Add To Variable
  "Değişkene ekle", Call Function "Fonksiyon çağır", Teleport "Işınla", Respawn "Respawn
  et" (Respawn At Point "Noktada respawn et"), Kill "Öldür", Freeze "Dondur", End Round "Raundu bitir", Restart Round "Raundu
  yeniden başlat", Change Map "Harita değiştir", Run Server/AMX Command "Sunucu/AMX komutu
  çalıştır".
- **Getters**: noun phrase: Health Of "Oyuncunun canı", Team Of "Oyuncunun takımı", Name Of
  "Oyuncunun adı", Money Of "Oyuncunun parası", Score Of "Oyuncunun skoru", Deaths Of
  "Oyuncunun ölümleri", Creature Health "Yaratığın canı", Get Variable "Değişkeni al", Get
  Setting "Ayarı al". World getters = the setting name (Gravity "Yerçekimi", Round Time
  "Raunt süresi", Friction "Sürtünme", Max Speed "Max hız", C4 Timer "C4 süresi").
- **Questions** end with "?": Is Alive "Hayatta mı?", Is Bot "Bot mu?", Is Team "Takımda
  mı?", Is Role "Rolü bu mu?", Has Perk "Perk'ü var mı?", Is Knocked Down "Yerde mi?", Text
  Is "Metin eşit mi?", Is Freeze Time "Donma süresi mi?", Is Valid "Geçerli mi?".
- **Blueprint nodes**: Branch "Dallanma", Compare "Karşılaştır", And / Or "Ve / Veya", Not
  "Değil", Math "Matematik", Random Number "Rastgele sayı", Delay "Gecikme", Repeat
  "Tekrarla", Countdown "Geri sayım", Stop Timer(s) "Zamanlayıcıyı / Zamanlayıcıları
  durdur", Function "Fonksiyon", For Each Player / Entity "Her oyuncu için / Her entity
  için", Pick Random Player / Entity "Rastgele oyuncu / entity seç", Menu "Menü".
- **Named in part 1's help, use as titles in parts 2-3**: Is Valid "Geçerli mi?", Get
  Transform "Transform al", Get Entity Transform "Entity transform al", Player About To Be
  Hurt "Oyuncu hasar almak üzere", Switch To Weapon "Silaha geç", Remove Weapon "Silahı
  kaldır", Play Sound 2D "2D ses çal", Kill Feed Line "Kill feed satırı", Players In Radius
  "Yarıçaptaki oyuncular", Find Entities "Entity bul", Entities In Radius "Yarıçaptaki
  entity'ler", For Each Creature "Her yaratık için", Arrays > For Each "Array'ler > Her biri
  için", Select "Seç", Make Color "Renk oluştur", Color (node) "Renk".
- **Part 2 (nodes 222-442), titles to keep apart**: Gate "Geçit" (Door is "Kapı"), Is Valid?
  (flow branch) "Geçerliyse" vs Is Valid "Geçerli mi?", Is Downed "Yerde yatıyor mu?" vs Is
  Knocked Down "Yerde mi?", Zone Stage (getter) "Bölgenin aşaması" vs the event "Bölge
  aşaması", Fire / On Custom Event (plugins) "Özel olay gönder / Özel olay gelince" vs
  Custom Event / Call Custom Event "Özel olay / Özel olay çağır", Append "Metin
  birleştir" (array Add stays free), As Player / As Creature "Oyuncu olarak / Yaratık olarak"
  (cast; part 3's As NPC, As Projectile... follow: "NPC olarak"), help says "Cast:" for
  "Casting:". Other part-2 patterns: Bots: X "Botlar: X" (Evre, Etiket, Hedef, Teklif), Bot
  Go To / Hold / Follow / Free "Botu gönder / beklet / takip ettir / serbest bırak",
  Creature Go To / Hold / Flee To "Yaratığı gönder / beklet / kaçır", Set Kills "Frag
  ayarla", Mute Voice / Gag Chat "Mikrofonu sustur / Yazıyı sustur (gag)", For Loop / While
  Loop "For döngüsü / While döngüsü", Sequence "Sıra", Do Once / Do N "Bir kez / N kez",
  Print String "Metin yazdır", Timeline "Zaman çizelgesi". Old Play Sound At "Konumda ses çal".
- **Named in part 2's help, use as titles in part 3**: Play Sound at Location "Konumda 3D
  ses çal" (part 3's Play Sound on Entity then "Entity'de ses çal").
- **Part 3 (nodes 443-662)**: grenade "el bombası" (C4 stays "bomba"): Grenade Thrown /
  Exploded "El bombası atıldı / patladı", Set Grenade Fuse "El bombası fitili ayarla" · button
  (game key) "tuş": Player Pressed Button "Oyuncu tuşa bastı" · cooldown "bekleme süresi"
  (palette "Bekleme süreleri"), Is Ready "Hazır mı?" · trigger volume overlaps: Begin / End
  Overlap "Alana girdi / Alandan çıktı", Is Overlapping "Alanda mı?" · Bullet Hit "Kurşun isabet
  etti" (bullet "kurşun", projectile "mermi") · attachment "bağlantı noktası" · Player Command
  "Oyuncu komutu", Tell Player To Bind "Oyuncuya bind göster" · On Tick "Her tick'te" · Break X
  "X'i ayır" (Vektörü ayır, Struct'ı ayır, Rengi ayır), Make X "X oluştur" · map collection nodes
  "Map'e ekle / Map'te bul / Map key'leri" (label "Map", never "Harita") · Volume (sound)
  "Ses seviyesi", Pitch (sound) "Perde", Pitch (angle) "Pitch" · Strength "Şiddet" · Loop Sound
  "Sesi döngüde çal", Handle "Tutamaç" · NPC Move To / Follow Path / Stop "NPC'yi gönder / NPC'yi
  yolda yürüt / NPC'yi durdur" · Start Vote "Oylama başlat", Tie "Berabere" · radio lines and
  soundtrack names stay English (the game's audio), "Announcer" "Spiker" · casts "NPC olarak,
  Mermi olarak, Tetikleme alanı olarak, Hedef işareti olarak, Bileşen olarak".
- **Validation fixes (2026-12)**: Creature Attack "Yaratığı saldırt" (accusative: the creature
  attacks; "Yaratığa" would mean attacking it) · cast pins: Success "Entity bu türdeyse çalışır.",
  Failed "Entity bu türde değilse çalışır." · array nodes name the array like the map nodes:
  "Array'e ekle, Array'de araya ekle, Array'i temizle / karıştır / sırala / ters çevir, Array'den al,
  Array uzunluğu, Array'de var mı?, Array'de bul, Array'den dilim al" · Detach "Bağlantıyı çöz" ·
  Next Zone Stage Now "Sonraki bölge aşamasına geç", Zone Next "Bölgenin sonraki hareketi" · counts
  are named as counts: "Hayatta kalan" (pin), "Hayattaki yaratık sayısı", "Hayatta kalan taraf
  sayısı", Alive Cap "Aynı anda yaratık sınırı", choice Alive "Hayatta olanlar" · Direction To
  "Aradaki yön" · weather Clear "Açık hava" · Cross (vector) "Çapraz çarpım" · damage kind Freeze
  "Donma" · yes/no result Done "Yapıldı", Hit (Aim Point) "İsabet", Clear (line of sight) "Görüş
  açık", Open (state) "Açık", Knocked Down's By "Düşüren" (Kaldıran is the reviver) · Which (match
  by) "Neye göre" · Bounces "Sekme sayısı" · Retry every "Deneme aralığı (sn)" · In/Out Min/Max
  "Giriş/Çıkış min/max" · Compare's Is "Karşılaştırma", Or "en az biri (Veya)" · Off again (fall
  damage) "Kapat (normale dön)" · Trigger Volume is always "Tetikleme alanı" (never "tetik hacmi"),
  Limits names in help match studio.json limits.* exactly · pins named in help are always quoted
  ("Evet" ya da "Hayır" çıkışına gider, "Döngü gövdesi" çıkışını, "Hedef" pin'ine bağlanan).
- **studio.json patterns**: "Call {{name}}" "{{name}} çağır" · "Set Timer by {{name}}" "{{name}}
  ile zamanlayıcı kur" · "Switch on {{name}}" "Switch: {{name}}" (no suffix on the placeholder).
- **Part 2 pins**: Loop Body "Döngü gövdesi" · Completed "Tamamlandı" · First / Last "İlk"
  / "Son" · Limit "Sınır" · Default "Varsayılan" · Cases "Durumlar" · Selection "Seçim" ·
  Holds (array/value type setting) "İçerik türü"; "the type set in Holds" '"İçerik türü"
  ayarında seçilen tür' · Item (array element) "Öğe" (not "Eşya") · Reset "Sıfırla" · Enter
  "Giriş" · Personality influence "Kişilik etkisi" · Key (data table) "Key" · Row / Column
  "Satır" / "Sütun" · Timeline pins Play / Play from Start / Stop / Reverse / Reverse from
  End / Set New Time / Update / Finished "Oynat / Baştan oynat / Durdur / Geri oynat / Sondan
  geri oynat / Yeni zamanı ayarla / Güncelleme / Bitti" · "any value" "herhangi bir değer".
- **Pin types**: Flow Akış, Player Oyuncu, Entity Entity, Team Takım, Number Sayı, Yes/No
  Evet/Hayır, Text Metin, Vector Vektör, Timer Zamanlayıcı, Enum, Struct, Anything Herhangi,
  Model, Sprite, Sound Ses, Decal, Color Renk, NPC, Creature Yaratık, Projectile Mermi,
  Trigger Volume Tetikleme alanı, Objective Marker Hedef işareti, Component Bileşen, Sound
  Loop Ses döngüsü, Variable Değişken.
- **Pins**: Then "Sonra" · True / False "Evet" / "Hayır" · Each (loop body, Repeat tick)
  "Her seferinde" · Break "Döngüden çık" · Index "İndeks" · Done "Bitti" · Found "Bulundu" ·
  None "Yok" · Result "Sonuç" · Value "Değer" · Condition "Koşul" · Who "Kim" · Only these
  "Sadece bunlar" · In "Giriş" · Spawned / Failed "Oluştu" / "Başarısız" · Success "Başarılı"
  · Moved "Kaydırıldı" · Failure reason "Hata nedeni" (its values Blocked, Out of entity
  slots… stay English) · At entity / At position "Entity'de" / "Konumda" · At "Nerede" ·
  Local offset "Yerel kaydırma (ileri, sağ, yukarı)" · Rotation "Dönüş (pitch, yaw, roll)" ·
  Rotation offset "Dönüş kaydırması" · Face the way At entity faces "Entity'nin yönüne bak" ·
  Velocity "Hız vektörü" (Speed "Hız") · Direction "Yön" · Scale "Ölçek" · Hit Position "Vuruş
  konumu" · Hit zone "Vuruş bölgesi" · Attacker "Saldıran" · Victim "Kurban" · Killer
  "Öldüren" · Owner "Sahibi" · On Hit / On Expired "Çarpınca" / "Süre bitince" · Times
  (multiplier) "Çarpan" · Count "Adet" · Kind / Type "Tür".
- **Stock help phrases**: "Runs this node." "Bu node'u çalıştırır." · "Goes on when it's
  done." "Bitince devam eder." · "Runs on X." '"X" çıkışında çalışır.' · "Runs when the
  answer is yes/no." "Cevap evetse/hayırsa çalışır." · "Leave it empty to use the setting."
  "Boş bırakırsan ayardaki değer kullanılır." · "A wire into the pin of the same name is used
  instead." "Aynı adlı pin'e kablo bağlıysa onun değeri kullanılır." · "Needs a wire."
  "Kablo bağlanmalı." · "Optional." "İsteğe bağlı." · "On or off." "Açık veya kapalı." · "A
  number from 0.1 to 60." "0,1 ile 60 arası bir sayı." (decimal comma, 100.000) · "Pick one:
  a, b." "Birini seç: a, b." · "<Label>: a number / yes or no / text / a player / an entity
  (a thing in the map) / a position or direction (X, Y, Z)" "<Etiket>: sayı / evet veya
  hayır / metin / oyuncu / entity (haritadaki bir nesne) / konum veya yön (X, Y, Z)" · "A
  name, as the map or the game knows it (…)" "Haritanın veya oyunun bildiği ad (…)". Example
  captions: 'Raunt başlayınca "X" çalışır.', 'Oyuncu spawn olunca "X" okunur ve sunucu
  konsoluna yazılır.', '"X" verdiği her şeyi sunucu konsoluna yazar.', '... "X" çalışır ve
  sonucu konsola yazılır.'
- **Spawn collision choices** (Unreal names stay in parentheses in help): Always spawn "Her
  zaman oluştur, çarpışmayı yok say" · Try a nearby spot, but always spawn "Yakında bir yer
  dene, ama her zaman oluştur" · …don't spawn if still blocked "Yakında bir yer dene, hâlâ
  doluysa oluşturma" · Don't spawn if blocked "Doluysa oluşturma" · Retry "N saniyede bir, en
  fazla M kez tekrar dene". If the spot is blocked "Yer doluysa".
- **Mode words**: capture point "ele geçirme noktası" · safe / shrinking / damage zone
  "güvenli / daralan / hasar bölgesi" · loot container "loot sandığı" · crate "sandık" ·
  supply drop "destek paketi" · extraction point "tahliye noktası" · barricade "barikat" ·
  spawner "spawner" · knocked down "yere düştü / yerde", get up "ayağa kaldır", bleed out
  "kan kaybından ölmek" · squad "manga" (Studio, to keep it apart from Team "Takım"; matches
  the palette category "Mangalar") · pickup "bonus" · healing items "iyileştirme eşyaları"
  (bandaj, medkit, içecek) · interactable "etkileşimli nesne" · prompt "ipucu yazısı" ·
  projectile "mermi" · hitgroup "hitgroup" · turret / turret kit "taret / taret kiti" · round
  table "raunt tablosu" · tier "kademe" · perk "perk" (perk'ü, perk'ler) · shop "dükkân" ·
  mystery box "gizemli kutu" · upgrade bench "geliştirme tezgâhı" · reply / line (NPC
  dialog) "cevap / replik" · modifier "çarpan" · role "rol".

## Community, creatures, spray, people (added with community/creatures/spray/people)

| English | Turkish | Notes |
|---|---|---|
| creation (Community) | eser / eserler | |
| credits / credit (verb) | emeği geçenler / emeğini belirtmek | GameBanana's Credits/Authors kept in English |
| publish / unlist / list again | yayınla / listeden kaldır / yeniden listele | |
| package | paket | "Paketi hazırla" |
| entry (Community listing) | kayıt | |
| Try it / Get / Get everything | Dene / Al / Hepsini al | |
| badges | Botlarla çalışır, Botlarla kontrol edildi, Öne çıkan, Loner-Strike ile yapıldı | Must fix = Düzeltilmeli, Worth a look = Bakmaya değer |
| maker / by X | yapımcı / " · yapan: X" | never a suffix on the name |
| permission choices | Evet / Önce sor / Sadece aynı hakları verirsen / Hayır | |
| ported | port edilmiş | |
| report (creation) | şikâyet et | |
| cover card | kapak kartı | |
| type (creature type) / built in / template | tür / yerleşik / şablon | "Şablondan yeni" |
| wave / mix / weight / lineup | dalga / karışım / ağırlık / dalga listesi | |
| tier / enrage, enraged | kademe ("Kademe 2") / öfke, öfkeli | |
| pack round | sürü dalgası | |
| stand-in (model) | yedek model | |
| aggression / home range / flee point | saldırganlık / ev alanı / kaçış noktası | |
| behaviors | Avla, Koru, Devriye gez, Dolaş, Sabit dur, Uzak dur | |
| creature names | headcrab, garg, gonarch, vortigaunt, hound, snark kept; templates Zombi, Koşucu, Dev (Brute), Tükürücü (Spitter), Suikastçı, Asker, Taret | |
| spray suffixes | sprayi, sprayin, sprayler (no apostrophe, as in tools) | |
| design / layer / canvas / sticker | tasarım / katman / kanvas / çıkartma | template = şablon |
| lettering / words (layer) | yazı stili / yazı | |
| one color / full color | tek renk / tam renk | |
| kind of people / trait / value | insan tipi / özellik / değer | fixed = sabit |
| play styles | Rusher, Gezgin, Lurker, Temkinli, Kampçı, Bıçakçı, Ninja, El bombası meraklısı (nade thrower), Görev oyuncusu | |
| talk / temper / warmth | Konuşma (Sessiz, Az konuşan, Geveze, Spamcı) / Sinir (Sakin, Tiltçi) / Sıcaklık | |
| admin wannabe / passing through / often away | admin özentisi / uğrayıp geçen / sık sık AFK | |

## Map tools, config, plugins, demos (added with navfix/playercfg/plugins/doctor/health/assets/callouts/overview/demos)

| English | Turkish | Notes |
|---|---|---|
| reach check | erişim kontrolü | "botlar oraya gidemiyor / geri dönemiyor" |
| link / unlink (nav) | bağlantı, bağla / bağlantıyı kopar | both ways / one way = iki yönlü / tek yön |
| drop (one-way) | düşüş | |
| hiding spot | saklanma noktası | |
| crouch / jump / precise / no jump | Eğil / Zıpla / Hassas / Zıplama yok | nav attributes; crouch/duck is "eğil" everywhere (eğilmiş, eğilme), never "çömel" (only in the teabag "çömel-kalk") |
| bot knowledge | bot bilgisi | = harita bilgisi; "yeniden oluştur" (rebuild) |
| place (callout area) | bölge | place name = bölge adı; callouts kept as callout'lar |
| floor (zemin / kat) | zemin (height), kat (building story) | |
| paint / erase / brush (Callouts) | Boya / Sil / Fırça | |
| overview (radar) | overview | suffixes overview'u, overview'lar; "Overview (radar)" |
| roof | çatı | |
| download list (.res) | indirme listesi (.res) | |
| safe fix | güvenli düzeltme | Fix all safe = Güvenli olanları düzelt |
| Teach bots this map | Botlara bu haritayı öğret | |
| simulation / bot-minute | simülasyon / bot-dakika | |
| choke point | darboğaz | |
| kill (stats in simulator) | leş | |
| crosshair (opens up) | nişangâh (açılır) | |
| sensitivity / zoomed sensitivity | hassasiyet / zoom hassasiyeti | |
| net graph, rate, raw mouse input, quick switch | same | cvar names kept |
| frame rate | FPS | |
| duck | eğil | |
| compile / compiler output | derle / derleyici çıktısı | |
| include file | include dosyası | |
| native / forward / stock | same | |
| docs | dokümanlar | |
| read only | salt okunur | |
| Try it in my game | Oyunumda dene | |
| skin / part / bones / props | skin / parça / kemikler / objeler | |
| wireframe | tel kafes | |
| decal | decal | |
| Cut short (demo) | Yarım kalmış | |

## In game (added with loner_tr.txt)

| English | Turkish | Notes |
|---|---|---|
| Jailbreak: warden / guard / prisoner | komutan / gardiyan / mahkum | Turkish JB servers' words |
| rebel / freeday / freekill | isyancı / freeday / freekill | |
| last request (LR) / the ring | son istek (/lr) / ring | |
| kill on sight (KOS) / out / warning | görüldüğü yerde vurulur (HUD "Vurulacaklar: …") / elendi, elenir / uyarı | Jailbreak round 3 |
| Simon Says / red light, green light / last to react / hide and seek | Simon diyor ki / kırmızı ışık, yeşil ışık / en son yapan elenir / saklambaç | commands: eğil, kalk, zıpla |
| warday / hide and seek day / special day | warday (kept) / saklambaç günü / özel gün | |
| duels: shot for shot / gun toss / no-scope / dodgeball / Russian roulette / race | atış atışa / silah fırlatma / no-scope / yakar top (HE) / Rus ruleti / yarış | names before a verb with no suffix ("tetiği ^3%n^1 çekiyor") |
| control room / vent / restricted area (Jailbreak) | kontrol odası / havalandırma / yasak bölge | |
| wave held / overrun (Last Stand = Son Direniş) | dalga tamam / üs düştü | |
| armory / shopkeeper / shop | cephanelik / dükkâncı / dükkân | |
| down / out (revivable / gone) | yerde / elendi | |
| zone / safe zone / supply drop | bölge / güvenli bölge / destek paketi | "Bölge daralıyor" |
| squad / squads of 4 / duos | takım / 4 kişilik takım / ikili | |
| crate / loot up | sandık / loot topla | |
| extraction | tahliye | |
| meeting / voted out | toplantı / oylamayla atıldı | |
| point (capture) | nokta | "Nokta A", "%s noktasını aldı" |
| rarity | Yaygın, Sıradışı, Nadir, Destansı, Efsanevi | tags Y S N D E |
| compass | K, KD, D, GD, G, GB, B, KB | |
| perks | Dayanıklı, Hızlı eller, Çift atış, Hızlı diriliş, Hafif adımlar | tags DYN HE ÇA HD HA |
| power-ups | Tam ikmal, Çift para, Tek vuruşta öldürme, Hava saldırısı | |
| class (component) | sınıf | "Sınıfın: %s." |
| race place (RC_PLACE) | %d. | "1. sırada bitirdi" |

Delta review (2026-12):

| English | Turkish | Note |
|---|---|---|
| does more than its own game (risk badges) | sadece kendi oyununu değiştirmekle kalmıyor | not "kendi oyunundan fazlasını yapıyor" |
| Do as you're told (system warning) | Söyleneni yap | the server speaks, not the warden ("Dediğimi" only in the warden's own game calls) |
| the guards hunt | gardiyanlar ava çıkar | "avlanır" also reads as passive |
| game calls to all prisoners | plural imperative: eğilin, kalkın, zıplayın, yapın | Simon / plain / react lines |
| %d vs %d units | %d birime karşı %d birim | "%d / %d" reads as "x of y" |

## Feature names (2026-12-03)

Follows docs/i18n-glossary/feature-names.md (tr column), everywhere: sidebar, Tools, page
titles, sentences, Studio nodes, server.json and loner_tr.txt.

| English | Turkish |
|---|---|
| Game Mode Studio / Studio | Oyun Modu Stüdyosu / Stüdyo |
| Creature Studio / Plugin Studio | Yaratık Stüdyosu / Plugin Stüdyosu |
| Game Mode Menu | Mod Menüsü |
| Tools | Araçlar |
| Map viewer / Radar maker / Spray maker / Nav fixer | Harita görüntüleyici / Radar yapıcı / Spray yapıcı / Nav düzeltici |
| Crosshair & config | Nişangâh ve config |
| Replay | Tekrar izleme ("Tekrar izleme aracında göster"; button Watch in Replay = "Tekrar izle") |
| Timeline / Custom Event | Zaman çizelgesi / Özel olay |
| Community / Add-ons / Presets / Badges | Topluluk / Eklentiler / Hazır ayarlar / Rozetler |
| Kit | kit (defuse kiti, mod kiti) |

Kept in English, with Turkish suffixes:
- **Demo / Demolar**: what Turkish players and Steam's Turkish say.
- **Callout'lar**: Turkish CS players say "callout"; "bölge isimleri" only as an explanation.
- Also kept: Ease In / Ease Out / Ease In-Out (curve names as Turkish UE users say), Enum,
  Struct (Studio types), the game's own English radio lines and soundtrack titles (CS has no
  Turkish audio or UI), "Sin / Cos / Tan".

Mode names: kept Deathmatch, Gun Game (Takımlı / Solo), Zombie Plague (Advanced), Zombie
Escape, Surf, Warcraft 3, Paintball, Kreedz (tırmanış), Deathrun, Jailbreak, Base Builder,
SoccerJam, SuperHero, Battle Royale (İkili / Takımlar), Scoutz & Knivez, Gun Game Lite.
Translated: Klasik, Herkes herkese karşı (Free for all), Maç (5v5), Bıçak Arenası, Sadece
Tabanca, Sadece Deagle, Sadece AWP, El Bombası Savaşı, Eğlence, Yarış, Son Direniş (Last
Stand; Son Direniş'te), Saklambaç (Hide and Seek), Tepenin Kralı, Namludaki Tek Kurşun.
Presets: Rekabetçi 5v5, Arcade kaosu, Sniper düellosu, Ayda bıçak kavgası, Zombi gecesi,
Surf seansı, Rahat antrenman. Add-on Roll the Dice = Zar At.

Bot orders (misc.json botCommands.lines), what Turkish players type in team chat, English
callouts mixed in: "b'ye gidin, a rush, herkes orta, b fake, geri çekilin, beni takip et,
burada bekle, boşver"; "eko, force, full buy, biri bana awp alsın, ak at bana"; "bana flaş
at, long'a flaş, ortaya sis"; "long'da iki, ortada awp, hepsi b'de, bomba b'de"; "b'ye kur,
git çöz, bomba nerede"; "para?, ne silah?, can?, kaç kişi kaldı?, awp kimde?"; "zıpla, eğil
kalk, duvara spray at".

Bot People archetypes: player-type nicknames (Sessiz müdavim, Kampçı, Tuzlu veteran, Lag'ı
suçlayan, Akıl veren, Velet, Eski toprak, Gece kuşu, İmla polisi, WH paranoyağı...);
Lurker, Ninja, Tryhard, Troll (Trol), Leetspeak stay as players say them. Cheat names stay
English (wallhack, aimbot, no recoil...).

## Tools graduation batch (1.2: Studio checks, compiler help, drafts, quit dialog)

| English | Turkish | Notes |
|---|---|---|
| Unsaved changes / Don't save | Kaydedilmemiş değişiklikler / Kaydetme | quit dialog: "Kaydedilmemiş değişiklikler var: {{what}}." (where.* nominative, no suffix on the list) |
| recovery copy / draft | kurtarma kopyası / taslak | Recover = Kurtar, Discard = Sil, Untitled = Adsız; "...var: {{name}}." |
| bad or repeated id | id'si hatalı ya da tekrarlanmış | |
| orphaned (pin/value) | sahipsiz | |
| test run | deneme turu | progress lines passive, no "…": "Mod yükleniyor" |
| run-time error | çalışma zamanı hatası | |
| deprecated | eskimiş (deprecated) | compiler help; tag = tag (tag'li, tag'siz), const, forward, native kept |
| declaration / definition | bildirim / tanım | |
| stock maps | oyunun kendi haritaları | |
| *.what.theFunction... | Fonksiyon / Makro / Özel olay / Struct | sentence form '{{what}} "{{name}}": ...' |
| gen.what.* | "bir model dosyası (…)", plural-ish counts "model ve sprite", "ses" | fit "{{label}}: {{what}} olmalı", "Bu mod {{count}} {{what}} yüklüyor" |
| {{node}} / {{label}} | never suffixed: "{{node}} node'unda", "{{label}} pin'ine", "{{label}}: ..." | |

## 2.0 terms

Settled for the 2.0 pass (terms-2.0.md). Use only these words everywhere: sidebar, tabs, page
titles, sentences, server.json, loner_tr.txt, bot chat.

- **Career** stays "Career" (product name). Turks read it like "kariyer", so suffixes go with
  front vowels after an apostrophe: Career'de, Career'i, Career'e, Career'in, Career'ler. Prefer a
  helper noun where it reads better: "Career modu" (Career modunda). Careers (list) = Career'ler;
  New career = Yeni Career; "your career" = Career'in; "a new career" = yeni bir Career.
- **AI Conversation** = AI sohbeti (shipped; never "Geveze botlar", "Akıllı sohbet").
- **Parody names** (CXL, World Cyber Gathering, clans, handles, cups, sponsors, sites, #channels)
  stay as written; suffix after an apostrophe or rephrase with a helper noun.

| English | Turkish | Notes |
|---|---|---|
| Home (career tab) | Ana sayfa | |
| The week / Week | Bu hafta / Hafta | tab "Hafta" |
| Locker room | Soyunma odası | the clan's IRC chat; a name, keep it the same everywhere |
| Team | Takım | |
| League | Lig | |
| Web | Web | the in-app browser |
| Career settings | Career ayarları | |
| Living world | Yaşayan dünya | presets Odaklı / Hareketli / Tam |
| Custom world | Özel dünya | sandbox career, out of the Şöhretler Müzesi |
| clan | klan | era word; never kulüp/lonca |
| clan tag | klan tagı | shipped |
| clan fund | klan kasası | "kasaya para koy" (chip in) |
| night | gece | one evening's game; "oyun gecesi" when alone it could read as nighttime |
| match night | maç gecesi | |
| scrim | scrim | shipped (scrim'i, scrim'de) |
| rest night / free day | boş gece / boş gün | |
| Play it / Watch / Let bots play | Oyna / İzle / Botlar oynasın | |
| hidden server | gizli sunucu | shipped |
| Match simulation | Maç simülasyonu | Hızlı / Hafif / Dengeli / Tam |
| Tryouts | Seçmeler | page; candidates from #findclan |
| Transfers | Transferler | |
| roster lock | kadro kilidi | |
| ringer | takviye oyuncu (short: takviye) | one-night stand-in; "yedek" is the bench |
| bench | yedek (yedek oyuncu) | the sixth player |
| Captain / Coach | Kaptan / Koç | your role |
| caller / In-game leader (IGL) | caller / IGL (oyun içi lider) | Turkish scene says caller and IGL |
| Entry, AWPer, Lurker, Support, Anchor | Entry, AWPer, Lurker, Support, Anchor | kept: what Turkish players say (entry'ci colloquial in chat only) |
| morale / form / nerve | moral / form / soğukkanlılık | streaks: alev alev / istikrarlı / biraz soğuk |
| Played together (chemistry) | Birlikte oynadıkları (uyum) | label "Birlikte oynadıkları"; chemistry = uyum |
| Scrim reputation | Scrim itibarı | |
| rival / Rival skill | rakip / Rakip gücü | Gentle / Normal / Steep = Yumuşak / Normal / Sert |
| Consequences | Bedel | what a loss costs: Rahat / Standart / Hardcore |
| Pace | Tempo | Kendi temponda / Gerçek zamanlı |
| Open, Main, Premier, Invite | same | division names, kept |
| playoffs / semifinal / final / table | playoff / yarı final / final / puan tablosu | |
| Weekend cup / Regional cups | Hafta sonu kupası / Bölge kupaları | |
| World Cyber Gathering | same | kept |
| Hall of Fame / Legacy / finale | Şöhretler Müzesi / Miras / final sezonu | |
| Trophy cabinet / Scoreboards | Kupa dolabı / Skor tabloları | |
| Gear | Donanım | era hardware (CRT, mouse, kulaklık); spawn gear stays "ekipman" |
| Away | Gelemeyenler (state: yok, "bu gece yok") | people missing nights |
| Make a player | Oyuncu yap | |
| Co-op / officer | Co-op / yetkili | |
| Practice | Antrenman | section name; "Rahat antrenman" preset already ships |
| Drills | Alıştırmalar | El bombaları, Prefire, Retake, Aim ve DM ısınması, Execute |
| Dry run | Kuru prova | |
| Practice match / sparring clan | Antrenman maçı / sparring klanı | |
| Lineup library / Jump throw key | Lineup kütüphanesi / Jump throw tuşu | Turkish players say lineup, jump throw |
| Tactics | Taktikler | the tool |
| plan / Playbook / Saved throws | plan / Taktik defteri / Kayıtlı atışlar | |
| Plan trail | Plan izi | |
| Quick play | Hızlı oyun | |
| Match reviews / the coach | Maç analizleri / koç | |
| Quick bot test | Hızlı bot testi | |
| test range | atış poligonu | |
| Weapon Studio / Class Studio / Skin Studio | Silah Stüdyosu / Sınıf Stüdyosu / Skin Stüdyosu | pattern of Yaratık Stüdyosu; suffix after apostrophe (Silah Stüdyosu'nda) |
| Weapons & items | Silahlar ve eşyalar | |
| base weapon | temel silah | |
| class | sınıf | |
| power / ability | güç / yetenek | |
| sticker / recolor | çıkartma / yeniden renklendirme (verb: renklendir) | |
| Mode balance / Bot people / Bot chat | Mod dengesi / Bot insanları / Bot sohbeti | last two shipped |
| Bot voices | Bot sesleri | |
| voice pack / pack lines / live lines | konuşma paketi / paket replikleri / canlı replikler | "ses paketi" is the sound pack |
| Talk vs type | Konuşma mı yazı mı | how much bots speak instead of typing |
| Mic spammers | Mikrofon spamcıları | |
| Men and women | Kadın ve erkek | share of women = kadın oranı |
| Memory / Bots remember you | Hafıza / Botlar seni hatırlar | |
| Bot friends | Bot arkadaşlar | |
| looks (Photo, Model, Voice) | görünüm (Fotoğraf, Model, Ses) | |
| AI & voice (server tab) | AI ve ses | shipped |
| Overlay / overlay key | overlay / overlay tuşu | kept: Turkish players say overlay (Discord, Steam overlay); overlay'i, overlay'de |
| In-game menu | Oyun içi menü | |
| Phone page / Use on your phone | Telefon sayfası / Telefonda kullan | |
| borderless window | çerçevesiz pencere | |
| Share / share card | Paylaş / paylaşım kartı | |
| Steam Deck controls | Steam Deck kontrolleri | |
| Lineup (Career step, tonight's five) / the five | İlk beş / beşli | roster stays "kadro"; "Bu geceki ilk beş" |
| Get ready (Career step/button) / ready check (co-op) | Hazırlan / hazır kontrolü | |
| Scout them (Career step) | Rakibi incele | |
| off-night (co-op: aim practice or pickup that counts) | bireysel antrenman | keeps it apart from rest night "boş gece" |
| Get maps & more (page) | Haritalar ve daha fazlası | was "Daha fazlası" |
| Host / Create (sidebar hubs) | Sunucu aç / Oluştur | "Sunucu aç › Yeni sunucu", "Oluştur › Oyun Modu Stüdyosu" |
| drill / Build a drill | alıştırma / Alıştırma kur | "Oyna › Antrenman › Alıştırma kur" |
| speech model / order model / phrase matcher / written line | konuşma tanıma modeli / emir modeli / ifade eşleştirici / hazır satır | Talk to the bots = "Botlarla konuş" (shipped); threads = iş parçacığı |
| flag (bot chat condition) | işaret | "işaretini koyar" |
| a person (bot chat sections, human) vs someone | bir insan vs biri | keeps the host's filter split |

Settled in app-04 (editor, insights, Locker room):

- invalid solid / Triangulate = geçersiz solid (solid'ler) / Üçgenlere böl (busy "Üçgenlere bölünüyor…")
- Terrain (editor tool) = Arazi; Create / Sculpt / Paint = Oluştur / Şekillendir / Boya; Raise, Lower, Flatten, Smooth, Noise, Walkable = Yükselt, Alçalt, Düzleştir, Yumuşat, Pürüz, Yürünebilir; heightmap kept
- Surf ramp / Ramp tool = Surf rampası / Rampa aracı
- compile switch / compile profile = parametre / derleme profili; texture lights = texture ışıkları; sky box, decal, path corner kept
- Timings (editor panel) = Süreler; stuck spot = takılma noktası; hot spot = sıcak nokta
- Weapon test (simulator) = Silah testi; time to kill = öldürme süresi; win share = kazanma oranı; stock weapon = orijinal silah
- Locker room IRC client lines: "* konu değiştirildi: …", "* X artık Y olarak biliniyor", "* X çıktı (…)", "* X #kanal kanalından ayrıldı (…)", "* X away'e geçti (…)"; league bot lines formal ("veriniz"); fx.someone = "Bu oyuncu" ({{who}}: morali yükselir)
- forfeit = hükmen yenilgi ("hükmen yenilgi sayılır"); no-show = maça çıkmamak ("{{count}} kez maça çıkılmadı")
- overrule (the caller) = kararını geçersiz kılmak (button "Geçersiz kıl: bunu oyna"); suggest = öner; call (a plan) = taktik vermek, "Taktiği kim verir"
- trade (a kill) = trade etmek; timeout (match) = mola; Graveyard / memorial = Mezarlık / anıt; crest = arma; Away message = away mesajı
- transfer file (.lscareer, Hardcore move) = taşıma dosyası; world code = dünya kodu; tier (league editor) = kademe; IRC topic = (kanal) konusu
- editor 2.0 (app-04): Background pictures = Arka plan resimleri; Strength (picture opacity) = Belirginlik; falloff (sculpt brush) = Geçiş; Path corners (group) = Path corner'lar; Ramp tool labels: Yol, Yumuşak / Yaylar, Düz tepe, Uç kapakları, Clip katmanı, Yatış° (bank); terrain/ramp "Pieces" = parça; joints = birleşim
- Quick bot test steps / views: Isı haritası, Kullanılan rotalar, Çatışmalar, Takılma noktaları; mode balance tester = Mod dengesi (tool name); Test plans (Map simulator) = Planları test et, playbook = Taktik defteri
- Locker room chips: "{{who}}: seni daha çok sever / morali yükselir / sonraki maça as başlar / kenarda kalır" (label form, no suffix on {{who}}); IRC +m = "* X kanala +m modunu verdi"; +o = "* X kendine +o verdi"; pcw / ladder kept

Settled in app-01 (bot friends, memory, bot voices, Career site/league/coach):

- player card stats = Aim, Refleks, Soğukkanlılık, Takım oyunu, Utility, Saldırganlık (Aim and Utility kept, as players say them); tab Scouting = Gözlem (scouting report = gözlem raporu)
- sign (a player) = kadroya kat (button "Kadroya kat", both sexes); starter = as (as oyuncu, "as başlamak"); sits out = kenarda kalır; Rest (button) = Dinlen
- moment/memory (bots) = an / anı; forget / Forget me / Clear all = Unut / Beni unut / Hepsini temizle; nickname = lakap
- Soundboard (mic spammers) = ses panosu; clip = klip; Live lines voice model = canlı replik ses modeli
- cheating claim = hile iddiası; reputation = itibar (Şaibeli, Tanınmıyor, Saygın, Ünlü); verdicts Temize çıktı / Kanıtlanamadı / Suçlu; DERBY / GRUDGE = DERBİ / HESAPLAŞMA
- clan site: Shoutbox kept, hit counter = ziyaretçi sayacı, Clan radio = klan radyosu, Crest & tag = Arma ve tag
- Set Class (Studio node) = Sınıf ayarla (Class Studio text already uses it)
- Spray pool (bot sprays) = Spray havuzu; order files "Understanding what you ask" = Ne istediğini anlama (Küçük / Büyük)
- opening duel = açılış düellosu; full buy / save / force buy (round buys) = full alım / eko / force buy
- rivalry scale = Dostane / Rakip / Kızışmış / Kan davası; quiet rival = Sakin; head to head = Karşılıklı
- map veto: strike (a map) = (haritayı) çizmek ("Çiz: {{map}}", "{{map}} çizildi"); wild card kept
- weekend cup rounds = Çeyrek finaller / Yarı finaller / Final; third-place game = üçüncülük maçı; entry fee = giriş (ücreti)

Settled in game-01 (in-game dictionary: mode settings quoted by the Rules notes, Practice, classes, custom weapons):

- mode groups (F3 > Oyun modu) = Klasik, Deathmatch, Tek silah, Zombiler, Hayatta kalma, Hareket, Parti, RPG, Diğer modlar; Death Race kept (mode name); Practice mode = Antrenman
- in-game Loner-Strike menu (overlay fallback): Emirler (orders, said in team chat in English), Oylama, Mola (timeout), Botlar: ekle, çıkar; parsed calls marked "(İngilizce)"
- setting options, 2.0 bot/voice: Kadın ve erkek = Hepsi erkek / Çoğu erkek / Birkaç kadın / Yarı yarıya / Hepsi kadın; Konuşma mı yazı mı = Hep yazar / Çoğunlukla yazar / Biraz konuşur / Pub gibi / Çoğunlukla konuşur / Hep konuşur; Mikrofon spamcıları: Kaç bot = Nadir / Birkaç / Çok, Ne sıklıkla çalarlar = Arada bir / Sık / Sürekli, Mikrofondan müzik, Ses spamı; Duyulanı sohbette göster; Botlar taktik kullanır = Asla / Bazen / Her zaman; Botlar araç sürer = Asla / Bazen / Fırsat buldukça
- recurring option words: Serbest (Allowed), Yasak (Blocked; not Engelli, which reads as disabled person), Kaldırılır / Kalır (Removed / Kept), Kalsın (Keep), Sınırsız (No limit), Otomatik (Auto), Yarı fiyat / İki kat / Üç kat, "1 (oyununki)" (the game's own default), "(klasik ZE)" (classic ZE), "N rauntta bir", "N dalgada bir", "N sn sonra", "Bir insanı bekle / Botlar yine oynar" (bots-only games)
- HNS: Saklananlara HE / sis bombası, Sessiz adımlar = Kimse / Saklananlar / Arayanlar / Herkes, Boost (sırta çıkma) = Serbest / Takım arkadaşına yasak / Herkese yasak, Arayanlara bıçak darbesi, Takım değişimi = Arayanlar kazanınca / ..., Harita ışığı = Normal / Loş / Karanlık
- Last Stand / BR: Uçan yaratıklar = Kapalı / Raunt tablosuna göre / Daha erken; Hazırlık süresi; Dalgalar arası mola; Destek paketleri; Aynı anda düşman; Taşınan HE / flaş / sis bombası; İlk bölge daralması; Başlama şekli = Gökyüzünden atla / Yerde başla; Mermi = Kıt / Normal; Ölüm sandıkları; Takım lobisi; Kan kaybı süresi = Yere düşme yok / ...; Takım içi dost ateşi; 5. slotta iyileştirme eşyaları = Açık / Kapalı (sadece F ve menü)
- KZ / Deathrun / BB / SJ / SH: Checkpoint'ler = Serbest / Kapalı (sadece pro run); Hook hızı = Yavaş (klasik) / Normal / Hızlı; Süre göstergesi = Raunt sayacı / HUD / Kapalı; Kill komutu = Yasak / Serbest; X'in içinden geçme (semiclip); Botlar ikiye ayrılır = 4 botta / ...; Silah ve sınıf kilitleri = Klasik / Daha hızlı / Hepsi açık; Şut gücü = Yumuşak / Normal / Sert / Çok sert; Kale koruma alanı; XP kaydı = Kaydedilir / Sadece bu harita; Yetişme XP'si; Görev XP'si
- ZE / ZP / GG / MP: knockback = Geri itme (shipped); Zombi sıçraması = Tüm zombiler / İlk zombi / Son zombi; Enfeksiyon başlar = N sn sonra; ammo pack kept; İnsanlara sınırsız mermi = Kapalı / Yedek mermi / Şarjör değiştirmeden; Dondurucu bomba (frost nade); TK cezası; AFK ve TK'cıları kickle; Ölüler kimi izler = Herkesi / Kendi takımını / Kendi takımını, birinci şahıs; Alltalk kept; Galibiyet sınırı; Rehine yapay zekâsı = Condition Zero / Klasik 1.6; Geç katılanların seviyesi = 1. seviye / Ortalama seviye / En düşük seviye
- Practice in game: drill = alıştırma ("Hedef alıştırmaları", "Burada alıştırma kur"); lineup / jump throw / prefire / retake / execute / tap / burst / peek / spread kept; landed (lineup) = tuttu; kill challenge = Leş hedefi; part (in an execute) = görev ("Görevin: %s"); trail = iz; units = birim ("birim/sn"); Path preview / Real path = Yol önizlemesi / Gerçek yol; Flash check = Flaş kontrolü
- Classes / custom weapons in game: class = sınıf ("%s sınıfı dolu"), ability = yetenek, Abilities menu = Yetenekler; custom weapons = özel silahlar; buy zone = satın alma bölgesi; Saved throws = Kayıtlı atışlar
- Career feel lines: LIVE ON %d, LIVE! LIVE! LIVE!, MATCH POINT kept (lo3 era flavor); gl hf, iyi oyunlar; Scrapbook = Skor tabloları ("Career > Klan > Skor tabloları"); CHAMPIONS = ŞAMPİYONLAR

Settled in rust-01 (server.json 2.0 messages):

- co-op host (the friend whose app runs the career) = host ("host'un Loner-Strike'ı", "Host'tan yeni bir davet iste"); officer = yetkili
- Career settings › Storage = "Career ayarları › Depolama"; game feel (Career setting) = oyun hissi; Quiet hours (notifications) = Sessiz saatler
- custom league tiers: Division 1 (default first tier name) = 1. Lig; Tier {{n}} = Kademe {{n}}; My League = Ligim; take over (a clan) = devralmak
- move (a Real time night) = (geceyi) taşımak; vacation = tatil; claim (cheating) = hile iddiası; approach (transfer offer) = teklif
- weapon/class logic (Studio graph behind a custom weapon) = (silahın) mantığı ("{{weapon}} silahının mantığı"); sequence (model animation) kept: sequence, sequence tablosu
- compile stats labels: Brush'lar, Yüzeyler, Plane'ler, Leaf'ler (görünürlük), Marksurface'ler, Clipnode'lar (çarpışma)
- voice model (bot voices) = ses modeli; AI Conversation's model = AI sohbetinin modeli

Settled in app-06 (Weapon Studio, Skin Studio, Tactics, settings, servers, share, tools):

- hubs/pages: Library = Kütüphane (shipped server tab); Effects (was Fun & effects) = Efektler; Jump to (command palette) = Hızlı git; Back to game = Oyuna dön; Downloads & features = İndirmeler ve özellikler; More modes = Diğer modlar; Duplicate = Çoğalt (shipped)
- Tools groups: Stüdyolar, Test ve düzeltme, Harita ekstraları, İzle, Kişiselleştir; Export for any server = Her sunucu için dışa aktar
- Weapon Studio: item = eşya, power-up kept (power-up'lar); clip / spare ammo = şarjör / yedek mermi; reload kept (Reload, reload süresi); recoil kept (Recoil); spread = saçılma; pellets = saçma; fire modes Tekli / Otomatik / Burst / Pompalı / Sürgülü; spread kinds Lazer / Koni / Desen; Alt fire = Alternatif ateş; Part only = Sadece parça; split / children = bölünme / parça; fuse = fitil; homing = hedef takibi; Range (tab) = Menzil
- weapon powers (bh.*, nouns): Işınlanma, Geri itme, Kendini fırlatma, Çekme, Kanca, Bırakma, Dondurma, Yavaşlatma, Yakma, Zehirleme, İyileştirme, Can çalma, Mayına dönüşme, Patlatma, Hedef takibi, Kalkan, Yaratık oluşturma, Şarj etme, Mermi çalma, İşaretleme, Atılma, Jetpack, Görünmezlik, Çift zıplama, Duvara tırmanma, Aura, Çığlık
- weapon events named in help (nodes should match): On Weapon Fire = "Silah ateşlendi", On Weapon Hit = "Silah isabet etti", On Projectile Land = "Mermi yere düştü"
- Skin Studio: skin suffixes without apostrophe like spray (skini, skinin, skinler); recolor modes Tint / Hue / Color = Renk kat / Ton / Boya; sticker = çıkartma, Mirror = Aynala; slots Birinci şahıs / Elde / Yerde / Oyuncu modeli
- Tactics: Rush / Execute / Split / Default / Fake / Stack kept as plan names; Eko rush, Anti-eko, Kur ve tut, Tut ve retake; stop = durak, spot = nokta, group = grup; acts Devam et / Herkesi bekle / Burayı tut / Gir; buys Her zamanki gibi / Eko / Force buy
- share: card = kart, caption = açıklama, Story = Hikâye; own copy of the game (non-Steam) = kendi oyun kopyası

Settled in app-02 (Career: consequences, pace, team, overlay, Living world, cabinet, league editor):

- Consequences screens: Hardcore badge = Hardcore rozeti; "Was Hardcore / Was Real time" = Eskiden Hardcore / Eskiden Gerçek zamanlı; Fell (badge) = Düştü; Make it {{level}} = "{{level}} yap"; Replay this night = Bu geceyi yeniden oyna; Stops (history) = Duraklamalar; counted as leaving = çıkmak sayıldı; benefit of the doubt = şüpheden yararlanmak
- Real time: reminders = hatırlatmalar; vacation = tatil ("Tatile çık"); fell through (scrim) = suya düştü
- take over (a clan) = devral; expectations = beklenti; poaching = oyuncu kapma; loyalty / pull = sadakat / çekim; signing fee = imza ücreti; transfer fee (they leave, you get) = bonservis
- weekend cup / LAN entry = giriş ücreti; map pool = harita havuzu; Practice partner (league editor) = antrenman partneri
- Scrim reputation levels = Yeni / Maça çıkmıyor / Sallantılı / Güvenilir / Herkes seni istiyor
- Trophy cabinet looks: jersey patch = forma arması; engraved gun = isim kazınmış silah; MVP gold trim = MVP altın şeridi; clutch decal = clutch çıkartması; milestone = kilometre taşı; Highlights = Öne çıkanlar; Game feel = oyun hissi; Announcer = Spiker
- Living world pages: Gear shop = Donanım dükkânı; Away = Gelemeyenler; #pickup / PUG kept ("pickup oyunları"); How often = Az / Normal / Çok
- overlay: Window on top = Üstte pencere; orders = Emirler (Beni takip et, Burada bekle, B'ye git, Save'e geç, Bana AWP at); in-game menu bots line = "Botlar: ekle, çıkar"
- UI names with suffixes in quotes: "Seçmeler"den, "Odaklı"da, "Hızlı"da, "Mezarlık"ta, "Ana sayfa"dan
- home folder (Linux ~) → home klasörü (2.0 servers page; lead decision; shipped servers:newServer.thePrivateKeyYouLog still says ana klasör)
- Bot chat (botchat-01): Jailbreak KOS/rebels in bot chat = "isyancı" / "vurulacak" ("{site} kişi vurulacak"); hobby=church lines stay faith-neutral (ibadet, koro, vaaz); Locker room slots that arrive in English go after a label: "sen dedin: {said}", "dediğin olsun: {ask}", "{ask} falan yok"; {spot}/{place} take a helper noun, never a suffix ("{spot} tarafında", "{place} tarafına"); {moment_map} = "{moment_map} mapinde/mapindeki"; {moment_when} left out

Settled in app-03 (Bot chat editor, Class Studio, coach, co-op, downloads, Steam Deck):

- Bot chat page: section = bölüm, line = satır, condition = koşul, Loner-Strike's lines / Your lines = Loner-Strike'ın satırları / Senin satırların, turn off / on = Kapat / Aç, placeholder = yer tutucu, regulars = müdavim; group "Threads" = Konuşmalar ("Konuşmada: …"); flag = işaret; ops = eşittir / eşit değildir / en az / en fazla / büyüktür / küçüktür (numbers: tam / eşit değil / en az / en fazla / büyüktür / küçüktür)
- Class Studio: tabs Görünüm / Değerler / Silahlar / Yetenekler / Kimler seçebilir; stock player = normal oyuncu; effective health = efektif can; cooldown "Ready again after" = Tekrar hazır olma süresi; uses each life = Can başına kullanım; ability menu = yetenek menüsü; trigger = tetikleyici; Remix… = Remix'le… (Remix'lendi); presets Atılma, Çift zıplama, Jetpack, Duvara tırmanma, Depar, Görünmezlik, Kendini iyileştir, Takımı iyileştir, Kalkan, Çığlık, Dondurma, Patlatma
- coach: review = analiz ("Maç analizleri", "Analizi aç"); buys in tables = full alım / eko / force buy / tabanca; first death = ilk ölüm; "{{of}}, {{by}} tarafından öldürüldü" (no suffix on names); half-time tags İşe yarıyor / Kaybettiriyor / Sonraki devre / Yine {{side}} olunca
- co-op: "{{host}}'s career" = "Career sahibi: {{host}}"; Clans you play in = Oynadığın klanlar; Join a friend's clan = Arkadaşının klanına katıl; My player = Oyuncum; off-night = bireysel antrenman; league table heads O / G / M / AV, form badges G / M / B
- Downloads & hardware: threads = iş parçacığı, cores = çekirdek, memory (RAM) = bellek, graphics card = ekran kartı, processor = işlemci, disk = disk alanı; Light / Full / Base / Small / Big = Hafif / Tam / Temel / Küçük / Büyük; voice pack = konuşma paketi; seconds "sn", decimal comma (0,4 GB)
- Steam Deck (Steam's Turkish UI): Oyun Modu, "Düzeni Düzenle", "Klavye (WASD) ve Fare" template, Dairesel Menü, Görünüm düğmesi; key column values untouched

Settled in nodes-01 (Studio nodes: custom weapons, classes, powers, hints, Jailbreak, race, ZE):

- weapon events: Silah ateşlendi, Alternatif ateş kullanıldı, Silah isabet etti, Mermi yere düştü, Mermi oyuncuya değdi, Mermi sekti, Reload başladı, Özel silah çekildi, Özel silahla öldürüldü, Eşya kullanıldı, Özel silah satın alındı; nodes Eldeki özel silah, Özel silah elinde mi?, Özel silahı var mı?, Özel silahı al, Silah menüsünü aç; pins Namlu, Nişan yönü, Nişan noktası, Nişan alınan, Vurulan, Yüzey normali, Cepten kullanıldı
- class nodes: Sınıf seçildi, Yetenek kullanıldı, Sınıf ayarla, Oyuncunun sınıfı, Sınıfı bu mu?, Yetenek kullan (choices Yetenek 1..16), Yetenek bekleme süresini sıfırla, Sınıf menüsünü aç
- power nodes: Güç uygula ("Şiddet", "Uygulayan", "Uygulandı"), Güçleri temizle, Gücü var mı?; power names follow app-06's list: Yavaşlatma, Dondurma, Yakma, Zehirleme, İşaretleme (kırmızı parıltı), Geri itme, İyileştirme, Hız, Kalkan, Hasar artışı, Görünmezlik, Yerçekimi, Çift zıplama, Duvara tırmanma, Jetpack
- hint nodes: En yakın / Rastgele ipucu noktası, Tüm ipucu noktaları; kinds as toolsCommon ships: Kamp noktası, Sniper noktası, Tutma noktası, Buton, Üs noktası, Zıplama, Eğilme, Kaçınma bölgesi
- Jailbreak nodes: Komutan oldu, Emir verildi, İsyancı oldu, Freekill yapıldı, Son istek başladı / bitti, Hücreler açıldı, Şu anki komutan, İsyancı mı?, Emir ver (Yerinde kal, Komutanı takip et, Şuraya git, Emri iptal et); kill on sight in help = "görüldüğü yerde vurulacak"
- race / ZE nodes: Yarış başladı, Checkpoint geçildi, Tur bitti, Yarışçı bitirdi, Yarış bitti, Yarıştaki sırası; İlk zombi seçildi, Enfekte oldu, İnsan butona bastı, Kaçış açıldı, İnsan kaçtı, Kaçış raundu bitti, Zombi mi?; Bot Say = "Bota yazdır" (pin "Yazdı")
- in-game Loner-Strike menu orders follow app-02's overlay labels: Beni takip et, Burada bekle, B'ye git, Save'e geç, Bana AWP at
- Career Hardcore 'Fell' badge → Öldü / Bir kez öldü (lead: 'düştü' reads as relegated)

Settled in app-05 (Locker room events/chat, Looks, People named bots/hobbies, Practice, test range, nav):

- Looks (button/dialog) = Görünüm ("{{name}}: görünüm"); Mic spam (a person's setting) = Mikrofon spamı (Kişiliğe göre / Asla / Müzik / Ses klipleri); Automatic (model/voice) = Otomatik
- Named bots (People tab) = İsimli botlar; Hobbies = Hobiler; a hobby's "In {{lang}}" box = "{{lang}} karşılığı"; How common = Ne kadar yaygın
- Locker room: pistol round = pistol raundu; division (in sentences) = lig ("{{division}} ligi", "bir alt lige düşmek"), relegation = küme düşmek; flame / flaming kept (flame atmak); carry = sırtlamak; IRC "sets away" = away'e geçti, "sets topic" = konuyu değiştirdi
- overlay pin / unpin = Sabitle / Sabitlemeyi kaldır ("Sabitlendi"); radar (was overview) = radar, "(overview)" once in explanations; Playtest cross-link = Test et
- off-night (Practice review) = bireysel antrenman ("Bireysel antrenman say"); landed % = Tutan %; Throw kinds = Durarak / Eğilerek / Koşarak atış, Jump throw kept
- bot orders (misc.botCommands.lines, Turkish phrasings): ben deyince gir, sessiz ol, dağılın, önce sen gir, yolumdan çekil; 2 dakika b'yi tut, bomba kurulana kadar, raunt bitene kadar, dur diyene kadar; beni boostla, kurarken beni koru, peek atma beni bekle, şu kapıyı kolla, ateş etme, adamın canı az, clutch'ı bana bırak; yelek al, şu silahı al, tabancana geç, silahını sakla; bölgeye flaş atar mısınız, flaş alın, tünele gelince b'ye flaş; daha kurma, bombayı koru; strat ruleti, simon diyor ki zıpla, benle bıçak kapışması, b'ye yarışalım, sonraki raunt sadece tabanca; beni taklit et, çılgın bi şey yap, conga dansı, korumam olun, havaya sık, silahını at, disko, dans et, bana laf sok
- editor entity form field names (Collision, Custom, Box…) come from the game's entity definitions and show in English: quote them in English
- Creature Studio: Movement (fly.movement) = Hareket şekli; Moves toggle = Hareket (shipped); Fly = Uç; hover range = Havada durma mesafesi
- (top-up) Add existing servers: nav Add one you already run → **Zaten çalıştırdığın birini ekle**; Remove from this computer only → **Yalnızca bu bilgisayardan kaldır**; start option (server) = başlatma seçeneği; call a plan (game) = call etmek
- (top-up v2 correction) nav Add one you already run → **Zaten çalıştırdığın bir sunucuyu ekle** (= shipped Servers button servers:servers.addOneYouAlreadyRun), not «…birini ekle»; server state stopped = «durdu» (nav:serverState)
