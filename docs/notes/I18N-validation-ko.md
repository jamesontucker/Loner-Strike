# ko validation: what was applied

Inputs: two independent reviews of all player-facing text, each with helpers for the Studio node
catalog, the editor/tools and the game file. A: 168 findings, B: 127 (295 in all; about 30 keys
were named by both). Where both named a key, the better wording won, and some pairs were merged.
Sweeps of the patterns below changed about 670 strings in all (app, nodes.json, loner_ko.txt).

- **Applied: A 163, B 118** (as proposed, the better of A/B, merged, or with small wording changes
  so they fit the sweeps below).
- **Rejected as written: A 5, B 9** (below). Each of those keys still got a fix.

## Rejected, with reasons

| Finding | Proposal | Why not | Done instead |
|---|---|---|---|
| A game CP_PK_LIGHT_FEET_T | "속도" | The other perk tags shorten the perk name (빠손, 빠부, 더탭) | B's "발빠" |
| A game GM_ADDON_NAME_HOOK, VP_AB_HOOK | "그래플링 훅" | The app calls the add-on 갈고리 everywhere (mods, admins) | "갈고리" (drops the doubled "훅") |
| A navfix botsWorkNavSightlines | 월뱅 → 벽샷 | The app uses 월뱅 in three places, the game file 벽샷 once | the other way: game GMS_GM_HACK_WALLBANG → 월뱅 |
| A getMore whoSees | "{{name}}: 누구에게 보일지" | A heading; B's noun phrase reads cleaner | B's "{{name}} 표시 대상" |
| B nav waiting.gameOpenComputer / gameOpenPhone, play start.openNotHosting | "켜져 있지만 연 게임이 없어요" | Still uses 열다 for hosting next to "내가 연 게임" | A's "켜져 있지만 아직 방을 만들지 않았어요", "내가 방장인 게임" |
| B misc playVoice.pttReady | "{{key}}(을)를 누른 채" | Fallback particle where a noun fixes it | A's "{{key}} 키를 누른 채" |
| B toolsCommon fillsWindowTool | "을 누르면 도구가…" | The code puts a space after the bold label, so it renders "집중 을 누르면" | "모드로 이 도구를 창 가득 펼쳐요" ("집중 모드로 …") |
| B studio/nodes spatial~nearest_entity.help | "없으면 없음이에요" | Stiff | A's "없으면 비어 있어요" |
| B studio/nodes random~weighted.in.items | "항목 목록" | The node's own output is ‘항목’; the help already says it's a list | A's "항목" |
| B assets textureCountMatching* | "검색어 "{{query}}"와 일치하는…" | 와 after a placeholder | A's "“{{query}}” 검색 결과: 텍스처 {{count}}개" |
| B doctor doesntLookCopyingPuts | "게임({{game}})은 거기서…" | 은 after a parenthesis; {{game}} is the game folder | merged: "{{value}}에 있는데, 거기는 {{game}} 게임이 찾지 않는 곳이에요." |
| B game GM_QUICK_NOCLIP + glossary noclip | 노클립 everywhere | App menus (players, admins, misc) use the command name noclip | kept both; glossary now says app noclip, in-game lines 노클립 |

## Picks between A and B (and small changes)

- editor compilePanel.yourVersionIsStays: B's colon form "내 버전: {{editName}}." (A's ‘…’예요 still
  glues a copula to the name).
- community about / thanksTheLonerStrikeModerators: about = " {{name}} 관련", moved before 신고
  ("검토자가 de_dust2 관련 신고를 받았고").
- col~on_touch secs: B's "첫 접촉만 (간격, 초)". br~kills: "집계해요" (B allowed it).
- playercfg rawMouseInput: "로우 인풋" without the cvar A added.
- tools groups.watch.label "보기 & 분석"; people dry / kindJokesMakeDry / dry_wit all 시니컬.
- serverExtras kickers.unlessTheyJoinATeam: "두 단계 대기 시간을 모두 거쳐요".
- LST_IS_DOWN_HOLD_USE_2: "가까이에서 USE를 꾹 눌러".
- misc botCommands.note: the added sentence "지금은 영어 명령만 알아들어요." removed (project decision).

## Patterns swept across all of ko (app, nodes.json, loner_ko.txt)

- Particles after placeholders: every "포트 {{port}}는/를/가/로/에" → "{{port}}번 포트…" (19 strings);
  camera/bookmark numbers "{{number}}번"; 을(를)/이(가)/은(는)/(으)로 after a placeholder removed in
  about 80 strings (typed Studio items "“{{name}}” 변수를 / 함수를 / 맵 마커를", generic "항목",
  table cells "값", colon forms "옮긴 위치: {{path}}", "새 이름: {{name}}"). The remaining
  "(으)로/(이)" fallbacks are none outside the studio "{{value}}" debugger lines, which now use a colon.
- 끌다 forms → 드래그 in every string whose English says drag (about 90: 끄세요, 끈 상자, 끄는 동안,
  끌기, 끌어서, 끌면, 끌어다 놓기). "켜고 끄세요" (turn off) left alone.
- 세다 as "세요" (reads as an order): getMore, webStatus, server visit counter and edict budget,
  studio table editor, six node help texts → 집계해요 / 쳐요 / 시작해요 / 갱신돼요.
- 그림 → 이미지 (77 strings; particles adjusted), take a picture → 캡처; 개요 for the radar overview →
  오버뷰 (the Overview tab and Tools overview page stay 개요).
- Terms: 플레이어 모델 → 캐릭터 모델, 후원자 → 서포터 for Loner-Strike supporters (server donors keep
  후원자), 웹훅 → 웹후크, 방송국 → 채널, 시험해 보기 → 바로 플레이 (community), ‘직접’ → ‘직접 연결’,
  시작 돈 → 시작 자금, 1 켜기 → 1 = 켜짐, brand names in node help back to Latin, Space → 스페이스바
  outside the studio namespace.
- Game file: every "Hold USE" line now says "USE를 꾹 눌러"; Mk %s → "Mk %s 버전으로".
- GMS_ lines changed, so ko/modeSettings.json and ko/gameText.json were regenerated.
