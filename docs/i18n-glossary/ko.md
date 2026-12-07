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
- Punctuation: Latin . , ? ! and … for ellipsis. **UI names, menu paths and quoted labels in
  sentences: ‘…’** (curly single quotes, as Korean software writes them): ‘설정 > 도움말’에서,
  ‘저장’을 누르세요. Example text the user types or sees in game: "…" (curly double quotes “…”).
- Lists: `common:listSep` ", ", `listLastSep` " 및 "; `sentenceSep` ". ".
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
| god mode / noclip | 무적 / noclip | app menus keep noclip; in-game lines write 노클립 |
| rock the vote / nominate | 맵 투표 (rtv) / 맵 추천 | rtm 모드 투표 |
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
| kick / ban / mute | 강퇴 / 밴 / 음소거 | unban 밴 해제; chat gag 채팅 금지; 차단 only for blocking a friend/person |
| update / backup / restore | 업데이트 / 백업 / 복원 | |
| skin / player model | 스킨 / 캐릭터 모델 | |
| AI Conversation | AI 대화 | feature name (feature-names.md) |
| match (5v5) / scrim | 매치 / 스크림 (연습 경기) | |
| bomb site | A 사이트 / B 사이트 | 폭탄 설치 지점 in formal text |
| buy zone / buy time | 구매 구역 / 구매 시간 | |
| primary / secondary weapon | 주무기 / 보조무기 | |
| half-time | 하프 타임 / 진영 교체 | |
| draw | 무승부 | |
| ready | 준비 | `/ready` kept |
| pause / tactical pause | 일시정지 / 작전 타임 | |
| callouts | 콜아웃 (위치 콜) | tool name 콜아웃 |
| map vote / next map | 맵 투표 / 다음 맵 | map restart 맵 재시작 |
| zombie modes | 좀비 모드 | Zombie Plague kept |
| teabagging | 티배깅 | |
| tilt | 멘탈 나감 | |
| regular (player) | 단골 | |
| lobby (people on a server) | 방 / 서버 인원 | |
| team kill | 팀킬 | |
| assist | 어시스트 | |
| accuracy / headshot % | 명중률 / 헤드샷 비율 | |

## The app (settled)

| English | 한국어 | Notes |
|---|---|---|
| Play (page / button) | 플레이 / 시작 | sidebar 플레이 |
| Rules (page) | 규칙 | |
| Fun & effects | 재미와 효과 | sidebar 재미 |
| Add-ons | 애드온 | |
| Mods (page) | 모드 | |
| Get more | 더 받기 | |
| Players / Admins | 플레이어 / 관리자 | |
| Moderation | 관리 | reports, bans, mutes |
| host (the person) | 방장 | 호스트 only for a host name / machine ("호스트 이름") |
| machine (rented Linux) | 머신 | |
| dedicated server | 전용 서버 | |
| setup (the installer) | 설치 / 설치 프로그램 | Run full setup 전체 설치 실행 |
| Repair | 복구 | |
| rotation | 로테이션 (맵 로테이션) | |
| Quick bar | 퀵 바 | |
| nav (file) | nav 파일 | learn a map 맵 학습 (bots build the .nav) |
| waypoint | 웨이포인트 | |
| sprite | 스프라이트 | |
| texture / texture pack | 텍스처 / 텍스처 팩 | |
| sound pack / track | 사운드 팩 / 곡 | round-end music 라운드 종료 음악 |
| defaults | 기본값 | Restore defaults 기본값 복원 |
| slay / slap / freeze | 처형 / 때리기 / 얼리기 | |
| roles: Owner, Admin, Moderator, VIP | 소유자, 관리자, 운영자, VIP | |
| phone panel | 휴대폰 패널 | sign out 로그아웃 |
| personality | 성격 | |
| AI agent / model / token | AI 에이전트 / 모델 / 토큰 | |
| port / router / firewall | 포트 / 공유기 / 방화벽 | |
| relay | 릴레이 | |
| invite | 초대 | cancel an invite 초대 취소 |
| player slots | 슬롯 | reserved slot 예약 슬롯 |
| Save / Cancel / Close / Back / OK | 저장 / 취소 / 닫기 / 뒤로 / 확인 | |
| Undo / Redo | 실행 취소 / 다시 실행 | |
| Try again | 다시 시도 | |
| Remove / Delete | 제거 / 삭제 | 제거 keeps the files elsewhere |
| Install / Reinstall / Uninstall | 설치 / 재설치 / 제거 | |
| Show / Hide / Sort / Search / Copy | 표시 / 숨기기 / 정렬 / 검색 / 복사 | |
| Loading… / Saving… / Working… | 불러오는 중… / 저장 중… / 처리 중… | |
| Lost track of X | X 진행 상황을 확인할 수 없어요 | |
| Leave them (discard changes) | 변경 사항 버리기 | Leave (a page) 나가기; Close without saving 저장하지 않고 닫기 |
| Reset / Refresh | 초기화 / 새로고침 | |
| Revive / Respawn | 부활 / 리스폰 | |
| Join password | 접속 비밀번호 | |
| console password / RCON | 콘솔 비밀번호 / RCON | |
| start options | 실행 옵션 | |
| listed / unlisted | 공개 / 비공개 | |
| public address | 공인 주소 | |
| crash | 크래시 / 튕김 | |
| fast downloads | 빠른 다운로드 | |
| report (a player) | 신고 | chat log 채팅 기록 |
| swear filter | 욕설 필터 | |
| stats & ranks | 전적과 랭킹 | |
| HLTV broadcast | HLTV 중계 | |
| remix | 리믹스 | |
| tier | 티어 | |
| Fit (zoom) | 화면에 맞추기 | |
| Uses (where a file is used) | 사용 위치 | |
| overtime / add map time | 연장전 / 10분 연장 | |
| Restart round busy | 재시작 중… | |

## Feature names (feature-names.md)

Game Mode Studio 게임 모드 스튜디오 · Studio (short) 스튜디오 · Creature Studio 크리처 스튜디오 ·
Plugin Studio 플러그인 스튜디오 · Game Mode Menu 게임 모드 메뉴 (in game F3) · Tools 도구 · Map viewer 맵 뷰어 ·
Radar maker 레이더 제작기 · Spray maker 스프레이 제작기 · Nav fixer nav 수정기 · Callouts 콜아웃 ·
Crosshair & config 크로스헤어 & 컨피그 · Replay 리플레이 · Demo(s) 데모 (record 데모 녹화; viewdemo/record kept) ·
Timeline 타임라인 · Custom Event 커스텀 이벤트 · Community 커뮤니티 · Add-ons 애드온 · Presets 프리셋 ·
Kit 키트 (defuse kit 해체 키트) · Badges 배지 · Beta 베타 · Map editor 맵 에디터 · Map doctor 맵 진단 ·
Map simulator 맵 시뮬레이터 · Bot people 봇 인물 · Textures & models 텍스처와 모델 · Effects 효과 · Overview 개요 · Skins 스킨.
Korean players write these loanwords in Hangul, so nothing but brand names stays in Latin letters.

## Mode names

Classic 클래식 · Deathmatch 데스매치 · Free for all 개인전 · Match (5v5) 매치 (5v5) · Knife arena 칼전 ·
Pistols Only 권총전 · Deagle Only 데글전 · AWP Only AWP전 · Grenade War 수류탄전 · Surf 서핑 · Hide and Seek 숨바꼭질 ·
Kreedz (climb) Kreedz (점프맵) · Jailbreak 탈옥 · Fun 펀 모드 · Racing 레이싱 · Last Stand 최후의 저항 ·
Battle Royale 배틀로얄 (Solo 솔로, Duos 듀오, Squads 스쿼드) · (Teams) (팀) · (Solo) (개인).
Kept: Gun Game, Zombie Plague (Advanced), Zombie Escape, Scoutz & Knivez, Warcraft 3, Paintball, Deathrun,
Base Builder, SoccerJam, SuperHero, Nemesis, Survivor, Chameleon. Add-on Roll the Dice 주사위 굴리기.

## Bot styles (games:botStyle)

Original 오리지널 · Newbie lobby 뉴비방 · Pub server 공방 · Mixed lobby 혼합방 · LAN party PC방 내전 ·
Matchmaking 매치메이킹 · Old-timers 고인물 · Veterans 베테랑 · Locked in 집중 모드 · Gods 신 · Hackers 핵 유저.
Option labels: Fixed 고정 · Fill server 서버 채우기 · Per human 사람당 · Minimal 최소 · Radio 무전 · None 없음 ·
Players vote 플레이어 투표 · Next on the list 목록의 다음 · Random from the list 목록에서 무작위 ·
Toxic 독설 · Friendly 친절 · Plain 무난 (Mild 약하게, Normal 보통, Strong 강하게, Exaggerated 과장) ·
Their own way 마음대로 · Mostly 대체로 · Always 항상 · Closet 클로짓 · Mixed 혼합 · Rage 레이지 · Random 무작위 ·
"Welcome screen" 환영 화면 · "Bots answer you" 봇이 대답 · "Spawn protection" 스폰 보호.

## Map editor

brush 브러시 · face 면 · entity 엔티티 (point / brush entity 포인트 / 브러시 엔티티, world brush 월드 브러시) ·
classname kept · key / value 키 / 값 · prefab 프리팹 · visgroup 비스그룹 · grid 그리드 · vertex 꼭짓점 · shear 기울이기 ·
extrude 돌출 · hollow 속 비우기 · carve 파내기 · Clip 자르기 · Merge 병합 · Group / Ungroup 그룹 / 그룹 해제 ·
Isolate 단독 표시 · Transform 변형 · snap 스냅 (그리드에 스냅) · texture lock 텍스처 고정 · justify / fit 정렬 / 맞춤 ·
roll / pitch / yaw 롤 / 피치 / 요 · Duplicate 복제 · Paste special 선택하여 붙여넣기 · compile 컴파일 · Playtest 플레이 테스트 ·
Publish 게시 · leak / leak line 릭 / 릭 라인 · pointfile kept · cordon 코든 영역 · pane 창 · dock / float 도킹 / 띄우기 ·
Top / Front / Side 위 / 앞 / 옆 · Inspector 인스펙터 · Outline 아웃라인 · Content browser 콘텐츠 브라우저 · Checks 검사
(Problem 문제 · Warning 경고 · Note 참고) · set off (trigger) 작동시키기 · cylinder/cone/sphere/arch/ring/tube/spike/wedge/torus
원기둥/원뿔/구/아치/링/튜브/스파이크/쐐기/토러스 · render: Textured 텍스처 · Flat 단색 · Wireframe 와이어프레임 · Collision 충돌.

## Studio (Unreal Blueprint terms as Korean UE docs say them)

node 노드 · pin 핀 · wire 와이어 · exec flow 실행 흐름 (실행 핀) · Event Graph 이벤트 그래프 · Function 함수 ·
Pure Function 순수 함수 · Macro 매크로 · Custom Event 커스텀 이벤트 · variable / local 변수 / 로컬 변수 · struct 구조체 ·
enum 열거형 · array 배열 · map (collection) 맵 컨테이너 · data table 데이터 테이블 · Timeline 타임라인 · key (Timeline) 키 ·
track 트랙 · Promote to Variable 변수로 승격 · Collapse to Function/Macro 함수로/매크로로 접기 · Context Sensitive 컨텍스트 감지 ·
reroute 경유 노드 · comment 코멘트 · snippet 스니펫 · breakpoint 중단점 · debugger 디버거 · component 컴포넌트 · cast 형변환.
Node titles: events as "~함/~됨" statements (Round Started 라운드 시작됨 · Player Killed 플레이어 처치됨 · Player Spawned
플레이어 스폰됨 · Bomb Planted 폭탄 설치됨); actions "X 설정 / X 지급 / X 생성 / X 제거 / X 찾기"; getters nouns
(Health Of 체력 · Team Of 팀); questions "~ 여부" (Is Alive 생존 여부 · Is Bot 봇 여부 · Is Valid 유효 여부).
Blueprint nodes: Branch 분기 · Delay 지연 · Sequence 시퀀스 · Do Once 한 번만 실행 · Do N N번 실행 · Gate 게이트 ·
Flip Flop kept · For Loop / While Loop For 루프 / While 루프 · For Each X X마다 반복 · Switch on X X로 분기 ·
Print String 문자열 출력 · Clamp 범위 제한 · Make X / Break X X 만들기 / X 분해 · Select 선택.
Pins: True / False 참 / 거짓 · Then 다음 · Each 반복 · Break 중단 · Index 인덱스 · Found 찾음 · None 없음 · Done / Completed 완료 ·
Result 결과 · Value 값 · Alpha / Lerp / Min / Max / Delta kept. Volume (sound) 볼륨 vs (zone) 볼륨 영역 · Pitch (sound) 음높이 vs
(angle) 피치 · Dot / Cross Product 내적 / 외적 · Round (math) 반올림 vs CS 라운드 · Item (array) 항목 vs game 아이템.
Stock help: "Runs this node." 이 노드를 실행해요. · "Goes on when it's done." 끝나면 계속해요. · "Needs a wire." 와이어를 연결해야 해요.
Names of pins and settings inside help text in ‘ ’.

## Community, creatures, spray, bot people

creation 작품 · Browse / Installed / Publish / Yours 둘러보기 / 설치됨 / 게시 / 내 작품 · list / unlist 등록 / 등록 해제 ·
credits / permissions 크레딧 / 허락 · Featured 추천 · Works with bots 봇 지원 · Checked with bots 봇 테스트 완료 ·
moderator (Loner-Strike team) 검토자 · maker 제작자 · ported 이식.
Creatures: type 종류 · template 템플릿 · wave 웨이브 (3웨이브) · boss 보스 · enraged 분노 · Hunt / Guard / Patrol / Wander /
Stand still / Keep away 추격 / 경비 / 순찰 / 배회 / 제자리 / 거리 유지 · health 체력 · headcrab 헤드크랩 · vortigaunt 보르티건트 ·
houndeye 하운드아이 · garg 가르강튀아 · snark 스나크 · Zombie 좀비 · Runner 러너 · Brute 브루트 · Turret 터렛.
Spray: layer 레이어 · sticker 스티커 · canvas 캔버스 · opacity 불투명도 · YOUR TAG 내 태그.
Bot people: kind of people 인물 유형 · trait 특성 · weight 가중치 · play styles Rusher 돌격형 · Roamer 로머 · Lurker 뒤치기형 ·
Careful 신중형 · Camper 캠퍼 · Knifer 칼잡이 · Nade thrower 수류탄 장인 · troll 트롤 · spammer 도배러.

## In game

Chat tags: Server 서버 · Game Mode 게임 모드 · Match 매치 · Host 방장 · Report 신고 · Squads 스쿼드. On / Off 켜짐 / 꺼짐.
Quick actions (F4) 빠른 메뉴 · Player tools 플레이어 도구 · Admin tools 관리자 도구 · save a spot / teleport 위치 저장 / 텔레포트.
Race: lap 바퀴 · checkpoint 체크포인트 · place %d위. Jailbreak: warden 간수장 · prisoner 죄수 · guard 간수 · rebel 반란자 ·
freeday 프리데이 · freekill 프리킬 · last request 마지막 요청 (LR) · cells 감방 · duel 결투 · Simon Says 시몬 가라사대 ·
warday 워데이. Last Stand: wave %d웨이브 · barricade 바리케이드 · down / out 다운 / 탈락 · revive 부활 · overrun 함락.
Battle Royale: zone 자기장 (first shrink 첫 자기장 축소) · loot 파밍 · crate 상자 · supply drop 보급 · knocked down 기절 ·
squad 스쿼드. rarity 일반 / 고급 / 희귀 / 영웅 / 전설. Cheats: 월핵 · 에임핵 · 트리거봇 · 스핀봇 · 노리코일 · 노스프레드 ·
버니합 스크립트 · 백트랙. Radio lines and Half-Life soundtrack titles stay English; bot command examples stay English.

## Key names

Keys as Korean keyboards print them: Ctrl, Shift, Alt, Delete, Enter, Esc, Tab, Page Up kept; Space 스페이스바 (Shift+스페이스바;
the studio namespace keeps the literal key name Space, see i18n-context/studio.md);
mouse 마우스 왼쪽 / 오른쪽 / 가운데 버튼; wheel 마우스 휠.

## Settled while translating (2026-12-05)

App pages and tabs: Shared control 공동 관리 (helper 도우미, "People who can run it" 운영할 수 있는 사람) · Overview 개요 ·
Health 상태 · AI & voice AI & 음성 · Who can join 접속 허용 대상 (This network 이 네트워크 · Anyone with the address
주소를 아는 누구나 · Listed on Steam Steam에 공개) · Your server 내 서버 · Website, downloads & Discord 웹사이트, 다운로드 & Discord ·
Add a shared server 공유받은 서버 추가 · Backups & defaults 백업 & 기본값 · Stats 전적 · Welcome page 환영 페이지 ·
Find servers 서버 찾기 · Play with friends 친구와 플레이 · Rotation & extras 로테이션 & 기타 · Skins & models 스킨 & 모델 ·
My library 내 라이브러리 · New Game menu (game) ‘새 게임’ · Forget (a folder) 목록에서 빼기 · Wipe and rebuild 초기화 후 재구축 ·
claim (a server) 등록 / 등록 해제 · moderator application 지원 (지원자, 지원서) · Phone access 휴대폰 접근 · bot brain 봇 브레인 ·
push to talk 누르고 말하기 · fill-ins 자동 입력 항목 · swear filter 욕설 필터 (Star it out 별표로 가리기 · Don't send it 보내지 않기) ·
mute (chat) 채팅 금지 in the Players menu, 음소거 elsewhere · reserved slot 예약 슬롯 · donate link 후원 링크 · supporter 서포터 ·
fast downloads 빠른 다운로드 · daily restart 매일 재시작 · hidden server 숨은 서버 · bot-minute 봇-분 · map knowledge 맵 지식 ·
choke point 길목 · drop (fall height) 낙차 · overview (radar) 오버뷰 · Map doctor 맵 진단 · safe fix 안전한 수정 · download list (.res) 다운로드 목록.
Settings labels quoted in notes: Lobby mood 로비 분위기 · Bots can be rude 봇 비매너 허용 · Bots follow orders 봇 명령 따르기 ·
Bots' language 봇 언어 (Same as the app 앱과 같게 · Any 아무거나) · Rarely 거의 안 함 · Spawn protection 스폰 보호 ·
Welcome screen 환영 화면 · Bots answer you 봇이 대답.
Players: "{{name}} 님" after inserted player names (particles then attach to 님); slay 처형 · slap 때리기 · freeze 얼리기 ·
god mode 무적 모드 · noclip kept · Bring to me 내 위치로 데려오기.
Bot people archetypes are written as Korean player nicknames (고인물, 훈수충, 빡종러, 뒤치기, PC방 죽돌이, 잼민이…).
Example messages: server name 불금 킬 파티 · greeting 즐겜하세요 / ㅈㄱㅈㄱ · swear-filter example 시발 / 시발놈.

Studio and tools (helpers' notes): For Each X X마다 반복 · Is Valid 유효 여부 · Kill (node) 죽이기 · Spawn (creature/NPC) 생성 ·
Respawn 리스폰 · Anything (pin type) 모든 타입 · Holds 담는 타입 · Who 대상 · Only these 지정 목록 · At entity / At position
기준 엔티티 / 기준 위치 · Local offset 로컬 오프셋 · Velocity 속도 · Speed (run speed) 이동 속도 · cast / As X 형변환 / X로 형변환 ·
Personality influence 성격 영향 · projectile 투사체 · interactable 상호작용 물체 · prompt 안내 문구 · Objective Marker 목표 마커 ·
Sound Loop 반복 사운드 · Color (pin type) 색, node titles 색상 (색상 만들기, 색상 분해) · Then 0 다음 0 · Out 0 출력 0 ·
Timeline curves Linear 선형 · Constant 상수(계단) · Ease In/Out 이즈 인 / 이즈 아웃 · Custom 사용자 지정; Timeline pins
Play 재생 · Play from Start 처음부터 재생 · Reverse 역재생 · Set New Time 새 시간 설정 · Finished 완료 ·
"Leave it empty to use the setting." 비워 두면 노드 설정값을 써요. · Hit zone / Hit where 맞은 구역 / 맞은 부위.
Mode components: zone (BR) 자기장 · capture point 점령 거점 (Point 거점) · loot container 전리품 상자 · extraction point 탈출 지점 ·
wave spawner 스포너 · perk 퍽 · modifier 배율 · knocked down (BR) 기절 · downed (Last Stand) 다운 · bleed out 출혈사 ·
Armor (points) 아머 (BR vest/helmet 조끼/헬멧) · class 클래스 · meeting / voted out 회의 / 추방 · rarity tags 일/고/희/영/전 ·
tier 티어 · enraged 분노 · home range 활동 범위 · pack round 떼 라운드 · stand-in model 대체 모델.
Jailbreak: kill on sight 사살 대상 (KOS) · special day 특별한 날 · Red light, green light 무궁화 꽃이 피었습니다 · hide and seek day
숨바꼭질 데이 · armory / control room 무기고 / 통제실 · shopkeeper 상점 주인 · Nightmare (difficulty) 악몽.
Map editor: Budget (engine limits) 한도 · precache 프리캐시 · pick / picked 선택 / 선택한 것 · frame (camera) 화면에 맞추기 ·
Mine (own files) 내 파일 · Content drawer 콘텐츠 서랍 · pane 창 (1분할 / 4분할 / 2분할) · set off / Sets off / Set off by
작동시키다 / 작동 대상 / 작동시키는 것 · I/O 작동 관계 · seal 막기 (하늘로 / 검정으로 막기) · nudge 밀기 · pan 화면 이동 ·
camera Orbit / Fly / Top-down 궤도 / 비행 / 탑다운.
Nav fixer and hints: reach check 도달 검사 · one-way drop 한 방향 낙하 · hiding spot 숨을 곳 · camp spot 캠핑 위치 ·
sniper spot 저격 위치 · hold point 방어 지점 · avoid zone 회피 구역 · preferred route 선호 경로.
Studio panels: Quick check / Full check / Test run 빠른 검사 / 전체 검사 / 테스트 실행 · Make it mine 내 것으로 만들기 ·
map advice 맵 조언 · Details 세부 정보 · My mode 내 모드 · History & restore 기록과 복원 · focus mode 집중 모드.
Spray maker: one color / full color 단색 / 풀 컬러 · YOUR TAG 내 태그 · lettering 글자 스타일.

Not translated because a safety hook blocks shell commands containing the SSH folder path: three hostingGuide strings
(`sshKeyBrowseToThe`, `yourSshKeyTheFile`, `trouble.notSupportedYetMakeA`) still need a Korean value.

## Settled by the validation review (2026-12-05)

- **Particles after placeholders**: put a noun between ("{{port}}번 포트를", "{{number}}번 카메라", "{{name}} 파일을",
  "{{host}} 머신이", "“{{name}}” 변수를 삭제할까요?", "“{{name}}” 항목을…", cell errors "“{{text}}” 값은") or use a
  colon form ("새 이름: {{name}}", "{{name}}: 이름이 비어 있어요."). 을(를)/이(가)/(으)로 only where nothing else reads.
- **drag** 드래그 (드래그하세요, 드래그해서 놓기, 오른쪽 드래그). Not 끌기/끄세요/끈: they read as 끄다 "turn off".
- **count** (the app tallies): 집계해요 / 쳐요 (counts as) / 갱신돼요. Never "세요" (reads as an order).
- **picture / image file** 이미지 (이미지 추가, 레이더 이미지); take a picture 캡처 (캡처하기). 그림 not used.
- Overview tab / Tools overview page 개요; **radar overview** 오버뷰 (오버뷰 있음, 오버뷰 파일).
- host vs open: "{{game}} 게임은 켜져 있지만 아직 방을 만들지 않았어요"; the game you host 내가 방장인 게임.
- talk back (bots) 대답하다 (not 말대꾸). Full / Light (AI model) 풀 버전 / 라이트 버전.
- Hold USE "USE를 꾹 눌러" (press only: "USE를 눌러"). start money 시작 자금. wallbang 월뱅. grappling hook 갈고리.
- supporter (Loner-Strike) 서포터; a server's own donors 후원자. webhook 웹후크. Cloudflare route 라우트 (its Path field stays "Path").
- radio station 채널. Community "Try it" 바로 플레이. Take away access 권한 회수. Join (button) 참가 everywhere.
- Direct (join method) ‘직접 연결’. progress bar 진행 표시줄. A to Z / Z to A 이름순 / 이름 역순.
- Bot people: Ego 허세, Dry 시니컬 (Dry wit 시니컬 유머), New player 뉴비, bhop (cheat) 버니합 스크립트, AWP충 (suffix attached).
- Studio nodes: Table 테이블 · Speed of a projectile 속력 (Velocity 속도, run speed 이동 속도) · Sparks 스파크 (불꽃 = flames) ·
  At (entity pin) 기준 엔티티 · Keys (map key type) 키 타입 · Count (items) 개수, (times) 횟수 · Forward (distance) 앞, (Timeline
  direction) 정방향 · Items (array) 항목 · Clear (line of sight) 막힘 없음 · "(1 on)" "(1 = 켜짐)" · On or off 켜짐 또는 꺼짐 ·
  brand names in help text stay Latin (Counter-Strike, Condition Zero, Half-Life).
- Lists inside one choice use · ("권총·방어구·수류탄"), since help texts list choices with commas.
- Example lines said in game use curly “…”.

## Settled in the 1.2 tools graduation batch (2026-12-06)

- Quit guard: Unsaved changes 저장하지 않은 변경 사항 · Don't save 저장 안 함 · Quit/Update/Restart without saving
  저장하지 않고 종료/업데이트/다시 시작. Drafts: recovery copy 복구 사본 · draft 임시 저장본 · Recover 복구 · Discard 버리기 ·
  Untitled 제목 없음.
- Studio checks: bad or repeated id ID가 잘못됐거나 중복 · orphaned 고아 핀 / 고아 설정 · plain punctuation 일반 문장 부호 ·
  hidden copy 숨은 사본 · Test run steps "…하는 중" (no …) · run-time error 실행 중 오류 · crash 크래시됐어요.
- Compiler explanations (plugins.diag): deprecated 더 이상 권장되지 않아요(deprecated) · tag 태그 · nesting 중첩 ·
  stray 엉뚱한 · loose indentation 들여쓰기가 어긋나요 · forward/native/public/const/case/switch/default kept.
- Wave ranges: "{{from}}웨이브", "{{from}}웨이브부터", "{{from}}~{{to}}웨이브". Shortcut placeholders: "저장은 {{save}}",
  "{{mod}} 키를 누른 채" (no particle right after a key placeholder).
