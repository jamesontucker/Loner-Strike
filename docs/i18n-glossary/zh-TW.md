# Traditional Chinese (zh-TW) glossary

AMX Mod X code: `tw`. Readers: Taiwan and Hong Kong CS 1.6 / CZ players (網咖 generation,
private-server hosts). Write Taiwanese software and gaming usage, **not** Simplified Chinese
converted character by character: zh-CN.md is a reference for CS meaning only, its words are
often mainland ones (服务器, 设置, 文件, 默认, 视频, 鼠标, 举报, 质量 all have Taiwan words below).
Written 2026-12-05 (batch 2) from the prep notes; same structure as zh-CN.md.

## Notes for translators

- **Taiwan vocabulary**, as Windows/macOS 繁體中文（台灣） and Steam 繁體中文 use it: 伺服器, 設定,
  軟體, 檔案, 資料夾, 網路, 影片, 預設, 支援, 程式, 登入, 滑鼠, 螢幕, 解析度, 品質, 訊息, 視窗,
  下載, 更新, 備份, 還原. The language check flags common Simplified characters.
- **plugin**: in Taiwan 外掛 means a cheat. AMX Mod X plugins are **插件** everywhere (Plugin Studio
  插件工作室). Cheats: 外掛, a cheater 開外掛的.
- Address the user as **你** (not 您), friendly and short. Buttons: 2-4 characters (儲存, 取消,
  刪除, 開始遊戲). Busy labels: 儲存中…, 載入中…, 處理中… (where the code adds "…" itself, don't).
- **In game**: shows on the Windows client (Valve ships it in Traditional Chinese); the Linux
  client shows nothing, so the app sends English there (notes/I18N-SCRIPTS.md). Write the full
  `loner_tw.txt`. A character is 3 bytes: chat stops at ~190 bytes (~55 characters).

## Tone and typography

- Full-width punctuation in Chinese text: ，。：；？！（）、 and **「」** quotes (nested 『』), the
  Taiwan standard (never “” or ""). Lists use 、 (`common:listSep` 、, `listLastSep` 和,
  `sentenceSep` 。).
- Half-width space between Chinese and Latin words, numbers or placeholders (`在 de_dust2 上`,
  `5 分鐘`, `{{n}} 個機器人`, `從 {{game}} 移除`), not next to full-width punctuation.
  `{{what}}`-style noun placeholders that hold Chinese words sit directly against Chinese.
- UI names and menu paths in sentences are quoted: 「設定」, 「工具 > 社群」 (`&gt;` in markup texts).
- Inserted names are never made part of a phrase: put the noun before them (地圖 {{map}}、遊戲 {{game}})
  or use a colon form (已移除：{{name}}).
- No plural forms: `_other` only (and `_ordinal_other`). Measure words: 個 (bots, players, files),
  張 (maps), 局 (rounds/matches), 條 (lines, messages), 首 (tracks), 顆 (grenades), 處 (spots, broken
  links), 次 (times). Ordinals: 第 {{count}}（第 3 波）. `RC_PLACE`: 第 %d 名.
- Numbers with a unit: 5 分鐘, 30 秒, 10 公尺 → game units stay 單位. Percent 50%.
- Names stay as they are: Loner-Strike, Counter-Strike, Condition Zero, Tour of Duty, Steam,
  CrossOver, AMX Mod X, Metamod, ReHLDS, ReGameDLL, GameBanana, Discord, map names, console
  commands, cvars, file names. CS radio lines and Half-Life soundtrack names stay as the game says
  them; bot command examples (go b, rush a) stay English in misc botCommands.lines.
- Gender-neutral: 你 / 玩家 / 對方; no 他/她 for the user or players (use 對方, 該玩家).

## CS gameplay

| English | 繁體中文 | Notes |
|---|---|---|
| round | 回合 / 局 | 回合 in settings and events; 局 in counts (第 5 局) and casual lines |
| match | 比賽 | Match mode 比賽模式 |
| map | 地圖 | map names untranslated |
| mode / game mode | 模式 / 遊戲模式 | |
| bot | 機器人 | the app's word everywhere (電腦 also means computer here); BOT in casual chat |
| bot style | 機器人風格 | |
| difficulty | 難度 | Easy 簡單, Normal 普通, Hard 困難, Expert 專家 |
| Terrorists / T | 恐怖分子 / T（匪） | the TC game's names |
| Counter-Terrorists / CT | 反恐小組 / CT（警） | |
| team / side | 隊伍 / 陣營 | 陣營 for T/CT sides; pick a side 選邊 |
| bomb / C4 | C4 / 炸彈 | |
| plant | 安裝 / 下包 | formal 安裝炸彈 (C4 已安裝); casual 下包 |
| defuse | 拆除 / 拆包 | formal 拆除炸彈; casual 拆包 |
| bomb site | 包點 | A 點 / B 點 |
| defuse kit | 拆彈器 | |
| hostage | 人質 | rescue 救援 |
| kill / frag | 擊殺 | casual 殺 / 人頭 |
| death | 死亡 | |
| headshot | 爆頭 | |
| spawn / respawn | 出生 / 重生 | spawn point 出生點; spawn protection 出生保護 |
| revive (a downed player) | 救起 | never 重生 |
| buy / buy time / buy menu | 購買 / 購買時間 / 購買選單 | buy zone 購買區 |
| money | 金錢 | $16000 kept |
| freeze time | 凍結時間 | |
| round time / time limit | 回合時間 / 時間限制 | |
| friendly fire | 友軍傷害 | team kill 誤殺隊友 |
| knife | 刀 | knife round 刀局; Knife Arena 刀戰 |
| AWP / Scout | 大狙 / 鳥狙 | AWP kept in weapon lists and mode names |
| Desert Eagle / Deagle | 沙鷹 | |
| HE grenade / flashbang / smoke | 手榴彈 / 閃光彈 / 煙霧彈 | grenades counted with 顆 |
| Kevlar / helmet | 防彈衣 / 頭盔 | |
| primary / secondary weapon | 主武器 / 副武器 | |
| bunnyhop / bhop | 連跳 | |
| camp | 蹲點 | |
| rush | 衝 / rush | "rush b" kept as typed |
| eco | ECO 局 | |
| clutch | 殘局 | |
| spray (logo) | 噴漆 | spraying bullets 掃射 |
| warmup | 熱身 | |
| half-time / overtime | 半場 / 延長賽 | adding map time is 延長 (延長 10 分鐘) |
| ready / pause | 準備 / 暫停 | tactical pause 戰術暫停; `/ready` kept |
| draw | 平手 | |
| scoreboard | 計分板 | |
| spectate / spectators | 觀戰 / 觀戰者 | |
| ping | 延遲 / ping | |
| AFK | 掛機 | |
| cheater / hacker | 開外掛的 / 外掛 | closet 暗掛, rage 暴力掛; aimbot 自瞄, wallhack 透視, triggerbot 自動扳機 |
| God mode / noclip | 無敵模式 / 穿牆（noclip） | |
| callouts | 報點 | |
| rock the vote / nominate | 投票換圖（rtv） / 提名 | rtm 投票換模式; map vote 地圖投票; next map 下一張地圖 |
| demo | 錄影 | record demos 錄製錄影; HLTV demo HLTV 錄影; commands `record`, `viewdemo` kept |
| zombie modes | 殭屍模式 | Zombie Plague etc. kept |
| regular (player) | 常客 | |
| tilt | 上頭 / 心態爆炸 | |

## The app

| English | 繁體中文 | Notes |
|---|---|---|
| Play (page / button) | 開始遊戲 / 開始 | sidebar: 開始遊戲 |
| Rules (page) | 規則 | |
| Fun & effects | 娛樂與特效 | sidebar: 娛樂 |
| Add-ons | 擴充功能 | short: 擴充 |
| Mods (page) | 模組 | |
| plugin (AMXX) | 插件 | |
| Presets | 預設集 | default (alone) = 預設 |
| Get more | 取得更多 | |
| Community | 社群 | |
| Moderation / Admins | 管理 / 管理員 | |
| Players / Friends | 玩家 / 好友 | |
| server / dedicated server | 伺服器 / 專用伺服器 | |
| host (the person) | 房主 | 主機 only for a machine or a host name |
| host (verb) | 架設 / 開伺服器 | a game you host 你開的遊戲 |
| machine (rented Linux) | 主機 | |
| setup / set it up | 安裝 / 設定好 | Run full setup 執行完整安裝; Repair 修復 |
| settings | 設定 | |
| rotation | 地圖輪替 | |
| Tools / map editor | 工具 / 地圖編輯器 | |
| file / folder | 檔案 / 資料夾 | config file 設定檔; log 記錄 (log file 記錄檔) |
| default / custom / advanced | 預設 / 自訂 / 進階 | |
| enable / disable / toggle | 啟用 / 停用 / 切換 | On / Off 開 / 關 |
| undo / redo | 復原 / 重做 | restore (backup) 還原 |
| reset / refresh / reload | 重設 / 重新整理 / 重新載入 | restart (game, server, app) 重新啟動; restart round 重開 |
| save / save as / load | 儲存 / 另存新檔 / 載入 | |
| import / export | 匯入 / 匯出 | |
| search / filter / sort | 搜尋 / 篩選 / 排序 | |
| copy / paste / cut / duplicate | 複製 / 貼上 / 剪下 / 再製一份 | |
| delete / remove | 刪除 / 移除 | 移除 keeps files elsewhere; 刪除 deletes |
| install / uninstall / reinstall | 安裝 / 解除安裝 / 重新安裝 | |
| update / upload / download | 更新 / 上傳 / 下載 | |
| backup / restore | 備份 / 還原 | |
| sign in / sign out | 登入 / 登出 | account 帳號, password 密碼 |
| try again | 再試一次 | |
| skip / next / back / done | 略過 / 下一步 / 返回 / 完成 | |
| apply / confirm | 套用 / 確認 | |
| preview | 預覽 | |
| template | 範本 | |
| library | 資源庫 | My library 我的資源庫 |
| program / software / app | 程式 / 軟體 / App | "the app" = Loner-Strike: 本 App or Loner-Strike |
| window / tab / menu / button | 視窗 / 分頁 / 選單 / 按鈕 | sidebar 側邊欄, toolbar 工具列, status bar 狀態列 |
| click / right-click / double-click / drag | 點一下 / 按右鍵 / 按兩下 / 拖曳 | |
| shortcut | 快速鍵 | |
| mouse / keyboard / screen | 滑鼠 / 鍵盤 / 螢幕 | resolution 解析度 |
| video / audio / sound effects | 影片 / 音訊 / 音效 | volume 音量, microphone 麥克風 |
| network / LAN / internet | 網路 / 區域網路 / 網際網路 | online / offline 線上 / 離線 |
| IP address / port / router / firewall | IP 位址 / 連接埠 / 路由器 / 防火牆 | domain 網域, bandwidth 頻寬 |
| connection / relay / tunnel | 連線 / 中繼 / 通道 | |
| token / key (crypto) | 權杖 / 金鑰 | SSH key SSH 金鑰, private / public key 私密 / 公開金鑰, fingerprint 指紋 |
| certificate / encryption | 憑證 / 加密 | |
| service / process | 服務 / 處理程序 | |
| console (game / server) | 主控台 | command 指令 |
| crash | 當機 | the game crashed 遊戲當掉了 |
| cache / memory / disk | 快取 / 記憶體 / 磁碟 | free space 可用空間 |
| permission | 權限 | |
| message / notification | 訊息 / 通知 | |
| info / details / status | 資訊 / 詳細資料 / 狀態 | |
| help / feedback | 說明 / 意見回饋 | |
| support (works with) | 支援 | |
| quality / optimize | 品質 / 最佳化 | |
| font | 字型 | |
| tag / category | 標籤 / 類別 | |
| report (a player) | 檢舉 | a written report (tool output) 報告 |
| kick / ban / mute, gag | 踢出 / 封鎖 / 禁言 | mute (chat, or the app's general mute) 禁言; voice mute 禁語音 (Mute Voice node 禁語音, Gag Chat node 禁言); unban 解除封鎖; for good 永久 |
| slay / slap / freeze | 處死 / 甩巴掌 / 凍結 | |
| roles | 服主、管理員、協管、VIP | helper 幫手 |
| invite | 邀請 | |
| player slots | 玩家名額 | reserved slot 保留名額 |
| personality | 個性 | |
| AI Conversation | AI 對話 | feature name; AI agent AI 代理; model (AI) 模型 |
| phone panel | 手機面板 | |
| package (community) | 資源包 | make the package 打包 |
| creation | 作品 | |
| skin / player model | 造型 / 人物模型 | |
| texture pack / sound pack | 材質包 / 音效包 | |
| track (music) | 曲目 | playlist 播放清單 |
| Loading… / Saving… / Working… | 載入中… / 儲存中… / 處理中… | |
| Lost track of X | 無法取得 X 的進度 | 無法取得下載進度 (never 跟丟) |
| Leave them (discard changes) | 放棄修改 | Throw it away 丟棄; Close without saving 不儲存就關閉 |

## Feature names (feature-names.md)

Nothing kept in Latin letters. Game Mode Studio 遊戲模式工作室 · Studio (short) 工作室 · Creature
Studio 生物工作室 · Plugin Studio 插件工作室 · Game Mode Menu 模式選單 · Tools 工具 · Map viewer
地圖檢視器 · Radar maker 雷達圖製作 · Spray maker 噴漆製作 · Nav fixer 導航修復器 · Callouts 報點 ·
Crosshair & config 準星與設定檔 · Replay 重播 · Demo(s) 錄影 · Timeline 時間軸 · Custom Event 自訂事件 ·
Community 社群 · Add-ons 擴充功能 · Presets 預設集 · Kit 套件 (defuse kit 拆彈器, mode kit 模式套件,
turret kit 砲塔套件) · Badges 徽章 · Beta vet (the CS beta era) 測試版老兵 · Effects 特效 · Rotation
地圖輪替 · Overview 概覽 (map overview picture: 俯視圖) · Mods 模組 · Skins 造型.
Other tools: Map doctor 地圖診斷 · Map simulator 地圖模擬器 · Bot people 機器人玩家 · Textures & models
材質與模型. Tools groups (renamed in 1.2, the new ones not translated yet):
Studios · Test & fix · Map extras · Watch · Customize · Share 分享.

## Mode names (GM_MODE_NAME_*)

Classic 經典 · Deathmatch 死鬥 · Free for all 個人混戰 · Gun Game（團隊 / 個人） · Match (5v5) 比賽（5v5） ·
Knife Arena 刀戰 · Pistols Only 限手槍 · Deagle Only 限沙鷹 · AWP Only 限 AWP · Grenade War 手榴彈大戰 ·
Surf 衝浪 · Hide and Seek 躲貓貓 · Kreedz (climb) Kreedz（攀爬） · Jailbreak 越獄 · Fun 娛樂 · Racing 競速 ·
Last Stand 堅守到底 · Battle Royale 大逃殺（：雙人 / ：四人小隊）. Kept: Gun Game, Zombie Plague (Advanced),
Zombie Escape, Scoutz & Knivez, Warcraft 3, Paintball, Deathrun, Base Builder, SoccerJam, SuperHero,
Nemesis, Survivor. Presets: 競技 5v5 · 街機混戰 · 狙擊對決 · 月球刀戰 · 殭屍之夜 · 衝浪時光 · 輕鬆練習.
Example Studio modes: Infection 感染 · Rifle Reward 步槍獎勵 · King of the Hill 山丘之王 · One in the
Chamber 一發入魂 · Juggernaut 主宰者.

## Bot styles and option labels

Bot styles: Original 原版 · Newbie lobby 新手房 · Pub server 路人伺服器 · Mixed lobby 混合房 · LAN party
網咖揪團 (never 開黑, mainland slang) · Matchmaking 天梯配對 · Old-timers 老玩家 · Veterans 老兵 · Locked in 全神貫注 · Gods 神仙 ·
Hackers 外掛.
Options: Fixed 固定 · Fill server 填滿伺服器 · Per human 每位真人 · Minimal 精簡 · Radio 無線電 · None 無 ·
Players vote 玩家投票 · Next on the list 清單中的下一個 · Random from the list 從清單隨機 · Toxic 嘴砲 ·
Friendly 友善 · Plain 平淡 · Mild 溫和 · Normal 普通 · Strong 強烈 · Exaggerated 誇張 · Closet 暗掛 ·
Mixed 混合 · Rage 暴力 · Random 隨機 · Welcome screen 歡迎畫面 · Bots answer you 機器人會回應你.

## Servers, sharing, moderation

Shared control 共享控制 · Who can join 誰能加入 · Join password 加入密碼 · console password / RCON
主控台密碼 / RCON · start options 啟動參數 · listed / unlisted 公開列出 / 不公開 · public address 公開位址 ·
Wipe and rebuild 清空並重建 · bot brain 機器人大腦 · tick rate Tick 率 · uptime 已執行時間 · daily restart
每日重新啟動 · fast downloads 快速下載 · mirror 鏡像 · webhook Webhook · provider 服務商 · activity log
活動記錄 · chat log 聊天記錄 · swear filter 髒話過濾 · stats & ranks 統計與排名 · player history 玩家記錄 ·
claim (a server) 認領 · supporter 支持者 · VIP perks VIP 特權 · HLTV broadcast 直播 · spectator password
觀戰密碼 · Find servers 尋找伺服器 · Favorites / History / Internet 我的最愛 / 歷史記錄 / 網際網路 ·
LAN tab 區域網路 · Health tab 運作狀態 · Backups & defaults 備份與預設. Cloud console names (Cloudflare,
providers) stay English.

## Map editor and Studio

Map editor: brush 筆刷 · face 面 · entity 實體 (point / brush entity 點實體 / 筆刷實體) · classname kept ·
texture 材質 (sprite kept; lightmap 光照貼圖) · WAD kept · prefab 預製物件 · visgroup 可見群組 · grid 格線 ·
snap 貼齊 · vertex 頂點 · clip 裁切 · carve 切割 · hollow 挖空 · extrude 擠出 · merge 合併 · group /
ungroup 組成群組 / 取消群組 · compile 編譯 · Playtest 試玩 · Publish 發佈 · leak 漏洞 · cordon 隔離區 ·
pane 窗格 · dock / float 停駐 / 浮動 · Top / Front / Side 上視圖 / 前視圖 / 側視圖 · Inspector 檢查器 ·
Outline 大綱 · Checks 檢查 (Problem 問題 · Warning 警告 · Note 提示) · key / value 鍵 / 值 · set off
(trigger) 觸發 · roll / pitch / yaw 翻滾 / 俯仰 / 偏擺 · texture lock 材質鎖定 · Fit (view) 符合視窗.
Studio (Blueprint terms): node 節點 · pin 接腳 · wire 連線 · flow 執行流程 · Event Graph 事件圖表 ·
Function 函式 · Pure Function 純函式 · Macro 巨集 · variable / local variable 變數 / 區域變數 · struct
結構 · enum 列舉 · array 陣列 · map (collection) 對應表 · data table 資料表 · key (Timeline) 關鍵影格 ·
track 軌道 · reroute point 轉向點 · comment 註解 · snippet 片段 · scope 範圍 · breakpoint 中斷點 ·
debugger 偵錯工具 · Compile 編譯 · Test run 測試執行 · cast 型別轉換 · component 元件 · Requirements 依賴項目 ·
Make it mine 改成我的.
Node title style: events a short statement (Round Started 回合開始 · Player Killed 玩家被擊殺); actions a
verb (Set X 設定X · Give X 給予X · Spawn X 生成X); getters a noun (Health Of 玩家生命值); questions 是否…
(Is Alive 是否存活). Pins: True / False 真 / 假 · Then 然後 · Each 每次 · Done 完成 · Result 結果 · Value 值 ·
Index 索引 · Item (array) 項目. Short labels by sense: Round (math) 四捨五入 vs 回合; Volume (sound) 音量 vs
Volume (zone) 體積 / 區域; Pitch (sound) 音高 vs (angle) 俯仰; Dot / Cross product 內積 / 外積; Clear
(timer) 清除. Help text names pins and nodes in 「」. Lerp, Alpha, Min, Max, Delta, Tick, bitwise And / Or /
Xor / Not and Unreal setting names in parentheses stay English.

## Community, creatures, spray, bot people

Browse / Installed / Publish / Yours 瀏覽 / 已安裝 / 發佈 / 我的 · Try it 試玩看看 · list / unlist 上架 / 下架 ·
remix 改編 · credits / permissions 致謝 / 授權 · Featured 精選 · Works with bots 支援機器人 · Checked with
bots 機器人實測通過 · Update available 有更新 · moderator (Loner-Strike team) 審核員. GameBanana UI words stay
English.
Creatures: creature 生物 · wave 波 / 波次 (第 3 波) · boss Boss · tier 階 · enraged 狂暴 · headcrab 獵頭蟹 ·
Hunt / Guard / Patrol / Wander 追殺 / 守衛 / 巡邏 / 遊蕩. Spray: design 設計 · layer 圖層 · sticker 貼紙 ·
canvas 畫布 · opacity 不透明度. Bot people: kind of people 玩家類型 · trait 特徵 · weight 權重.

## In game

Chat tags: Server 伺服器 · Game Mode 遊戲模式 · Match 比賽 · Host 房主 · Report 檢舉 · Squads 小隊. On / Off
開 / 關 · Quick actions (F4) 快捷操作 · save a spot / teleport 存點 / 傳送 · lap 圈 · checkpoint 檢查點 ·
Jailbreak: warden 典獄長 · prisoner 囚犯 · guard 獄警 · rebel 叛亂者 · freeday 自由日 · last request 最後請求（LR）
· duel 決鬥 · kill on sight 格殺勿論 (a status: 「X 已被列為格殺勿論」). Last Stand: wave 第 %d 波 · barricade
路障 · revive 救起. Battle Royale: zone 安全區 · supply drop 空投 · knocked down 倒地. Rarity 普通 / 優秀 /
稀有 / 史詩 / 傳說.

## Added while translating

(Helpers append settled terms here; the lead merges them.)
- Option labels (GMS_*_V, quoted in rules notes): Bots can be rude 機器人可以很嗆 · Their own way 照自己的方式 ·
  Mostly 大多會 · Always 一定會 · Rarely 很少 · Radio only 僅無線電 · Any 不限 · Same as the app 與 App 相同 ·
  Spawn protection 出生保護 · Team spawns 隊伍出生點.
- Settled while translating (lead sweep 2026-12-05): graph (Studio, community) 圖表 · Event Graph 事件圖表 ·
  push to talk 按鍵說話 · Direct (friends method) 直連 · waypoints 路徑點 · map hint 提示點 · Replay 重播 ·
  recording (Map simulator) 錄製檔 · Who can join options 本網路 / 知道位址的任何人 / 在 Steam 上列出 ·
  On the Loner-Strike server list 列在 Loner-Strike 伺服器清單上 · Website, downloads & Discord 網站、下載與 Discord ·
  Rotation & extras 地圖輪替與其他 (額外 can't stand alone as a noun) · Spectators & demos 觀戰與錄影 · Security and health 安全與運作狀態 ·
  Check the machine 檢查主機 · Set it up like 設定方式 (我的遊戲 / 從頭開始) · tunnel token 通道權杖 · visit
  counter 瀏覽計數器 · daily restart 每日重新啟動 · fill-ins 插入項 · join messages 進出提示 · package 資源包 ·
  Quick add node names (toolsCommon) match studio/nodes titles: 分支 · 延遲 · 執行 N 次 · 只執行一次 · 對每位玩家 ·
  For 迴圈 · 閘門 · 列印字串 · 重複 · 序列 · While 迴圈 · 對每一列 · 拆開 · 取得列 · 建立.
- Studio and editor: handle 控制代碼 · Spawner 生成點 · interactable 可互動物件 · upgrade bench 升級工作台 · Holds
  (array pin) 元素類型 · Optional 可不填 · Gate 閘門 · Loop Body 迴圈主體 · casting 型別轉換 · view model 第一人稱模型 ·
  channel 聲道 · Make it mine 改成我的 · Starter library 入門資源庫 · Gameplay 玩法 · component 元件 · Content
  browser / drawer 內容瀏覽器 / 內容抽屜 · Budget 預算 · precache 預快取 · Isolate 單獨顯示 · leak line 漏洞線 ·
  shear 推移 · decal 貼花 · sprite kept (sprite frame 影格).
- Creatures: tier 第 N 階 · enraged 狂暴 · stand-in 替身 · home range 活動範圍 · lineup 波次編排 · pack round 群襲回合 ·
  runner / brute / spitter 跑者 / 壯漢 / 吐酸者; Gonarch, Snark, Vortigaunt, Barnacle kept.
- In game: freekill 濫殺 · Simon Says 老師說 · red light, green light 紅燈綠燈 · warday 戰爭日 · armory 軍械庫 ·
  the ring 擂台 · mystery box 神秘箱 · extraction 撤離點 · capture point 據點 · class 職業 · loot up 搜刮.
- Servers: checksum 總和檢查碼 · manifest 清單檔 · listen address 監聽位址 · announcer 播報員 · People (tab group) 人員.
- Settled by the validation (2026-12-05), one word each, swept: shotgun 霰彈槍 (auto shotgun 連發霰彈槍) ·
  grappling hook 鉤索 · crosshair 準星 (never 準心) · hold an angle 架槍 · respawn 重生 (never 復活) ·
  revive / revive time / Quick revive 救起 / 救起時間 / 快速救起 · Double tap (perk) 連發 (雙擊 = double-click) ·
  favorite maps 收藏 (app and game); the server browser's and file browsers' Favorites stay 我的最愛 ·
  the Loner-Strike list / community listing 清單 (never 列表) · Sounds (page, sidebar, tab) 音效 ·
  talk back (bots reply) 回話 (回嘴 = sass back) · internet bots / scanners 自動程式 (機器人 = game bots only) ·
  recover unsaved work 救回 (復原 is Undo) · copy (noun, duplicates) 副本 · cordon box 隔離區方框 (方塊 = Box tool) ·
  stretch 拉伸 · map hint file 提示點檔 · sprite frame 影格 (frames 個影格), frame rate FPS · Not solid 非實心 ·
  player slot (number) 編號, (capacity) 名額; entity limit 實體數量 (never 欄位, a form/table field) ·
  Forget (take off a list) 移除 · keep a view / camera 記住視角 / 記住攝影機位置 · creature home spot 原位
  (據點 = capture point) · extraction point pin 撤離點 · hiding spot 藏身點 · cover (nav) 掩護 · push zone 推力區 ·
  Taiwan words: 搜尋 / 尋找 (not 搜索 / 查找), 點一下 (not 點擊), 在玩 / 線上 (not 在線), 重新啟動 (not 重啟),
  3D 檢視 for a viewer pane, 熱度圖, 碎嘴王 / 美食控 / 英國小子 for the bot kinds.
- Players and bots are never 他 or 牠: 對方 / 該玩家 / 玩家 / 機器人; 牠 only for creatures. Plural 他們 for
  people in general is fine; for players on a server prefer 玩家.
- Studio short labels on a pin take the sense of their own node (not of the node that shares the English):
  Volume on sound nodes 音量, Pitch on Rotate Vector 俯仰, Item on array nodes 項目, Players (list pin) 玩家,
  Forward 前方, Hit (yes/no) 是否命中, Count (how many) 數量. Win limit (mp_winlimit) 勝利回合上限.

## 1.2 graduation batch (checks, drafts, quit guard)

Unsaved changes 未儲存的變更 · Don't save 不儲存 · Quit / Update / Restart without saving 不儲存直接結束 / 更新 /
重新啟動 · recovery copy 救回副本 · draft 草稿 · Recover / Discard 救回 / 捨棄 · Untitled 未命名 · orphaned 已失效 ·
bad or repeated id id 無效或重複 · plain punctuation 一般標點 · hidden server 隱藏伺服器 · stock maps 原版地圖 ·
run-time error 執行階段錯誤 · crashed 當掉 (crash report 當機報告) · table row / column 列 / 欄 · Plugin diag: tag 標籤（tag）·
declaration 宣告 · expression 運算式 · nesting 巢狀 · deprecated 已棄用 · public / forward / native / const kept.
`{{what}}` words for Studio checks are bare nouns (函式、巨集、結構、自訂事件), glued before 「{{name}}」.

## 2.0 terms

Settled by the zh-TW lead, 2026-12-21, from terms-2.0.md. Use these words everywhere (app, server.json, nodes,
loner_tw.txt, bot chat where it names them). Taiwan words, not zh-CN converted (盃 not 杯, 準決賽, 周邊 not 外設).
Career and the parody names (career-names.md) stay in Latin letters, half-width space next to Chinese
（「開始一個新 Career」）.

Career, the mode and its pages:
- Career → Career (name, never 生涯; a noun around it only where grammar needs one: Career 模式)
- Careers (list) → Career 列表 · New career → 新 Career (button 建立 Career); "your career" → 你的 Career
- Home (tab) → 首頁 · The week / Week → 本週 (tab) / 週（第 {{n}} 週、下週）
- Locker room → 休息室 (the clan's IRC chat; a name, keep it even though it is IRC)
- Team (tab) → 戰隊 · League → 聯賽 · Web → 網頁 (the in-app browser)
- Career settings → Career 設定
- Living world → 生動世界 (presets Focused / Lively / Full → 精簡 / 熱鬧 / 完整) · Custom world → 自訂世界

Career concepts:
- clan → 戰隊 (shipped; never 公會 / 俱樂部) · clan tag → 戰隊標籤 · clan fund → 戰隊基金 (chip in 出錢 / 湊錢)
- player (a clan member) → 選手 / 隊員 (玩家 stays for people in a game or on a server)
- night → 晚（今晚、那一晚、下一晚、第 3 晚; never 夜間） · match night → 聯賽之夜 · cup match → 盃賽
- rest night / free day → 休息夜 / 空閒日
- Play it / Watch / Let bots play → 親自上場 / 觀戰 / 交給機器人 (buttons 上場 / 觀戰 / 交給機器人)
- hidden server → 隱藏伺服器 (shipped)
- Match simulation → 比賽模擬 (Quick / Light / Balanced / Full → 快速 / 輕度 / 均衡 / 完整)
- Tryouts → 試訓 (sign someone 簽下) · Transfers → 轉會 · roster → 陣容 · roster lock → 陣容鎖定
- ringer → 外援 (one night's stand-in) · bench → 替補 · the five / tonight's five → 先發五人 / 今晚先發
- Captain / Coach → 隊長 / 教練 · caller / In-game leader (IGL) → 指揮 / 指揮（IGL）
- positions Entry, AWPer, Lurker, Support, Anchor → 突破手 / 狙擊手 / 自由人 / 輔助 / 主防
  (the bot-people play style Lurker keeps its shipped word)
- morale / form / nerve / tired → 士氣 / 狀態 / 心態 / 疲勞 (form on fire / steady / a bit cold → 手感火燙 / 穩定 / 手有點冷)
- Played together (chemistry) → 共同出賽（默契）; chemistry alone 默契
- scrim → 約戰 (shipped) · Scrim reputation → 約戰口碑
- rival / Rival skill → 宿敵 / 對手強度 (Gentle / Normal / Steep → 溫和 / 普通 / 強勁)
- Consequences → 落敗代價 (Relaxed / Standard / Hardcore → 輕鬆 / 標準 / 硬核)
- Pace → 節奏 (Your own pace / Real time → 自己的節奏 / 即時)
- Open, Main, Premier, Invite → kept English (division names; league names are built from them)
- playoffs / semifinal / final / table → 季後賽 / 準決賽 / 決賽 / 積分榜
- Weekend cup / Regional cups → 週末盃 / 地區盃 · World Cyber Gathering kept
- Hall of Fame / Legacy / finale → 名人堂 / 傳承 / 終章
- Trophy cabinet / Scoreboards → 獎盃櫃 / 計分板截圖
- Gear → 周邊 (CRT, mouse, headset: what Taiwan players call their hardware, 電競周邊) · Away → 缺席
- Make a player → 建立選手 (.lsplayer kept)
- Co-op / officer → 合作 / 幹部 (Co-op mode 合作模式)

Practice, tactics, reviews:
- Practice → 練習 · Drills → 練習項目 (Grenades 投擲物 · Prefire 預瞄 · Retakes 回防 · Aim & DM warmup 瞄準與 DM 熱身 ·
  Executes 戰術執行)
- Dry run → 走位演練 · Practice match / sparring clan → 練習賽 / 陪練戰隊
- Lineup library / Jump throw key → 投擲點位庫 / 跳投鍵 (lineup = 投擲點位)
- Tactics (tool) → 戰術 · plan / Playbook / Saved throws → 方案 / 戰術本 / 已存投擲
- Plan trail → 路線指引
- Quick play → 快速遊戲 · Match reviews / the coach → 賽後檢討 / 教練
- Quick bot test → 機器人快速測試 · test range → 靶場

Studios and creation (pattern of 生物工作室):
- Weapon Studio → 武器工作室 · Class Studio → 職業工作室 · Skin Studio → 造型工作室 (skin = 造型, shipped)
- Weapons & items → 武器與道具 · base weapon → 基礎武器 · class → 職業
- power / ability → 能力 / 技能 (an ability is a key that fires up to 4 powers: 一個技能最多觸發 4 個能力)
- sticker / recolor → 貼紙 / 改色
- Mode balance / Bot people / Bot chat → 模式平衡 / 機器人玩家 (shipped) / 機器人聊天

Bots, voice, memory:
- AI Conversation → AI 對話 (shipped name, always)
- Bot voices → 機器人語音 · voice pack / pack lines / live lines → 語音包 / 語音包台詞 / 即時台詞
- Talk vs type → 說話與打字
- Mic spammers → 麥霸 (bots blasting music or clips on the mic)
- Men and women → 男女比例 (share of women 女性比例)
- Memory / Bots remember you → 記憶 / 機器人記得你
- Bot friends → 機器人好友
- looks (Photo, Model, Voice) → 外觀（照片、模型、聲音）
- AI & voice (server tab) → AI 與語音 (shipped)

Overlay, sharing, devices:
- Overlay / overlay key → 覆蓋介面 / 覆蓋介面按鍵 (as Discord / NVIDIA 繁中 say 遊戲內覆蓋) · In-game menu → 遊戲內選單
- Phone page / Use on your phone → 手機面板 / 在手機上使用 (shipped)
- borderless window → 無邊框視窗
- Share / share card → 分享 / 分享卡片
- Steam Deck controls → Steam Deck 按鍵配置

Settled while translating (translators append one line each below):
- (app-01) Clan (career tab) → 戰隊資料 (Team tab stays 戰隊) · crest / clan logo → 隊徽 · Crest & tag → 隊徽與標籤 · division (word around Open/Main…) → 級別（「{{division}} 級別」）
- (app-01) seasons → 春季 / 夏季 / 秋季 / 冬季; "{{season}} {{year}}" → 「{{year}} 年{{season}}」 · quarterfinal / groups → 八強賽 / 分組賽 · promoted / relegated → 升級 / 降級
- (app-01) trade (a kill) → 補槍 · opening duel / first kill → 開局對槍 / 首殺 · full buy / save / force buy → 全起 / ECO / 強起 · forfeit / no-show → 判負 / 缺賽
- (app-01) rivalry / derby / grudge → 宿怨 / 德比戰 / 宿怨之戰 · reputation → 口碑 · cheating claim → 開外掛檢舉 · map veto / strike → 地圖 BP / 禁 · shoutbox → 留言板
- (app-01) player stats Aim / Reflexes / Nerve / Teamwork / Utility / Aggression → 瞄準 / 反應 / 心態 / 團隊合作 / 道具運用 / 侵略性 · tryout candidate → 人選 · transfer file (.lscareer) → 轉移檔
- (app-01) Bot friends kinds Met in a game / Made / After a real player → 在遊戲中認識 / 自己做的 / 以真人為原型 · Always bring → 一定帶 · Soundboard (mic spam) → 音效板 · #pickup game → #pickup 路人局
- (app-02) no-show → 缺賽 (Away stays 缺席 per 2.0 terms; app-01's 缺席 for no-show collides with it: align on 缺賽) · Graveyard / memorial → 墓園 / 紀念碑 · vacation → 休假 · world code / world seed → 世界代碼 / 世界種子
- (app-02) suggest / overrule / call (a plan) → 建議 / 推翻 / 下指令 · rotate → 轉點 · star player → 王牌 · tier (league editor) → 級別 · Custom (badge) → 自訂
- (app-02) jerseys / patch → 隊服 / 布章 (crest on the chest; not 臂章) · engraved gun → 刻名武器 · clutch decal → 殘局貼花 · MVP trim → MVP 金邊 · Scoreboards (screenshots) → 計分板截圖 · Game feel → 比賽臨場感 (not 遊戲感) · Light (level) → 輕量
- (lead) bigger clans → 大戰隊
- (app-03) nav hubs in menu paths: Host → 架設 (「架設 › 新增伺服器」) · Create → 創作 (「創作 > 遊戲模式工作室」) · Downloads & features → 下載與功能 · speech / order model → 語音辨識模型 / 指令模型 · phrase matcher → 片語比對 · written line (AI fallback) → 預寫台詞
- (app-03) co-op: ready check → 準備確認 · off-night → 場外練習 · night server → 比賽伺服器 · Classes: ability menu → 技能選單 · cooldown (Ready again after) → 冷卻時間 · stock player → 原版玩家 · passive (Always on) → 常駐 · Build a drill → 建立練習項目
- (app-03) Bot chat page: section → 段落 · flag → 旗標 · thread → 對話串 · regulars → 常客 · teabag → 蹲屍 · Steam Deck: Edit Layout 編輯配置 · Radial Menu 放射狀選單 · D-pad 方向鍵 · trackpad 觸控板
- (app-06) Weapon Studio: base weapon 基礎武器 · Part only (split child) 僅作為部件 · projectile 投射物 · clip / spare ammo 彈匣 / 備彈 · recoil / spread 後座力 / 擴散 · fire modes 半自動 / 全自動 / 點放 / 泵動 / 栓動 · Alt fire 次要開火 · power-up 強化道具 · logic graph 邏輯圖表 · node titles used: On Weapon Fire 武器射擊時 · On Weapon Hit 武器命中時 · On Projectile Land 投射物落地時 · Set Class 設定職業
- (app-06) Tactics: stop 停留點 · group 小組 · Bomb carrier 揹包手 · Rotator 補位手 · split / fake / stack 分攻 / 假打 / 堆點 · gun rounds 長槍局 · "Bots use tactics" (GMS_BOT_LS_PLANS) 機器人使用戰術 · Skins: tint / hue / color 染色 / 色相 / 換色 · Map extras 地圖附加 · Test & fix 測試與修復 · Customize 個人化 · Watch 觀看
- (app-04) editor: invalid solid → 無效幾何體 (valid brushes 有效筆刷) · Triangulate → 三角化 · Terrain tool 地形 (sculpt 雕塑, Raise/Lower/Flatten/Smooth/Noise/Walkable 升高/降低/整平/平滑/雜訊/可行走, falloff 衰減, heightmap 高度圖, cell 格子, Resample 重新取樣) · surf ramp 衝浪斜坡 · sky box 天空盒 · texture light 材質光源 · compile profile / switch 編譯設定檔 / 參數 · portal kept (portal 檔 .prt) · path corner 路徑點 · Detail (func_detail) 細節
- (app-04) Map tests: Timings 跑圖時間 · stock weapon 原版武器 · Weapon test 武器測試 · time to kill / win share 擊殺時間 / 勝率 · Test plans 測試方案
- (app-04) Locker room IRC: "has quit" * {{name}} 已離線（…） · "sets mode +m" 設定模式 +m · ghosting (via HLTV) 偷看轉播報點 · frag movie 擊殺影片 · bootcamp 集訓 · shoutcast / caster 賽評 · ladder (site) 天梯 · guestbook 留言板 · partner 另一半 (never 他/她)
- (botchat-01) Jailbreak bot chat: freekill 濫殺 (lead: same as the game text) · KOS 格殺勿論 · ring 擂台 · cells 牢房 · Simon Says 老師說 for the bot warden (game JB_ORDER_SIMON); a bot answering a person's "simon says" keeps it English (orders/zh-TW.ini maps no JB phrase) · 2005 Taiwan stand-ins: myspace 無名, anime con FF/漫博, limewire kuro, pokemon 神奇寶貝
- (rust-01) off-night → 場外練習 · ready check → 準備確認 · co-op nights → 合作之夜 · behavior (Weapon Studio check lines) → 能力 · invalid solid → 無效幾何體 · fence (gamelimits) → 隔離 · ramp lip → 平頂 · Map (BSP) / Brushes (CSG) / Normal (FGD values) kept English in 「」
- (game-01) Practice in game: lineup 投擲點位 · Path preview / Real path 軌跡預覽 / 實際軌跡 · Flash check 閃光檢查 · Target drills 標靶練習 · Shooting aids 射擊輔助 · wallbang 穿牆射擊 (noclip stays 穿牆) · taps / bursts 單發 / 點射 · stopped shots 急停射擊 · Scrapbook 計分板截圖 (剪貼簿 = clipboard) · ZE "classic ZE" 經典 ZE
- (nodes-01) powers (Weapon/Class Studio, Apply Power): Slow 減速 · Freeze 冰凍 · Burn 燃燒 · Poison 中毒 · Mark (red glow) 標記（紅光） · Knockback 擊退 · Heal 治療 · Speed 加速 · Shield 護盾 · Damage boost / power-up 傷害強化 · Invisible 隱形 · Double jump 二段跳 · Wall climb 爬牆 · Jetpack 噴射背包 · alt fire 次要開火 · touch / carried item 觸碰型 / 攜帶型道具
- (nodes-01) new event node titles end in 時 (武器射擊時, 武器命中時, 投射物落地時, 職業選定時, 技能使用時, 成為典獄長時, 通過檢查點時…), apart from shipped Weapon Fired 武器開火 / Checkpoint Reached 抵達檢查點 · Apply / Clear Powers 套用能力 / 清除能力 · Use Ability 使用技能 · Bot Say 機器人說話 · hint kinds: Base spot 基地點 (others as toolsCommon)
- (app-05) Named bots → 指定機器人 · hubs Create / Library → 創作 / 資源庫 · Jump to → 跳至 · radar (overview, 2.0 wording) → 雷達圖（俯視圖 in parentheses） · sparring side (Practice) → 陪練方 · Era demos → 當年錄影 · off-night → 場外練習 (as coop)
- (app-05) Locker room IRC: sets away → 「* X 設定離開：…」 · topic changed → 「* 主題已變更：「…」」 · smurf → 小號 · ace → ACE · Mic spam (Looks/People) → 麥霸
- (lead, after validators) Map extras → 地圖附加功能 · spare ammo → 備用彈藥 (as shipped nodes) · Rotator → 轉點手 · stock weapon → 原版武器 · path corner → 路徑角點 (路徑點 = bot waypoint) · Timings → 跑圖時間 · freekill → 濫殺 · guestbook and shoutbox are the same clan-site board: 留言板
- (top-6) Add existing servers: Remove from this computer only → 只從這台電腦移除 · look for servers (adopt) → 尋找伺服器 · Where it runs → 執行位置 · quoted Add one you already run = shipped 「加入你已在執行的伺服器」
