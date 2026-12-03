# tr validation: what was applied

Inputs: two independent reviews of all player-facing text (A: 521 findings, B: 424) and one of
the Studio node catalog (72 blocks, many covering several keys). The A and B rows named 647
distinct keys; 298 of those were named by both, and the better wording won.

- **Applied: 646 of 647 keys** (as proposed, the better of A or B, or with small wording changes
  so they fit the sweeps below), plus all 72 node blocks.
- **Rejected as written: 1 key** (below). In 32 other keys neither proposal was taken word for
  word because a sweep settled the wording (respawn, lost track, bot buttons). Those are listed
  under the picks.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game GMS_GM_BOTSTYLE_V | "Locked In" → "Tryhard" | "Tam odak" is the glossary's name for this bot style and is shared with the app's bot style list. "Tryhard" is also a put-down, not a lobby type | kept "Tam odak" |

## Picks between A and B (and small changes)

- **Respawn**: A and B proposed "yeniden doğ" / "yeniden doğur" / "respawn et" in different
  keys. "Yeniden doğur" still reads as "give birth again", and the transitive form can only be built
  from "doğurmak". The one wording for both the app and the game is now **respawn**:
  - "respawn olmak" when it is intransitive (Respawn ol, respawn oldun, respawn olunca)
  - "respawn etmek" when it is transitive (Ölüleri respawn et, the node "Respawn et")
  - the noun stays "respawn" (Respawn gecikmesi, Respawn noktası, "3 sn sonra respawn")

  This applies to quick.respawn, GM_QUICK_RESPAWN, GMS_GM_AUTORESPAWN / gm_autorespawn, players
  all.respawn / respawning / busy.respawn, and pbr_deathmatch.
- **Lost track of X**: A's and B's "durumunu kaybettik", "durumu artık görünmüyor" and "durumuna
  ulaşılamadı" became one phrase, **"X'in izini kaybettik."**, in 9 keys.
- **Bot −/+ buttons**: misc.quick and bots now both read "Bir bot çıkar" / "Bir bot ekle". B's
  "Bir bot azalt" and "Bir bot daha ekle" were not used.
- **Helper nouns**: where one reviewer quoted a name with a glued suffix ("Kur"a) and the other used
  a helper noun ("Kur" düğmesine), the helper noun won for buttons and settings.
  - buttons: düğmesine
  - settings: ayarını
  - tabs: sekmesinde
- **GMS lines shared by game and modeSettings**: these must say the same thing in both places.
  - GG_NADE_GLOCK: "El bombası seviyesinde tabanca" (B)
  - BOT_ALLOW_ROGUES: "Bazıları|Yok"
  - AUTO_RELOAD: "Otomatik şarjör değiştirme"
  - LST_LIVES: "Kâbus zorluğunda can sayısı" (no apostrophe on a common noun)
- **Busy labels**: backup's "Putting back…" is "Geri yükleniyor…" (B), to match prefsBack "geri
  yüklendi". playercfg and overview keep "Geri konuluyor…".
- **"Host etmiyor"**: play and nav "{{game}} is open, but not hosting a game" now read "bir oyun
  host etmiyor" with the game's own "New Game" menu name. B's "kurulmuş" was not used, because it
  reads as "installed".
- **Creature sound events**: "Hits" became "Vurur" instead of A's "İsabet ettirir"; "Misses" is
  "Iskalar". Both are verbs, like the rest of that list.
- **Nade thrower**: "El bombası meraklısı" instead of A's "El bombacısı", which isn't Turkish.
- **Spray**: sprayInstalledPressT and the server toast both read "spray atmak".
- **Studio nodes**: the 7 cast nodes said "Oysa çalışır." ("whereas it runs"). The reviewer's
  "Öyleyse" was still vague, so both cast pins now say what they test:
  - Success: "Entity bu türdeyse çalışır."
  - Failed: "Entity bu türde değilse çalışır."

## Patterns swept across all of tr (app, nodes.json, loner_tr.txt)

- **Bare UI names with a glued suffix** (about 160 strings): Ayarlar'da, Kur'a, Şimdi güncelle'ye
  and the like.
  - In sentences: quoted, with the suffix after the quote ("Ayarlar"dan, "Pluginlerim"de,
    "Hedef"in).
  - Short buttons get a helper noun instead: Modlar sayfasını aç, Sesler sayfasından açıp kapat,
    Modum panelini katla.
  - Paths: "Araçlar › Topluluk" bölümünde.
  - "Topluluk" declines as the common noun it is: topluluğa ekle, topluluktan kuruldu.
  - OS dialogs: "İzin Ver", "Çöp Sepeti", "Windows Ayarları › Uygulamalar".
  - CS's own menus stay in English ("Find Servers", "New Game").
- **Grenade "bomba" → "el bombası"** (bomba is the C4 only), in:
  - modeSettings / GMS, VP_LIST_NADES, LST_BUY_AT_THE_BASE
  - buy~allow, ent~spawn_weapon
  - people, playercfg, admins, rules, misc, setup, play

  "Sis bombası" (smoke) stays.
- **Respawn** (see above): about 40 strings in app, nodes and game. "Doğma noktaları" (spawn
  points) became "Spawn noktaları".
- **Install = kur**: updates "kuruluyor", "kurulurken", "kurulamadılar". Restore keeps "geri yükle".
- **Glossary terms**:
  - texture, not doku; spray, not sprey (the aerosol "sprey kutusu" stays); entity key = key
  - world (entity 0) = world; creation = eser
  - shop = Dükkân; built in = Yerleşik (no Dahili or Hazır)
  - crouch = eğil (no çömel, except in the teabag "çömel-kalk")
  - Bot insanları; Eski toprak
  - bullet hits = kurşun; ammo counts stay mermi
- **Busy and done labels**: "Çalışıyor…" → "İşleniyor…", "Tamam." → "Bitti.", "konuyor…" →
  "konuluyor…".
- **"X's own" and "another"**:
  - "kendisi" (itself) → "kendi X'i" (oyunun kendi sesi, türün kendi ayarı, Oyunun varsayılanı)
  - "başka biri" (someone else) → "başkası" / "başka bir entity", for things
  - "kendininkini" on buttons and blurbs → "kendi dosyanı / yaptıklarını / eserlerini"
- **Placeholders without a case ending**: "Verb: {{x}}" or a helper noun ({{key}} tuşunu, {{name}}
  sunucusunun, {{game}} oyunundan, Sunucular: {{tab}}).
- **Studio nodes**:
  - Creature Attack "Yaratığı saldırt", so the meaning is no longer reversed
  - event~player_hurt.cost written from scratch; it was a broken "Runs on X" template with English
    left in it
  - pins named in help are quoted ("Evet" ya da "Hayır" çıkışına, "Döngü gövdesi" çıkışını,
    "Hedef" pin'ine bağlanan)
  - array titles name the array ("Array'e ekle", "Array'i ters çevir")
  - "Bağlantıyı çöz", "Açık hava", "Çapraz çarpım", "Donma"
  - count titles: "Hayattaki yaratık sayısı" and the like
  - Limits names in help match studio.json
  - "raunt" declined right (raundun, raunttan)
  - "16.000", "10.000"
- **Trigger volume**: studio.json limits.trigger_volumes / volume_members said "tetik hacmi". They
  now say "tetikleme alanları" / "Bir tetikleme alanındaki şeyler", the same as the glossary and
  every use in nodes.json ("Tetikleme alanı").

## Glossary (docs/i18n-glossary/tr.md)

Added or changed:
- the rule for UI names in sentences (quotes, suffix after the quote or on a helper noun, paths,
  "düğme"); "Topluluk" as a common noun
- "başkası", not "başka biri"; "kendi X", not "kendisi"
- İşleniyor… and Bitti.; "X'in izini kaybettik"
- CS and OS menu names; respawn (respawn olmak / etmek, no doğ-)
- grenade = el bombası (bomba = C4 only); bullet = kurşun vs ammo = mermi
- kur for updates; yerleşik; dokümanlar
- the bot −/+ labels; Yıldızla / Gönderme; revoke = yetkiyi al
- Eski toprak; El bombası meraklısı; eğil everywhere
- the node title and pin fixes listed above ("Validation fixes (2026-12)"); Respawn "Respawn et"

## Checks

- `i18n-check.py tr`: no PROBLEM lines, 100% (app 12183, nodes 8718, game 1290).
- `i18n-langcheck.py tr`: 62 hits, the same set as before the changes (names, key combos, cvars).
- `i18n-studio-nodes.py --check` and `i18n-game-to-app.py --check` both pass.
- modeSettings.json was regenerated from loner_tr.txt. Running the generator also rewrote
  lv/modeSettings.json, which was left unstaged for the lv agent.

## Code bugs

None found. Neither review nor the sweep turned up a string that the code builds from pieces or
leaves out of the catalog for Turkish.

## QA

- Spray maker › layers: `spray:aa` "Aa Şğ" → "Şğ": the text layer's glyph sample wrapped in its
  28 px box and was cut (tools visual QA, I18N-QA-tools.md).

## Delta review (480 keys added or reworded after the main round)

Inputs: A (8 findings) and B (8); 6 keys overlapped. **Applied: 9 of 10 unique keys**, rejected 1.

- JB_WARN / JB_WARN_HUD → "Söyleneni yap" (A; closer to "do as you're told" than B's "Emirlere uy").
- JB_SIMON_START plural "yapın" (both); JB_HNSDAY_OTHER "ava çıkar" (both); JB_SPECIAL_LATE
  "ancak … başlatılabilir" (both); JB_GAME_OVER_OTHER "%d kişi elendi", JB_TOSS_WIN "%d birime karşı
  %d birim" (A); editor commandPalette.putBackPresetKeys with hazır ayar + geri yükle (B); node
  game~amx_command.risk (B's "gerçekten var olan haritalara geçiş").
- Rejected: B studio debugLog.round "{{round}}. raunt": health.json's round labels say
  "Raunt {{round}}"; kept the same label style.
- Cross-language: risk.question / trust.settingsRisky.note and the related community
  modeMoreOwnGame now say "sadece kendi oyununu değiştirmekle kalmıyor" (was a calque).
  kits.marks is "İşaret" (the glossary's marker noun) already.

Patterns swept: sen/siz mix in group calls: every JB_SIMON_*, JB_PLAIN_* and JB_REACT_* command
is now plural (eğilin, kalkın, zıplayın), matching RL_START / HIDE_START; one-player lines (JB_WARN,
zone warnings) stay singular. Warden voice: "dediğimi" kept only in JB_REACT_START, which is the
warden's own call in English too. -lan/-len verbs: only "elenir" (correct passive) left.
