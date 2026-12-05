# Korean (ko) glossary

AMX Mod X code: `ko`. Readers: Korean CS 1.6 players (PC방 generation, 카스 1.6 private-server
hosts, CS2 players trying the classic). Write what they say in game and on forums. Started
2026-12-05 (batch 2 prep); the first translator settles open terms and adds to it.

## Notes for translators

- **Politeness: 해요체.** Friendly-polite, the way Korean games and apps talk to players
  ("서버를 시작했어요.", "다시 시도해 주세요."). Not 합쇼체 everywhere (-습니다 reads stiff for a
  teammate app; use it at most in legal or error-report text), never 반말 in UI sentences.
- **Buttons, tabs, menu items: nouns** as Korean software does: 저장, 취소, 삭제, 다시 시작,
  참가, 시작. Busy labels: 저장 중…, 불러오는 중…, 시작하는 중…
- No "당신": leave the subject out ("맵을 선택하세요").
- **Particles after placeholders**: 은/는, 이/가, 을/를, 으로/로 depend on the last sound of the word,
  which a `{{name}}` or `{{map}}` doesn't tell you. Rephrase so no particle follows a placeholder
  ("{{map}} 맵으로 바꿀까요?", "플레이어 {{name}} 님을 추방했어요") or use the neutral pair only as a
  last resort ("{{name}}(이)가").
- **Spacing**: Korean uses spaces between words (띄어쓰기); follow standard spacing. A space
  between Korean and Latin words or numbers as normal words ("de_dust2 맵", "봇 5명").
- **Counters**: 명 (players, bots), 개 (things, maps, add-ons), 판 / 라운드 (rounds), 번 (times),
  초/분/시간. **Plurals**: write `_other` only.
- Hanja: none (the language check flags it). Loanwords in Hangul the way players write them.
- Punctuation: Latin . , ? ! and "" quotes; … for ellipsis.
- Names stay: Loner-Strike, Counter-Strike, Condition Zero, Steam, CrossOver, AMX Mod X,
  ReGameDLL, GameBanana, Discord, map names, cvars, console commands, file names.
- **In game**: Hangul shows on the Windows client (Valve ships the client in Korean); the Linux
  client shows nothing, so the app sends English there (notes/I18N-SCRIPTS.md). Write the full
  `loner_ko.txt`. A Hangul syllable is 3 bytes: chat stops at ~190 bytes (~55 syllables).

## CS gameplay

| English | 한국어 | Notes |
|---|---|---|
| round | 라운드 | |
| match | 경기 / 매치 | Match mode 매치 모드 |
| map | 맵 | map names untranslated |
| mode / game mode | 모드 / 게임 모드 | |
| bot | 봇 | |
| difficulty | 난이도 | Easy 쉬움, Normal 보통, Hard 어려움, Expert 전문가 |
| Terrorists / T | 테러리스트 / T | |
| Counter-Terrorists / CT | 대테러부대 / CT | players say CT, 대테러 |
| team / side | 팀 / 진영 | |
| bomb / C4 | 폭탄 / C4 | |
| plant | 설치 | 폭탄 설치 |
| defuse | 해체 | 폭탄 해체 |
| bomb site | 폭탄 설치 지역 / A 사이트 | |
| hostage | 인질 | |
| kill / frag | 킬 | |
| death | 데스 | K/D kept |
| headshot | 헤드샷 / 헤드 | |
| spawn / respawn | 스폰 / 리스폰 | spawn protection 스폰 보호 |
| buy / buy menu | 구매 / 구매 메뉴 | |
| money | 돈 | $16000 kept |
| freeze time | 프리즈 타임 | |
| round time / time limit | 라운드 시간 / 제한 시간 | |
| friendly fire | 아군 사격 / 팀킬 | 팀킬 = killing a teammate |
| knife | 칼 | knife round 칼전 |
| AWP / Scout | AWP / 스카웃 | |
| Desert Eagle | 데저트 이글 / 데글 | |
| HE / flashbang / smoke | 수류탄 / 섬광탄 / 연막탄 | 플래시, 연막 in casual lines |
| Kevlar | 방탄복 | + helmet 방탄모 |
| bunnyhop | 버니합 | |
| camp | 캠핑 / 짱박기 | |
| rush | 러시 | |
| eco | 에코 | |
| clutch | 클러치 | |
| spray (logo) | 스프레이 | |
| warmup | 워밍업 | |
| overtime | 연장전 | |
| scoreboard | 점수판 | |
| spectate | 관전 | |
| ping | 핑 | |
| AFK | 잠수 / AFK | |
| cheater / hacker | 핵 사용자 / 핵쟁이 | casual 핵; wallhack 월핵, aimbot 에임핵 |
| god mode / noclip | 무적 / noclip | |
| rock the vote / nominate | 맵 투표 (rtv) / 추천 | |
| demo | 데모 | record 데모 녹화 |

## The app

| English | 한국어 | Notes |
|---|---|---|
| Play | 플레이 | |
| Settings | 설정 | |
| server / dedicated server | 서버 / 전용 서버 | |
| host (a game) | 호스트 / 방장 | |
| setup | 설치 | Repair 복구 |
| preset | 프리셋 | |
| rotation | 맵 순환 | |
| add-on / plugin / mod | 애드온 / 플러그인 / 모드 | |
| Tools / map editor | 도구 / 맵 에디터 | |
| Game Mode Studio | 게임 모드 스튜디오 | |
| Get more / Community | 더 받기 / 커뮤니티 | |
| Moderation / Admins | 관리 / 관리자 | |
| kick / ban / mute | 추방 / 차단 / 음소거 | 킥, 밴 in casual lines |
| update / backup / restore | 업데이트 / 백업 / 복원 | |
| skin / player model | 스킨 / 캐릭터 모델 | |
| AI Conversation | AI 대화 | feature name (feature-names.md) |
