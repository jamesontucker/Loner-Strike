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

## Gameplay terms

| English | Turkish | Notes |
|---|---|---|
| round | raunt | "raunt" (raundu, raunda); "el" only in chat-like lines ("bu eli aldık") |
| match | maç | |
| map | harita | map names never translated |
| game mode / mode | oyun modu / mod | |
| bot / bots | bot / botlar | |
| bomb | bomba (C4) | "bombayı kurmak" (plant) |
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
| spawn / respawn | spawn / yeniden doğma | "doğma noktası" in long explanations |
| buy / buy menu | satın al / satın alma menüsü | |
| freeze time | donma süresi (freeze time) | |
| knife | bıçak | knife round = bıçak raundu |
| AWP, Scout, Deagle, AK, M4 | same | weapon names as the game shows |
| HE grenade | HE bombası | flash = flaş, smoke = sis |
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
| install / reinstall | kur / yeniden kur | not "yükle" (that's upload) |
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
| Studio / Game Mode Studio | Studio / Game Mode Studio | name, keep |
| Game Mode Menu | Game Mode Menu | name of in-game menu, keep; F3 |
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
Eski toprak (Old-timers), Veteranlar, Tam odak (Locked in), Tanrılar, Hileciler.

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
| creature / creature type | yaratık / yaratık türü | Creature Studio kept |
| kinds of people (people.ini) | insan tipleri | |
| graph (Studio) | grafik | Timeline, Tick, Update, node kept |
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
| event / Custom Event / Event Graph | event / Custom Event / Event Graph | event'ler; "event grafiği" in sentences |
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
| track / key (Timeline) / tangent | track / key / tanjant | keyframe kept |
| map marker / map advice | harita işareti / harita önerisi | |
| Context Sensitive | Bağlama duyarlı | |
| Tool names | Harita editörü, Harita doktoru, Harita simülatörü, Nav düzeltici, Callout'lar, Radar yapıcı, Nişangâh ve config, Bot insanları, Spray yapıcı, Harita görüntüleyici, Replay, Demolar, Texture ve modeller, Topluluk | Studio names kept |
| crosshair | nişangâh | |
| recording (Replay) | kayıt | |
| History & restore / version | Geçmiş ve geri yükleme / sürüm | |
| focus mode | odak modu; button "Odak" | |
| frame (camera verb) / frame (sprite) | odakla / kare | |
| hint (map hints) | ipucu | camp/sniper spot = kamp/sniper noktası, hold point = tutma noktası, avoid zone = kaçınma bölgesi, preferred route = tercih edilen rota |
| layers / heat map / cover / wallbang | katmanlar / ısı haritası / siper / wallbang | |
| orbit / fly / top-down (camera) | Yörünge / Uç / Kuşbakışı | |
| units (game) | birim | |
| see-through / clear (color) | saydam | |
| click (in key combos) | tık | "B + tık", "Shift+tık" |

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
| play styles | Rusher, Gezgin, Lurker, Temkinli, Kampçı, Bıçakçı, Ninja, Bombacı, Görev oyuncusu | |
| talk / temper / warmth | Konuşma (Sessiz, Az konuşan, Geveze, Spamcı) / Sinir (Sakin, Tiltçi) / Sıcaklık | |
| admin wannabe / passing through / often away | admin özentisi / uğrayıp geçen / sık sık AFK | |

## Map tools, config, plugins, demos (added with navfix/playercfg/plugins/doctor/health/assets/callouts/overview/demos)

| English | Turkish | Notes |
|---|---|---|
| reach check | erişim kontrolü | "botlar oraya gidemiyor / geri dönemiyor" |
| link / unlink (nav) | bağlantı, bağla / bağlantıyı kopar | both ways / one way = iki yönlü / tek yön |
| drop (one-way) | düşüş | |
| hiding spot | saklanma noktası | |
| crouch / jump / precise / no jump | Eğil / Zıpla / Hassas / Zıplama yok | nav attributes |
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
| wave held / overrun (Last Stand) | dalga tamam / üs düştü | |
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
