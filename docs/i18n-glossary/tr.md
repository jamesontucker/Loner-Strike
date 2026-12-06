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
- **Beta**: Steam's Turkish and Turkish players use it.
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
