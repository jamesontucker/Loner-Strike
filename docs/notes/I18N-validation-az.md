# az validation: what was applied

Inputs: two independent reviews of all player-facing text. A had 229 finding blocks, 48 of them on
the Studio node catalog. B had 158 blocks, 27 of them on the node catalog. Many blocks group
several keys. Where A and B flagged the same key, the better wording won, and some pairs were
merged.

- **Applied: A 226, B 156.** These went in as proposed, as the better of A/B, merged, or with small
  wording changes so they fit the sweeps below. In the node catalog, all of A's 48 and B's 27 were
  applied.
- **Rejected as written: A 3, B 2** (below). Each of those keys still got a fix.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| B health/match/plugins/rules freeze time | "dondurma vaxtı" everywhere | "dondurma" reads "ice cream" (A's point); decision: «donma vaxtı» | «donma vaxtı» in app, game (GMS_MP_FREEZETIME, SC_PAUSE_CALLED), Studio, glossary |
| B games botStyleNote.4 | "ardıcıl atəş açır və çox boşa vururlar" | Players say «sprey edir» for spraying bullets | A's "sprey edir və çox vura bilmirlər" |
| A doctor/health/panels cover | «gizlənmək üçün yer» | Too long for a label, and A's helper 2 proposed «sipər» for the same term | «sipər» everywhere («Sipər», "sipərin arxasına") |
| A spray speech, addSticker.bubble | «Söz buludu» | The app already says «danışıq buludu» (speechBubbleOneAlmost) | «Danışıq buludu» |
| A assets addOwn / makeOwn | «Öz faylını əlavə et» / «Özün yarat…» | Uses the sən form | «Özünüzünkünü əlavə et» / «Özünüzünkünü yarat…», as in tools |

## Picks between A and B (and small changes)

- Made for: B's «Hazırlandığı rejimlər» / " (hazırlandığı rejim)" (A: «Hansı rejim üçün»). The
  budget panel's menu path follows it.
- "up to {{max}}": B's «ən çoxu {{max}}».
- nav gameSwitch.back: A's «Öz oyunuma qayıt», the same as where.back.
- friends which.which: A's «Hansını seçməli?».
- CP_GEAR_HEALS: B's «Enerji», which matches CP_HEAL_DRINK.
- people: B's «Qumbaraçı», «heç fikir vermir» and community madeMe «Özüm hazırlamışam». A's
  girlfriend_guy «Sevgilisindən danışan».
- studio inspector.autoplays: B's «işə düşür».
- overview putOldOverviewBack: B was right that this is the done toast: «Köhnə radar şəkli geri
  qaytarıldı.»
- JB_RULES_2: shortened further («… Qalanı freekill-dir.») so it fits in one chat line with the
  [Jailbreak] tag.
- serverExtras kickers: A's picker labels («Tamaşaçılara keçirmə vaxtı», «Sonra kik vaxtı», «Kik:
  neçə yoxlamadan sonra»). youTheHostNeverAre: «Sizə (server sahibinə) də heç vaxt toxunulmur.»
- Decisions: «siz» stays; Player Spawned = «Oyunçu spawn oldu» (studio canvas.start too).

## Patterns swept across all of az (app, nodes.json, loner_az.txt)

- freeze time: «donma vaxtı», about 33 strings (app 10, game 2, nodes 21). GM_PACT_UNFREEZE is
  «Buzdan çıxar».
- overview: the Radar maker and the Map doctor now say «radar şəkli» / «Radar yarat» (31
  strings). «overview rejimi» / «overview düyməsi» stay only for the spectator mode and key.
- Endings glued to «…» (7 strings) and to placeholders (9 strings): they now use a helper noun
  («Tarixçə» bölməsində, «Dərc et» düyməsinin), «ən çoxu {{size}}», or a colon form. Bare «X» basın
  / basanda / işlədin / sınayın became «X» düyməsini … in 34 strings.
- Saving: «yadda saxla / yadda saxlanıldı / yadda saxlamadan» (about 25 strings).
- copy: «surət» became «nüsxə» in 30 strings.
- falls: from a height is «düşmək / düşmə» (app 20, nodes 22). A knock-down stays «yıxılmaq».
- cover: «sığınacaq» became «sipər». Shoot through walls is «divarı deşib vurmaq (wallbang)».
  noclip is «divarlardan keçib uçmaq».
- «qüvvəyə minir»: replaced in all 14 strings (app 13, game 1) by «işləyir / tətbiq olunur».
- dedicated server is «ayrıca server» (10 strings). host as a person is «server sahibi» / «oyunu
  açan». «host etmək» became «server açmaq».
- nav area: «sahə» became «zona» across the Nav fixer, its tool blurb and its server errors (73
  strings).
- recording: «yazı» became «qeyd / oyun qeydi» (18 strings).
- Other wording fixes:
  - «çox çoxdur» became «həddən artıq çox» (16).
  - «alınmamağa davam edərsə» became «yenə alınmasa» (4).
  - «X-siz üçün boş qoyun» became «X istəmirsinizsə, boş qoyun».
  - Disconnects are «bağlantısı kəsilir» (9).
- Turkish «kimlik» became «həqiqilik». «sönülü» became «söndürülüb / söndürə bilərsiniz».
- claim (Loner-Strike roles) is «sahibliyi təsdiqləmək», across moderation and server (19).
- Node catalog (helper):
  - Perk names match the game's CP_PK_*.
  - Sound Loop is «Təkrarlanan səs».
  - Strip Weapons is «Silahları əlindən al».
  - Attach To is «Bərkit».
  - The living is «sağ oyunçular».
  - Multiply is «əmsala vurur / ×».
