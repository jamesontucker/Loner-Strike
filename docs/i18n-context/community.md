# community: Community (browse, install, publish)

Tools, Share, Community: a catalog of things other Loner-Strike players made (maps, Game Mode
Studio modes, prefabs, sprays, creatures, textures), listed from GameBanana plus Loner-Strike's
own index with badges (works with bots, checked with bots). Players try one in a click;
creators publish their own (Publish checks it, makes a package, they upload it to GameBanana,
then add the page to Community). Also: Installed, Yours, reports, credits and permissions, and
a server's Community content tab.

## Terms
- **creation**: anything shared here (map, mode, prefab, spray, creature, textures).
- **GameBanana**: the community mod site where files are hosted; keep the name. Its UI words in
  sentences (Technical tab, Tags, Custom Tag, Authors / Credits module, Prefabs, Skins, the
  Counter-Strike 1.6 section, submit page) refer to GameBanana's English interface: keep them as
  GameBanana shows them (in English), maybe with a translation in parentheses.
- **LonerStrike**: the tag value typed on GameBanana: never translate.
- **the Loner-Strike list**: Loner-Strike's own index of creations (badges, bot data); the app falls
  back to it when GameBanana doesn't answer.
- **publish**: prepare and list a creation (check, package, upload, add). **package**: the zip
  Publish makes. **unlist / list again**: hide from or show again in Community.
- **remix**: an editable copy of someone else's creation, credited to the original.
- **prefab**: a saved group of brushes and entities from the map editor, reusable in other maps.
- **editable source**: the project and a Valve 220 `.map` so others can edit the map.
- **bot nav / map knowledge / callouts / radar (overview)**: what makes bots play a map well
  (see doctor.md, navfix.md, callouts.md, overview.md).
- **badges**: Works with bots, Checked with bots, Featured, Made with Loner-Strike.
- **credits / permissions**: who made each file the creation uses and whether it may be shared
  (`yes`, `askFirst`, `offerSameRights`, `no`: GameBanana's permission choices).
- **ported**: taken from another game (allowed only non-profit with credit).
- **Must fix**: a check that blocks publishing (a status label, keep it short and imperative).
- **moderator**: a Loner-Strike team member who reviews reports and new listings.
- **next map change**: a running server swaps in a new version at the next map.
- **FastDL**: fast HTTP downloads for players joining a server; keep the term.
- Keep untranslated: GameBanana, LonerStrike (tag), Discord, README, `.res`, `.map`, Valve 220,
  GoldSrc, Hammer, J.A.C.K., zip, PNG/JPEG, map names (`deDust2CsOffice` is an example list).

## Placeholders
- `{{name}}`, `{{title}}`, `{{name2}}`: a creation's name. `{{author}}`, `{{named}}`: a person.
- `{{map}}`, `{{mode}}`: map or mode names. `{{join}}`: a comma-separated list of names.
- `{{note}}`, `{{why}}`, `{{reason}}`, `{{error}}`: another sentence or a server's reason (may be English).
- `{{ago}}`: "3 days ago"-style text from `daysAgo`/`hAgo`. `{{toLocaleDateString}}`: a date.
- `{{part}}`, `{{author}}` in `community`/`community3`-`5`, `communityOpensPage`, `remix3`,
  `remixPackagePageCredit`: an optional fragment such as `by2` (" · by Someone") or empty.
- `installed2`: `{{kind}}` a kind word (Map, Spray...), `{{author}}` optional " · by ...".
- `installed`: `{{sprayNote}}` is `pickGetMoreSprays` (starts with a space) or empty.
- `inThePackageTheMap`: `{{nav}}` is `botNav2`, `{{knowledge}}` is `botMapKnowledge2` (both start
  with ", "), `{{files}}` is `fileUses_*` or `files2` (" and its files").
- `botSimulationMinBotsStuck`: `{{verdict}}` is `noRealProblems` / `realProblemsFound` /
  `fewThingsWorthLook`, `{{falls}}` is `falls` (", N falls") or empty, `{{coverage}}` is
  `botsUsedMap` or empty.
- `removeServersCarryingItDrop`: `{{files}}` is `fileUses_*` or empty.
- `mapSharePermissionCredit`: `{{part}}` is `someoneElses` or `makers` ("the maker's").
- `needsPackageReadmePage`: `{{parts}}` a list of requirements (`botBrainVersionOrNewer`...).
- `orBetter`: `{{ok}}` a badge or rating. `lastRun`: `{{verdict}}` as above.
- `likesDownloads`: `{{category}}` an optional " · category" fragment.
- `lonerStrikeSComponentsThey`, `creatures`: keep `<mark/>` and `<span>`; `{{components}}`/`{{types}}` names.
- `updateLonerStrikeToSee`: `{{ending}}` an optional end of sentence.
- `thanksTheLonerStrikeModerators`: `{{about}}` is `about` (" about X") or empty.
- `waitingNextMapChange`, `waitingNextMapChange2`: `{{waiting}}` a count or names.
- `files3`, `brushesPlainMapGoldsrc`, `entities`, `screenshotsBeside`: package summary pieces;
  `{{part}}` continues the list.
- `mostScreenshots`: `{{MAX_SHOTS}}` a number. `anythingThatHelpsOptionalCharacters`: `{{left}}` a number.

## Keys
- Sentences split into pieces around links or buttons (keep them readable in order):
  `gamebananasTechnicalTabUnder2` + `value` + `titleStayEmptyPress`/`titleStayEmptyPress2`;
  `gamebananas` + `section` ("section (") + `tabUnder` + `screenshots2` ("), with the screenshots.");
  `add` (", add a"), `unchanged` ("unchanged in the"), `nameAboutAddMaps` (starts with ". ").
  Ask in the Discord or check the page if the order can't work in your language.
- Fragments starting with " · " or ", " (`game`, `default`, `picked`, `picked2`, `badgesMayMissingEarlier`,
  `flaggedGamebananasVirusCheck`, `notSomethingAppInstalls`, `oneLonerStrikeLists`, `updatesAvailable_*`,
  `fileUses_*`, `files2`, `uploaded`, `namedLikeMap`): appended to other text; keep the leading punctuation.
- `kind` values: `map2`, `gameMode2`, `prefab`, `spray`, `textures`, `creature`, `other`: filter chips and
  card labels. `gameMode` ("GAME MODE") is drawn in capitals on the cover card image.
- `i` ("I have") + `permissionShare` + `iHaveTheRightTo`: checkbox texts; keep `<a>` around "Terms".
- `pasteTheAuthorsCreditsCopy`, `waitForGamebananaSFile`: keep `<b>`.
- Badges: `installed3`, `installedCommunity`, `updateAvailable`,
  `youHaveIt`, `worksBots`, `checkedBots`, `featured`, `madeLonerStrike`, `mustFix`, `worthLook`: short badges.
- `try` ("Try it"): install and play in a click (main button). `get` / `getEverything`: install with requirements.
- `checked2` ("Checked only"), `bots2` ("With bots"), `any`, `all`, `newest`, `mostLiked`, `sort`: filters.
- `report`, `reportCreation`, report reasons (`doesntWorkCrashesMissing`, `looksHarmfulMalwareSomething`,
  `offensiveInappropriate`, `someoneElsesWork`, `isntLonerStrikeCreation`, `somethingElse`): options.
- `madeMe`, `made2`, `notSaying`: answers to "Did you make this map?" (`makeMap`).
- `commercialUse`, `useMapShare`, `freeInstall`: permission rows (start with "· " or end with ":").
- `entry` ("Entry"): a Community listing. `creation`/`creations`: the shared things.
- Step numbers appear in sentences ("in step 3"): keep the numbers.
